//! A program's picture in the built-in desktop is the same whatever runs
//! beside it (SPEC §machines: machines share nothing but the content
//! device's store): Low Bell (its pictures' details fetched as blobs and
//! copied into its list), Stillwind (its scenes fetched as blobs) and the
//! soft reader (documents fetched), each played the same way beside sparks
//! (animated every frame) and beside hello (still), started before it or
//! after it (then minimised to an icon that keeps showing its live
//! picture), with both renderers: the subject's picture is the same pixels
//! at every frame looked at, among them the frames just after a place
//! changed, while a detail is fetched and copied in.
//!
//! Headless (`--screenshot`: reproducible, each content request completed
//! at the start of the next frame), at 1280 × 960, where the desktop's
//! windows have their pictures at whole pixels. `TERSE_BESIDE_SHOTS=<dir>`
//! keeps the pictures.

use std::path::Path;
use std::process::{Command, Output};

fn text(o: &Output) -> String {
    format!("status {:?}\n--- stdout\n{}--- stderr\n{}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn read_png(path: &Path) -> (Vec<u8>, u32) {
    let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let channels = info.color_type.samples();
    (buf.chunks_exact(channels).flat_map(|p| [p[0], p[1], p[2]]).collect(), info.width)
}

/// Where the desktop puts things, in screen units (2 pixels each here).
const PROGRAMS_DRAWER: (u16, u16) = (566, 448);
/// A program in the drawer's list.
fn in_drawer(name: &str) -> (u16, u16) {
    match name {
        "sparks" => (470, 216),
        "hello" => (470, 248),
        _ => unreachable!(),
    }
}
/// The minimise button of the second window.
const MINIMISE_SECOND: (u16, u16) = (334, 56);
/// The picture of the first and of the second window (pixels, inside its border).
const FIRST_PICTURE: [u32; 4] = [58, 70, 694, 546];
const SECOND_PICTURE: [u32; 4] = [130, 134, 766, 610];

/// A program played in a window: its launcher on the front panel and the
/// input after it opened (the first window, or `second`), with the frames
/// (counted from its first input) to look at.
struct Subject {
    name: &'static str,
    launcher: (u16, u16),
    input: fn(second: bool) -> (String, Vec<u32>),
}

/// Lines of an events file from frame 0 of the subject's input, and the
/// frames to look at: `look` after some lines (frames after them).
struct Script {
    lines: String,
    frame: u32,
    looks: Vec<u32>,
}

impl Script {
    fn new() -> Self {
        Script { lines: String::new(), frame: 0, looks: Vec::new() }
    }
    fn line(&mut self, l: &str) -> &mut Self {
        self.lines += &format!("{} {l}\n", self.frame);
        self
    }
    fn wait(&mut self, n: u32) -> &mut Self {
        self.frame += n;
        self
    }
    fn typed(&mut self, t: &str) -> &mut Self {
        for c in t.chars() {
            let key = if c == ' ' { "space".to_string() } else { c.to_string() };
            self.line(&format!("down {key}")).line(&format!("text {c}")).line(&format!("up {key}")).wait(1);
        }
        self
    }
    fn look(&mut self, after: &[u32]) -> &mut Self {
        self.looks.extend(after.iter().map(|a| self.frame + a));
        self
    }
    fn done(&mut self) -> (String, Vec<u32>) {
        self.looks.push(self.frame);
        (std::mem::take(&mut self.lines), std::mem::take(&mut self.looks))
    }
}

fn lowbell(_second: bool) -> (String, Vec<u32>) {
    let mut s = Script::new();
    // (The key after the "more" may be taken by it: a first command that
    // changes nothing.)
    s.line("press enter").wait(10).typed("look").line("press enter").wait(60);
    // Down the tower and out: each place's picture, then its detail a few
    // frames later, and the details of the places beside it fetched.
    for cmd in ["d", "d", "s"] {
        s.typed(cmd).line("press enter").look(&[2, 5]).wait(90);
    }
    s.done()
}

fn stillwind(_second: bool) -> (String, Vec<u32>) {
    let mut s = Script::new();
    s.line("press enter").wait(20).line("press enter").wait(20);
    s.line("down right").look(&[30, 90]).wait(150).line("up right").wait(60);
    s.line("down left").wait(120).line("up left").wait(60);
    s.done()
}

fn soft_reader(second: bool) -> (String, Vec<u32>) {
    let mut s = Script::new();
    // The manual (its "?" button), then a page down.
    let help = if second { (363, 77) } else { (327, 45) };
    s.wait(60).line(&format!("click {} {}", help.0, help.1)).look(&[10]).wait(120);
    s.line("press pagedown").wait(60);
    s.done()
}

const SUBJECTS: [Subject; 3] = [
    Subject { name: "lowbell", launcher: (472, 448), input: lowbell },
    Subject { name: "stillwind", launcher: (518, 448), input: stillwind },
    Subject { name: "soft-reader", launcher: (214, 448), input: soft_reader },
];

/// The events: `other` started from the drawer before the subject
/// (`subject_second`), or after it and then minimised; the subject's input
/// from the frame returned.
fn events(subject: &Subject, other: &str, subject_second: bool) -> (String, u32) {
    let mut s = Script::new();
    s.wait(30);
    let (dx, dy) = PROGRAMS_DRAWER;
    let (ox, oy) = in_drawer(other);
    let (lx, ly) = subject.launcher;
    if subject_second {
        s.line(&format!("click {dx} {dy}")).wait(30).line(&format!("click {ox} {oy}")).wait(120);
        s.line(&format!("click {lx} {ly}")).wait(120);
    } else {
        s.line(&format!("click {lx} {ly}")).wait(120);
        s.line(&format!("click {dx} {dy}")).wait(30).line(&format!("click {ox} {oy}")).wait(120);
        s.line(&format!("click {} {}", MINIMISE_SECOND.0, MINIMISE_SECOND.1)).wait(60);
    }
    (s.lines.clone(), s.frame)
}

/// The subject's picture after `frames` (None: no GPU).
fn picture(dir: &Path, renderer: &str, events: &Path, frames: u32, rect: [u32; 4], keep: &str) -> Option<Vec<u8>> {
    let out = dir.join(format!("{keep}.png"));
    let o = Command::new(env!("CARGO_BIN_EXE_terse-host"))
        .arg("--screenshot")
        .arg(&out)
        .args(["--frames", &frames.to_string(), "--events"])
        .arg(events)
        .args(["--size", "1280x960", "--renderer", renderer, "--relay", "none"])
        .arg("--store")
        .arg(dir.join(format!("{keep}-store")))
        .arg("--config")
        .arg(dir.join(format!("{keep}-config")))
        .arg("--data")
        .arg(dir.join(format!("{keep}-data")))
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .env("TERSE_AUDIO", "none")
        .output()
        .unwrap();
    if renderer == "gpu" && !o.status.success() && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
        return None;
    }
    assert!(o.status.success(), "{keep}: {}", text(&o));
    let (rgb, width) = read_png(&out);
    if let Some(k) = std::env::var_os("TERSE_BESIDE_SHOTS") {
        std::fs::create_dir_all(&k).unwrap();
        std::fs::copy(&out, Path::new(&k).join(format!("{keep}.png"))).unwrap();
    }
    let [x0, y0, x1, y1] = rect;
    let mut px = Vec::new();
    for y in y0..y1 {
        let at = ((y * width + x0) * 3) as usize;
        px.extend_from_slice(&rgb[at..at + ((x1 - x0) * 3) as usize]);
    }
    Some(px)
}

fn beside(renderer: &str) {
    let dir = tempfile::tempdir().unwrap();
    for subject in &SUBJECTS {
        for second in [true, false] {
            let (input, looks) = (subject.input)(second);
            let mut files = Vec::new();
            for other in ["hello", "sparks"] {
                let (before, from) = events(subject, other, second);
                let shifted: String = input
                    .lines()
                    .map(|l| {
                        let (f, rest) = l.split_once(' ').unwrap();
                        format!("{} {rest}\n", from + f.parse::<u32>().unwrap())
                    })
                    .collect();
                let path = dir.path().join(format!("{}-{other}-{second}.txt", subject.name));
                std::fs::write(&path, before + &shifted).unwrap();
                files.push((other, path, from));
            }
            let rect = if second { SECOND_PICTURE } else { FIRST_PICTURE };
            for &at in &looks {
                let mut shown = Vec::new();
                for (other, path, from) in &files {
                    let keep = format!("{renderer}-{}-{}-beside-{other}-{at}", subject.name, if second { "second" } else { "first" });
                    match picture(dir.path(), renderer, path, from + at, rect, &keep) {
                        Some(p) => shown.push(p),
                        None => {
                            terse_testkit::skip!("gpu", "no graphics adapter");
                            return;
                        }
                    }
                }
                let differ = shown[0].chunks_exact(3).zip(shown[1].chunks_exact(3)).filter(|(a, b)| a != b).count();
                assert!(
                    differ == 0,
                    "{renderer}: {}'s picture ({} window) {at} frames into its input differs beside sparks from beside hello in {differ} pixels",
                    subject.name,
                    if second { "second" } else { "first" }
                );
            }
        }
    }
}

#[test]
fn a_picture_is_the_same_beside_an_animated_program_software() {
    terse_testkit::slow!();
    beside("software");
}

#[test]
fn a_picture_is_the_same_beside_an_animated_program_gpu() {
    terse_testkit::slow!();
    beside("gpu");
}
