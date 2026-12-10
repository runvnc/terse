//! The website's try page: the WebAssembly builds, the copy the site uses
//! is built from the current sources, `terse manual site` writes the page
//! and its files within the size budget, and (where a Chrome and Node are
//! found) the page runs in a headless browser.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    terse_testkit::workspace()
}

/// The hash scripts/web-sources.py prints.
fn sources_hash() -> String {
    use sha2::{Digest, Sha256};
    let root = root();
    let mut files = Vec::new();
    for krate in ["crates/terse-core", "crates/terse-proto", "crates/terse-web"] {
        files.push(format!("{krate}/Cargo.toml"));
        let mut dirs = vec![root.join(krate).join("src")];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    files.push(p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    files.sort();
    let mut h = Sha256::new();
    for f in files {
        h.update(f.as_bytes());
        h.update([0]);
        h.update(std::fs::read(root.join(&f)).unwrap());
        h.update([0]);
    }
    format!("sha256 {}\n", h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// Whether rustc has the wasm32-unknown-unknown target.
fn has_wasm_target() -> bool {
    let Ok(out) = Command::new("rustc").args(["--print", "sysroot"]).output() else { return false };
    let sysroot = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Path::new(&sysroot).join("lib/rustlib/wasm32-unknown-unknown").is_dir()
}

/// The module builds for the browser, as scripts/build-web builds it, and
/// has the functions try.js calls.
#[test]
fn wasm_builds() {
    if !has_wasm_target() {
        terse_testkit::skip!("wasm32", "the wasm32-unknown-unknown target is not installed (rustup target add wasm32-unknown-unknown)");
        return;
    }
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .current_dir(root())
        .env("CARGO_PROFILE_RELEASE_LTO", "true")
        .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1")
        .env("CARGO_PROFILE_RELEASE_PANIC", "abort")
        .args(["rustc", "-p", "terse-web", "--release", "--target", "wasm32-unknown-unknown", "--crate-type", "cdylib"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let wasm = std::fs::read(root().join("target/wasm32-unknown-unknown/release/terse_web.wasm")).unwrap();
    assert!(wasm.starts_with(b"\0asm"));
    assert!(wasm.len() < 1_500_000, "the module is {} bytes", wasm.len());
    for name in ["tw_alloc", "tw_start", "tw_start_image", "tw_key", "tw_text", "tw_paste", "tw_pointer", "tw_buttons", "tw_wheel", "tw_home", "tw_frame", "tw_draw", "tw_draw_len", "tw_take_copied", "memory"] {
        assert!(wasm.windows(name.len()).any(|w| w == name.as_bytes()), "exports {name}");
    }
}

/// The module the site uses (docs/manual/site-files/terse-web.wasm) was
/// built from the current terse-core and terse-web.
#[test]
fn committed_wasm_is_current() {
    let wasm = std::fs::read(root().join("docs/manual/site-files/terse-web.wasm")).unwrap();
    assert!(wasm.starts_with(b"\0asm"));
    let recorded = std::fs::read_to_string(root().join("crates/terse-web/wasm.sources")).unwrap_or_default();
    assert_eq!(
        recorded,
        sources_hash(),
        "docs/manual/site-files/terse-web.wasm is older than terse-core or terse-web: run scripts/build-web and commit it"
    );
}

/// The pictures the try page shows before its machines start
/// (docs/manual/site-files/try-shot-*.webp) were taken of the current
/// images: scripts/try-shots records their hash in
/// docs/manual/try-shots.sources (the same hash as here).
#[test]
fn try_shots_are_current() {
    use sha2::{Digest, Sha256};
    // As scripts/try-shots lists them: (name, the images it shows), by name.
    let shots = [
        ("arcelite", "programs/arcelite/arcelite-mouse.terse"),
        ("desktop", "programs/desktop/desktop.terse"),
        ("reader", "programs/soft-reader/soft-reader.terse"),
    ];
    let mut h = Sha256::new();
    for (name, image) in shots {
        assert!(root().join(format!("docs/manual/site-files/try-shot-{name}.webp")).is_file(), "{name}: run scripts/try-shots");
        h.update(image.as_bytes());
        h.update([0]);
        h.update(std::fs::read(root().join(image)).unwrap());
        h.update([0]);
    }
    let want = format!("sha256 {}\n", h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>());
    let recorded = std::fs::read_to_string(root().join("docs/manual/try-shots.sources")).unwrap_or_default();
    assert_eq!(recorded, want, "the try page's pictures are older than their programs: run scripts/try-shots and commit them");
}

/// `terse manual site` in a temporary directory.
fn site() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let terse = terse_testkit::program("terse");
    let out = Command::new(terse)
        .current_dir(root())
        .args(["manual", "site", "--dir", "docs/manual", "--out", tmp.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    tmp
}

/// The site has the page, its script, the module and the content, which
/// holds the shell, the readers and the manual (the other programs are the
/// program feed's, got from the relay: NETWORK.md 4.4); the page names
/// neither the module nor the content (its script loads them), and what it
/// loads is under 2 MB compressed.
#[test]
fn site_has_the_try_page() {
    let tmp = site();
    let read = |n: &str| std::fs::read(tmp.path().join(n)).unwrap_or_else(|e| panic!("{n}: {e}"));
    let page = String::from_utf8(read("try.html")).unwrap();
    assert!(page.contains("curl -fsSL https&#58;//tersenet.org/install.sh | sh"));
    assert!(page.contains("https://github.com/runvnc/terse/releases/latest"));
    assert!(page.contains("<script src=\"try.js\" defer></script>") && page.contains("class=\"terse-demo\""));
    assert!(!page.contains("terse-web.wasm") && !page.contains("try-content.bin"), "the script loads the heavy parts");
    let js = String::from_utf8(read("try.js")).unwrap();
    assert!(js.contains("\"terse-web.wasm\"") && js.contains("\"try-content.bin\""));
    // (The paper looks' drawing is in try-paper.js, loaded only when a look is chosen.)
    assert!(page.len() + js.len() < 75_000, "the page is small");
    // ArcElite is a file of the site (on no feed): the image the repository builds.
    assert_eq!(read("arcelite.terse"), std::fs::read(root().join("programs/arcelite/arcelite.terse")).unwrap());
    assert_eq!(read("arcelite-mouse.terse"), std::fs::read(root().join("programs/arcelite/arcelite-mouse.terse")).unwrap());
    assert!(page.contains("data-src=\"arcelite-mouse.terse\"") && page.contains("data-go=\"run=arcelite.terse\"") && page.contains("runvnc@gmail.com"));
    // Each machine shows a picture of its first screen until it starts.
    for name in ["reader", "desktop", "arcelite"] {
        let shot = read(&format!("try-shot-{name}.webp"));
        assert!(shot.starts_with(b"RIFF") && shot.len() < 60_000, "{name}: {} bytes", shot.len());
        assert!(page.contains(&format!("try-shot-{name}.webp")), "{name}");
    }
    assert!(read("try-paper.js").len() < 10_000, "the paper looks are small");
    // (The phone keyboard is in try-kbd.js, loaded only when Keyboard is pressed.)
    assert!(js.contains("\"try-kbd.js\"") && !page.contains("try-kbd.js"));
    assert!(read("try-kbd.js").len() < 10_000, "the phone keyboard is small");
    let wasm = read("terse-web.wasm");
    assert!(wasm.starts_with(b"\0asm"));
    let content = read("try-content.bin");
    let bundle = miniz_oxide::inflate::decompress_to_vec_zlib(&content).unwrap();
    let entries = terse_web::bundle::decode(&bundle).unwrap();
    assert_eq!(entries.iter().filter(|e| e.0 == terse_web::bundle::SHELL).count(), 1);
    assert_eq!(entries.iter().filter(|e| e.0 == terse_web::bundle::PROGRAM).count(), 2, "the readers");
    assert_eq!(entries.iter().filter(|e| e.0 == terse_web::bundle::MANUAL_INDEX).count(), 1);
    let wasm_gz = miniz_oxide::deflate::compress_to_vec(&wasm, 9).len();
    eprintln!("try page: terse-web.wasm {} bytes ({wasm_gz} compressed), try-content.bin {} bytes ({} uncompressed)", wasm.len(), content.len(), bundle.len());
    assert!(wasm_gz + content.len() < 2_000_000, "Start loads {} bytes", wasm_gz + content.len());
    // The browser's device bus (DEVICES.md, "In the browser"): its scripts
    // and modules, what its Start loads also under 2 MB compressed, and the
    // headers that let the page use it (cross-origin isolation).
    let headers = String::from_utf8(read("_headers")).unwrap();
    assert!(headers.contains("Cross-Origin-Opener-Policy: same-origin") && headers.contains("Cross-Origin-Embedder-Policy: require-corp"));
    assert!(page.contains("<script src=\"try-bus.js\" defer></script>") && page.contains("<script src=\"try-draw.js\" defer></script>"));
    let bus = String::from_utf8(read("try-bus.js")).unwrap();
    let worker = String::from_utf8(read("bus-worker.js")).unwrap();
    assert!(bus.contains("\"terse-bus-core.wasm\"") && bus.contains("\"bus-worker.js\"") && worker.contains("importScripts(\"try-draw.js\")"));
    let mut loads = content.len();
    for m in ["core", "terminal", "vector", "page", "content", "sound"] {
        let w = read(&format!("terse-bus-{m}.wasm"));
        assert!(w.starts_with(b"\0asm"), "{m}");
        loads += miniz_oxide::deflate::compress_to_vec(&w, 9).len();
    }
    eprintln!("try page on the bus: {loads} bytes compressed");
    assert!(loads < 2_000_000, "Start on the bus loads {loads} bytes");
    assert!(read("driver-example.js").len() < 20_000, "the example driver is short");
}

/// Serves `dir` on 127.0.0.1 (a free port) until the test ends.
fn serve(dir: PathBuf) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut line = String::new();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                if reader.read_line(&mut line).is_err() {
                    return;
                }
                loop {
                    let mut h = String::new();
                    if reader.read_line(&mut h).is_err() || h.trim().is_empty() {
                        break;
                    }
                }
                let path = line.split(' ').nth(1).unwrap_or("/").split(['?', '#']).next().unwrap_or("/").trim_start_matches('/');
                let path = if path.is_empty() { "index.html" } else { path };
                let body = (!path.contains("..")).then(|| std::fs::read(dir.join(path)).ok()).flatten();
                let kind = match path.rsplit('.').next() {
                    Some("html") => "text/html; charset=utf-8",
                    Some("js") => "text/javascript",
                    Some("css") => "text/css",
                    Some("wasm") => "application/wasm",
                    _ => "application/octet-stream",
                };
                // The site's own response headers (Cloudflare Pages' `_headers`:
                // cross-origin isolation for the browser's device bus).
                let extra: String = std::fs::read_to_string(dir.join("_headers"))
                    .unwrap_or_default()
                    .lines()
                    .filter(|l| l.starts_with("  ") && l.contains(':'))
                    .map(|l| format!("{}\r\n", l.trim()))
                    .collect();
                let _ = match body {
                    Some(b) => {
                        let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n", b.len());
                        stream.write_all(&b)
                    }
                    None => write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
                };
            });
        }
    });
    port
}

fn find_chrome() -> Option<PathBuf> {
    if let Some(c) = std::env::var_os("TERSE_CHROME") {
        return Some(c.into());
    }
    // Playwright's headless shell, where it has been installed.
    if let Some(home) = std::env::var_os("HOME") {
        let cache = Path::new(&home).join(".cache/ms-playwright");
        let mut found: Vec<PathBuf> = std::fs::read_dir(&cache)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path().join("chrome-headless-shell-linux64/chrome-headless-shell"))
            .filter(|p| p.is_file())
            .collect();
        found.sort();
        if let Some(p) = found.pop() {
            return Some(p);
        }
    }
    let path = std::env::var_os("PATH")?;
    for name in ["google-chrome-stable", "google-chrome", "chromium", "chromium-browser", "chrome", "headless_shell"] {
        for dir in std::env::split_paths(&path) {
            let p = dir.join(name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// `scripts/try-browser.mjs` on the try page at `url` (`profile`: the
/// browser's data directory, kept), then `steps`; whether it succeeded, and
/// what it printed.
fn try_page(chrome: &Path, url: &str, shots: &Path, profile: Option<&Path>, steps: &[&str]) -> (bool, String) {
    let mut cmd = Command::new("node");
    cmd.arg(root().join("scripts/try-browser.mjs"));
    if let Some(p) = profile {
        cmd.arg("--profile").arg(p);
    }
    let out = cmd.arg(chrome).arg(url).arg(shots).args(steps).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    eprintln!("{text}");
    (out.status.success(), text)
}

/// Two browsers (two profiles: two IndexedDBs, two keys) on one relay,
/// in headless Chromes: the page opens on the Reader; A writes a post,
/// which asks A's name first; A's identity bar shows the name and the
/// feed; B's Discover shows A's post and A among the people; A's next
/// post appears in B's Discover while B looks at it; A's page, loaded
/// again, is still A, with the post.
#[test]
fn two_browsers_see_each_others_posts() {
    let Some(chrome) = find_chrome() else {
        terse_testkit::skip!("chrome", "no Chrome or Chromium found (TERSE_CHROME names one)");
        return;
    };
    let node_ok = Command::new("node").arg("-e").arg("process.exit(typeof WebSocket === 'function' ? 0 : 1)").status().is_ok_and(|s| s.success());
    if !node_ok {
        terse_testkit::skip!("node", "no Node 22 or later (with WebSocket) to drive the browser");
        return;
    }
    let tmp = site();
    let port = serve(tmp.path().to_path_buf());
    let relay_dir = tempfile::tempdir().unwrap();
    let relay_port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let relay = Command::new(terse_testkit::program("terse-relay"))
        .args(["--listen", &format!("127.0.0.1:{relay_port}"), "--store"])
        .arg(relay_dir.path())
        .spawn()
        .unwrap();
    struct Kill(std::process::Child);
    impl Drop for Kill {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let _relay = Kill(relay);
    std::thread::sleep(std::time::Duration::from_millis(500));
    let url = format!("http://127.0.0.1:{port}/try.html?relay=ws://127.0.0.1:{relay_port}");
    let shots = root().join("target/try-browser");
    std::fs::create_dir_all(&shots).unwrap();
    let people = tempfile::tempdir().unwrap();
    let (a, b) = (people.path().join("a"), people.path().join("b"));
    // The Write button (screen units), and Publish in the write dialog.
    let (write, publish) = (["click", "540", "24"], ["click", "548", "400"]);
    let mut steps = vec!["start", "wait", "30", "expect-text", "Welcome to Tersenet", "shot", "20-reader-first.png"];
    steps.extend(write);
    steps.extend(["wait", "10", "typekeys", "Alice", "press", "Enter", "allow", "wait", "30"]);
    steps.extend(["typekeys", "Hello from Alice", "press", "Tab", "typekeys", "My first post."]);
    steps.extend(publish);
    steps.extend(["allow", "wait", "60", "expect-text", "Hello from Alice", "print-you", "shot", "21-reader-published.png"]);
    let (ok, text) = try_page(&chrome, &url, &shots, Some(&a), &steps);
    assert!(ok, "A:\n{text}");
    assert!(text.contains("you You are Alice · your feed"), "A's identity bar:\n{text}");
    // B watches Discover while A publishes again.
    let b_steps = [
        "start", "wait", "30", "click", "160", "24", "expect-text", "Hello from Alice", "300", "expect-text", "PEOPLE", "expect-text", "Alice",
        "shot", "22-discover.png", "expect-text", "Second from Alice", "1500", "shot", "23-discover-live.png",
    ];
    let (url_b, shots_b, chrome_b) = (url.clone(), shots.clone(), chrome.clone());
    let watcher = std::thread::spawn(move || try_page(&chrome_b, &url_b, &shots_b, Some(&b), &b_steps));
    std::thread::sleep(std::time::Duration::from_secs(15));
    let mut steps = vec!["start", "wait", "30", "expect-text", "Hello from Alice", "print-you"];
    steps.extend(write);
    steps.extend(["wait", "10", "typekeys", "Second from Alice", "press", "Tab", "typekeys", "Again."]);
    steps.extend(publish);
    steps.extend(["allow", "wait", "60", "expect-text", "Second from Alice"]);
    let (ok, text) = try_page(&chrome, &url, &shots, Some(&a), &steps);
    assert!(ok, "A again:\n{text}");
    assert!(text.contains("you You are Alice"), "A after loading the page again:\n{text}");
    let (ok, text) = watcher.join().unwrap();
    assert!(ok, "B:\n{text}");
}

/// In a headless Chrome (never a window), Start runs the shell, Up and Enter
/// open the manual, the page's Home button goes back to the launcher and a program starts; the page
/// logs no error. Screenshots go to target/try-browser/ to look at.
#[test]
fn runs_in_a_headless_browser() {
    terse_testkit::slow!();
    let Some(chrome) = find_chrome() else {
        terse_testkit::skip!("chrome", "no Chrome or Chromium found (TERSE_CHROME names one)");
        return;
    };
    let node_ok = Command::new("node").arg("-e").arg("process.exit(typeof WebSocket === 'function' ? 0 : 1)").status().is_ok_and(|s| s.success());
    if !node_ok {
        terse_testkit::skip!("node", "no Node 22 or later (with WebSocket) to drive the browser");
        return;
    }
    let tmp = site();
    // The page follows a scratch program feed on a local relay (as the
    // project's on relay.tersenet.org): the programs it does not carry
    // (sparks, holo, ...) come from there.
    let feed = terse_testkit::ProgramFeed::start();
    let html = tmp.path().join("try.html");
    let page = std::fs::read_to_string(&html).unwrap();
    let demo = "<div class=\"terse-demo\">";
    assert!(page.contains(demo));
    let page = page.replace(demo, &format!("<div class=\"terse-demo\" data-relay=\"{}\" data-program-feed=\"{}\">", feed.url, feed.key));
    std::fs::write(&html, page).unwrap();
    let port = serve(tmp.path().to_path_buf());
    let shots = root().join("target/try-browser");
    std::fs::create_dir_all(&shots).unwrap();
    let steps = "start wait 60 shot 1-shell.png press ArrowUp press Enter wait 90 shot 2-manual.png \
                 press Tab press Enter wait 60 press PageDown wait 30 shot 3-article.png \
                 home wait 10 shot 4-launcher.png press ArrowUp press Enter wait 120 shot 5-two-machines.png \
                 home wait 5 press KeyL wait 30 shot 8-layout1.png press KeyL wait 30 shot 9-layout2.png press KeyL wait 40 shot 10-layout3.png";
    let out = Command::new("node")
        .arg(root().join("scripts/try-browser.mjs"))
        .arg(&chrome)
        .arg(format!("http://127.0.0.1:{port}/try.html#desktop"))
        .arg(&shots)
        .args(steps.split(' ').filter(|s| !s.is_empty()))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    eprintln!("{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "the page failed:\n{text}");
    assert!(text.contains("frames ") && !text.contains("frames 0 "), "{text}");
    // A program alone, started by the page's address (try.html#sparks).
    let out = Command::new("node")
        .arg(root().join("scripts/try-browser.mjs"))
        .arg(&chrome)
        .arg(format!("http://127.0.0.1:{port}/try.html#sparks"))
        .arg(&shots)
        .args("wait 120 shot 6-sparks.png press Enter wait 90 shot 7-sparks-playing.png".split(' '))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    eprintln!("{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "sparks alone failed:\n{text}");
    // Holo's cockpit: its consoles are Surfaces, drawn in perspective below
    // the heads-up line (SPEC §vector3d.presentation; compare with terse-host's shot).
    let out = Command::new("node")
        .arg(root().join("scripts/try-browser.mjs"))
        .arg(&chrome)
        .arg(format!("http://127.0.0.1:{port}/try.html#holo"))
        .arg(&shots)
        .args("wait 30 press Digit6 wait 120 shot 11-holo-cockpit.png wait 120".split(' '))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    eprintln!("{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "holo alone failed:\n{text}");
    // The paper looks (the toolbar's Look): sparks in pencil, holo's solids
    // engraved; the page logs no error and keeps drawing.
    for (prog, steps) in [
        ("sparks", "wait 60 look 1 wait 60 shot 12-sparks-pencil.png press Enter wait 60 shot 13-sparks-pencil-playing.png"),
        ("holo", "wait 30 press Digit5 wait 60 look 2 wait 90 shot 14-holo-engraving.png look 0 wait 30"),
    ] {
        let out = Command::new("node")
            .arg(root().join("scripts/try-browser.mjs"))
            .arg(&chrome)
            .arg(format!("http://127.0.0.1:{port}/try.html#{prog}"))
            .arg(&shots)
            .args(steps.split(' '))
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        eprintln!("{text}{}", String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success(), "{prog} on paper failed:\n{text}");
        assert!(text.contains("frames ") && !text.contains("frames 0 "), "{text}");
    }
    for s in ["12-sparks-pencil.png", "14-holo-engraving.png"] {
        assert!(shots.join(s).metadata().is_ok_and(|m| m.len() > 1000), "{s}");
    }
    for s in ["1-shell.png", "2-manual.png", "4-launcher.png", "5-two-machines.png", "7-sparks-playing.png", "11-holo-cockpit.png"] {
        assert!(shots.join(s).metadata().is_ok_and(|m| m.len() > 1000), "{s}");
    }
}

/// In a headless Chrome (never a window, muted): the try page's ArcElite
/// section (a file of the site, on no feed) shows its picture, starts when
/// the pointer moves over it and plays; try.html#run=arcelite.terse runs
/// the same file in the page's first machine; a .terse file chosen with
/// "Run a .terse file" runs there too (try.html#file). No relay is
/// reachable: none of this needs one. Screenshots go to target/try-browser/.
#[test]
fn files_run_in_a_headless_browser() {
    terse_testkit::slow!();
    let Some(chrome) = find_chrome() else {
        terse_testkit::skip!("chrome", "no Chrome or Chromium found (TERSE_CHROME names one)");
        return;
    };
    let node_ok = Command::new("node").arg("-e").arg("process.exit(typeof WebSocket === 'function' ? 0 : 1)").status().is_ok_and(|s| s.success());
    if !node_ok {
        terse_testkit::skip!("node", "no Node 22 or later (with WebSocket) to drive the browser");
        return;
    }
    let tmp = site();
    let port = serve(tmp.path().to_path_buf());
    let shots = root().join("target/try-browser");
    std::fs::create_dir_all(&shots).unwrap();
    // A relay nobody listens on: the page must not need one.
    let page = format!("http://127.0.0.1:{port}/try.html?relay=ws://127.0.0.1:9");
    let drive = |url: &str, demo: &str, steps: &str| {
        let out = Command::new("node")
            .arg(root().join("scripts/try-browser.mjs"))
            .args(["--demo", demo])
            .arg(&chrome)
            .arg(url)
            .arg(&shots)
            .args(steps.split(' '))
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        eprintln!("{text}{}", String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success(), "{url} {steps}:\n{text}");
        assert!(text.contains("frames ") && !text.contains("frames 0 "), "{text}");
        text
    };
    drive(&page, "2", "shot 30-arcelite-picture.png start wait 60 shot 31-arcelite-title.png press Space wait 240 shot 32-arcelite-space.png");
    drive(&format!("{page}#run=arcelite.terse"), "0", "wait 60 shot 33-arcelite-run.png");
    let hello = root().join("programs/hello/hello.terse");
    drive(&page, "0", &format!("run-file {} wait 60 expect-text llo shot 34-hello-file.png", hello.display()));
    for s in ["30-arcelite-picture.png", "32-arcelite-space.png", "33-arcelite-run.png", "34-hello-file.png"] {
        assert!(shots.join(s).metadata().is_ok_and(|m| m.len() > 1000), "{s}");
    }
    // The page took the browser's device bus (it is cross-origin isolated);
    // ?bus=0 keeps the single module, which runs the same file.
    let text = drive(&format!("{page}#run=arcelite.terse"), "0", "wait 30 print-path");
    assert!(text.contains("path 1 "), "{text}");
    let text = drive(&format!("http://127.0.0.1:{port}/try.html?bus=0&relay=ws://127.0.0.1:9#run=arcelite.terse"), "0", "wait 30 print-path shot 35-arcelite-single.png");
    assert!(text.contains("path 0 ") && text.contains("single module (?bus=0)"), "{text}");
}

/// `scripts/try-browser.mjs` (node) on `url`; its output, which must say
/// it succeeded.
fn browse(chrome: &Path, url: &str, demo: &str, steps: &[&str]) -> String {
    let shots = root().join("target/try-browser");
    std::fs::create_dir_all(&shots).unwrap();
    let out = Command::new("node")
        .arg(root().join("scripts/try-browser.mjs"))
        .args(["--demo", demo])
        .arg(chrome)
        .arg(url)
        .arg(&shots)
        .args(steps)
        .env("TERSE_TRY_TIMEOUT", "400000")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    eprintln!("{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{url}:\n{text}");
    text
}

/// The `hash <frame> <hash>` lines a scripted run printed.
fn hashes(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.strip_prefix("hash ")).map(str::to_string).collect()
}

/// In a headless Chrome (muted), the same scripted runs (STATE.md 6.2) on
/// the try page's two paths, the browser's device bus (?bus=1: the core and
/// each driver in a Web Worker) and the single module (?bus=0), give the
/// same state hashes, and those of `terse run`, `terse-bus` and `tcore`
/// where the repository has them: the conformance image, ArcElite's flight
/// (device 9 version 1), the desktop with programs started (the shell's and
/// each machine's hashes), and the conformance image with the example
/// browser driver (driver-example.js) as its terminal.
#[test]
fn hashes_are_the_same_on_both_paths() {
    terse_testkit::slow!();
    let Some(chrome) = find_chrome() else {
        terse_testkit::skip!("chrome", "no Chrome or Chromium found (TERSE_CHROME names one)");
        return;
    };
    let node_ok = Command::new("node").arg("-e").arg("process.exit(typeof WebSocket === 'function' ? 0 : 1)").status().is_ok_and(|s| s.success());
    if !node_ok {
        terse_testkit::skip!("node", "no Node 22 or later (with WebSocket) to drive the browser");
        return;
    }
    let tmp = site();
    std::fs::copy(root().join("programs/conform/conform.terse"), tmp.path().join("conform.terse")).unwrap();
    // The tiles shell (programs/shell), run as the shell (?shell=1) with the
    // page's programs: two started from its launcher, typed into, then its
    // layouts, the 3D gallery among them (panels: SPEC §machines.screens).
    std::fs::copy(root().join("programs/shell/shell.terse"), tmp.path().join("shell.terse")).unwrap();
    let shell_events = tmp.path().join("shell.events");
    std::fs::write(&shell_events, "5 press up\n6 press enter\n100 home\n110 press up\n111 press enter\n200 text hello\n220 home\n230 press l\n290 press l\n350 press l\n").unwrap();
    let desktop_events = tmp.path().join("desktop.events");
    // The desktop (1024 x 768): a key, a click, a key.
    std::fs::write(&desktop_events, "5 press tab\n30 click 300 300\n60 press right\n").unwrap();
    let port = serve(tmp.path().to_path_buf());
    let url = |q: &str, hash: &str| format!("http://127.0.0.1:{port}/try.html?repro=1&relay=ws://127.0.0.1:9&{q}#{hash}");
    let expected = |p: &str| std::fs::read_to_string(root().join(p)).unwrap().lines().map(str::to_string).collect::<Vec<_>>();
    let conform = root().join("programs/conform/conform.events");
    let flight = root().join("programs/arcelite/sessions/flight.txt");
    let (conform, flight, desktop) = (conform.to_str().unwrap(), flight.to_str().unwrap(), desktop_events.to_str().unwrap());
    let shell = shell_events.to_str().unwrap();
    let (mut desktops, mut shells) = (Vec::new(), Vec::new());
    for bus in ["0", "1"] {
        let q = format!("bus={bus}");
        let text = browse(&chrome, &url(&q, "run=conform.terse"), "0", &["print-path", "script", conform, "200", "10"]);
        assert!(text.contains(&format!("path {bus} ")), "{text}");
        assert_eq!(hashes(&text), expected("programs/conform/expected-hashes.txt"), "conform, ?bus={bus}");
        let text = browse(&chrome, &url(&q, "run=arcelite.terse"), "0", &["script", flight, "240", "30"]);
        assert_eq!(hashes(&text), expected("programs/arcelite/expected/flight-hashes.txt"), "ArcElite's flight, ?bus={bus}");
        let text = browse(&chrome, &url(&q, "desktop"), "0", &["script", desktop, "120", "20"]);
        desktops.push(hashes(&text));
        let text = browse(&chrome, &url(&format!("{q}&shell=1"), "run=shell.terse"), "0", &["script", shell, "420", "60"]);
        let h = hashes(&text);
        assert!(h.len() >= 9 && h.iter().filter(|l| l.split(' ').nth(1).is_some_and(|x| x.len() == 64)).count() >= 9, "the shell's and two machines' hashes:\n{text}");
        shells.push(h);
    }
    assert_eq!(desktops[0], desktops[1], "the desktop's hashes on the two paths");
    assert_eq!(shells[0], shells[1], "the tiles shell's and its machines' hashes on the two paths");
    let text = browse(&chrome, &url("bus=1&driver=driver-example.js", "run=conform.terse"), "0", &["script", conform, "200", "10"]);
    assert_eq!(hashes(&text), expected("programs/conform/expected-hashes.txt"), "conform with the example browser driver");
}

/// Frame times and memory of the try page's two paths in a headless Chrome
/// (muted): the Reader, ArcElite in flight, the desktop with three
/// programs; printed (`measure ...` lines), for comparing them by hand.
/// Run it alone: `TERSE_TEST_SLOW=1 scripts/cargo test -p terse-web --test
/// wasm measure_both_paths -- --ignored --nocapture`.
#[test]
#[ignore]
fn measure_both_paths() {
    let Some(chrome) = find_chrome() else {
        terse_testkit::skip!("chrome", "no Chrome or Chromium found (TERSE_CHROME names one)");
        return;
    };
    let tmp = site();
    let port = serve(tmp.path().to_path_buf());
    for bus in ["0", "1"] {
        let url = |hash: &str| format!("http://127.0.0.1:{port}/try.html?bus={bus}&relay=ws://127.0.0.1:9{hash}");
        let reader = format!("start wait 60 press PageDown wait 30 measure 600 reader-{bus}");
        let arcelite = format!("start wait 60 press Space wait 120 measure 600 arcelite-{bus}");
        let desktop = format!("start wait 30 click 618 737 wait 90 click 384 737 wait 90 click 758 737 wait 120 measure 600 desktop-{bus}");
        for (u, demo, steps) in [(url(""), "0", reader), (url(""), "2", arcelite), (url("#desktop"), "0", desktop)] {
            let text = browse(&chrome, &u, demo, &steps.split(' ').collect::<Vec<_>>());
            for l in text.lines().filter(|l| l.starts_with("measure ")) {
                println!("{l}");
            }
        }
    }
}
