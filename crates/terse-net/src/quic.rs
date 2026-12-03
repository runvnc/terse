//! QUIC for encrypted relays (NETWORK 3, "Transports"), on both sides.
//!
//! A `wss://` relay is reached first over QUIC (RFC 9000, TLS 1.3) on UDP
//! at the URL's host and port, ALPN [`ALPN`]. The client opens one
//! bidirectional stream; on it each side sends the relay protocol's
//! messages, each preceded by its length (4 bytes, little-endian). There
//! is no HTTP and no WebSocket. [`crate::relay::connect_link`] falls back
//! to the WebSocket over TLS when QUIC is unavailable.
//!
//! quinn runs on a small tokio runtime of its own ([`runtime`]); the rest
//! of the crate, and the relay, stay blocking: a [`Link`] waits on the
//! runtime from the calling thread (`block_on`), as a TCP stream with
//! timeouts would.
//!
//! Certificates are checked as over TCP ([`crate::tls::quic_client_config`]),
//! with the user's authorities and pins. TLS sessions are resumed, but no
//! early data (0-RTT) is sent or accepted: a request is never replayed.

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn::{Connection, ConnectionError, Endpoint, IdleTimeout, RecvStream, SendStream, TransportConfig, TransportErrorCode, VarInt};

/// The ALPN of the relay protocol over QUIC (NETWORK 3).
pub const ALPN: &[u8] = b"terse/1";
/// How long a client waits for QUIC before it starts the WebSocket over
/// TLS beside it (NETWORK 3: a short time).
pub const HEAD_START: Duration = Duration::from_millis(300);
/// How long a client remembers that QUIC to a relay was unavailable, and
/// goes to the WebSocket at once (NETWORK 3).
pub const UNAVAILABLE_FOR: Duration = Duration::from_secs(600);
/// A connection with nothing received for this long is closed (each side
/// proposes it; the shorter wins).
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// A client sends a keep-alive this often on a silent connection, so that
/// a NAT keeps its UDP mapping.
pub const CLIENT_KEEP_ALIVE: Duration = Duration::from_secs(15);
/// The longest message either side accepts: as over the WebSocket
/// ([`crate::relay::MAX_MESSAGE`]), with room so that an oversize put
/// still reaches the relay to be refused.
pub const MAX_MESSAGE: usize = crate::relay::MAX_MESSAGE;
/// A relay's flow-control windows per connection: what a client may send
/// ahead of the relay reading it, and what the relay keeps unacknowledged.
pub const RELAY_RECEIVE_WINDOW: u32 = 256 * 1024;
pub const RELAY_SEND_WINDOW: u64 = 512 * 1024;
/// A client's receive window: a whole get reply in one flight.
pub const CLIENT_RECEIVE_WINDOW: u32 = 2 * 1024 * 1024;
/// Handshakes a relay carries at once at most (besides its connections).
pub const MAX_HANDSHAKES: usize = 1024;

/// Application error codes a relay closes a QUIC connection with
/// (NETWORK 3): those of the HTTP refusals of a WebSocket handshake.
pub mod code {
    /// Closed normally.
    pub const DONE: u32 = 0;
    /// A message that could not be read (its length is 0 or too large, or
    /// a message of a known type is malformed).
    pub const MALFORMED: u32 = 1;
    /// The relay does not accept the client's address (its policy).
    pub const FORBIDDEN: u32 = 403;
    /// Too many connections from the client's address.
    pub const TOO_MANY_FROM_ADDRESS: u32 = 429;
    /// Too many connections in all.
    pub const TOO_MANY: u32 = 503;
}

/// The runtime quinn runs on: two threads, for every QUIC connection of
/// the process.
pub fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("terse-quic")
            .enable_all()
            .build()
            .expect("the QUIC runtime")
    })
}

/// One relay connection over QUIC: its one stream, read and written from
/// a blocking thread.
pub struct Link {
    conn: Connection,
    send: SendStream,
    recv: RecvStream,
    /// Bytes received that do not make a whole message yet.
    inbox: Vec<u8>,
    write_timeout: Duration,
    /// The other side finished its stream.
    ended: bool,
}

fn io_err(kind: io::ErrorKind, what: impl std::fmt::Display) -> io::Error {
    io::Error::new(kind, what.to_string())
}

fn connection_error(e: &ConnectionError) -> io::Error {
    let kind = match e {
        ConnectionError::TimedOut => io::ErrorKind::TimedOut,
        ConnectionError::LocallyClosed => io::ErrorKind::NotConnected,
        // A relay refusing the connection just after the handshake
        // (NETWORK 3): said in words.
        ConnectionError::ApplicationClosed(c) if [403, 429, 503].contains(&c.error_code.into_inner()) => {
            return io_err(io::ErrorKind::ConnectionRefused, refusal_words(c.error_code.into_inner()));
        }
        _ => io::ErrorKind::ConnectionAborted,
    };
    io_err(kind, e)
}

impl Link {
    pub fn new(conn: Connection, send: SendStream, recv: RecvStream, write_timeout: Duration) -> Self {
        Link { conn, send, recv, inbox: Vec::new(), write_timeout, ended: false }
    }

    /// The address of the other side.
    pub fn remote(&self) -> SocketAddr {
        self.conn.remote_address()
    }

    /// The round-trip time measured (for `terse relay info`).
    pub fn rtt(&self) -> Duration {
        self.conn.rtt()
    }

    /// Sends one message, waiting at most the write timeout for the other
    /// side to take it in.
    pub fn send(&mut self, message: &[u8]) -> io::Result<()> {
        if message.is_empty() || message.len() > MAX_MESSAGE {
            return Err(io_err(io::ErrorKind::InvalidInput, format!("a message of {} bytes", message.len())));
        }
        let head = (message.len() as u32).to_le_bytes();
        let send = &mut self.send;
        let written = runtime().block_on(async {
            tokio::time::timeout(self.write_timeout, async {
                send.write_all(&head).await?;
                send.write_all(message).await
            })
            .await
        });
        match written {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(io_err(io::ErrorKind::BrokenPipe, e)),
            Err(_) => Err(io_err(io::ErrorKind::TimedOut, "the other side did not take a message in time")),
        }
    }

    /// Writes bytes on the stream as they are, with no length before them
    /// (tests of what a relay does with malformed lengths).
    pub fn send_raw(&mut self, bytes: &[u8]) -> io::Result<()> {
        let send = &mut self.send;
        runtime().block_on(async { send.write_all(bytes).await }).map_err(|e| io_err(io::ErrorKind::BrokenPipe, e))
    }

    /// The next whole message in the inbox, if there is one.
    fn take(&mut self) -> io::Result<Option<Vec<u8>>> {
        if self.inbox.len() < 4 {
            return Ok(None);
        }
        let len = u32::from_le_bytes(self.inbox[..4].try_into().unwrap()) as usize;
        if len == 0 || len > MAX_MESSAGE {
            return Err(io_err(io::ErrorKind::InvalidData, format!("a message of {len} bytes")));
        }
        if self.inbox.len() < 4 + len {
            return Ok(None);
        }
        let rest = self.inbox.split_off(4 + len);
        let mut message = std::mem::replace(&mut self.inbox, rest);
        message.drain(..4);
        Ok(Some(message))
    }

    /// The next message, waiting at most `wait` for it (`Ok(None)`: none
    /// came). An error once the other side has closed its stream or the
    /// connection, or sent a length that is 0 or too large.
    pub fn recv(&mut self, wait: Duration) -> io::Result<Option<Vec<u8>>> {
        let deadline = Instant::now() + wait;
        loop {
            if let Some(m) = self.take()? {
                return Ok(Some(m));
            }
            if self.ended {
                let why = if self.inbox.is_empty() { "the other side closed the connection" } else { "the connection ended inside a message" };
                return Err(io_err(io::ErrorKind::ConnectionAborted, why));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            let recv = &mut self.recv;
            // A read is cancel-safe: when the wait ends first, nothing is lost.
            let got = runtime().block_on(async { tokio::time::timeout(left, recv.read_chunk(MAX_MESSAGE, true)).await });
            match got {
                Err(_) => return Ok(None),
                Ok(Ok(Some(chunk))) => self.inbox.extend_from_slice(&chunk.bytes),
                Ok(Ok(None)) => self.ended = true,
                Ok(Err(quinn::ReadError::ConnectionLost(e))) => return Err(connection_error(&e)),
                Ok(Err(e)) => return Err(io_err(io::ErrorKind::ConnectionAborted, e)),
            }
        }
    }

    /// Closes the connection with an application error code ([`code`]).
    pub fn close(&mut self, code: u32, reason: &str) {
        let _ = self.send.finish();
        self.conn.close(VarInt::from_u32(code), reason.as_bytes());
    }

    /// Finishes this side's stream and waits (at most `wait`) for the
    /// other side to have everything sent, then closes the connection.
    pub fn finish(&mut self, wait: Duration) {
        let _ = self.send.finish();
        let send = &mut self.send;
        let _ = runtime().block_on(async { tokio::time::timeout(wait, send.stopped()).await });
        self.conn.close(VarInt::from_u32(code::DONE), b"");
    }
}

// ---------------------------------------------------------------------
// The client side.

/// Why a QUIC attempt failed, and so whether the client may fall back to
/// the WebSocket over TLS (NETWORK 3).
#[derive(Debug)]
pub enum Failure {
    /// QUIC is unavailable to this relay from here: no answer, UDP
    /// blocked, or a handshake that failed for a reason of the transport
    /// (no QUIC, not this protocol's ALPN). The client may fall back.
    Unavailable(io::Error),
    /// The relay was reached over QUIC and the connection failed for
    /// another reason: a certificate that is not trusted (the same check
    /// as over TCP), or the relay refusing the connection. No fallback.
    Failed(io::Error),
}

impl Failure {
    pub fn error(self) -> io::Error {
        match self {
            Failure::Unavailable(e) | Failure::Failed(e) => e,
        }
    }
}

/// The client endpoints, one per address family, made when first needed.
fn client_endpoint(v6: bool) -> io::Result<Endpoint> {
    static ENDPOINTS: Mutex<[Option<Endpoint>; 2]> = Mutex::new([None, None]);
    let mut eps = ENDPOINTS.lock().unwrap();
    let slot = &mut eps[usize::from(v6)];
    if let Some(e) = slot {
        return Ok(e.clone());
    }
    let any: SocketAddr = if v6 { "[::]:0".parse().unwrap() } else { "0.0.0.0:0".parse().unwrap() };
    let _in = runtime().enter();
    let e = Endpoint::client(any)?;
    *slot = Some(e.clone());
    Ok(e)
}

fn client_transport() -> TransportConfig {
    let mut t = TransportConfig::default();
    t.max_concurrent_bidi_streams(VarInt::from_u32(0))
        .max_concurrent_uni_streams(VarInt::from_u32(0))
        .max_idle_timeout(Some(IdleTimeout::try_from(IDLE_TIMEOUT).unwrap()))
        .keep_alive_interval(Some(CLIENT_KEEP_ALIVE))
        .stream_receive_window(VarInt::from_u32(CLIENT_RECEIVE_WINDOW))
        .receive_window(VarInt::from_u32(2 * CLIENT_RECEIVE_WINDOW))
        .datagram_receive_buffer_size(None);
    t
}

/// Whether this machine has a route to `addr` (no packet is sent): an
/// IPv6 address on a network without IPv6 is skipped.
fn routable(addr: &SocketAddr) -> bool {
    let any = if addr.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    UdpSocket::bind(any).and_then(|s| s.connect(addr)).is_ok()
}

/// The words for a relay that refused a QUIC connection (NETWORK 3, the
/// codes of [`code`]).
fn refusal_words(c: u64) -> String {
    match c {
        429 => "too many connections from this address; try again later".into(),
        503 => "the relay has too many connections; try again later".into(),
        403 => "the relay does not accept connections from this address (its operator's policy)".into(),
        c => format!("the relay closed the QUIC connection (code {c})"),
    }
}

/// The TLS alert `no_application_protocol`, as a QUIC error code.
const NO_APPLICATION_PROTOCOL: u8 = 120;

fn classify(e: ConnectionError, refused: &crate::tls::Refusal) -> Failure {
    if let Some(r) = refused.lock().unwrap().take() {
        return Failure::Failed(io_err(io::ErrorKind::InvalidData, crate::tls::failure_words(&r)));
    }
    match e {
        ConnectionError::ApplicationClosed(c) => {
            Failure::Failed(io_err(io::ErrorKind::ConnectionRefused, refusal_words(c.error_code.into_inner())))
        }
        ConnectionError::ConnectionClosed(c) if c.error_code == TransportErrorCode::CONNECTION_REFUSED => {
            Failure::Failed(io_err(io::ErrorKind::ConnectionRefused, refusal_words(503)))
        }
        ConnectionError::ConnectionClosed(c) if c.error_code == TransportErrorCode::crypto(NO_APPLICATION_PROTOCOL) => {
            Failure::Unavailable(io_err(io::ErrorKind::Unsupported, "QUIC is served there, but not the relay protocol (terse/1)"))
        }
        ConnectionError::TimedOut => Failure::Unavailable(io_err(io::ErrorKind::TimedOut, "no QUIC answer")),
        e => Failure::Unavailable(connection_error(&e)),
    }
}

/// Opens a QUIC connection to the relay named `host`, and its stream:
/// to the first of `addrs` of each address family this machine has a
/// route to, both at once (as TCP tries one address after another), the
/// first to connect being kept. Waits at most `timeout`, or until
/// `cancel` is set. `addrs` are the addresses resolved and checked for
/// the relay ([`crate::relay::resolve`]); no name is resolved again.
pub fn connect(host: &str, addrs: &[SocketAddr], timeout: Duration, cancel: &AtomicBool) -> Result<Link, Failure> {
    type Opened = Result<(Connection, SendStream, RecvStream), ConnectionError>;
    let unavailable = |kind, what: &str| Failure::Unavailable(io_err(kind, what));
    let mut picked: Vec<SocketAddr> = Vec::new();
    for a in addrs {
        if !picked.iter().any(|p| p.is_ipv6() == a.is_ipv6()) && routable(a) {
            picked.push(*a);
        }
    }
    if picked.is_empty() {
        return Err(unavailable(io::ErrorKind::NetworkUnreachable, "no route for UDP"));
    }
    let name = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(Opened, crate::tls::Refusal)>();
    let mut tasks = Vec::new();
    let mut last = None;
    for addr in picked {
        let (tls, refused) = crate::tls::quic_client_config(name, ALPN).map_err(Failure::Failed)?;
        let tls = QuicClientConfig::try_from(tls).map_err(|e| Failure::Failed(io::Error::other(e)))?;
        let mut config = quinn::ClientConfig::new(Arc::new(tls));
        config.transport_config(Arc::new(client_transport()));
        // quinn starts the connection's driver on the runtime.
        let _entered = runtime().enter();
        let connecting = match client_endpoint(addr.is_ipv6()).and_then(|e| e.connect_with(config, addr, name).map_err(io::Error::other)) {
            Ok(c) => c,
            Err(e) => {
                last = Some(Failure::Unavailable(e));
                continue;
            }
        };
        let tx = tx.clone();
        tasks.push(runtime().spawn(async move {
            let opened = async {
                let conn = connecting.await?;
                let (send, recv) = conn.open_bi().await?;
                Ok((conn, send, recv))
            };
            let _ = tx.send((opened.await, refused));
        }));
    }
    drop(tx);
    let stop = |tasks: &[tokio::task::JoinHandle<()>]| tasks.iter().for_each(|t| t.abort());
    let deadline = Instant::now() + timeout;
    loop {
        if cancel.load(Ordering::Relaxed) {
            stop(&tasks);
            return Err(unavailable(io::ErrorKind::Interrupted, "given up for the WebSocket"));
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            stop(&tasks);
            return Err(unavailable(io::ErrorKind::TimedOut, "no QUIC answer"));
        }
        let slice = left.min(Duration::from_millis(20));
        match runtime().block_on(async { tokio::time::timeout(slice, rx.recv()).await }) {
            Err(_) => continue,
            Ok(None) => return Err(last.unwrap_or_else(|| unavailable(io::ErrorKind::TimedOut, "no QUIC answer"))),
            Ok(Some((Ok((conn, send, recv)), _))) => {
                stop(&tasks);
                return Ok(Link::new(conn, send, recv, timeout));
            }
            Ok(Some((Err(e), refused))) => match classify(e, &refused) {
                f @ Failure::Failed(_) => {
                    stop(&tasks);
                    return Err(f);
                }
                f => last = Some(f),
            },
        }
    }
}

/// Relays QUIC was unavailable to lately (`host:port`), until when, and
/// why.
static UNAVAILABLE: Mutex<Option<HashMap<String, (Instant, String)>>> = Mutex::new(None);
/// Relays remembered at most.
const REMEMBERED: usize = 256;

/// Why QUIC to the relay at `authority` (`host:port`) is remembered as
/// unavailable, if it is.
pub fn unavailable(authority: &str) -> Option<String> {
    let mut m = UNAVAILABLE.lock().unwrap();
    let map = m.get_or_insert_with(HashMap::new);
    match map.get(authority) {
        Some((until, why)) if Instant::now() < *until => Some(why.clone()),
        Some(_) => {
            map.remove(authority);
            None
        }
        None => None,
    }
}

/// Remembers that QUIC to the relay at `authority` is unavailable, for
/// [`UNAVAILABLE_FOR`].
pub fn mark_unavailable(authority: &str, why: &str) {
    let mut m = UNAVAILABLE.lock().unwrap();
    let map = m.get_or_insert_with(HashMap::new);
    let now = Instant::now();
    map.retain(|_, (until, _)| now < *until);
    if map.len() >= REMEMBERED {
        map.clear();
    }
    map.insert(authority.to_string(), (now + UNAVAILABLE_FOR, why.to_string()));
}

/// Forgets that QUIC was unavailable to a relay (it worked), or to every
/// relay (`None`: the network changed, or a test begins).
pub fn mark_available(authority: Option<&str>) {
    let mut m = UNAVAILABLE.lock().unwrap();
    match (m.as_mut(), authority) {
        (Some(map), Some(a)) => drop(map.remove(a)),
        (Some(map), None) => map.clear(),
        (None, _) => {}
    }
}

// ---------------------------------------------------------------------
// The relay side.

/// A relay's QUIC configuration: its certificate (`tls`, the one it serves
/// TLS over TCP with) with the ALPN [`ALPN`] and no early data; one
/// bidirectional stream per connection and none the other way; the idle
/// timeout, a keep-alive every `keep_alive` (the relay's pings), and the
/// windows and handshake bounds above.
pub fn server_config(tls: &rustls::ServerConfig, keep_alive: Option<Duration>) -> io::Result<quinn::ServerConfig> {
    let mut tls = tls.clone();
    tls.alpn_protocols = vec![ALPN.to_vec()];
    tls.max_early_data_size = 0;
    let crypto = QuicServerConfig::try_from(tls).map_err(io::Error::other)?;
    let mut config = quinn::ServerConfig::with_crypto(Arc::new(crypto));
    let mut t = TransportConfig::default();
    t.max_concurrent_bidi_streams(VarInt::from_u32(1))
        .max_concurrent_uni_streams(VarInt::from_u32(0))
        .max_idle_timeout(Some(IdleTimeout::try_from(IDLE_TIMEOUT).unwrap()))
        .keep_alive_interval(keep_alive)
        .stream_receive_window(VarInt::from_u32(RELAY_RECEIVE_WINDOW))
        .receive_window(VarInt::from_u32(RELAY_RECEIVE_WINDOW))
        .send_window(RELAY_SEND_WINDOW)
        .datagram_receive_buffer_size(None);
    config.transport_config(Arc::new(t));
    config.max_incoming(MAX_HANDSHAKES).incoming_buffer_size(64 * 1024).incoming_buffer_size_total(8 * 1024 * 1024);
    Ok(config)
}

/// A relay's QUIC endpoint on `socket` (bound to the port of its TCP
/// listener).
pub fn server_endpoint(socket: UdpSocket, config: quinn::ServerConfig) -> io::Result<Endpoint> {
    let _in = runtime().enter();
    Endpoint::new(quinn::EndpointConfig::default(), Some(config), socket, Arc::new(quinn::TokioRuntime))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_unavailable_relays() {
        assert_eq!(unavailable("quic-test.invalid:443"), None);
        mark_unavailable("quic-test.invalid:443", "no QUIC answer");
        assert_eq!(unavailable("quic-test.invalid:443").as_deref(), Some("no QUIC answer"));
        assert_eq!(unavailable("quic-test.invalid:444"), None);
        mark_available(Some("quic-test.invalid:443"));
        assert_eq!(unavailable("quic-test.invalid:443"), None);
    }

    #[test]
    fn refusals_in_words() {
        assert!(refusal_words(429).contains("too many connections from this address"));
        assert!(refusal_words(503).contains("too many connections"));
        assert!(refusal_words(403).contains("does not accept"));
    }
}
