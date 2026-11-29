//! programs/desktop, the built-in shell, in the window, driven as a user
//! drives it (`--drive`, in a headless compositor the host starts; skipped
//! without weston): three programs from the front panel, a window moved by
//! its title bar over the others, one minimised to an icon, a drawer and
//! the style manager, workspaces, Alt+Tab. With the 3D fill and shadows the
//! desktop gets by default, at the owner's window size and at 1280 × 960,
//! with both renderers: every step's picture is still when nobody moves
//! (`expect idle`), and the shell's frames stay within half its budget
//! while a window is dragged (`expect budget 50`; the programs' own starts
//! take more). Late frames depend on the computer's load and the host's
//! compose time: they are checked by hand with a release build (README,
//! The shell), as for Low Bell. `TERSE_DESKTOP_SHOTS=<dir>` keeps the
//! pictures.

#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::{Command, Output};

static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn have_weston() -> bool {
    let ok = Command::new("weston").arg("--version").output().is_ok_and(|o| o.status.success());
    if !ok {
        terse_testkit::skip!("weston", "no weston: --drive needs a headless compositor");
    }
    ok
}

/// The built-in desktop driven by `script` in a window of `size`, scratch
/// directories, no relay.
fn drive(dir: &Path, script: &str, renderer: &str, size: &str) -> Output {
    let s = dir.join(format!("script-{renderer}-{size}.txt"));
    std::fs::write(&s, script).unwrap();
    Command::new(env!("CARGO_BIN_EXE_terse-host"))
        .arg("--drive")
        .arg(&s)
        .args(["--renderer", renderer, "--size", size, "--consent", "deny"])
        // The host's slow-frame rule is about the host, not the desktop: a
        // debug build drawing the 3D fill and shadows (gpu: on llvmpipe)
        // makes frames late, and the rule's notice and shedding would
        // change the pictures `expect idle` watches. Late frames are
        // checked by hand with a release build (above).
        .args(["--perf-rule", "off", "--no-shed"])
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

/// The session: each step settles, is still, and leaves a picture.
const SCRIPT: &str = "\
time 1800000000
settle max 300
expect idle 60
shot 1-empty.png
click 168 448
settle max 300
click 426 448
settle max 300
click 214 448
settle max 300
expect idle 120
shot 2-three.png
budget
drag 120 20 170 70
settle max 300
expect idle 60
expect budget 50
shot 3-moved.png
click 349 72
settle max 300
expect idle 60
shot 4-icon.png
click 566 416
settle max 300
expect idle 60
shot 5-drawer.png
press escape
settle max 300
click 612 448
settle max 300
expect idle 60
shot 6-style.png
press escape
settle max 300
press tab alt
settle max 300
expect idle 60
shot 7-alt-tab.png
click 362 427
settle max 300
expect idle 60
shot 8-two.png
click 282 427
settle max 300
expect idle 60
budget
quit
";

fn run(renderer: &str, size: &str) {
    let dir = tempfile::tempdir().unwrap();
    let o = drive(dir.path(), SCRIPT, renderer, size);
    if let Some(keep) = std::env::var_os("TERSE_DESKTOP_SHOTS") {
        let keep = Path::new(&keep).join(format!("{renderer}-{size}"));
        std::fs::create_dir_all(&keep).unwrap();
        for e in std::fs::read_dir(dir.path()).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "png") {
                std::fs::copy(e.path(), keep.join(e.file_name())).unwrap();
            }
        }
        std::fs::write(keep.join("out.txt"), text(&o)).unwrap();
    }
    if renderer == "gpu" && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
        terse_testkit::skip!("gpu", "no graphics adapter in the compositor");
        return;
    }
    assert!(o.status.success(), "{}", text(&o));
    for n in ["1-empty", "2-three", "3-moved", "4-icon", "5-drawer", "6-style", "7-alt-tab", "8-two"] {
        assert!(dir.path().join(format!("{n}.png")).exists(), "{n}: {}", text(&o));
    }
}

#[test]
fn desktop_in_the_window_software() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    run("software", "1900x1000");
    run("software", "1280x960");
}

#[test]
fn desktop_in_the_window_gpu() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    run("gpu", "1900x1000");
    run("gpu", "1280x960");
}

/// The built-in desktop gets the 3D fill and shadows unless the options
/// say otherwise (README, the help's --3d-fill): its picture with no
/// option is the one with `--3d-fill --3d-shadows`, and `--no-3d-fill`
/// draws it as line art. Headless (`--screenshot`), software renderer.
#[test]
fn the_desktop_fills_its_faces_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let shot = |name: &str, opts: &[&str]| -> Vec<u8> {
        let out = dir.path().join(format!("{name}.png"));
        let o = Command::new(env!("CARGO_BIN_EXE_terse-host"))
            .args(opts)
            .arg("--screenshot")
            .arg(&out)
            .args(["--frames", "10", "--size", "640x480", "--renderer", "software"])
            .arg("--store")
            .arg(dir.path().join("store"))
            .arg("--config")
            .arg(dir.path().join("config"))
            .arg("--data")
            .arg(dir.path().join("data"))
            .output()
            .unwrap();
        assert!(o.status.success(), "{name}: {}", text(&o));
        std::fs::read(&out).unwrap()
    };
    let plain = shot("default", &[]);
    assert!(plain == shot("filled", &["--3d-fill", "--3d-shadows"]), "the desktop's default is the fill and shadows");
    assert!(plain == shot("named", &["--shell", "desktop"]), "--shell desktop is the built-in desktop");
    assert!(plain != shot("lines", &["--no-3d-fill"]), "--no-3d-fill turns it off");
}
