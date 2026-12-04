//! The paper looks (`--look pencil`, `--look engraving`, `paper.rs`): the
//! GPU and software renderers ink the same picture; a still picture stays
//! still in the window (`--drive`, in a headless compositor; skipped where
//! there is none); and an image's look hints (SPEC §image.hints) are
//! followed only where the user chose nothing.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The tests that run a window or take every core run one at a time.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn program(name: &str) -> PathBuf {
    root().join(format!("programs/{name}/{name}.terse"))
}

fn text(o: &Output) -> String {
    format!("status {:?}\n--- stdout\n{}--- stderr\n{}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// terse-host with scratch directories and no relay.
fn host(dir: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_terse-host"));
    c.env("XDG_CACHE_HOME", dir.join("cache"))
        .env("XDG_CONFIG_HOME", dir.join("xdg-config"))
        .env("XDG_DATA_HOME", dir.join("xdg-data"))
        .env("TERSE_AUDIO", "none")
        .env_remove("TERSE_DRIVE_DISPLAY")
        .env_remove("TERSE_DRIVE_NESTED")
        .current_dir(dir);
    c
}

fn read_png(path: &Path) -> Vec<u8> {
    let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let channels = info.color_type.samples();
    buf.chunks_exact(channels).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

/// The largest difference of a channel, the share of pixels with a channel
/// more than 2 levels off, and the PSNR (dB).
fn differ(a: &[u8], b: &[u8]) -> (u8, f64, f64) {
    assert_eq!(a.len(), b.len());
    let (mut max, mut off, mut sq) = (0u8, 0usize, 0f64);
    for (p, q) in a.chunks_exact(3).zip(b.chunks_exact(3)) {
        let d = [p[0].abs_diff(q[0]), p[1].abs_diff(q[1]), p[2].abs_diff(q[2])];
        let m = d[0].max(d[1]).max(d[2]);
        max = max.max(m);
        off += (m > 2) as usize;
        sq += d.iter().map(|&v| (v as f64).powi(2)).sum::<f64>();
    }
    let mse = sq / a.len() as f64;
    (max, off as f64 / (a.len() / 3) as f64, if mse == 0.0 { 99.0 } else { 10.0 * (255.0f64.powi(2) / mse).log10() })
}

/// The mean brightness of a picture (0-255).
fn mean(rgb: &[u8]) -> f64 {
    rgb.iter().map(|&v| v as f64).sum::<f64>() / rgb.len() as f64
}

/// A screenshot of `image` with `args`, or `None` (and a skip) where the
/// GPU renderer has no adapter.
fn shot(dir: &Path, image: &Path, args: &[String], renderer: &str, size: &str, out: &str) -> Option<(Vec<u8>, Output)> {
    let path = dir.join(out);
    let o = host(dir)
        .arg(image)
        .args(args)
        .args(["--relay", "none", "--renderer", renderer, "--size", size, "--screenshot"])
        .arg(&path)
        .output()
        .unwrap();
    if renderer == "gpu" && !o.status.success() && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
        terse_testkit::skip!("gpu", "no graphics adapter");
        return None;
    }
    assert!(o.status.success(), "{out}: {}", text(&o));
    Some((read_png(&path), o))
}

/// The software renderer and the GPU renderer ink the same picture of the
/// same frame on paper: the light is the same as without the look (as
/// mame_look.rs checks), and the paper, wobble, grain and hatching are the
/// same arithmetic. Within 24 levels on any channel (in a clean picture
/// with fills, 24 more than its fills' edges differ without the look), at most 0.2% of the
/// pixels more than 2 levels off, 45 dB: the wobble samples the light
/// between pixels, so a light that differs by a level moves the ink a
/// little more than the light alone does.
#[test]
fn the_gpu_and_the_software_renderer_agree_on_paper() {
    terse_testkit::slow!();
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<String>>();
    let sparks = root().join("programs/sparks/sessions/phosphor.txt").display().to_string();
    let scenes: [(&str, PathBuf, Vec<String>); 4] = [
        ("sparks", program("sparks"), s(&["--events", &sparks, "--frames", "300"])),
        ("holo-solid", program("holo"), s(&["--frames", "120", "--3d-fill"])),
        ("lowbell", program("lowbell"), s(&["--frames", "60"])),
        ("painted-test", program("painted-test"), s(&["--frames", "60"])),
    ];
    for look in ["pencil", "engraving"] {
        for (name, image, args) in &scenes {
            for size in ["640x480", "1280x960"] {
                let mut args = args.clone();
                args.extend(["--look".to_string(), look.to_string()]);
                let Some((sw, _)) = shot(dir.path(), image, &args, "software", size, &format!("{name}-{look}-{size}-sw.png")) else { return };
                let Some((gpu, _)) = shot(dir.path(), image, &args, "gpu", size, &format!("{name}-{look}-{size}-gpu.png")) else { return };
                let (max, off, psnr) = differ(&sw, &gpu);
                eprintln!("{name} {look} {size}: max {max}, {:.4}% more than 2 off, {psnr:.1} dB", off * 100.0);
                // The clean style blends a fill's edge in sRGB on the CPU and
                // in linear light on the GPU, without the look as with it:
                // its edge pixels may differ as much as they do without it.
                let mut most = 24;
                if *name == "painted-test" {
                    let base = |r: &str| shot(dir.path(), image, &args[..args.len() - 2], r, size, &format!("{name}-{size}-{r}-light.png")).map(|s| s.0);
                    let (Some(a), Some(b)) = (base("software"), base("gpu")) else { return };
                    let (bmax, _, _) = differ(&a, &b);
                    eprintln!("{name} {size} without the look: max {bmax}");
                    most = most.max(bmax.saturating_add(24));
                }
                assert!(max <= most && off <= 0.002 && psnr >= 45.0, "{name} {look} {size}: max {max}, {:.4}% more than 2 off, {psnr:.1} dB", off * 100.0);
                // Ink on paper: the picture is mostly light paper.
                assert!(mean(&sw) > 170.0, "{name} {look} {size}: mean {:.0}, not paper", mean(&sw));
            }
        }
    }
}

/// An image with `hints` (SPEC §image.hints) at the end of its ROM: the
/// image `name` rebuilt.
fn with_hints(dir: &Path, name: &str, hints: &[(&str, &str)]) -> PathBuf {
    let bytes = std::fs::read(program(name)).unwrap();
    let image = terse_core::Image::parse(&bytes).unwrap();
    let hints: Vec<(String, String)> = hints.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let mut rom = image.rom.clone();
    rom.extend(terse_core::image::look_hints_table(&hints));
    let file = terse_core::Image::build(&String::from_utf8_lossy(&image.title), image.ram_pages, &image.devices, &rom);
    let out = dir.join(format!("{name}-hinted.terse"));
    std::fs::write(&out, file).unwrap();
    out
}

/// A program's look hint is followed where the user chose nothing, with a
/// line saying so; `--look` and the look file win over it; an unknown key
/// or value changes nothing.
#[test]
fn look_hints_give_way_to_the_user() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let hinted = with_hints(d, "sparks", &[("look", "pencil"), ("colour", "mauve")]);
    let frames = vec!["--frames".to_string(), "30".to_string()];
    let (plain, _) = shot(d, &program("sparks"), &frames, "software", "640x480", "plain.png").unwrap();
    let (paper, o) = shot(d, &hinted, &frames, "software", "640x480", "hinted.png").unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("look hint look=pencil is followed"), "{err}");
    assert!(!err.contains("colour"), "an unknown hint is ignored: {err}");
    assert!(mean(&paper) > 170.0 && mean(&plain) < 60.0, "paper {:.0}, phosphor {:.0}", mean(&paper), mean(&plain));
    let (pencil, _) = shot(d, &program("sparks"), &[frames.clone(), vec!["--look".into(), "pencil".into()]].concat(), "software", "640x480", "pencil.png").unwrap();
    assert_eq!(paper, pencil, "the hint gives the look --look gives");
    // The user's --look wins.
    let (mine, o) = shot(d, &hinted, &[frames.clone(), vec!["--look".into(), "mame".into()]].concat(), "software", "640x480", "mine.png").unwrap();
    assert!(!String::from_utf8_lossy(&o.stderr).contains("look hint"), "{}", text(&o));
    assert_eq!(mine, plain, "--look mame over the hint");
    // So does the look file.
    let config = d.join("other-config");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join("look"), "look engraving\n").unwrap();
    let (filed, o) = shot(d, &hinted, &[frames.clone(), vec!["--config".into(), config.display().to_string()]].concat(), "software", "640x480", "filed.png").unwrap();
    assert!(!String::from_utf8_lossy(&o.stderr).contains("look hint"), "{}", text(&o));
    let (engraving, _) = shot(d, &program("sparks"), &[frames.clone(), vec!["--look".into(), "engraving".into()]].concat(), "software", "640x480", "engraving.png").unwrap();
    assert_eq!(filed, engraving, "the look file over the hint");
    // A hint whose value is unknown is ignored.
    let odd = with_hints(d, "sparks", &[("look", "crayon")]);
    let (crayon, o) = shot(d, &odd, &frames, "software", "640x480", "crayon.png").unwrap();
    assert!(!String::from_utf8_lossy(&o.stderr).contains("look hint"), "{}", text(&o));
    assert_eq!(crayon, plain);
}

fn have_weston() -> bool {
    let ok = Command::new("weston").arg("--version").output().is_ok_and(|o| o.status.success());
    if !ok {
        terse_testkit::skip!("weston", "no weston: --drive needs a headless compositor");
    }
    ok
}

/// In the window, on paper, a still picture stays exactly still (the grain,
/// pressure and wobble belong to the paper, not the frame), and typing
/// changes only the picture near the letters; in both renderers.
#[test]
fn still_pictures_stay_still_on_paper() {
    terse_testkit::slow!();
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    if !have_weston() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let script = "settle max 300\npress enter\nwait 4\npress esc\nwait 4\nsettle\nexpect idle 120\ntype look\nwait 6\nsettle\nexpect idle 60\nshot still.png\nquit\n";
    std::fs::write(dir.path().join("script.txt"), script).unwrap();
    for (renderer, look) in [("software", "pencil"), ("software", "engraving"), ("gpu", "pencil")] {
        let o = host(dir.path())
            .arg(program("lowbell"))
            .args(["--drive", "script.txt", "--size", "1280x960", "--renderer", renderer, "--look", look, "--consent", "deny", "--no-shed"])
            .args(if renderer == "gpu" { &["--perf-rule", "off"][..] } else { &[] })
            .output()
            .unwrap();
        if renderer == "gpu" && String::from_utf8_lossy(&o.stderr).contains("no graphics adapter") {
            terse_testkit::skip!("gpu", "no graphics adapter in the compositor");
            continue;
        }
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(o.status.success() && out.contains("drive: done, no expectation failed"), "{renderer} {look}: {}", text(&o));
        assert!(mean(&read_png(&dir.path().join("still.png"))) > 170.0, "{renderer} {look}: not on paper");
    }
}
