//! The screen fills the window at 4:3, a program run alone as well as the
//! shell (README "Build, run, test"): at 1280 × 960 the whole window, at
//! 1900 × 1000 the full height with a band on each side; Alt+minus zooms
//! it out (five tenths: half the size, centred) and Alt+0 fills the
//! window again, with both renderers, in a real window (`--drive`).

#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::{Command, Output};

fn have_weston() -> bool {
    let ok = Command::new("weston").arg("--version").output().is_ok_and(|o| o.status.success());
    if !ok {
        terse_testkit::skip!("weston", "no weston: --drive needs a headless compositor");
    }
    ok
}

fn text(o: &Output) -> String {
    format!("status {:?}\n--- stdout\n{}--- stderr\n{}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn read_png(path: &Path) -> (Vec<u8>, (u32, u32)) {
    let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let channels = info.color_type.samples();
    let rgb: Vec<u8> = buf.chunks_exact(channels).flat_map(|p| [p[0], p[1], p[2]]).collect();
    (rgb, (info.width, info.height))
}

/// The columns and rows (first, last) where the picture is not black: the
/// screen (Stillwind's background is a dark blue, the band around it black).
fn screen_box(path: &Path) -> ((u32, u32), (u32, u32), (u32, u32)) {
    let (rgb, (w, h)) = read_png(path);
    let lit = |x: u32, y: u32| rgb[((y * w + x) * 3) as usize..][..3].iter().any(|&c| c > 6);
    let y = h / 2;
    let xs: Vec<u32> = (0..w).filter(|&x| lit(x, y)).collect();
    let x = w / 2;
    let ys: Vec<u32> = (0..h).filter(|&y| lit(x, y)).collect();
    ((xs[0], *xs.last().unwrap()), (ys[0], *ys.last().unwrap()), (w, h))
}

#[test]
fn the_screen_fills_the_window_and_zooms() {
    terse_testkit::slow!();
    if !have_weston() {
        return;
    }
    let image = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../programs/stillwind/stillwind.terse");
    let script = "settle max 300\nsettle\nshot fill.png\n\
                  press 0x2d alt\npress 0x2d alt\npress 0x2d alt\npress 0x2d alt\npress 0x2d alt\nwait 5\nsettle\nshot half.png\n\
                  press 0 alt\nwait 5\nsettle\nshot back.png\nquit\n";
    for renderer in ["software", "gpu"] {
        for (size, (sw, sh)) in [("1280x960", (1280, 960)), ("1900x1000", (1333, 1000))] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("script.txt"), script).unwrap();
            let o = Command::new(env!("CARGO_BIN_EXE_terse-host"))
                .arg(&image)
                .args(["--drive", "script.txt", "--size", size, "--renderer", renderer, "--consent", "deny"])
                // What is measured is the picture's place, not its speed: a
                // loaded machine's notice or shed look would only get in
                // the way (as in sheet_window.rs).
                .args(["--perf-rule", "off", "--no-shed"])
                .env("TERSE_AUDIO", "off")
                .env("XDG_CACHE_HOME", dir.path().join("cache"))
                .env("XDG_CONFIG_HOME", dir.path().join("xdg-config"))
                .env("XDG_DATA_HOME", dir.path().join("xdg-data"))
                .env_remove("TERSE_DRIVE_DISPLAY")
                .env_remove("TERSE_DRIVE_NESTED")
                .current_dir(dir.path())
                .output()
                .unwrap();
            if renderer == "gpu" && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
                terse_testkit::skip!("gpu", "no graphics adapter in the compositor");
                break;
            }
            assert!(o.status.success(), "{renderer} {size}: {}", text(&o));
            let (w, h) = (sw as u32, sh as u32);
            let ((x0, x1), (y0, y1), (vw, vh)) = screen_box(&dir.path().join("fill.png"));
            let x = (vw - w) / 2;
            assert!(x0.abs_diff(x) <= 1 && x1.abs_diff(x + w - 1) <= 1, "{renderer} {size}: columns {x0}..{x1}, want {x}..{}", x + w - 1);
            assert!(y0 <= 1 && y1 + 2 >= vh.min(h), "{renderer} {size}: rows {y0}..{y1}");
            // Half the size, centred.
            let ((x0, x1), (y0, y1), _) = screen_box(&dir.path().join("half.png"));
            let (hw, hh) = (w / 2, h / 2);
            assert!((x1 - x0 + 1).abs_diff(hw) <= 2 && (y1 - y0 + 1).abs_diff(hh) <= 2, "{renderer} {size}: half {x0}..{x1} x {y0}..{y1}");
            assert!(x0.abs_diff((vw - hw) / 2) <= 2 && y0.abs_diff((vh - hh) / 2) <= 2, "{renderer} {size}: not centred: {x0}, {y0}");
            // Alt+0: the window filled again, nothing left of the smaller picture.
            assert_eq!(screen_box(&dir.path().join("back.png")).0, screen_box(&dir.path().join("fill.png")).0, "{renderer} {size}");
        }
    }
}
