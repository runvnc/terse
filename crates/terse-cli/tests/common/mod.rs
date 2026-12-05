//! Helpers for the program tests: finding the RISC-V tools (staleness tests
//! are skipped with a message when they are missing), building a program
//! with `terse build` exactly as its `build.sh` does, golden files, and
//! frame statistics.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub mod twin;

use terse_core::{BUDGET_PER_FRAME, Image};

pub fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

pub fn programs() -> PathBuf {
    workspace().join("programs")
}

pub fn lib() -> PathBuf {
    programs().join("lib")
}

/// Whether clang (with the riscv32 target) and ld.lld, which `terse build`
/// runs, work; a skip for the calling test when they do not.
pub fn have_tools() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    let ok = *OK.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("t.c");
        std::fs::write(&src, "int f(int a) { return a * 3; }\n").unwrap();
        let cc = Command::new("clang")
            .args(["--target=riscv32-unknown-elf", "-march=rv32imc", "-mabi=ilp32", "-c"])
            .arg(&src)
            .arg("-o")
            .arg(dir.path().join("t.o"))
            .output();
        cc.is_ok_and(|o| o.status.success()) && Command::new("ld.lld").arg("--version").output().is_ok_and(|o| o.status.success())
    });
    if !ok {
        terse_testkit::skip!("clang", "needs clang with the riscv32 target and ld.lld");
    }
    ok
}

/// `terse build` of `sources` (paths) with `extra` options after the
/// options their `terse build:` lines declare: the image, as a program's
/// build.sh makes it.
pub fn terse_build(sources: &[PathBuf], extra: &[&str]) -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.terse");
    let o = terse_command().arg("build").args(sources).args(extra).arg("-o").arg(&out).output().unwrap();
    assert!(o.status.success(), "terse build {sources:?}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    std::fs::read(&out).unwrap()
}

/// The ROM `terse build` makes of `sources` with programs/lib.
pub fn build_rom(sources: &[PathBuf]) -> Vec<u8> {
    Image::parse(&terse_build(sources, &["--device", "2:0", "--title", "t"])).unwrap().rom
}

/// Checks that the checked-in image is what its build.sh makes from the
/// sources (relative to programs/, in its order) with `terse build` and
/// the options their `terse build:` lines declare, byte for byte; and that
/// its header is the one given (each device as its header entry: slot,
/// version byte, whose top bit marks an optional device). The build is
/// skipped without the tools.
pub fn check_up_to_date(image: &[u8], sources: &[&str], title: &str, ram_pages: u8, devices: &[(u8, u8)]) {
    check_up_to_date_with_hints(image, sources, title, ram_pages, devices, &[]);
}

/// [`check_up_to_date`], and the image's look hints are `hints`.
pub fn check_up_to_date_with_hints(image: &[u8], sources: &[&str], title: &str, ram_pages: u8, devices: &[(u8, u8)], hints: &[(&str, &str)]) {
    let parsed = Image::parse(image).unwrap();
    assert_eq!(parsed.title, title.as_bytes());
    assert_eq!(parsed.ram_pages, ram_pages, "{title}: RAM pages");
    let devs: Vec<(u8, u8)> = parsed.devices.iter().map(|d| (d.slot, d.version_byte())).collect();
    assert_eq!(devs, devices, "{title}: devices");
    if !hints.is_empty() {
        let h: Vec<(String, String)> = hints.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
        assert!(parsed.rom.ends_with(&terse_core::image::look_hints_table(&h)), "{title}: look hints");
    }
    if !have_tools() {
        return;
    }
    let srcs: Vec<PathBuf> = sources.iter().map(|s| programs().join(s)).collect();
    let built = terse_build(&srcs, &[]);
    let dir = sources[0].split('/').next().unwrap();
    assert!(built == image, "programs/{dir}/{title}.terse is out of date: run programs/{dir}/build.sh");
}

/// Compares `got` with the golden file at `path` (relative to programs/);
/// UPDATE_GOLDEN=1 rewrites the file instead.
pub fn golden(path: &str, got: &str) {
    let path = programs().join(path);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e} (UPDATE_GOLDEN=1 writes it)", path.display()));
    assert!(want == got, "{} differs; got:\n{got}", path.display());
}

/// Busiest and typical (median) frame of a run, in budget units.
pub struct FrameStats {
    pub busiest_frame: usize,
    pub busiest: u64,
    pub median: u64,
}

impl FrameStats {
    pub fn new(used: &[u64]) -> Self {
        let (busiest_frame, busiest) = used.iter().copied().enumerate().max_by_key(|&(_, v)| v).unwrap();
        let mut sorted = used.to_vec();
        sorted.sort_unstable();
        FrameStats { busiest_frame, busiest, median: sorted[sorted.len() / 2] }
    }

    pub fn describe(&self) -> String {
        format!(
            "busiest frame {} with {} units ({:.2}% of {BUDGET_PER_FRAME}); typical (median) frame {} units ({:.2}%)",
            self.busiest_frame,
            self.busiest,
            pct(self.busiest),
            self.median,
            pct(self.median),
        )
    }
}

pub fn pct(units: u64) -> f64 {
    units as f64 * 100.0 / BUDGET_PER_FRAME as f64
}

/// The `terse` binary, isolated from the user's own setup: its default
/// config, cache and data directories are in a temporary directory, and the
/// local relay it looks for is on a port nothing listens on (never 7878).
pub fn terse_command() -> Command {
    static ENV: OnceLock<(tempfile::TempDir, u16)> = OnceLock::new();
    let (home, port) = ENV.get_or_init(|| {
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        (tempfile::tempdir().unwrap(), port)
    });
    // Compiled into terse-devices' tests (common/twin.rs), the terse
    // program is another package's, built from the current sources.
    let exe = option_env!("CARGO_BIN_EXE_terse").map(PathBuf::from).unwrap_or_else(|| terse_testkit::program("terse"));
    let mut cmd = Command::new(exe);
    for var in ["XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME"] {
        cmd.env(var, home.path().join(var));
    }
    cmd.env(terse_net::local::PORT_ENV, port.to_string());
    cmd
}

/// Every program the hosts used to carry, in that order, as the shell's
/// built-ins, then `extra` (the shell's lists as the tests have always
/// read them; terse_testkit::every_program), with their blobs and the
/// manual in `store`. The hosts themselves carry only the readers; the
/// rest come from the program feed (NETWORK.md 4.4).
pub fn every_builtin(store: &terse_net::BlobStore, extra: &[Vec<u8>]) -> Vec<[u8; 32]> {
    terse_net::builtin::install_data(store).unwrap();
    let (images, blobs) = terse_testkit::every_program();
    for b in &blobs {
        store.put_unsynced(b).unwrap();
    }
    images.iter().chain(extra).map(|i| store.put_unsynced(i).unwrap()).collect()
}
