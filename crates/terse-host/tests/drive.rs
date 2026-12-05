//! `terse-host --drive` (README "Driving the window", STATE.md 6.5): the
//! window driven by a script and watched, in a headless compositor the
//! host starts for itself (weston; skipped where there is none). Keys
//! typed as a keyboard types them change hello's screen; a page that
//! changes while nobody types is reported, and its expectation fails; a
//! page re-submitted every frame unchanged, figure and all, is still (it
//! made its figure blink before the host kept figures across layouts).

#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::{Command, Output};

use terse_core::image::DeviceReq;
use terse_core::worst::{Builder, Call};

/// The tests run one at a time: each runs a window in real time.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn have_weston() -> bool {
    let ok = Command::new("weston").arg("--version").output().is_ok_and(|o| o.status.success());
    if !ok {
        terse_testkit::skip!("weston", "no weston: --drive needs a headless compositor");
    }
    ok
}

/// `terse-host <image> --drive <script>` with scratch directories, no
/// relay, the renderer given, then `extra` arguments.
fn drive(dir: &Path, image: &Path, script: &str, renderer: &str) -> Output {
    drive_with(dir, image, script, renderer, &[])
}

fn drive_with(dir: &Path, image: &Path, script: &str, renderer: &str, extra: &[&str]) -> Output {
    let s = dir.join(format!("script-{renderer}.txt"));
    std::fs::write(&s, script).unwrap();
    Command::new(env!("CARGO_BIN_EXE_terse-host"))
        .arg(image)
        .arg("--drive")
        .arg(&s)
        .args(["--renderer", renderer, "--consent", "deny"])
        .args(extra)
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .env("XDG_CONFIG_HOME", dir.join("xdg-config"))
        .env("XDG_DATA_HOME", dir.join("xdg-data"))
        .env_remove("TERSE_DRIVE_DISPLAY")
        .env_remove("TERSE_DRIVE_NESTED")
        .current_dir(dir)
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!("status {:?}\n--- stdout\n{}--- stderr\n{}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// A page document: `words` in light grey, then a blue 200 × 100 figure.
fn doc(words: &str) -> Vec<u8> {
    let mut d = vec![0x04, 230, 230, 230, 0x01];
    d.extend((words.len() as u16).to_le_bytes());
    d.extend(words.as_bytes());
    let mut p = vec![0x01, 66, 120, 210, 255];
    for (op, x, y) in [(0x03u8, 0i16, 0i16), (0x04, 3200, 0), (0x04, 3200, 1600), (0x04, 0, 1600)] {
        p.push(op);
        p.extend(x.to_le_bytes());
        p.extend(y.to_le_bytes());
    }
    p.push(0x07);
    d.push(0x08);
    d.extend(200u16.to_le_bytes());
    d.extend(100u16.to_le_bytes());
    d.push(0);
    d.extend((p.len() as u16).to_le_bytes());
    d.extend(p);
    d.push(0x00);
    d
}

/// An image that sets the page's rectangle and submits documents: the
/// cycle's frames each submit the document given (or nothing).
fn page_image(dir: &Path, name: &str, cycle: &[Option<&str>]) -> std::path::PathBuf {
    let mut b = Builder::new();
    let docs: Vec<Option<(u32, u32)>> = cycle.iter().map(|w| w.map(|w| doc(w)).map(|d| (b.blob(&d), d.len() as u32))).collect();
    for d in docs {
        let mut calls = vec![Call::new(0x702, [0, 0, 640, 480])];
        if let Some((at, n)) = d {
            calls.push(Call::new(0x700, [at, n, 0, 0]));
        }
        b.frame(calls);
    }
    let image = b.build(name, &[DeviceReq::new(2, 0), DeviceReq::new(7, 0)]);
    let path = dir.join(format!("{name}.terse"));
    std::fs::write(&path, image).unwrap();
    path
}

/// Typed keys reach hello as a keyboard gives them (key, text, key up,
/// with Shift for capitals), and its screen shows them.
#[test]
fn keys_typed_change_the_screen() {
    terse_testkit::slow!();
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let hello = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../programs/hello/hello.terse");
    let o = drive(dir.path(), &hello, "wait 10\ntype Hi there\nwait 5\nexpect terminal contains Hi there\nshot hi.png\nquit\n", "software");
    assert!(o.status.success(), "{}", text(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("ok: terminal contains \"Hi there\""), "{}", text(&o));
    assert!(dir.path().join("hi.png").exists(), "{}", text(&o));
}

/// A page that changes every 3 frames with nobody typing fails `expect
/// idle`; one re-submitted every frame unchanged (its figure too) passes,
/// with both renderers.
#[test]
fn a_changing_picture_is_caught_and_a_still_one_is_not() {
    terse_testkit::slow!();
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let flicker = page_image(dir.path(), "flicker", &[Some("one"), None, None, Some("two"), None, None]);
    let still = page_image(dir.path(), "still", &[Some("the same words")]);
    let script = "settle max 120\nexpect idle 60\nquit\n";
    for renderer in ["software", "gpu"] {
        // The gpu pass runs on llvmpipe here, where a loaded machine makes
        // frames slow: the rule then sheds the look and shows its slow
        // notice, which changes the picture and is not what this test
        // watches. Without the rule (as sheet_window.rs and
        // lowbell_window.rs run it) the same expectations hold.
        let extra: &[&str] = if renderer == "gpu" { &["--perf-rule", "off", "--no-shed"] } else { &[] };
        let o = drive_with(dir.path(), &flicker, script, renderer, extra);
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        if renderer == "gpu" && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
            terse_testkit::skip!("gpu", "no graphics adapter in the compositor");
            continue;
        }
        assert_eq!(o.status.code(), Some(1), "{renderer}: {}", text(&o));
        assert!(out.contains("the picture changed while idle"), "{renderer}: {}", text(&o));
        let o = drive_with(dir.path(), &still, script, renderer, extra);
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(o.status.success(), "{renderer}: {}", text(&o));
        assert!(out.contains("ok: expect idle 60") && !out.contains("blinks"), "{renderer}: {}", text(&o));
    }
}

/// The Reader (programs/soft-reader) in the window: a first visit shows
/// the welcome; Write asks for a name first, the host asks before it
/// publishes the name and the post (answered Y), and the post is in Home
/// under that name. Nothing is late.
#[test]
fn the_reader_publishes_under_the_name_chosen() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let reader = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../programs/soft-reader/soft-reader.terse");
    let script = "settle max 200\nexpect page contains Welcome to Tersenet\n\
                  press w\nwait 10\ntype Alice\npress enter\nwait 20\npress y\nwait 60\n\
                  type Hello from Alice\npress tab\ntype My first post.\npress enter ctrl\nwait 20\npress y\nwait 120\n\
                  press y\nwait 60\nsettle max 120\nexpect page contains Hello from Alice\nexpect page contains Alice (\n\
                  shot reader.png\nexpect no-slow\nquit\n";
    let s = dir.path().join("script.txt");
    std::fs::write(&s, script).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_terse-host"))
        .arg(&reader)
        .arg("--drive")
        .arg(&s)
        .args(["--renderer", "software", "--consent", "ask", "--relay", "none"])
        .env("XDG_CACHE_HOME", dir.path().join("cache"))
        .env("XDG_CONFIG_HOME", dir.path().join("xdg-config"))
        .env("XDG_DATA_HOME", dir.path().join("xdg-data"))
        .env_remove("TERSE_DRIVE_DISPLAY")
        .env_remove("TERSE_DRIVE_NESTED")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o));
    assert!(dir.path().join("reader.png").exists(), "{}", text(&o));
}

/// A document whose words change every 10 frames under the same figure
/// (as a spreadsheet's do under its chart): the words change, the figure
/// never blinks (SPEC §page.layout: a host keeps a figure shown across
/// layouts; it used to vanish for the frames each new layout's figure took
/// to rasterise).
#[test]
fn a_figure_does_not_blink_when_the_words_around_it_change() {
    terse_testkit::slow!();
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut cycle = vec![Some("one")];
    cycle.extend([None; 9]);
    cycle.push(Some("two"));
    cycle.extend([None; 9]);
    let image = page_image(dir.path(), "words", &cycle);
    for renderer in ["software", "gpu"] {
        let o = drive(dir.path(), &image, "wait 30\nwatch 150\nwait 160\nquit\n", renderer);
        if renderer == "gpu" && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
            terse_testkit::skip!("gpu", "no graphics adapter in the compositor");
            continue;
        }
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(o.status.success(), "{renderer}: {}", text(&o));
        assert!(out.contains("watch 150: 150 pictures") && out.contains(" changed"), "{renderer}: {}", text(&o));
        assert!(!out.contains("blinks"), "{renderer}: the figure blinked: {}", text(&o));
    }
}

/// The pixels of a PNG screenshot that are not black, in the rectangle
/// x0..x1, y0..y1.
fn lit(path: &Path, (x0, y0, x1, y1): (usize, usize, usize, usize)) -> usize {
    let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap())).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    let n = info.color_type.samples();
    let w = info.width as usize;
    (y0..y1.min(info.height as usize)).flat_map(|y| (x0..x1.min(w)).map(move |x| (y * w + x) * n)).filter(|&i| buf[i..i + 3].iter().any(|&c| c > 40)).count()
}

/// ArcElite, which uses device 9 version 1 (its lists are measured,
/// kept lists called, facets culled and the view clipped above the
/// console), flown in the window with both renderers: the ships are
/// drawn in the space view, in the solid and the glowing style, and no
/// frame is late. (The GPU renderer on a CPU adapter, as a headless
/// compositor may give it, is late with the version 0 game too: then
/// only the pictures are checked.)
#[test]
fn arcelite_flies_in_the_window() {
    terse_testkit::slow!();
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let image = terse_testkit::workspace().join("programs/arcelite/arcelite.terse");
    let script = "wait 60\npress space\nwait 90\nshot launched.png\ndown up\nwait 20\nup up\ndown a\nwait 20\nup a\nwait 30\nshot flying.png\npress p\nwait 30\nshot glowing.png\nexpect no-slow\nquit\n";
    for renderer in ["software", "gpu"] {
        let o = drive_with(dir.path(), &image, script, renderer, &["--size", "800x600"]);
        let err = String::from_utf8_lossy(&o.stderr);
        if renderer == "gpu" && err.contains("no graphics adapter") {
            terse_testkit::skip!("gpu", "no graphics adapter in the compositor");
            continue;
        }
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        let cpu_adapter = renderer == "gpu" && err.contains("Cpu)");
        if cpu_adapter && out.contains("FAIL: expect no-slow") {
            terse_testkit::skip!("gpu", "the GPU renderer on a CPU adapter is late in this compositor (so is the version 0 game)");
        } else {
            assert!(o.status.success(), "{renderer}: {}", text(&o));
            assert!(out.contains("ok: no slow frames"), "{renderer}: {}", text(&o));
        }
        // The space view (above the console: at 800 × 600 the top 400
        // pixels) holds stars, the planet, the sun and the ships.
        for shot in ["launched.png", "flying.png", "glowing.png"] {
            let n = lit(&dir.path().join(shot), (0, 40, 800, 390));
            assert!(n > 2_000, "{renderer} {shot}: {n} lit pixels");
            std::fs::rename(dir.path().join(shot), dir.path().join(format!("{renderer}-{shot}"))).unwrap();
        }
    }
}
