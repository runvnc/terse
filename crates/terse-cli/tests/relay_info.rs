//! `terse relay info <relay>` (NETWORK.md 3, "Relay info"): the contact a
//! relay gives, one line each; a relay without one says so; a relay that
//! does not answer (as one before this request) is reported, not waited
//! for for ever.

mod common;

use std::net::TcpListener;
use std::sync::Arc;

use terse_net::BlobStore;
use terse_relay::{Policy, Relay};

fn serve(dir: &std::path::Path, contact: &[&str]) -> String {
    let mut policy = Policy::unlimited(terse_relay::DEFAULT_FEED_CAP);
    policy.contact = contact.iter().map(|c| c.to_string()).collect();
    let relay = Arc::new(Relay::with_policy(BlobStore::open(dir, None).unwrap(), policy).unwrap());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || terse_relay::serve(listener, relay));
    url
}

fn info(url: &str, config: &std::path::Path) -> std::process::Output {
    common::terse_command().args(["relay", "info", url, "--config"]).arg(config).output().unwrap()
}

#[test]
fn relay_info_prints_the_contact() {
    let dir = tempfile::tempdir().unwrap();
    let url = serve(&dir.path().join("a"), &["abuse@relay.example", "https://relay.example/abuse"]);
    let o = info(&url, &dir.path().join("config"));
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8_lossy(&o.stdout), format!("relay {url}\ntransport: WebSocket (TCP, not encrypted)\ncontact: abuse@relay.example\ncontact: https://relay.example/abuse\n"));

    let url = serve(&dir.path().join("b"), &[]);
    let o = info(&url, &dir.path().join("config"));
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8_lossy(&o.stdout), format!("relay {url}\ntransport: WebSocket (TCP, not encrypted)\nno contact given by its operator\n"));
}

/// A relay that takes the connection and never answers the request (a
/// relay before this revision ignores it): reported after the timeout.
#[test]
fn a_relay_that_does_not_answer_gives_no_info() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for s in listener.incoming().flatten() {
            if let Ok(ws) = tungstenite::accept(s) {
                held.push(ws);
            }
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let o = info(&url, &dir.path().join("config"));
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("gave no info"), "{}", String::from_utf8_lossy(&o.stderr));
}

/// Over TLS (NETWORK.md 3, "Transports"): the transport used is said,
/// QUIC when the relay serves it, else the WebSocket over TLS and why.
#[test]
fn relay_info_says_the_transport() {
    let certs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../terse-testkit/tls");
    let dir = tempfile::tempdir().unwrap();
    let start = |name: &str, quic: bool| {
        let relay = Arc::new(Relay::with_policy(BlobStore::open(dir.path().join(name), None).unwrap(), Policy::unlimited(terse_relay::DEFAULT_FEED_CAP)).unwrap());
        relay.set_tls(Some(terse_net::tls::server_config(&certs.join("localhost.pem"), &certs.join("localhost.key")).unwrap()));
        let (listener, udp) = loop {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            if let Ok(u) = std::net::UdpSocket::bind(l.local_addr().unwrap()) {
                break (l, u);
            }
        };
        let url = format!("wss://{}", listener.local_addr().unwrap());
        if quic {
            let r = relay.clone();
            std::thread::spawn(move || terse_relay::serve_quic(udp, r));
        }
        std::thread::spawn(move || terse_relay::serve(listener, relay));
        url
    };
    let run = |url: &str| {
        let o = common::terse_command()
            .args(["relay", "info", url, "--config"])
            .arg(dir.path().join("config"))
            .env("TERSE_RELAY_CA", certs.join("ca.pem"))
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let url = start("quic", true);
    assert_eq!(run(&url), format!("relay {url}\ntransport: QUIC\nno contact given by its operator\n"));
    let url = start("tcp", false);
    let out = run(&url);
    assert!(out.contains("transport: WebSocket over TLS (TCP) (QUIC: "), "{out}");
}
