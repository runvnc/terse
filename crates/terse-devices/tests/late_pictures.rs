//! Pictures drawn in the background (DEVICES.md 7, draft): a driver that
//! draws slowly (`TERSE_DEV_SLOW_DRAW_MS`: each picture takes at least that
//! long) no longer makes the core's frames late. With late pictures the
//! core composes each frame from the newest pictures finished and never
//! waits for the drawing; with `--present-sync` it waits, and every frame
//! takes the drawing's time. The picture the slow drivers finish appears:
//! the settled screenshot after the run is exactly the one of a run whose
//! drivers draw at once. (That a layer's current file is never written
//! while the core reads it, so nothing is torn, is
//! `terse_bus::driver`'s `a_layer_drawn_in_the_background_is_never_torn`.)

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn terse_bus() -> PathBuf {
    terse_testkit::program("terse-bus")
}

/// Runs holo for 90 frames, composing every one, then a screenshot; the
/// composition time of each frame (ms) and the emulation time (ms).
fn run(dir: &Path, name: &str, slow_ms: Option<u32>, sync: bool) -> (Vec<f64>, Vec<f64>) {
    let times = dir.join(format!("{name}.txt"));
    let shot = dir.join(format!("{name}.png"));
    let mut c = Command::new(terse_bus());
    c.arg(workspace().join("programs/holo/holo.terse"))
        .args(["--present-every-frame", "--frames", "90", "--size", "800x600", "--relay", "none", "--frame-times"])
        .arg(&times)
        .arg("--screenshot")
        .arg(&shot)
        .env("TERSE_AUDIO", "off")
        .env_remove("TERSE_DEV_SLOW_DRAW_MS");
    if sync {
        c.arg("--present-sync");
    }
    for k in ["store", "config", "data"] {
        let p = dir.join(format!("{name}-{k}"));
        std::fs::create_dir_all(&p).unwrap();
        c.arg(format!("--{k}")).arg(p);
    }
    if let Some(ms) = slow_ms {
        c.env("TERSE_DEV_SLOW_DRAW_MS", ms.to_string());
    }
    let out = c.output().unwrap();
    assert!(out.status.success(), "terse-bus: {}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&times).unwrap();
    let rows: Vec<Vec<f64>> = text.lines().map(|l| l.split_whitespace().map(|v| v.parse().unwrap()).collect()).collect();
    (rows.iter().map(|r| r[1]).collect(), rows.iter().map(|r| r[0]).collect())
}

fn median(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

#[test]
fn a_slow_driver_lags_instead_of_making_frames_late() {
    terse_testkit::slow!();
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    // Every drawing takes at least 40 ms.
    let (late, late_emu) = run(dir, "late", Some(40), false);
    let (sync, _) = run(dir, "sync", Some(40), true);
    let (_, _) = run(dir, "quick", None, true);
    // Waiting, every frame that draws takes the drawing's time; late, the
    // core's frame (its emulation and its composing) does not wait for it.
    let (l, s, e) = (median(&late), median(&sync), median(&late_emu));
    eprintln!("composing per frame, median: late {l:.2} ms, waiting {s:.2} ms; emulation late {e:.2} ms");
    assert!(s >= 40.0, "with --present-sync the core waits for the drawing ({s:.2} ms)");
    assert!(l + e < 10.0, "late pictures: the frame does not wait for the drawing ({l:.2} + {e:.2} ms)");
    // The pictures appear: the screenshot (which settles) is the one of
    // drivers that draw at once, pixel for pixel.
    let a = std::fs::read(dir.join("late.png")).unwrap();
    let b = std::fs::read(dir.join("quick.png")).unwrap();
    assert!(a == b, "the settled picture after slow late drawing differs from the quick one");
}
