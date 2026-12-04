//! Two people on the try page, as two browsers (two Contents: two
//! IndexedDBs, two keys) on one relay: A chooses a name and publishes in
//! the Reader; B sees the post and A among the people in Discover, sees
//! A's next post there within its 10-second refresh, follows A and gets
//! A's posts in Home as A publishes them. A post written while A's relay
//! is away reaches the relay when it is back.

use terse_net::BlobStore;
use terse_relay::{Answer, Connection, Relay};
use terse_web::bundle::{self, BLOB, MANUAL_INDEX, PROGRAM, SHELL};
use terse_web::draw::{self, Ops};
use terse_web::{Host, Start};

fn bundle() -> Vec<u8> {
    let root = terse_testkit::workspace();
    let read = |p: &str| std::fs::read(root.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let mut entries: Vec<(u8, Vec<u8>)> = vec![(SHELL, read("programs/shell/shell.terse"))];
    entries.push((PROGRAM, read("programs/soft-reader/soft-reader.terse")));
    entries.push((BLOB, read("programs/soft-reader/icon.path")));
    let manifest = String::from_utf8(read("docs/manual/build/manifest")).unwrap();
    for line in manifest.lines().filter(|l| !l.is_empty()) {
        let name = line.split(' ').nth(1).unwrap();
        entries.push((if name == "index" { MANUAL_INDEX } else { BLOB }, read(&format!("docs/manual/build/{name}.txt"))));
    }
    let refs: Vec<(u8, &[u8])> = entries.iter().map(|(k, d)| (*k, d.as_slice())).collect();
    bundle::encode(&refs)
}

const W: u8 = 0x1A;
const F: u8 = 0x09;
const ESC: u8 = 0x29;
const TWO: u8 = 0x1F;
const ENTER: u8 = 0x28;
const TAB: u8 = 0x2B;
const DOWN: u8 = 0x51;
const CTRL: u8 = 2;

/// One browser: the Reader alone, its content device on a connection to
/// the relay, every question of the host answered yes.
struct Person {
    host: Host,
    conn: Connection,
    online: bool,
    time: u32,
    asked: Vec<String>,
}

impl Person {
    fn new(relay: &Relay, seed: u8) -> Person {
        let mut host = Host::new(&bundle(), Start::Alone("soft-reader")).unwrap();
        host.content.consent_interactive = true;
        host.content.ensure_identity([seed; 32]);
        host.content.ws_set_connected(true);
        Person { host, conn: relay.connect(), online: true, time: 1_800_000_000, asked: Vec::new() }
    }

    fn frames(&mut self, relay: &Relay, n: usize) {
        for i in 0..n {
            self.time += (i % 60 == 0) as u32;
            assert!(self.host.frame(self.time, 0), "the Reader stopped");
            if let Some(p) = self.host.content.consent_prompt() {
                self.asked.push(p.to_string());
                self.host.content.consent_reply(true);
            }
            if self.online {
                while let Some(m) = self.host.content.poll_ws_out() {
                    if let Answer::Reply(r) = relay.respond(&self.conn, &m) {
                        self.host.content.ws_recv(&r);
                    }
                }
                for m in self.conn.take_queued() {
                    self.host.content.ws_recv(&m);
                }
            }
        }
    }

    /// A key as a browser gives it: down, its text (letters and digits
    /// without Ctrl), up.
    fn press(&mut self, relay: &Relay, usage: u8, mods: u8) {
        self.host.input.key(true, usage, mods);
        let ch = match usage {
            0x04..=0x1D => Some((b'a' + usage - 0x04) as char),
            0x1E..=0x26 => Some((b'1' + usage - 0x1E) as char),
            _ => None,
        };
        if let Some(c) = ch.filter(|_| mods & CTRL == 0) {
            self.host.input.text(c);
        }
        self.frames(relay, 1);
        self.host.input.key(false, usage, mods);
        self.frames(relay, 3);
    }

    fn type_text(&mut self, relay: &Relay, s: &str) {
        for c in s.chars() {
            self.host.input.text(c);
            self.frames(relay, 1);
        }
    }

    /// Chooses the name (asked for by Write the first time) or not, then
    /// writes and publishes a post.
    fn publish(&mut self, relay: &Relay, name: Option<&str>, title: &str, body: &str) {
        self.press(relay, W, 0);
        if let Some(name) = name {
            self.type_text(relay, name);
            self.press(relay, ENTER, 0);
            self.frames(relay, 30);
        }
        self.type_text(relay, title);
        self.press(relay, TAB, 0);
        self.type_text(relay, body);
        self.press(relay, ENTER, CTRL);
        self.frames(relay, 30);
    }

    fn text(&mut self) -> String {
        let (mut last, mut ops) = (Default::default(), Ops::default());
        draw::frame(&self.host, &mut last, &mut ops);
        draw::texts(&ops.buf).join("\n")
    }
}

#[test]
fn a_post_reaches_another_browser() {
    let dir = tempfile::tempdir().unwrap();
    let relay = Relay::new(BlobStore::open(dir.path(), None).unwrap(), 1024);

    // A: no name yet; Write asks for it, then the post is published.
    let mut a = Person::new(&relay, 0xA1);
    a.frames(&relay, 30);
    assert!(a.text().contains("Welcome to Tersenet"), "{}", a.text());
    a.publish(&relay, Some("Alice"), "Hello from Alice", "My first post.");
    assert!(a.asked.iter().any(|p| p.contains("profile name") && p.contains("Alice")), "{:?}", a.asked);
    assert!(a.asked.iter().any(|p| p.contains("Hello from Alice")), "{:?}", a.asked);
    let at = a.text();
    assert!(at.contains("Hello from Alice") && at.contains("You"), "{at}");
    assert_eq!(a.host.content.own_name().as_deref(), Some("Alice"));
    let key = a.host.content.feed_public_key().unwrap();
    let short = format!("{:02x}{:02x}{:02x}", key[0], key[1], key[2]);

    // B: another key; Discover shows A's post and A.
    let mut b = Person::new(&relay, 0xB2);
    b.frames(&relay, 30);
    b.press(&relay, TWO, 0);
    b.frames(&relay, 60);
    let bt = b.text();
    assert!(bt.contains("NEW POSTS") && bt.contains("Hello from Alice"), "{bt}");
    assert!(bt.contains("PEOPLE") && bt.contains("Alice") && bt.contains(&short), "{bt}");

    // A's next post is in B's Discover after its next refresh.
    a.publish(&relay, None, "Second from Alice", "Still here.");
    b.frames(&relay, 660);
    let bt = b.text();
    assert!(bt.contains("Second from Alice") && bt.contains("Hello from Alice"), "{bt}");

    // B follows A (the person, after the two posts), and gets A's next post
    // in Home as it is published.
    // (The first arrow shows the selection, on the first post.)
    for _ in 0..3 {
        b.press(&relay, DOWN, 0);
    }
    b.press(&relay, ENTER, 0);
    b.frames(&relay, 10);
    assert!(b.text().contains("You do not follow this feed"), "{}", b.text());
    b.press(&relay, F, 0);
    b.frames(&relay, 30);
    assert!(b.text().contains("You follow this feed"), "{}", b.text());
    // Escape: back to Discover, then Home (in Discover the keys type into
    // its search field).
    b.press(&relay, ESC, 0);
    b.press(&relay, ESC, 0);
    assert!(b.text().contains("Hello from Alice") && !b.text().contains("NEW POSTS"), "B's Home:\n{}", b.text());
    a.publish(&relay, None, "Third from Alice", "For my followers.");
    b.frames(&relay, 30);
    let bt = b.text();
    assert!(bt.contains("Third from Alice") && bt.contains("Alice"), "B's Home:\n{bt}");

    // A post written with no relay reaches the relay when it is back.
    a.host.content.ws_set_connected(false);
    a.online = false;
    a.publish(&relay, None, "Written offline", "Sent later.");
    assert!(a.text().contains("Written offline"), "{}", a.text());
    a.online = true;
    a.host.content.ws_set_connected(true);
    a.frames(&relay, 30);
    b.frames(&relay, 30);
    let bt = b.text();
    assert!(bt.contains("Written offline"), "B's Home:\n{bt}");
}
