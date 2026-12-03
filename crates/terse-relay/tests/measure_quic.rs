//! Connect and fetch a first blob, over QUIC and over the WebSocket over
//! TLS on TCP, fresh (no TLS session to resume) and resumed, over
//! loopback and through a proxy that delays every packet (UDP) and every
//! chunk (TCP) by half a round trip, so that round trips can be counted.
//! The proxy takes the TCP handshake itself, undelayed, so over TCP the
//! count leaves out that round trip: add 1 for a real network (TCP 1,
//! TLS 1, the WebSocket's upgrade 1, the get 1; QUIC: its handshake 1,
//! the get 1, resumed or not, since no early data is sent).
//! A measurement, not a check: run it with
//!
//!     scripts/cargo test -p terse-relay --test measure_quic -- --ignored --nocapture


use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use terse_net::relay::{Transport, WsTransport};
use terse_net::{BlobStore, blob_id, protocol, quic, relay, tls};
use terse_relay::{DEFAULT_FEED_CAP, Policy, Relay};

fn certs() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../terse-testkit/tls")
}

/// Sends what arrives on `rx` once its time has come.
fn delayed<T: Send + 'static>(rx: mpsc::Receiver<(Instant, T)>, mut send: impl FnMut(T) -> bool + Send + 'static) {
    std::thread::spawn(move || {
        for (due, item) in rx {
            let now = Instant::now();
            if due > now {
                std::thread::sleep(due - now);
            }
            if !send(item) {
                break;
            }
        }
    });
}

/// A proxy at a port of its own to `to`, delaying each way by `delay`:
/// UDP datagrams (for one client at a time) and TCP connections.
fn proxy(to: SocketAddr, delay: Duration, drop_udp: bool) -> SocketAddr {
    let (tcp, udp) = loop {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        if let Ok(u) = UdpSocket::bind(l.local_addr().unwrap()) {
            break (l, u);
        }
    };
    let at = tcp.local_addr().unwrap();
    // UDP: the client's datagrams go on from a socket of the proxy's.
    let up = UdpSocket::bind("127.0.0.1:0").unwrap();
    let client: Arc<Mutex<Option<SocketAddr>>> = Arc::default();
    {
        let (tx, rx) = mpsc::channel::<(Instant, Vec<u8>)>();
        let up2 = up.try_clone().unwrap();
        delayed(rx, move |d| up2.send_to(&d, to).is_ok());
        let (udp, client) = (udp.try_clone().unwrap(), client.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
            while let Ok((n, from)) = udp.recv_from(&mut buf) {
                *client.lock().unwrap() = Some(from);
                if drop_udp {
                    continue;
                }
                let _ = tx.send((Instant::now() + delay, buf[..n].to_vec()));
            }
        });
    }
    {
        let (tx, rx) = mpsc::channel::<(Instant, Vec<u8>)>();
        let (udp, client2) = (udp.try_clone().unwrap(), client.clone());
        delayed(rx, move |d| {
            if let Some(c) = *client2.lock().unwrap() {
                let _ = udp.send_to(&d, c);
            }
            true
        });
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
            while let Ok((n, _)) = up.recv_from(&mut buf) {
                let _ = tx.send((Instant::now() + delay, buf[..n].to_vec()));
            }
        });
    }
    // TCP: each connection, each way.
    std::thread::spawn(move || {
        for c in tcp.incoming().flatten() {
            let Ok(s) = TcpStream::connect(to) else { continue };
            let _ = (c.set_nodelay(true), s.set_nodelay(true));
            for (mut from, mut into) in [(c.try_clone().unwrap(), s.try_clone().unwrap()), (s, c)] {
                let (tx, rx) = mpsc::channel::<(Instant, Vec<u8>)>();
                delayed(rx, move |d| into.write_all(&d).is_ok());
                std::thread::spawn(move || {
                    let mut buf = [0u8; 65536];
                    while let Ok(n) = from.read(&mut buf) {
                        if n == 0 || tx.send((Instant::now() + delay, buf[..n].to_vec())).is_err() {
                            break;
                        }
                    }
                });
            }
        }
    });
    at
}

/// Connects and gets the blob: how long it took.
fn first_blob(url: &str, over_quic: bool, id: &[u8; 32]) -> Duration {
    let t = Instant::now();
    let mut link: Box<dyn Transport> = if over_quic {
        let (end, addrs) = relay::resolve(url, false).unwrap();
        let l = quic::connect(&end.host, &addrs, Duration::from_secs(5), &AtomicBool::new(false)).unwrap();
        Box::new(relay::RelayLink { carrier: relay::Carrier::Quic(l), fallback: None })
    } else {
        Box::new(WsTransport::connect(url, Duration::from_secs(5)).unwrap())
    };
    link.send(protocol::encode_get(1, id)).unwrap();
    loop {
        if let Some(m) = link.try_recv().unwrap() {
            assert_eq!(m[0], 0x81);
            break;
        }
    }
    t.elapsed()
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

#[test]
#[ignore]
fn measure_connect_and_first_blob() {
    tls::trust_ca_file(&certs().join("ca.pem")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let relay = Arc::new(Relay::with_policy(BlobStore::open(dir.path(), None).unwrap(), Policy::unlimited(DEFAULT_FEED_CAP)).unwrap());
    relay.set_tls(Some(tls::server_config(&certs().join("localhost.pem"), &certs().join("localhost.key")).unwrap()));
    let (listener, udp) = loop {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        if let Ok(u) = UdpSocket::bind(l.local_addr().unwrap()) {
            break (l, u);
        }
    };
    let addr = listener.local_addr().unwrap();
    let r = relay.clone();
    std::thread::spawn(move || terse_relay::serve_quic(udp, r));
    let r = relay.clone();
    std::thread::spawn(move || terse_relay::serve(listener, r));
    let blob = vec![b'x'; 4096];
    relay.blobs().put(&blob).unwrap();
    let id = blob_id(&blob);

    const RUNS: usize = 15;
    let half = Duration::from_millis(10);
    let mut table = String::from("\nconnect + first blob (4 KiB), median of 15\n");
    for (name, at, rtt) in [("loopback", addr, Duration::ZERO), ("20 ms RTT", proxy(addr, half, false), half * 2)] {
        let url = format!("wss://{at}");
        for (transport, over_quic) in [("QUIC", true), ("TCP+TLS+WebSocket", false)] {
            let fresh: Vec<Duration> = (0..RUNS)
                .map(|_| {
                    tls::forget_sessions();
                    first_blob(&url, over_quic, &id)
                })
                .collect();
            first_blob(&url, over_quic, &id);
            let resumed: Vec<Duration> = (0..RUNS).map(|_| first_blob(&url, over_quic, &id)).collect();
            let (f, r) = (median(fresh), median(resumed));
            let trips = |d: Duration| if rtt.is_zero() { String::new() } else { format!(" = {:.1} RTT", d.as_secs_f64() / rtt.as_secs_f64()) };
            table.push_str(&format!(
                "{name:<10} {transport:<18} fresh {:>7.2} ms{:<11} resumed {:>7.2} ms{}\n",
                f.as_secs_f64() * 1e3,
                trips(f),
                r.as_secs_f64() * 1e3,
                trips(r)
            ));
        }
    }
    // The fallback: UDP dropped on the way, so the WebSocket over TLS
    // after the head start, once; then remembered.
    let url = format!("wss://{}", proxy(addr, half, true));
    let t = Instant::now();
    let mut link = relay::connect_link(&url, Duration::from_secs(5), false).unwrap();
    let first = t.elapsed();
    let how = link.describe();
    link.send(protocol::encode_get(1, &id)).unwrap();
    while link.try_recv().unwrap().is_none() {}
    let with_get = t.elapsed();
    let t = Instant::now();
    let mut link = relay::connect_link(&url, Duration::from_secs(5), false).unwrap();
    link.send(protocol::encode_get(1, &id)).unwrap();
    while link.try_recv().unwrap().is_none() {}
    let again = t.elapsed();
    table.push_str(&format!("20 ms RTT, UDP dropped: first {:.1} ms (connected after {:.1} ms: {how}), remembered {:.1} ms = {:.1} RTT\n", with_get.as_secs_f64() * 1e3, first.as_secs_f64() * 1e3, again.as_secs_f64() * 1e3, again.as_secs_f64() / 0.02));
    eprintln!("{table}");
}
