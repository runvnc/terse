//! The host's Connections page (F10, then 6; `src/you.rs`) in the window,
//! driven as a user drives it (`--drive`, in a headless compositor the
//! host starts; skipped without weston), against a TLS relay this test
//! starts (`terse-relay` with the test certificates, their authority
//! trusted through TERSE_RELAY_CA): one serving QUIC, where the page says
//! the connection is over QUIC, and one started with --no-quic, where it
//! says the WebSocket over TLS (TCP) and why not QUIC. `--log-connections`
//! says the same on stderr. TERSE_SHOTS_OUT: a directory to copy the
//! shots to.

#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

fn certs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../terse-testkit/tls")
}

/// A TLS relay on a free port, its store in `dir`, killed when dropped.
struct Relay(Child, String);

impl Drop for Relay {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn relay(dir: &Path, extra: &[&str]) -> Relay {
    let c = certs();
    let mut child = Command::new(terse_testkit::program("terse-relay"))
        .args(["--listen", "127.0.0.1:0", "--store"])
        .arg(dir)
        .arg("--tls-cert")
        .arg(c.join("localhost.pem"))
        .arg("--tls-key")
        .arg(c.join("localhost.key"))
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
    let url = line.trim().strip_prefix("listening on ").unwrap_or_else(|| panic!("relay said {line:?}")).to_string();
    assert!(url.starts_with("wss://127.0.0.1:"), "{url}");
    Relay(child, url)
}

/// Opens the Connections page once the relay has had time to connect,
/// and looks at it.
fn script(shot: &str, expects: &[&str]) -> String {
    let mut s = String::from("settle max 300\nsleep 2500\npress f10\nwait 30\npress 6\nwait 45\n");
    for e in expects {
        s += &format!("expect host contains {e}\n");
    }
    s += &format!("dump host\nshot {shot}\npress escape\nwait 10\nexpect host contains closed\nquit\n");
    s
}

fn drive(d: &Path, url: &str, script_text: &str) -> Output {
    let script = d.join("script.txt");
    std::fs::write(&script, script_text).unwrap();
    Command::new(env!("CARGO_BIN_EXE_terse-host"))
        .arg("--drive")
        .arg(&script)
        .args(["--renderer", "software", "--size", "1280x960", "--consent", "deny", "--log-connections", "--no-feed-relays", "--relay", url])
        .arg("--config")
        .arg(d.join("config"))
        .arg("--data")
        .arg(d.join("data"))
        .arg("--store")
        .arg(d.join("store"))
        .env("TERSE_RELAY_CA", certs().join("ca.pem"))
        .env("XDG_CACHE_HOME", d.join("cache"))
        .env("XDG_CONFIG_HOME", d.join("xdg-config"))
        .env("XDG_DATA_HOME", d.join("xdg-data"))
        .env_remove("TERSE_DRIVE_DISPLAY")
        .env_remove("TERSE_DRIVE_NESTED")
        .current_dir(d)
        .output()
        .unwrap()
}

fn keep_shot(d: &Path, name: &str) {
    if let Ok(out) = std::env::var("TERSE_SHOTS_OUT") {
        let _ = std::fs::copy(d.join(name), Path::new(&out).join(name));
    }
}

#[test]
fn the_connections_page_says_quic() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let r = relay(&d.join("relay-store"), &[]);
    let o = drive(d, &r.1, &script("connections-quic.png", &[&r.1, "connected for", "Transport   QUIC", "QUIC's measure", "Last error  none"]));
    keep_shot(d, "connections-quic.png");
    assert!(o.status.success(), "{}", text(&o));
    let all = text(&o);
    assert!(!all.contains("Not QUIC"), "{all}");
    assert!(all.contains(&format!("terse-host: relay {}: connected over QUIC in ", r.1)), "{all}");
}

#[test]
fn the_connections_page_says_why_not_quic() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let r = relay(&d.join("relay-store"), &["--no-quic"]);
    let o = drive(d, &r.1, &script("connections-websocket.png", &[&r.1, "connected for", "Transport   WebSocket over TLS (TCP)", "Not QUIC"]));
    keep_shot(d, "connections-websocket.png");
    assert!(o.status.success(), "{}", text(&o));
    let all = text(&o);
    assert!(all.contains(&format!("terse-host: relay {}: connected over WebSocket over TLS (TCP) in ", r.1)) && all.contains("(QUIC: "), "{all}");
}
