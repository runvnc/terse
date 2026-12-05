//! The program feed (NETWORK.md 4.4): the programs a host offers besides
//! those it carries are content, published by `terse feed publish-programs`
//! (scripts/publish-programs) and fetched from the relays. Against a local
//! relay and a scratch key (terse_testkit::ProgramFeed): publishing is
//! idempotent; the tiling shell lists the program feed's programs among the
//! built-ins, marked while not downloaded; one started without its image
//! and without a relay fails, not found; with the relay it is fetched and runs; a
//! feed subscribed by the user is never listed as the host's.

mod common;

use std::path::Path;
use std::process::Output;

use terse_testkit::ProgramFeed;

fn text(o: &Output) -> String {
    format!("status {:?}\n--- stdout\n{}--- stderr\n{}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// `terse run --shell tiles` for `frames` on `store`, following `feed` as
/// the program feed, with `args`; the page as dumped.
fn tiles(feed: &str, store: &Path, dir: &Path, frames: u32, args: &[&str]) -> String {
    let o = common::terse_command()
        .args(["run", "--shell", "tiles", "--frames", &frames.to_string(), "--dump", "--dump-page", "--store"])
        .arg(store)
        .arg("--config")
        .arg(dir.join("config"))
        .arg("--data")
        .arg(dir.join("data"))
        .args(args)
        .env("TERSE_PROGRAM_FEED", feed)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// The launcher's lines (`[name]{id}`) of a page dump.
fn launcher(page: &str) -> Vec<String> {
    page.lines().filter_map(|l| l.split_once('|').map(|(_, t)| t.trim().to_string())).collect()
}

#[test]
fn the_shell_offers_the_program_feeds_programs() {
    let feed = ProgramFeed::start();
    assert!(feed.published.contains("10 programs and 22 attachments published"), "{}", feed.published);
    // Again: nothing to publish.
    let again = common::terse_command()
        .args(["feed", "publish-programs"])
        .arg(common::workspace().join("programs/published"))
        .arg("--key")
        .arg(feed.dir.join("key/identity.key"))
        .args(["--relay", &feed.url, "--config"])
        .arg(feed.dir.join("config"))
        .arg("--store")
        .arg(feed.dir.join("store2"))
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&again.stdout);
    assert!(again.status.success() && out.contains("0 programs and 0 attachments published"), "{}", text(&again));
    assert!(out.contains("lowbell: unchanged"), "{out}");

    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store");
    // With the relay, but downloading no program: the entries come, the
    // images do not: every one marked, listed after the carried readers.
    let page = tiles(&feed.key, &store, dir.path(), 120, &["--relay", &feed.url, "--no-program-download"]);
    let lines = launcher(&page);
    let at = |l: &str| lines.iter().position(|x| x == l).unwrap_or_else(|| panic!("no {l}:\n{page}"));
    assert!(at("[reader]{100}") < at("[soft-reader]{101}") && at("[soft-reader]{101}") < at("[fetch]{200}[ ↓]{200}"), "{page}");
    for (i, name) in ["fetch", "hello", "holo", "lowbell", "reef", "reports", "sheet", "sketch", "sparks", "stillwind"].iter().enumerate() {
        at(&format!("[{name}]{{{id}}}[ ↓]{{{id}}}", id = 200 + i));
    }
    assert!(!page.contains("FROM YOUR FEEDS") && !page.contains("arcelite"), "ArcElite is on no feed: {page}");

    // No relay: hello (the fourth line after Manual) cannot be had.
    let events = dir.path().join("hello.events");
    std::fs::write(&events, "10 press down\n11 press down\n12 press down\n13 press down\n20 press enter\n").unwrap();
    let ev = events.to_str().unwrap();
    let page = tiles(&feed.key, &store, dir.path(), 90, &["--events", ev]);
    assert!(page.contains("not found"), "the machine failed, not found: {page}");

    // With the relay: the images come in the background, the marks go,
    // and hello runs.
    let page = tiles(&feed.key, &store, dir.path(), 60, &["--relay", &feed.url]);
    assert!(page.contains("[hello]{201}") && !page.contains('↓'), "{page}");
    let page = tiles(&feed.key, &store, dir.path(), 150, &["--relay", &feed.url, "--events", ev]);
    assert!(page.contains("héllo, wörld"), "hello runs: {page}");

    // The same feed subscribed by the user, with another program feed (or
    // none): its programs are that feed's, under "From your feeds".
    let sub = common::terse_command()
        .args(["feed", "subscribe", &feed.key, "--config"])
        .arg(dir.path().join("config"))
        .arg("--store")
        .arg(&store)
        .output()
        .unwrap();
    assert!(sub.status.success(), "{}", text(&sub));
    let page = tiles("none", &store, dir.path(), 60, &[]);
    assert!(page.contains("FROM YOUR FEEDS") && page.contains("[hello]{201}"), "{page}");
    let lines = launcher(&page);
    let feeds = lines.iter().position(|l| l == "FROM YOUR FEEDS").unwrap();
    assert!(lines.iter().position(|l| l == "[fetch]{200}").unwrap() > feeds, "{page}");
}
