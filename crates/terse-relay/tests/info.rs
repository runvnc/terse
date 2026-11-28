//! Relay info (NETWORK.md 3, "Relay info"): the operator's contact, given
//! to a client that asks (09h, 89h) and on the page a web browser gets at
//! the relay's address; a relay without one says so; a WebSocket client
//! on the same port is served as before.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use terse_net::BlobStore;
use terse_net::relay::{DEFAULT_TIMEOUT, RelayClient, RelayReply};
use terse_relay::{Policy, Relay};

fn serve(dir: &std::path::Path, contact: &[&str]) -> (Arc<Relay>, String) {
    let mut policy = Policy::unlimited(terse_relay::DEFAULT_FEED_CAP);
    policy.contact = contact.iter().map(|c| c.to_string()).collect();
    let relay = Arc::new(Relay::with_policy(BlobStore::open(dir, None).unwrap(), policy).unwrap());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let r = relay.clone();
    std::thread::spawn(move || terse_relay::serve(listener, r));
    (relay, addr)
}

fn info(addr: &str) -> RelayReply {
    let mut client = RelayClient::websocket(&format!("ws://{addr}"), DEFAULT_TIMEOUT);
    client.connect().unwrap();
    let req = client.info();
    loop {
        if let Some((_, reply)) = client.poll().into_iter().find(|(r, _)| *r == req) {
            return reply;
        }
    }
}

/// A plain HTTP request; the whole answer.
fn http(addr: &str, request: &str) -> String {
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s.write_all(request.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn the_contact_is_given_to_a_client_that_asks() {
    let dir = tempfile::tempdir().unwrap();
    let (_r, addr) = serve(dir.path(), &["abuse@relay.example", "https://relay.example/abuse"]);
    let RelayReply::Info(text) = info(&addr) else { panic!() };
    assert_eq!(text, b"contact: abuse@relay.example\ncontact: https://relay.example/abuse\n");
    assert_eq!(terse_net::protocol::info_contacts(&text).unwrap(), ["abuse@relay.example", "https://relay.example/abuse"]);

    let dir = tempfile::tempdir().unwrap();
    let (_r, addr) = serve(dir.path(), &[]);
    assert_eq!(info(&addr), RelayReply::Info(Vec::new()), "no contact: an empty text");
}

#[test]
fn a_web_browser_gets_a_page_with_the_contact() {
    let dir = tempfile::tempdir().unwrap();
    let (r, addr) = serve(dir.path(), &["abuse@relay.example"]);
    let page = http(&addr, "GET / HTTP/1.1\r\nHost: relay.example\r\nUser-Agent: test\r\nAccept: text/html\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
    assert!(page.contains("Content-Type: text/plain; charset=utf-8\r\n"), "{page}");
    let body = page.split_once("\r\n\r\n").unwrap().1;
    assert_eq!(body, r.web_page());
    assert!(body.contains("Tersenet relay") && body.contains("report abuse") && body.contains("contact: abuse@relay.example"), "{body}");
    assert!(page.contains(&format!("Content-Length: {}\r\n", body.len())), "{page}");
    // Any path; HEAD has the headers only.
    let head = http(&addr, "HEAD /anything HTTP/1.1\r\nHost: relay.example\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n") && head.ends_with("\r\n\r\n"), "{head}");
    // A WebSocket client on the same port is served as before.
    assert!(matches!(info(&addr), RelayReply::Info(_)));

    let dir = tempfile::tempdir().unwrap();
    let (_r, addr) = serve(dir.path(), &[]);
    let page = http(&addr, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(page.contains("Tersenet relay") && page.contains("gives no contact") && !page.contains("contact: "), "{page}");
}
