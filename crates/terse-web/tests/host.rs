//! The page's host run natively: the shell starts, its launcher opens the
//! manual in the reader, a program runs alone, and the draw list holds what
//! the screens show.

use std::collections::HashMap;

use terse_web::bundle::{self, BLOB, MANUAL_INDEX, PROGRAM, SHELL};
use terse_web::draw::{self, Ops};
use terse_web::{Host, Start};

const PROGRAMS: [&str; 11] = ["reader", "sparks", "fetch", "hello", "sketch", "holo", "reports", "reef", "sheet", "soft-reader", "stillwind"];

/// The bundle `terse manual site` writes, from the repository's files.
fn bundle() -> Vec<u8> {
    let root = terse_testkit::workspace();
    let read = |p: &str| std::fs::read(root.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let mut entries: Vec<(u8, Vec<u8>)> = vec![(SHELL, read("programs/shell/shell.terse"))];
    for p in PROGRAMS.iter().chain(["lowbell"].iter()) {
        entries.push((PROGRAM, read(&format!("programs/{p}/{p}.terse"))));
    }
    entries.push((BLOB, read("programs/fetch/message.txt")));
    entries.push((BLOB, read("programs/stillwind/blobs/foot-4cf47c0a8b546aa2.scene")));
    entries.push((BLOB, read("programs/stillwind/blobs/hall-5b010eae2ef866df.scene")));
    entries.push((BLOB, read("programs/stillwind/blobs/meadow-2d1630d561ebda01.scene")));
    let manifest = String::from_utf8(read("docs/manual/build/manifest")).unwrap();
    for line in manifest.lines().filter(|l| !l.is_empty()) {
        let name = line.split(' ').nth(1).unwrap();
        entries.push((if name == "index" { MANUAL_INDEX } else { BLOB }, read(&format!("docs/manual/build/{name}.txt"))));
    }
    let refs: Vec<(u8, &[u8])> = entries.iter().map(|(k, d)| (*k, d.as_slice())).collect();
    bundle::encode(&refs)
}

struct Run {
    host: Host,
    last: HashMap<u32, Vec<u8>>,
    ops: Ops,
}

impl Run {
    fn new(start: Start) -> Run {
        Run { host: Host::new(&bundle(), start).unwrap(), last: HashMap::new(), ops: Ops::default() }
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            assert!(self.host.frame(0, 0), "the system stopped");
        }
    }

    fn press(&mut self, usage: u8) {
        self.host.input.key(true, usage, 0);
        self.frames(1);
        self.host.input.key(false, usage, 0);
        self.frames(3);
    }

    /// All the text the screens draw now (every screen, as if new).
    fn text(&mut self) -> String {
        self.last.clear();
        draw::frame(&self.host, &mut self.last, &mut self.ops);
        draw::texts(&self.ops.buf).join("\n")
    }
}

#[test]
fn shell_opens_the_manual() {
    let mut r = Run::new(Start::Shell);
    r.frames(30);
    let text = r.text();
    assert!(text.contains("Manual"), "the launcher lists the manual:\n{text}");
    assert!(text.contains("sparks") && text.contains("lowbell"), "and the programs:\n{text}");
    // The cursor starts on "Manual": Enter opens the reader on the index.
    r.press(0x28);
    r.frames(60);
    assert!(r.host.system.children().any(|(_, c)| c.title == "reader" && c.machine.is_some()), "a reader runs");
    let text = r.text();
    assert!(text.contains("Tersenet") && text.contains("way to share information"), "the reader shows the index:\n{text}");
    // A screen that did not change is given once.
    r.frames(1);
    draw::frame(&r.host, &mut r.last, &mut r.ops);
    let again = r.ops.buf.len();
    draw::frame(&r.host, &mut r.last, &mut r.ops);
    assert!(r.ops.buf.len() <= again);
}

#[test]
fn programs_run_alone() {
    for title in ["sparks", "sheet", "sketch", "lowbell", "stillwind", "soft-reader", "reader"] {
        let mut r = Run::new(Start::Alone(title));
        r.frames(120);
        assert!(r.host.system.stopped().is_none(), "{title} runs");
        let mut last = HashMap::new();
        let mut ops = Ops::default();
        draw::frame(&r.host, &mut last, &mut ops);
        assert!(ops.buf.len() > 20, "{title} draws something");
    }
    let mut r = Run::new(Start::Alone("reader"));
    r.frames(60);
    let text = r.text();
    assert!(text.contains("way to share information"), "the reader alone opens the manual:\n{text}");
    assert!(Host::new(&bundle(), Start::Alone("nothing")).is_err());
}

/// An image the page is given (a file of the site, try.html#run=<file>,
/// or one from the user's disk; ArcElite is no built-in and on no feed)
/// runs alone with the bundle or with none, within its budget, with no
/// publisher (its records are its image's); what is not an image, or is
/// larger than the largest, is refused before anything runs.
#[test]
fn an_image_given_runs_alone() {
    let image = std::fs::read(terse_testkit::workspace().join("programs/arcelite/arcelite.terse")).unwrap();
    for with_bundle in [true, false] {
        let mut bundled = if with_bundle { terse_web::Bundled::new(&bundle()).unwrap() } else { terse_web::Bundled::empty() };
        let id = bundled.put_image(&image).unwrap();
        assert_eq!(id, *blake3::hash(&image).as_bytes(), "kept under its hash");
        assert!(bundled.image_ready(&id), "ArcElite lists no blob");
        assert!(!bundled.ready("arcelite"), "not a built-in");
        let mut r = Run { host: Host::start(bundled, Start::Image(id)).unwrap(), last: HashMap::new(), ops: Ops::default() };
        r.frames(120);
        assert!(r.host.system.stopped().is_none(), "ArcElite runs");
        assert!(r.host.system.shell().identity().is_none(), "no publisher");
        assert!(r.host.used.iter().all(|u| u.1 <= 125_000), "{:?}", r.host.used);
        // Its title screen (drawn in strokes of its own, not text).
        r.last.clear();
        draw::frame(&r.host, &mut r.last, &mut r.ops);
        assert!(r.ops.buf.len() > 1000, "ArcElite draws its title screen");
    }
    let mut b = terse_web::Bundled::empty();
    assert!(b.put_image(b"not an image").is_err());
    let mut big = image.clone();
    big.resize(300_000, 0);
    assert!(b.put_image(&big).unwrap_err().contains("largest"));
}

/// The machines keep to their budget and run the same given the same input
/// (the clock at 0, random bytes 0 outside the page).
#[test]
fn deterministic() {
    let hashes = || {
        let mut r = Run::new(Start::Shell);
        r.frames(20);
        r.press(0x28);
        r.frames(40);
        let mut h: Vec<[u8; 32]> = vec![r.host.system.shell().state_hash()];
        h.extend(r.host.system.children().filter_map(|(_, c)| c.machine.as_ref().map(|m| m.state_hash())));
        assert!(r.host.used.iter().all(|u| u.1 <= 2 * 125_000), "{:?}", r.host.used);
        h
    };
    assert_eq!(hashes(), hashes());
}

/// Holo's cockpit (scene 6) has three Surfaces (SPEC §vector3d.presentation): the draw
/// list leaves their sources black and draws them where terse-host's
/// projection of the same frame puts them, in cells small enough that each,
/// drawn as an affine image, is within a fraction of a unit of the
/// perspective.
#[test]
fn holo_draws_its_surfaces() {
    use terse_core::vector3;
    use terse_host::display;
    let mut r = Run::new(Start::Alone("holo"));
    r.frames(30);
    r.press(0x23); // 6: the cockpit
    r.frames(60);
    r.last.clear();
    draw::frame(&r.host, &mut r.last, &mut r.ops);
    let (sources, drawn) = draw::surfaces(&r.ops.buf);
    let list = r.host.system.shell().list3();
    let layers = display::surface_layers_of(&list, (0.0, 0.0), vector3::INK_CAP).expect("the cockpit has Surfaces in effect");
    assert_eq!(layers.panels.len(), 3, "three consoles");
    assert_eq!(sources, vec![(0, layers.rects.iter().map(|r| r.map(|v| v as f32)).collect::<Vec<_>>())]);
    assert_eq!(drawn.len(), layers.panels.len());
    let eye = display::eye_point((0.0, 0.0));
    let glass = |q: [f64; 3]| {
        let (x, y, _) = display::to_pixels(q, eye, (0.0, 0.0, 640.0, 480.0));
        (x, y)
    };
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    for (d, p) in drawn.iter().zip(&layers.panels) {
        assert_eq!((d.key, d.front, d.source), (0, p.front, p.source.map(|v| v as f32)));
        for (c, q) in d.corners().iter().zip(p.corners) {
            let (x, y) = glass(q);
            assert!((c.0 as f64 - x).abs() < 0.01 && (c.1 as f64 - y).abs() < 0.01, "corner {c:?} against terse-host's ({x}, {y})");
        }
        // Each cell drawn as the affine image that fits its corners best
        // puts its centre and its corners near where the perspective does.
        let (m, n) = (d.cols, d.rows);
        let c = p.corners;
        let at = |i: usize, j: usize| {
            let q = d.points[j * (m + 1) + i];
            (q.0 as f64, q.1 as f64)
        };
        let mut worst = 0.0f64;
        for j in 0..n {
            for i in 0..m {
                let (a, b, e, f) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                let mean = ((a.0 + b.0 + e.0 + f.0) / 4.0, (a.1 + b.1 + e.1 + f.1) / 4.0);
                let (u, v) = ((i as f64 + 0.5) / m as f64, (j as f64 + 0.5) / n as f64);
                let (x, y) = glass(lerp(lerp(c[0], c[3], v), lerp(c[1], c[2], v), u));
                let twist = (a.0 - b.0 + e.0 - f.0).hypot(a.1 - b.1 + e.1 - f.1) / 4.0;
                worst = worst.max((mean.0 - x).hypot(mean.1 - y)).max(twist);
            }
        }
        eprintln!("surface {:?}: {m} × {n} cells, a cell at most {worst:.3} units off", d.source);
        assert!(worst < 0.3, "a cell is {worst} units off");
    }
    // The consoles' text is in the 2D layers the Surfaces show.
    let text = draw::texts(&r.ops.buf).join("\n");
    assert!(text.contains("INSTRUMENTS") && text.contains("TARGETS"), "{text}");
}

#[test]
fn persistence_and_relay_protocol() {
    use terse_web::content::Content;
    use terse_web::net;

    // 1. Entry signing & strict Ed25519 verification (+ tamper rejection).
    let seed = [0x42u8; 32];
    let pk = net::public_key(&seed);
    let body = b"hello tersenet from browser";
    let blob_id = *blake3::hash(body).as_bytes();
    let signed = net::sign_entry(&seed, 1, 1_700_000_000, 1, body.len() as u32, &blob_id, &[0; 32], b"Browser Post")
        .expect("signed entry must verify");
    let mut tampered = signed.clone();
    tampered[0] ^= 1;
    assert!(tersenet::verify_entry(&tampered).is_err());

    // 2. Relay ENTRY push + persistence op emission + hydration round-trip.
    let mut c = Content::default();
    c.hydrate_identity(seed);
    c.hydrate_sub(pk);
    let mut frame = vec![net::ENTRY];
    frame.extend_from_slice(&signed);
    c.ws_recv(&frame);
    let ops = c.take_persist();
    assert!(!ops.is_empty() && ops[0] == net::OP_PUT_ENTRY, "pushed entry emits OP_PUT_ENTRY");

    // 3. Reconnect re-subscribes followed feeds.
    c.ws_set_connected(true);
    let sub_msg = c.poll_ws_out().expect("reconnect emits SUBSCRIBE");
    assert_eq!(sub_msg[0], net::SUBSCRIBE);
    assert_eq!(&sub_msg[5..37], &pk);

    // 4. Record hydration round-trip.
    let mut c2 = Content::default();
    c2.hydrate_record(b"owner".to_vec(), b"cmdr".to_vec(), b"JAMESON".to_vec());
    c2.hydrate_blob(body.to_vec());
    assert_eq!(c2.get(&blob_id), Some(&body[..]));
}

/// A relay for the page's content device in a test: answers what the page
/// sends (subscribe: the feed's entries; get: the blob) from what it holds,
/// as `terse-relay` would.
struct FakeRelay {
    entries: Vec<Vec<u8>>,
    blobs: HashMap<[u8; 32], Vec<u8>>,
}

impl FakeRelay {
    /// Answers every message the page has queued; returns how many.
    fn serve(&mut self, c: &mut terse_web::content::Content) -> usize {
        use terse_web::net;
        let mut n = 0;
        while let Some(msg) = c.poll_ws_out() {
            n += 1;
            let req = &msg[1..5];
            match msg[0] {
                net::SUBSCRIBE => {
                    let feed = msg[5..37].to_vec();
                    let mut reply = vec![net::SUBSCRIBE_REPLY];
                    reply.extend_from_slice(req);
                    reply.push(net::STATUS_DONE);
                    reply.extend_from_slice(&(self.entries.len() as u32).to_le_bytes());
                    c.ws_recv(&reply);
                    for e in self.entries.iter().filter(|e| e[..32] == feed[..]) {
                        let mut m = vec![net::ENTRY];
                        m.extend_from_slice(e);
                        c.ws_recv(&m);
                    }
                }
                net::GET => {
                    let id: [u8; 32] = msg[5..37].try_into().unwrap();
                    let mut reply = vec![net::GET_REPLY];
                    reply.extend_from_slice(req);
                    match self.blobs.get(&id) {
                        Some(b) => {
                            reply.push(net::STATUS_DONE);
                            reply.extend_from_slice(b);
                        }
                        None => reply.push(net::STATUS_NOT_FOUND),
                    }
                    c.ws_recv(&reply);
                }
                _ => {}
            }
        }
        n
    }
}

/// The bundle as `terse manual site` now writes it: the shell and the
/// readers only (the other programs are the program feed's, NETWORK 4.4).
fn carried_bundle() -> Vec<u8> {
    let root = terse_testkit::workspace();
    let read = |p: &str| std::fs::read(root.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let mut entries: Vec<(u8, Vec<u8>)> = vec![(SHELL, read("programs/shell/shell.terse"))];
    for p in ["reader", "soft-reader"] {
        entries.push((PROGRAM, read(&format!("programs/{p}/{p}.terse"))));
    }
    entries.push((BLOB, read("programs/soft-reader/icon.path")));
    let refs: Vec<(u8, &[u8])> = entries.iter().map(|(k, d)| (*k, d.as_slice())).collect();
    bundle::encode(&refs)
}

/// A relay holding a scratch program feed: every published program, with
/// the blobs published with it (programs/published), as
/// scripts/publish-programs publishes the project's.
fn program_feed_relay(seed: &[u8; 32]) -> FakeRelay {
    use terse_web::net;
    let mut relay = FakeRelay { entries: Vec::new(), blobs: HashMap::new() };
    for (seq, (image, blobs)) in terse_testkit::published().into_iter().enumerate() {
        let parsed = terse_core::Image::parse(&image).unwrap();
        let id = *blake3::hash(&image).as_bytes();
        relay.entries.push(net::sign_entry(seed, seq as u32 + 1, 1_800_000_000, 3, image.len() as u32, &id, &[0; 32], &parsed.title).unwrap());
        relay.blobs.insert(id, image);
        for b in blobs {
            relay.blobs.insert(*blake3::hash(&b).as_bytes(), b);
        }
    }
    relay
}

/// NETWORK 4.4: the page follows its program feed: on connecting it
/// subscribes to it and downloads its programs' images in the background
/// (and the blobs they list); a program the bundle does not carry, started
/// alone, waits for them and then runs; the shell's launcher lists them
/// among the built-ins.
#[test]
fn programs_come_from_the_program_feed() {
    use terse_web::{Bundled, Loader};
    let seed = [0x51u8; 32];
    let feed = terse_web::net::public_key(&seed);
    let mut relay = program_feed_relay(&seed);

    // Alone: stillwind, which lists three scenes.
    let mut bundled = Bundled::new(&carried_bundle()).unwrap();
    bundled.content.program_feed = Some(feed);
    assert!(!bundled.ready("stillwind") && bundled.ready("reader"));
    let mut loader = Loader::new(bundled, "stillwind");
    assert!(loader.poll(100).is_none(), "nothing without a relay");
    loader.bundled.content.ws_set_connected(true);
    let mut t = 100;
    while loader.poll(t).is_none() {
        relay.serve(&mut loader.bundled.content);
        t += 1;
        assert!(t < 120, "stillwind never came");
    }
    assert!(loader.poll(t).unwrap().is_ok());
    let host = Host::start(loader.bundled, Start::Alone("stillwind")).unwrap();
    let image = terse_core::Image::parse(&terse_testkit::image("stillwind")).unwrap();
    for b in image.blob_list() {
        assert!(host.content.get(&b.id).is_some(), "the scenes it lists came with it");
    }
    let mut run = Run { host, last: HashMap::new(), ops: Ops::default() };
    run.frames(60);

    // Not connected, and not carried: the loader says why after a while.
    let mut bundled = Bundled::new(&carried_bundle()).unwrap();
    bundled.content.program_feed = Some(feed);
    let mut loader = Loader::new(bundled, "sheet");
    assert!(loader.poll(1000).is_none());
    assert!(loader.poll(1100).unwrap().unwrap_err().contains("could not get sheet"));

    // The shell: its launcher lists the program feed's programs among the
    // built-ins once their entries are here, and starts one by its name.
    let mut r = Run { host: Host::new(&carried_bundle(), Start::Shell).unwrap(), last: HashMap::new(), ops: Ops::default() };
    r.host.content.program_feed = Some(feed);
    r.host.content.ws_set_connected(true);
    for _ in 0..60 {
        relay.serve(&mut r.host.content);
        r.frames(1);
    }
    let text = r.text();
    for name in ["sparks", "sheet", "lowbell", "stillwind", "reader"] {
        assert!(text.contains(name), "the launcher lists {name}:\n{text}");
    }
    assert!(!text.contains("FROM YOUR FEEDS"), "as built-ins, not as a feed's:\n{text}");
}
