//! QUIC (NETWORK 3, "Transports"): relays in this process serving wss://
//! with a certificate of the private test authority
//! (crates/terse-testkit/tls), over QUIC on UDP and the WebSocket over TLS
//! on TCP at the same port. A client goes over QUIC; falls back to the
//! WebSocket when UDP is closed or dropped (and remembers it); never falls
//! back for a certificate it refuses or a refusal by the relay; and QUIC
//! connections are limited as TCP ones are.

use std::net::{TcpListener, UdpSocket};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use terse_net::relay::{DEFAULT_TIMEOUT, RelayClient, RelayReply};
use terse_net::{BlobStore, Done, Draft, FeedEvent, Identity, Node, blob_id, quic, relay, tls};
use terse_relay::deny::{self, Item};
use terse_relay::limits::{Rate, Rates};
use terse_relay::{DEFAULT_FEED_CAP, Policy, Reason, Relay};

fn certs() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../terse-testkit/tls")
}

fn trust_test_ca() {
    tls::trust_ca_file(&certs().join("ca.pem")).unwrap();
}

fn server(name: &str) -> Arc<tls::ServerConfig> {
    tls::server_config(&certs().join(format!("{name}.pem")), &certs().join(format!("{name}.key"))).unwrap()
}

/// What answers on the relay's UDP port.
enum Udp {
    /// The relay, over QUIC.
    Quic,
    /// Nothing: the port is closed.
    Closed,
    /// A socket that never reads: UDP dropped on the way.
    Blackhole,
    /// Another relay, with this certificate.
    Other(&'static str),
}

struct Started {
    url: String,
    relay: Arc<Relay>,
    _hole: Option<UdpSocket>,
    _other: Option<Arc<Relay>>,
}

fn new_relay(dir: &Path, policy: Policy, cert: &str) -> Arc<Relay> {
    let relay = Arc::new(Relay::with_policy(BlobStore::open(dir, None).unwrap(), policy).unwrap());
    relay.set_tls(Some(server(cert)));
    relay
}

/// A relay at 127.0.0.1 serving the WebSocket over TLS with `cert`, and
/// on the same port's UDP what `udp` says.
fn start(dir: &Path, policy: Policy, cert: &str, udp: Udp) -> Started {
    let relay = new_relay(&dir.join("relay"), policy, cert);
    let (listener, socket) = loop {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        if let Ok(u) = UdpSocket::bind(l.local_addr().unwrap()) {
            break (l, u);
        }
    };
    let url = format!("wss://{}", listener.local_addr().unwrap());
    let (mut hole, mut other) = (None, None);
    match udp {
        Udp::Quic => {
            let r = relay.clone();
            std::thread::spawn(move || terse_relay::serve_quic(socket, r).unwrap());
        }
        Udp::Closed => drop(socket),
        Udp::Blackhole => hole = Some(socket),
        Udp::Other(cert) => {
            let r = new_relay(&dir.join("other"), Policy::unlimited(DEFAULT_FEED_CAP), cert);
            other = Some(r.clone());
            std::thread::spawn(move || terse_relay::serve_quic(socket, r).unwrap());
        }
    }
    let served = relay.clone();
    std::thread::spawn(move || terse_relay::serve(listener, served));
    Started { url, relay, _hole: hole, _other: other }
}

fn reply(c: &mut RelayClient, req: u32) -> RelayReply {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        assert!(Instant::now() < deadline, "no reply to {req}");
        if let Some((_, r)) = c.poll().into_iter().find(|(r, _)| *r == req) {
            return r;
        }
    }
}

fn connected(url: &str) -> (RelayClient, Duration) {
    let mut c = RelayClient::websocket(url, DEFAULT_TIMEOUT);
    let t = Instant::now();
    c.connect().unwrap_or_else(|e| panic!("{url}: {e}"));
    (c, t.elapsed())
}

fn connect_error(url: &str) -> String {
    match relay::connect_link(url, Duration::from_secs(5), false) {
        Ok(l) => panic!("{url}: connected over {}", relay::Transport::describe(&l)),
        Err(e) => e.to_string(),
    }
}

/// Why the relay refused a connection: at once (before the handshake), or
/// by closing it just after with a code (NETWORK 3), which the client
/// keeps as its last failure. Never by falling back.
fn refused(url: &str) -> String {
    let mut c = RelayClient::websocket(url, DEFAULT_TIMEOUT);
    if let Err(e) = c.connect() {
        return e.to_string();
    }
    assert_eq!(c.transport_description(), "QUIC");
    let deadline = Instant::now() + Duration::from_secs(10);
    while c.connected() {
        assert!(Instant::now() < deadline, "{url}: not refused");
        c.poll();
    }
    c.last_failure().unwrap_or_default().to_string()
}

/// Waits until the relay counts `n` connections (it takes a QUIC
/// connection in once its handshake is done, a moment after the client).
fn counted(relay: &Relay, n: usize) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while relay.connection_count() != n {
        assert!(Instant::now() < deadline, "{} connections, not {n}", relay.connection_count());
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn authority(url: &str) -> String {
    url.trim_start_matches("wss://").to_string()
}

/// Put, get, publish, subscribe with entries pushed live, over QUIC, by
/// IP address and by a name that resolves to ::1 as well (where nothing
/// answers).
#[test]
fn everything_works_over_quic() {
    trust_test_ca();
    let (rd, ad, bd) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let s = start(rd.path(), Policy::unlimited(DEFAULT_FEED_CAP), "localhost", Udp::Quic);

    let (mut c, _) = connected(&s.url);
    assert_eq!(c.transport_description(), "QUIC");
    let req = c.info();
    assert!(matches!(reply(&mut c, req), RelayReply::Info(_)));
    assert_eq!(s.relay.connection_count(), 1);
    let blob = vec![7u8; 1_048_576];
    let req = c.put(&blob);
    assert_eq!(reply(&mut c, req), RelayReply::Put(blob_id(&blob)));
    let req = c.get(&blob_id(&blob));
    assert_eq!(reply(&mut c, req), RelayReply::Got(blob.clone()));
    let req = c.get(&[9; 32]);
    assert_eq!(reply(&mut c, req), RelayReply::NotFound);
    let req = c.info();
    assert!(matches!(reply(&mut c, req), RelayReply::Info(_)));
    // Over the bound: refused, as over the WebSocket.
    let req = c.put(&vec![1u8; 1_048_577]);
    assert!(matches!(reply(&mut c, req), RelayReply::Refused(_)));
    drop(c);

    let by_name = s.url.replace("127.0.0.1", "localhost");
    let (c, _) = connected(&by_name);
    assert_eq!(c.transport_description(), "QUIC");
    drop(c);

    let author = Identity::from_seed([41; 32]);
    let mut a = Node::new(BlobStore::open(ad.path(), None).unwrap(), None);
    a.add_relay(&s.url, RelayClient::websocket(&s.url, DEFAULT_TIMEOUT));
    a.set_identity(author.clone());
    let draft = Draft { data: b"Over QUIC.\n\nHello.\n".to_vec(), title: "Over QUIC".into(), reply_to: None, time: 1_800_000_000 };
    assert!(matches!(a.publish_article(&draft), Done::Published { seq: 1, .. }));
    let mut b = Node::new(BlobStore::open(bd.path(), None).unwrap(), None);
    b.add_relay(&by_name, RelayClient::websocket(&by_name, DEFAULT_TIMEOUT));
    b.subscribe(author.feed_key()).unwrap();
    let draft2 = Draft { data: b"Second.\n".to_vec(), title: "Second".into(), reply_to: None, time: 1_800_000_001 };
    let mut seqs = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut published = false;
    while seqs.len() < 2 {
        assert!(Instant::now() < deadline, "entries over QUIC: {seqs:?}");
        b.poll();
        for e in b.take_feed_events() {
            if let FeedEvent::Entry { entry, .. } = e {
                seqs.push(entry.seq);
            }
        }
        if seqs == [1] && !published {
            assert!(matches!(a.publish_article(&draft2), Done::Published { seq: 2, .. }));
            published = true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(seqs, [1, 2]);
}

/// UDP closed: the WebSocket over TLS, at once or after the head start;
/// remembered, so the next connection goes there at once.
#[test]
fn falls_back_when_udp_is_closed() {
    trust_test_ca();
    let rd = tempfile::tempdir().unwrap();
    let s = start(rd.path(), Policy::unlimited(DEFAULT_FEED_CAP), "localhost", Udp::Closed);
    let (mut c, took) = connected(&s.url);
    let how = c.transport_description();
    assert!(how.starts_with("WebSocket over TLS") && how.contains("QUIC"), "{how}");
    assert!(took < Duration::from_secs(3), "{took:?}");
    s.relay.blobs().put(b"over the fallback").unwrap();
    let req = c.get(&blob_id(b"over the fallback"));
    assert_eq!(reply(&mut c, req), RelayReply::Got(b"over the fallback".to_vec()));
    assert!(quic::unavailable(&authority(&s.url)).is_some());
    let (c, took) = connected(&s.url);
    let how = c.transport_description();
    assert!(how.contains("remembered"), "{how}");
    assert!(took < quic::HEAD_START, "{took:?}");
}

/// UDP dropped (no answer at all): the WebSocket after the head start.
#[test]
fn falls_back_when_udp_is_dropped() {
    trust_test_ca();
    let rd = tempfile::tempdir().unwrap();
    let s = start(rd.path(), Policy::unlimited(DEFAULT_FEED_CAP), "localhost", Udp::Blackhole);
    let (c, took) = connected(&s.url);
    let how = c.transport_description();
    assert!(how.starts_with("WebSocket over TLS") && how.contains("QUIC: no answer"), "{how}");
    assert!(took >= quic::HEAD_START && took < Duration::from_secs(3), "{took:?}");
}

/// A certificate QUIC refuses fails the attempt: no fallback to the
/// WebSocket (whose certificate, here, is trusted), and nothing is
/// remembered.
#[test]
fn certificate_failure_does_not_fall_back() {
    trust_test_ca();
    let rd = tempfile::tempdir().unwrap();
    let s = start(rd.path(), Policy::unlimited(DEFAULT_FEED_CAP), "localhost", Udp::Other("untrusted"));
    let e = connect_error(&s.url);
    assert!(e.contains("certificate is not trusted"), "{e}");
    assert_eq!(s.relay.connection_count(), 0);
    assert_eq!(quic::unavailable(&authority(&s.url)), None);
    let rd = tempfile::tempdir().unwrap();
    let s = start(rd.path(), Policy::unlimited(DEFAULT_FEED_CAP), "localhost", Udp::Other("wrong"));
    let e = connect_error(&s.url);
    assert!(e.contains("certificate is for another name"), "{e}");
    // The same relay's own certificate over both: refused over QUIC the
    // way it is over TCP.
    let rd = tempfile::tempdir().unwrap();
    let s = start(rd.path(), Policy::unlimited(DEFAULT_FEED_CAP), "untrusted", Udp::Quic);
    let e = connect_error(&s.url);
    assert!(e.contains("certificate is not trusted"), "{e}");
}

fn quic_link(url: &str) -> Result<quic::Link, String> {
    let (end, addrs) = relay::resolve(url, false).map_err(|e| e.to_string())?;
    quic::connect(&end.host, &addrs, Duration::from_secs(5), &AtomicBool::new(false)).map_err(|f| f.error().to_string())
}

/// The limits of TCP connections apply to QUIC ones: connections per
/// address and in all (refused, with no fallback), the deny list, rates
/// per address, subscriptions per connection; a malformed length closes
/// the connection.
#[test]
fn limits_apply_over_quic() {
    trust_test_ca();
    // Connections per address.
    let rd = tempfile::tempdir().unwrap();
    let policy = Policy { connections_per_address: Some(1), ..Policy::unlimited(DEFAULT_FEED_CAP) };
    let s = start(rd.path(), policy, "localhost", Udp::Quic);
    let (first, _) = connected(&s.url);
    counted(&s.relay, 1);
    assert_eq!(first.transport_description(), "QUIC");
    let e = refused(&s.url);
    assert!(e.contains("too many connections from this address"), "{e}");
    assert_eq!(quic::unavailable(&authority(&s.url)), None, "not a reason to fall back");
    assert_eq!(s.relay.refused(Reason::Connections), 1);
    drop(first);
    let deadline = Instant::now() + Duration::from_secs(10);
    while s.relay.connection_count() > 0 {
        assert!(Instant::now() < deadline, "the closed connection is still counted");
        std::thread::sleep(Duration::from_millis(10));
    }

    // Connections in all: refused before the handshake.
    let rd = tempfile::tempdir().unwrap();
    let policy = Policy { max_connections: Some(1), ..Policy::unlimited(DEFAULT_FEED_CAP) };
    let s = start(rd.path(), policy, "localhost", Udp::Quic);
    let (_first, _) = connected(&s.url);
    counted(&s.relay, 1);
    let e = refused(&s.url);
    assert!(e.contains("too many connections"), "{e}");

    // The deny list.
    let rd = tempfile::tempdir().unwrap();
    let list = rd.path().join("deny");
    deny::add(&list, Item::parse("address", "127.0.0.1").unwrap(), "test").unwrap();
    let policy = Policy { deny: Some(list), ..Policy::unlimited(DEFAULT_FEED_CAP) };
    let s = start(rd.path(), policy, "localhost", Udp::Quic);
    let e = refused(&s.url);
    assert!(e.contains("does not accept connections from this address"), "{e}");
    // Refused once over QUIC; when the QUIC handshake is slower than the
    // race (seen on Windows CI), the TCP attempt is refused too.
    assert!((1..=2).contains(&s.relay.refused(Reason::DeniedAddress)));

    // Rates per address and subscriptions per connection.
    let rd = tempfile::tempdir().unwrap();
    let m = Duration::from_secs(60);
    let rates = Rates { uploads: Rate::new(1.0, m), upload_bytes: Rate::new(4e6, m), new_feeds: Rate::new(10.0, m), finds: Rate::new(10.0, m) };
    let policy = Policy { rates: Some(rates), subscriptions_per_connection: Some(1), ..Policy::unlimited(DEFAULT_FEED_CAP) };
    let s = start(rd.path(), policy, "localhost", Udp::Quic);
    let (mut c, _) = connected(&s.url);
    assert_eq!(c.transport_description(), "QUIC");
    let req = c.put(b"one");
    assert_eq!(reply(&mut c, req), RelayReply::Put(blob_id(b"one")));
    let req = c.put(b"two");
    assert!(matches!(reply(&mut c, req), RelayReply::Refused(terse_net::protocol::Refusal::TryLater(_))));
    let req = c.subscribe(&Identity::from_seed([1; 32]).feed_key(), 0);
    assert!(matches!(reply(&mut c, req), RelayReply::Subscribed { .. }));
    let req = c.subscribe(&Identity::from_seed([2; 32]).feed_key(), 0);
    assert!(matches!(reply(&mut c, req), RelayReply::Refused(_)));

    // A length of 0 is malformed: the relay closes the connection.
    let mut raw = quic_link(&s.url).unwrap();
    raw.send(&terse_net::protocol::encode_info(1)).unwrap();
    assert!(raw.recv(Duration::from_secs(5)).unwrap().is_some());
    raw.send_raw(&[0, 0, 0, 0]).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match raw.recv(Duration::from_millis(100)) {
            Err(_) => break,
            Ok(_) => assert!(Instant::now() < deadline, "still open"),
        }
    }
}

/// The relay's keepalives keep a silent QUIC connection open; a graceful
/// close of the relay ends it.
#[test]
fn silent_connection_stays_open() {
    trust_test_ca();
    let rd = tempfile::tempdir().unwrap();
    let policy = Policy { ping_every: Some(Duration::from_millis(30)), ..Policy::unlimited(DEFAULT_FEED_CAP) };
    let s = start(rd.path(), policy, "localhost", Udp::Quic);
    s.relay.blobs().put(b"still here").unwrap();
    let (mut c, _) = connected(&s.url);
    let quiet = Instant::now();
    while quiet.elapsed() < Duration::from_millis(600) {
        assert!(c.poll().is_empty());
        std::thread::sleep(Duration::from_millis(10));
    }
    let req = c.get(&blob_id(b"still here"));
    assert_eq!(reply(&mut c, req), RelayReply::Got(b"still here".to_vec()));
    assert_eq!(c.transport_description(), "QUIC");
    s.relay.close();
    let deadline = Instant::now() + Duration::from_secs(10);
    while c.connected() {
        assert!(Instant::now() < deadline, "still connected after the relay closed");
        c.poll();
    }
}
