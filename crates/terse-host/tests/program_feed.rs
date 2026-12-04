//! The desktop's Applications window lists the program feed's programs
//! (NETWORK.md 4.4) among the built-ins, fetched from a relay in the
//! background, and starts one: in the window, driven as a user drives it
//! (`--drive`, a headless compositor the host starts; skipped without
//! weston), against a local relay holding a scratch program feed
//! (terse_testkit::ProgramFeed). `TERSE_PROGRAM_FEED_SHOTS=<dir>` keeps
//! the pictures.

#![cfg(target_os = "linux")]

use std::process::{Command, Output};

use terse_testkit::ProgramFeed;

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

/// Applications (its launcher on the front panel) on a first run: the
/// readers the host carries, then every program of the feed once the host
/// has them; a click on hello starts it.
const SCRIPT: &str = "\
time 1800000000
settle max 300
click 518 448
wait 60
settle max 600
expect terminal contains stillwind
expect terminal contains lowbell
shot 1-applications.png
click 244 138
wait 120
expect terminal contains wörld
shot 2-hello.png
quit
";

#[test]
fn applications_lists_and_starts_the_program_feeds_programs() {
    terse_testkit::slow!();
    if !have_weston() {
        return;
    }
    let feed = ProgramFeed::start();
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("script.txt");
    std::fs::write(&script, SCRIPT).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_terse-host"))
        .arg("--drive")
        .arg(&script)
        .args(["--renderer", "software", "--relay", &feed.url, "--consent", "deny"])
        // A debug build is slow to draw; late frames are not what this
        // looks at (a release build is checked by hand, README).
        .args(["--perf-rule", "off", "--no-shed"])
        .env("TERSE_PROGRAM_FEED", feed.address())
        .env("XDG_CACHE_HOME", dir.path().join("cache"))
        .env("XDG_CONFIG_HOME", dir.path().join("xdg-config"))
        .env("XDG_DATA_HOME", dir.path().join("xdg-data"))
        .env_remove("TERSE_DRIVE_DISPLAY")
        .env_remove("TERSE_DRIVE_NESTED")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o));
    if let Some(keep) = std::env::var_os("TERSE_PROGRAM_FEED_SHOTS") {
        std::fs::create_dir_all(&keep).unwrap();
        for s in ["1-applications.png", "2-hello.png"] {
            std::fs::copy(dir.path().join(s), std::path::Path::new(&keep).join(s)).unwrap();
        }
    }
    for s in ["1-applications.png", "2-hello.png"] {
        assert!(dir.path().join(s).metadata().is_ok_and(|m| m.len() > 1000), "{s}");
    }
}
