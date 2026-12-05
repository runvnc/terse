//! The browser's bus off the browser (each driver on a thread, as each is
//! a Web Worker in the page): a scripted run gives the checked-in hashes
//! of `terse run` and `terse-bus`, and the same as the page's single
//! module, frame for frame.

use terse_core::script::Script;
use terse_web::bus::content::ContentDriver;
use terse_web::bus::host::{BusHost, start_bus};
use terse_web::bus::local;
use terse_web::host::{Bundled, Host, Start};

fn root() -> std::path::PathBuf {
    terse_testkit::workspace()
}

/// `bundle` (or none) with `image` put in it, as the page has it.
fn bundled(bundle: &[u8], image: Option<&[u8]>) -> (Bundled, Option<[u8; 32]>) {
    let mut b = if bundle.is_empty() { Bundled::empty() } else { Bundled::new(bundle).unwrap() };
    let id = image.map(|i| b.put_image(i).unwrap());
    (b, id)
}

/// The hash after every `every` frames of `frames` (STATE.md 3), and the
/// hashes of the machines of a system at the end.
type Hashes = (Vec<String>, Vec<(u8, Option<String>)>);

fn on_bus(bundle: &[u8], image: Option<&[u8]>, start: Start, script: &Script, frames: u32, every: u32) -> Hashes {
    let (b, id) = bundled(bundle, image);
    let (b2, _) = bundled(bundle, image);
    let start = match (start, id) {
        (Start::Image(_), Some(id)) => Start::Image(id),
        (s, _) => s,
    };
    let content = ContentDriver::new(b2.content);
    let bus = start_bus(local::reference(content)).unwrap();
    let mut host = BusHost::start(bus, &b, &start).unwrap().expect("in the bundle");
    host.reproducible = true;
    let mut out = Vec::new();
    for f in 0..frames {
        let running = host.frame_with(0, script.events(f), script.controllers(f));
        assert!(host.error.is_none(), "frame {f}: {:?}", host.error);
        // What the page would show, so that presenting is exercised too.
        let _ = host.compose(1.5);
        if (f + 1) % every == 0 {
            out.push(format!("{} {}", f + 1, host.hashes().0));
        }
        if !running {
            break;
        }
    }
    let all = host.hashes().1;
    host.bus.borrow_mut().shutdown();
    (out, all)
}

fn single(bundle: &[u8], image: Option<&[u8]>, start: Start, script: &Script, frames: u32, every: u32) -> Hashes {
    let (b, id) = bundled(bundle, image);
    let start = match (start, id) {
        (Start::Image(_), Some(id)) => Start::Image(id),
        (s, _) => s,
    };
    let mut host = Host::start(b, start).unwrap();
    host.reproducible = true;
    let mut out = Vec::new();
    let hex = |h: [u8; 32]| h.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for f in 0..frames {
        let running = host.frame_with(0, 0, script.events(f), script.controllers(f));
        if (f + 1) % every == 0 {
            out.push(format!("{} {}", f + 1, hex(host.system.shell().state_hash())));
        }
        if !running {
            break;
        }
    }
    let all = host.system.children().map(|(h, c)| (h, c.machine.as_ref().map(|m| hex(m.state_hash())))).collect();
    (out, all)
}

fn script(path: &str) -> Script {
    Script::parse(&std::fs::read_to_string(root().join(path)).unwrap()).unwrap()
}

fn expected(path: &str) -> Vec<String> {
    std::fs::read_to_string(root().join(path)).unwrap().lines().map(str::to_string).collect()
}

/// The conformance image with its script: STATE.md's expected hashes
/// (those of `terse run`, `terse-bus` and `tcore`) on the browser's bus
/// and in the single module.
#[test]
fn conform_hashes() {
    let image = std::fs::read(root().join("programs/conform/conform.terse")).unwrap();
    let s = script("programs/conform/conform.events");
    let want = expected("programs/conform/expected-hashes.txt");
    let bus = on_bus(&[], Some(&image), Start::Image([0; 32]), &s, 200, 10).0;
    let one = single(&[], Some(&image), Start::Image([0; 32]), &s, 200, 10).0;
    assert_eq!(one, want, "the single module");
    assert_eq!(bus, want, "the browser's bus");
}

/// ArcElite's flight (device 9 version 1: kept lists, measures read back):
/// its checked-in hashes on the browser's bus and in the single module.
#[test]
fn arcelite_flight_hashes() {
    let image = std::fs::read(root().join("programs/arcelite/arcelite.terse")).unwrap();
    let s = script("programs/arcelite/sessions/flight.txt");
    let want = expected("programs/arcelite/expected/flight-hashes.txt");
    let frames = want.last().unwrap().split(' ').next().unwrap().parse().unwrap();
    let bus = on_bus(&[], Some(&image), Start::Image([0; 32]), &s, frames, 30).0;
    let one = single(&[], Some(&image), Start::Image([0; 32]), &s, frames, 30).0;
    assert_eq!(one, want, "the single module");
    assert_eq!(bus, want, "the browser's bus");
}

/// The desktop (a 1024 × 768 shell: the terminal's grid and the 3D
/// display follow its screen), keys and clicks: the same hashes on the bus
/// and in the single module.
#[test]
fn desktop_on_the_bus_is_the_single_module() {
    let desktop = std::fs::read(root().join("programs/desktop/desktop.terse")).unwrap();
    let reader = std::fs::read(root().join("programs/soft-reader/soft-reader.terse")).unwrap();
    let bundle = terse_web::bundle::encode(&[(terse_web::bundle::SHELL, desktop.as_slice()), (terse_web::bundle::PROGRAM, reader.as_slice())]);
    let s = Script::parse("5 press tab\n10 click 220 470\n60 text hello\n90 press right\n").unwrap();
    let bus = on_bus(&bundle, None, Start::Shell, &s, 240, 20);
    let one = single(&bundle, None, Start::Shell, &s, 240, 20);
    assert_eq!(bus.0, one.0, "the shell's hashes");
}

/// The tiles shell (programs/shell) with the two readers: two machines
/// started from its launcher and typed into, then its layouts (the 3D
/// gallery: panels), the shell's and each machine's hashes the same on the
/// bus and in the single module.
#[test]
fn a_shell_and_its_machines_on_the_bus() {
    let shell = std::fs::read(root().join("programs/shell/shell.terse")).unwrap();
    let reader = std::fs::read(root().join("programs/reader/reader.terse")).unwrap();
    let soft = std::fs::read(root().join("programs/soft-reader/soft-reader.terse")).unwrap();
    let bundle = terse_web::bundle::encode(&[
        (terse_web::bundle::SHELL, shell.as_slice()),
        (terse_web::bundle::PROGRAM, reader.as_slice()),
        (terse_web::bundle::PROGRAM, soft.as_slice()),
    ]);
    let s = Script::parse("5 press up\n6 press enter\n100 home\n110 press up\n111 press enter\n200 text hello\n220 home\n230 press l\n290 press l\n350 press l\n").unwrap();
    let bus = on_bus(&bundle, None, Start::Shell, &s, 420, 60);
    let one = single(&bundle, None, Start::Shell, &s, 420, 60);
    assert_eq!(bus.0, one.0, "the shell's hashes");
    assert_eq!(bus.1, one.1, "the machines' hashes");
    assert!(bus.1.len() >= 2 && bus.1.iter().all(|m| m.1.is_some()), "two machines: {:?}", bus.1);
}

/// Where a run on the bus first differs from the single module's
/// (`DBG_IMAGE`, `DBG_SCRIPT`): for finding why, by hand.
#[test]
#[ignore]
fn first_difference() {
    let desktop = std::env::var("DBG_DESKTOP").is_ok();
    let (bundle, image, s) = if desktop {
        let d = std::fs::read(root().join("programs/desktop/desktop.terse")).unwrap();
        let r = std::fs::read(root().join("programs/soft-reader/soft-reader.terse")).unwrap();
        let bundle = terse_web::bundle::encode(&[(terse_web::bundle::SHELL, d.as_slice()), (terse_web::bundle::PROGRAM, r.as_slice())]);
        (bundle, None, Script::parse("5 press f12\n10 press up\n12 press enter\n60 text hello\n90 press down\n120 click 220 734\n122 click 300 300\n").unwrap())
    } else {
        let path = std::env::var("DBG_IMAGE").unwrap_or("programs/conform/conform.terse".into());
        let sp = std::env::var("DBG_SCRIPT").unwrap_or("programs/conform/conform.events".into());
        (Vec::new(), Some(std::fs::read(root().join(path)).unwrap()), script(&sp))
    };
    let (b, id) = bundled(&bundle, image.as_deref());
    let (b2, _) = bundled(&bundle, image.as_deref());
    let (b3, _) = bundled(&bundle, image.as_deref());
    let start = match id {
        Some(id) => Start::Image(id),
        None => Start::Shell,
    };
    let start2 = match id {
        Some(id) => Start::Image(id),
        None => Start::Shell,
    };
    let mut one = Host::start(b3, start).unwrap();
    one.reproducible = true;
    let bus = start_bus(local::reference(ContentDriver::new(b2.content))).unwrap();
    let mut host = BusHost::start(bus, &b, &start2).unwrap().unwrap();
    host.reproducible = true;
    for f in 0..400 {
        host.frame_with(0, s.events(f), s.controllers(f));
        one.frame_with(0, 0, s.events(f), s.controllers(f));
        let a = host.system.shell_mut().try_state().unwrap();
        let b = one.system.shell_mut().try_state().unwrap();
        if a != b {
            let at = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
            eprintln!("frame {f}: lengths {} {}, first difference at {at}", a.len(), b.len());
            eprintln!("bus    {:?}", &a[at.saturating_sub(16)..(at + 48).min(a.len())]);
            eprintln!("single {:?}", &b[at.saturating_sub(16)..(at + 48).min(b.len())]);
            eprintln!("events {:?}", s.events(f));
            panic!("they differ");
        }
    }
}
