//! Tersenet in a web page (tersenet.org/try.html): the machine of
//! terse-core, compiled to WebAssembly, run by a small script (`try.js`)
//! that gives it the page's keys and pointer, runs a frame every 1/60 s and
//! draws the commands [`draw`] makes on a canvas.
//!
//! The module's interface is plain functions on its memory (no
//! wasm-bindgen): the script allocates with [`tw_alloc`], writes the
//! content bundle there, starts a system with [`tw_start`], and each frame
//! calls the input functions, [`tw_frame`] and [`tw_draw`]. The module
//! imports one function, `env.tw_random(ptr, len)`, which fills memory with
//! random bytes (`crypto.getRandomValues`).
//!
//! What runs is what a window runs: the built-in shell and its programs
//! (or one program alone), each machine with its 125,000 units a frame
//! (SPEC §frames), deterministic given its input. The bundle carries the
//! shell, the readers and the manual; the other programs are the program
//! feed's (NETWORK.md 4.4), which the content device follows on the
//! page's relay (a WebSocket the script opens) and keeps in the browser's
//! storage. What the page leaves out: sound, game controllers, snapshots,
//! the phosphor look of terse-host (the canvas draws plain lines with a
//! glow), and the host's own page typesetting: pages are laid out with
//! the reference layout (SPEC §page.reference) and drawn in the browser's
//! fonts.

// A module of the browser's bus exports its own functions (bus::exports):
// the single module's state is then unused.
#![cfg_attr(not(feature = "single"), allow(dead_code, unused_imports))]

pub mod bundle;
pub mod bus;
pub mod content;
pub mod draw;
pub mod fill3d;
pub mod host;
pub mod keys;
pub mod net;

use std::cell::RefCell;
use std::collections::HashMap;

pub use host::{Bundled, Host, Loader, Start};

pub(crate) struct State {
    host: Option<Host>,
    /// A program alone the bundle does not carry, being got (NETWORK 4.4).
    loader: Option<Loader>,
    last: HashMap<u32, Vec<u8>>,
    ops: draw::Ops,
    error: String,
    copied: String,
    eye: (f32, f32),
    target_eye: (f32, f32),
    parallax: bool,
    audio: [i16; 2 * terse_core::sound::FRAME_SAMPLES],
    has_audio: bool,
    persist_buf: Vec<u8>,
    ws_out_buf: Vec<u8>,
    consent_buf: Vec<u8>,
    feed_key_buf: [u8; 32],
    /// The own feed's name or the identity's seed, for the page (tw_own_name, tw_seed).
    own_buf: Vec<u8>,
    tz_offset_secs: i32,
    /// The content driver of the browser's bus (its module only), whose
    /// store the content functions below reach.
    pub(crate) driver: Option<bus::content::ContentDriver>,
    /// What `tw_script` wrote.
    script_out: Vec<u8>,
    /// The next `tw_start_image` starts its image as the shell.
    as_shell: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            host: None,
            loader: None,
            last: HashMap::new(),
            ops: draw::Ops::default(),
            error: String::new(),
            copied: String::new(),
            eye: (0.0, 0.0),
            target_eye: (0.0, 0.0),
            parallax: false,
            audio: [0; 2 * terse_core::sound::FRAME_SAMPLES],
            has_audio: false,
            persist_buf: Vec::new(),
            ws_out_buf: Vec::new(),
            consent_buf: Vec::new(),
            feed_key_buf: [0; 32],
            own_buf: Vec::new(),
            tz_offset_secs: 0,
            driver: None,
            script_out: Vec::new(),
            as_shell: false,
        }
    }
}

impl State {
    /// [`State::content`], to read.
    fn content_ref(&self) -> Option<&content::Content> {
        self.host.as_ref().map(|h| &h.content).or(self.loader.as_ref().map(|l| &l.bundled.content)).or(self.driver.as_ref().map(|d| &d.content))
    }

    /// The content device's state: the host's, or the loader's before it.
    fn content(&mut self) -> Option<&mut content::Content> {
        match (&mut self.host, &mut self.loader) {
            (Some(h), _) => Some(&mut h.content),
            (None, Some(l)) => Some(&mut l.bundled.content),
            _ => self.driver.as_mut().map(|d| &mut d.content),
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub(crate) fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// # Safety
/// `ptr` and `len` name memory the module gave out.
pub(crate) unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(ptr, len) } }
}

/// Memory for `len` bytes, for the script to write into.
#[unsafe(no_mangle)]
pub extern "C" fn tw_alloc(len: usize) -> *mut u8 {
    let mut v = vec![0u8; len.max(1)];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Gives back memory from [`tw_alloc`].
///
/// # Safety
/// `ptr` and `len` are what [`tw_alloc`] gave and was asked for.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, len.max(1), len.max(1)) });
}

/// Starts a system from the bundle at `bundle`: the built-in shell if
/// `title` is empty, else the built-in program with that title alone.
/// Returns 1, or 0 with the reason in [`tw_error`], or 2 for a program the
/// bundle does not carry: the page gets it from the relay first (its
/// program feed, NETWORK 4.4) while [`tw_loading`] says so, and
/// [`tw_frame`] starts it once it is here.
///
/// # Safety
/// The pointers and lengths name memory the module gave out.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_start(bundle: *const u8, bundle_len: usize, title: *const u8, title_len: usize) -> u32 {
    let (bundle, title) = unsafe { (bytes(bundle, bundle_len), bytes(title, title_len)) };
    let title = String::from_utf8_lossy(title);
    let start = if title.is_empty() { Start::Shell } else { Start::Alone(&title) };
    with(|s| {
        s.last.clear();
        s.loader = None;
        let bundled = match Bundled::new(bundle) {
            Ok(b) => b,
            Err(e) => {
                s.error = e;
                return 0;
            }
        };
        if !title.is_empty() && !bundled.ready(&title) {
            s.host = None;
            s.loader = Some(Loader::new(bundled, &title));
            return 2;
        }
        match Host::start(bundled, start) {
            Ok(h) => {
                s.host = Some(h);
                1
            }
            Err(e) => {
                s.error = e;
                0
            }
        }
    })
}

/// Starts the image at `image` alone (a `.terse` file the page was given:
/// a file of the site, `try.html#run=<file>`, or one from the user's disk),
/// with the content of the bundle at `bundle` (none if `bundle_len` is 0).
/// The image is checked as any image a host gets (its size, header and
/// devices, SPEC §image) and runs as one does in terse-host: its own
/// budget, the same questions before it reads or publishes, its named
/// records under its image's ID. It is kept in memory only, never sent to
/// a relay. `name` names it in messages. Returns 1, 0 with the reason in
/// [`tw_error`], or 2 when it lists blobs the page does not hold: they are
/// got from the relay first while [`tw_loading`] says so.
///
/// # Safety
/// The pointers and lengths name memory the module gave out.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_start_image(
    bundle: *const u8,
    bundle_len: usize,
    image: *const u8,
    image_len: usize,
    name: *const u8,
    name_len: usize,
) -> u32 {
    let (bundle, image, name) = unsafe { (bytes(bundle, bundle_len), bytes(image, image_len), bytes(name, name_len)) };
    let name = String::from_utf8_lossy(name).into_owned();
    with(|s| {
        s.last.clear();
        s.loader = None;
        s.host = None;
        let bundled = if bundle.is_empty() { Ok(Bundled::empty()) } else { Bundled::new(bundle) };
        let mut bundled = match bundled {
            Ok(b) => b,
            Err(e) => {
                s.error = e;
                return 0;
            }
        };
        let id = match bundled.put_image(image) {
            Ok(id) => id,
            Err(e) => {
                s.error = format!("{name}: {e}");
                return 0;
            }
        };
        if !bundled.image_ready(&id) {
            s.loader = Some(Loader::for_image(bundled, id, &name));
            return 2;
        }
        let start = if s.as_shell { Start::ShellImage(id) } else { Start::Image(id) };
        match Host::start(bundled, start) {
            Ok(h) => {
                s.host = Some(h);
                1
            }
            Err(e) => {
                s.error = format!("{name}: {e}");
                0
            }
        }
    })
}

/// The look hints of the program started (SPEC §image.hints), `key=value`
/// lines: their address; [`tw_hints_len`] their length.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_hints() -> *const u8 {
    with(|s| s.host.as_ref().map_or(std::ptr::null(), |h| h.hints.as_ptr()))
}

#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_hints_len() -> usize {
    with(|s| s.host.as_ref().map_or(0, |h| h.hints.len()))
}

/// The last error's text: its address; [`tw_error_len`] its length.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_error() -> *const u8 {
    with(|s| s.error.as_ptr())
}

#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_error_len() -> usize {
    with(|s| s.error.len())
}

/// A key went down (1) or up (0): `code` is its `KeyboardEvent.code`,
/// `mods` the modifier bits (SPEC §events). Returns the key's HID usage, 0
/// if it has none (the key is ignored).
///
/// # Safety
/// `code` and `len` name memory the module gave out.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_key(down: u32, code: *const u8, len: usize, mods: u32) -> u32 {
    let code = String::from_utf8_lossy(unsafe { bytes(code, len) }).into_owned();
    let Some(usage) = keys::hid_usage(&code) else { return 0 };
    with(|s| {
        if let Some(h) = &mut s.host {
            // F12 is the home key of a system (SPEC §machines.input), as in terse-host.
            if usage == 0x45 && h.system.is_system() {
                if down != 0 {
                    h.input.home();
                }
            } else {
                h.input.key(down != 0, usage, mods as u8);
            }
        }
    });
    usage as u32
}

/// Text typed: one Unicode scalar value.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_text(cp: u32) {
    if let Some(c) = char::from_u32(cp) {
        with(|s| s.host.as_mut().map(|h| h.input.text(c)));
    }
}

/// The paste key (`code`, with `mods`) was pressed with `text` (UTF-8) to
/// paste: its key down, the text, and its key up once the text has gone.
///
/// # Safety
/// The pointers and lengths name memory the module gave out.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_paste(code: *const u8, code_len: usize, mods: u32, text: *const u8, text_len: usize) {
    let code = String::from_utf8_lossy(unsafe { bytes(code, code_len) }).into_owned();
    let text = String::from_utf8_lossy(unsafe { bytes(text, text_len) }).into_owned();
    let Some(usage) = keys::hid_usage(&code) else { return };
    with(|s| s.host.as_mut().map(|h| h.input.paste(usage, mods as u8, &text)));
}

/// The pointer is at (x, y) in the shell's screen units.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_pointer(x: u32, y: u32) {
    let max = terse_core::vector3::MAX_EYE_OFFSET;
    with(|s| {
        if let Some(h) = &mut s.host {
            let (sw, sh) = h.system.shell().screen_size();
            let ux = x.min(sw as u32 - 1);
            let uy = y.min(sh as u32 - 1);
            if s.parallax {
                let hw = sw as f32 * 0.5;
                let hh = sh as f32 * 0.5;
                let ex = ((ux as f32 + 0.5 - hw) / hw * max).clamp(-max, max);
                let ey = ((uy as f32 + 0.5 - hh) / hh * max).clamp(-max, max);
                s.target_eye = (ex, ey);
            }
            h.input.pointer(ux as u16, uy as u16);
        }
    });
}

/// Enables (1) or disables (0) mouse-driven 3D parallax.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_set_parallax(on: u32) {
    with(|s| {
        s.parallax = on != 0;
        if !s.parallax {
            s.target_eye = (0.0, 0.0);
        }
        s.last.clear();
    });
}

/// The page's paper look (0 off, 1 pencil, 2 engraving): the 3D fill
/// shades faces as ink (try.js inks the picture).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_set_paper(code: u32) {
    fill3d::set_paper(code.min(2) as u8);
    with(|s| s.last.clear());
}

/// Enables (1) or disables (0) 3D face fill, studio lighting, and cast shadows.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_set_fill3d(on: u32) {
    fill3d::set_enabled(on != 0);
    with(|s| s.last.clear());
}

/// The buttons now held (bit 0 primary, 1 secondary, 2 middle).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_buttons(buttons: u32) {
    with(|s| s.host.as_mut().map(|h| h.input.buttons(buttons as u8)));
}

/// Wheel travel in steps (positive: down, right).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_wheel(v: f64, h: f64) {
    with(|s| s.host.as_mut().map(|x| x.input.wheel(v, h)));
}

/// The home key, from the page's button.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_home() {
    with(|s| s.host.as_mut().map(|h| h.input.home()));
}

/// Sets the local timezone offset in seconds from UTC (e.g. `-21600` for UTC-6)
/// so the desktop clock and calendar show local wall-clock time while network
/// signatures remain UTC.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_tz_offset(secs: i32) {
    with(|s| s.tz_offset_secs = secs);
}

/// Logical screen width/height granted to the top-level machine (default 640×480,
/// up to 1024×768 when requested via `--hint screen=<W>x<H>`).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_screen_w() -> u32 {
    with(|s| s.host.as_ref().map_or(terse_core::SCREEN_WIDTH as u32, |h| h.system.shell().screen_size().0 as u32))
}

#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_screen_h() -> u32 {
    with(|s| s.host.as_ref().map_or(terse_core::SCREEN_HEIGHT as u32, |h| h.system.shell().screen_size().1 as u32))
}

/// Runs the next frame at `unix_time` (seconds). Returns 1 while the
/// system runs (or its program is being got, [`tw_loading`]), 0 once it
/// has stopped, or the program could not be got (the reason in
/// [`tw_error`]).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_frame(unix_time: f64) -> u32 {
    with(|s| {
        if let Some(l) = s.loader.as_mut() {
            s.has_audio = false;
            match l.poll(unix_time as u32) {
                None => return 1,
                Some(Err(e)) => {
                    s.error = e;
                    s.loader = None;
                    return 0;
                }
                Some(Ok(())) => {
                    let l = s.loader.take().unwrap();
                    let (title, image) = (l.title.clone(), l.image);
                    let start = match image {
                        Some(id) => Start::Image(id),
                        None => Start::Alone(&title),
                    };
                    match Host::start(l.bundled, start) {
                        Ok(h) => s.host = Some(h),
                        Err(e) => {
                            s.error = e;
                            return 0;
                        }
                    }
                }
            }
        }
        frame(s, unix_time)
    })
}

/// 1 while the program started alone is being got from the relay (no
/// frame of it has run yet, [`tw_start`]), else 0.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_loading() -> u32 {
    with(|s| s.loader.is_some() as u32)
}

/// Makes the page's program feed (NETWORK 4.4, "The program feed") the
/// feed key at `key` (32 bytes) instead of the project's; called before
/// the relay is connected (try.js, from the page's `data-program-feed`).
///
/// # Safety
/// The pointer names 32 bytes the module gave out.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_set_program_feed(key: *const u8, len: usize) {
    let b = unsafe { bytes(key, len) };
    let Ok(key) = <[u8; 32]>::try_from(b) else { return };
    with(|s| {
        if let Some(c) = s.content() {
            c.program_feed = Some(key);
        }
    });
}

#[cfg(feature = "single")]
fn frame(s: &mut State, unix_time: f64) -> u32 {
    match s.host.as_mut() {
        Some(h) => {
            let ok = h.frame(unix_time as u32, s.tz_offset_secs);
            s.has_audio = h.take_audio(&mut s.audio);
            ok as u32
        }
        None => {
            s.has_audio = false;
            0
        }
    }
}

/// Interleaved stereo 48 kHz PCM samples (`i16`) from the last frame.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_audio() -> *const i16 {
    with(|s| s.audio.as_ptr())
}

/// Number of `i16` samples in [`tw_audio`] for the last frame (1600, or 0 if silent).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_audio_len() -> usize {
    with(|s| if s.has_audio { s.audio.len() } else { 0 })
}

/// Budget units the machines used in the last frame, all together.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_used() -> f64 {
    with(|s| s.host.as_ref().map_or(0.0, |h| h.used.iter().map(|u| u.1).sum::<u64>() as f64))
}

/// Draws what the system shows now (module [`draw`]): the commands'
/// address; [`tw_draw_len`] their length.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_draw() -> *const u8 {
    with(|s| {
        let step = |e: f32, t: f32| if (t - e).abs() < 0.05 { t } else { e + (t - e) * 0.25 };
        s.eye = (step(s.eye.0, s.target_eye.0), step(s.eye.1, s.target_eye.1));
        let State { host, last, ops, eye, .. } = s;
        match host {
            Some(h) => draw::frame_with_eye(h, *eye, last, ops),
            None => ops.buf.clear(),
        }
        ops.buf.as_ptr()
    })
}

#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_draw_len() -> usize {
    with(|s| s.ops.buf.len())
}

/// Text a machine offered the clipboard since the last call (SPEC
/// §system `copy`): its length (0: none); the text is then at
/// [`tw_copied`] until the next call.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_take_copied() -> usize {
    with(|s| {
        let text = s.host.as_mut().and_then(|h| h.copied.take()).unwrap_or_default();
        s.copied = String::from_utf8_lossy(&text).into_owned();
        s.copied.len()
    })
}

#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_copied() -> *const u8 {
    with(|s| s.copied.as_ptr())
}

/// Whether the next [`tw_start_image`] starts its image as the shell, with
/// the bundle's built-in programs (1), or alone (0, the default).
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_as_shell(on: u32) {
    with(|s| s.as_shell = on != 0);
}

/// A reproducible run (STATE.md 6.1) from now on: no random bytes; the
/// page then gives time 0. For the tests that compare the page's state
/// hashes with other hosts'.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_reproducible(on: u32) {
    with(|s| s.host.as_mut().map(|h| h.reproducible = on != 0));
}

/// A scripted run (STATE.md 6.2) of `frames` frames from where the system
/// is, at time 0: the shell's hash after every `every` frames (`<frame>
/// <hash>` lines), then each machine's (`<handle> <hash>`); their length,
/// at [`tw_script_ptr`]. The same as the browser's bus core's `twc_script`.
///
/// # Safety
/// `text` and `len` name memory the module gave out.
#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_script(text: *const u8, len: usize, frames: u32, every: u32) -> usize {
    let text = String::from_utf8_lossy(unsafe { bytes(text, len) }).into_owned();
    let hex = |h: [u8; 32]| h.iter().map(|b| format!("{b:02x}")).collect::<String>();
    with(|s| {
        let mut out = String::new();
        match (terse_core::script::Script::parse(&text), s.host.as_mut()) {
            (Ok(script), Some(h)) => {
                for f in 0..frames {
                    let running = h.frame_with(0, 0, script.events(f), script.controllers(f));
                    if every > 0 && (f + 1) % every == 0 {
                        out.push_str(&format!("{} {}\n", f + 1, hex(h.system.shell().state_hash())));
                    }
                    if !running {
                        break;
                    }
                }
                for (handle, c) in h.system.children() {
                    out.push_str(&format!("{handle} {}\n", c.machine.as_ref().map_or("-".to_string(), |m| hex(m.state_hash()))));
                }
            }
            (Err(e), _) => out = format!("error {e}\n"),
            (_, None) => out = "error not started\n".into(),
        }
        s.script_out = out.into_bytes();
        s.script_out.len()
    })
}

#[cfg(feature = "single")]
#[unsafe(no_mangle)]
pub extern "C" fn tw_script_ptr() -> *const u8 {
    with(|s| s.script_out.as_ptr())
}

// ---- IndexedDB Hydration & Persistence ------------------------------------

/// Enables interactive browser consent prompts (1) or refuses all (0).
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_set_consent_interactive(on: u32) {
    with(|s| {
        if let Some(c) = s.content() {
            c.consent_interactive = on != 0;
        }
    });
}

/// Ensures an Ed25519 feed identity exists (generating a fresh seed via
/// `tw_random` if none was hydrated) and stores the 32-byte public key.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_ensure_identity() -> *const u8 {
    with(|s| {
        let mut seed = [0u8; 32];
        host::fill_random(&mut seed);
        if let Some(key) = s.content().map(|c| c.ensure_identity(seed)) {
            s.feed_key_buf = key;
        }
        s.feed_key_buf.as_ptr()
    })
}

/// The display name of the own feed's profile in force, as UTF-8 at
/// `tw_own_ptr`; its length (0: none yet).
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_own_name() -> usize {
    with(|s| {
        s.own_buf = s.content_ref().and_then(|c| c.own_name()).map(String::into_bytes).unwrap_or_default();
        s.own_buf.len()
    })
}

/// The identity's 32-byte secret seed at `tw_own_ptr` (the page's key
/// backup); 32, or 0 if there is no identity.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_seed() -> usize {
    with(|s| {
        s.own_buf = s.content_ref().and_then(|c| c.identity_seed()).map(|k| k.to_vec()).unwrap_or_default();
        s.own_buf.len()
    })
}

#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_own_ptr() -> *const u8 {
    with(|s| s.own_buf.as_ptr())
}

/// # Safety: pointers name memory from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_hydrate_record(
    owner: *const u8,
    owner_len: usize,
    name: *const u8,
    name_len: usize,
    data: *const u8,
    data_len: usize,
) {
    let o = unsafe { bytes(owner, owner_len) }.to_vec();
    let n = unsafe { bytes(name, name_len) }.to_vec();
    let d = unsafe { bytes(data, data_len) }.to_vec();
    with(|s| {
        if let Some(c) = s.content() {
            c.hydrate_record(o, n, d);
        }
    });
}

/// # Safety: pointer names memory from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_hydrate_blob(data: *const u8, data_len: usize) {
    let d = unsafe { bytes(data, data_len) }.to_vec();
    with(|s| {
        if let Some(c) = s.content() {
            c.hydrate_blob(d);
        }
    });
}

/// # Safety: pointer names 32 bytes from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_hydrate_identity(seed: *const u8, seed_len: usize) {
    let b = unsafe { bytes(seed, seed_len) };
    if b.len() != 32 {
        return;
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(b);
    with(|s| {
        if let Some(c) = s.content() {
            c.hydrate_identity(arr);
            s.feed_key_buf = net::public_key(&arr);
        }
    });
}

/// # Safety: pointer names 32 bytes from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_hydrate_sub(feed: *const u8, feed_len: usize) {
    let b = unsafe { bytes(feed, feed_len) };
    if b.len() != 32 {
        return;
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(b);
    with(|s| {
        if let Some(c) = s.content() {
            c.hydrate_sub(arr);
        }
    });
}

/// # Safety: pointer names memory from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_hydrate_entry(entry: *const u8, entry_len: usize) {
    let d = unsafe { bytes(entry, entry_len) }.to_vec();
    with(|s| {
        if let Some(c) = s.content() {
            c.hydrate_entry(d);
        }
    });
}

/// # Safety: pointers name memory from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_hydrate_nick(feed: *const u8, feed_len: usize, name: *const u8, name_len: usize) {
    let f = unsafe { bytes(feed, feed_len) };
    if f.len() != 32 {
        return;
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(f);
    let n = String::from_utf8_lossy(unsafe { bytes(name, name_len) }).into_owned();
    with(|s| {
        if let Some(c) = s.content() {
            c.hydrate_nick(arr, n);
        }
    });
}

/// Drains queued persistence ops for IndexedDB; returns byte length (0: none).
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_persist_take() -> usize {
    with(|s| {
        s.persist_buf = s.content().map_or_else(Vec::new, |c| c.take_persist());
        s.persist_buf.len()
    })
}

#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_persist_ptr() -> *const u8 {
    with(|s| s.persist_buf.as_ptr())
}

// ---- WebSocket Relay Bridge -----------------------------------------------

#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_ws_state(connected: u32) {
    with(|s| {
        if let Some(c) = s.content() {
            c.ws_set_connected(connected != 0);
        }
    });
}

/// # Safety: pointer names memory from `tw_alloc`.
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_ws_recv(ptr: *const u8, len: usize) {
    let data = unsafe { bytes(ptr, len) };
    with(|s| {
        if let Some(c) = s.content() {
            c.ws_recv(data);
        }
    });
}

/// Pops the next outbound binary relay message; returns byte length (0: none).
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_ws_poll() -> usize {
    with(|s| {
        s.ws_out_buf = s.content().and_then(|c| c.poll_ws_out()).unwrap_or_default();
        s.ws_out_buf.len()
    })
}

#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_ws_out_ptr() -> *const u8 {
    with(|s| s.ws_out_buf.as_ptr())
}

// ---- Interactive Consent Bridge -------------------------------------------

/// Returns the UTF-8 byte length of the active consent prompt (0: none).
#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_consent_prompt() -> usize {
    with(|s| {
        s.consent_buf = s
            .content_ref()
            .and_then(|c| c.consent_prompt())
            .map(|p| p.as_bytes().to_vec())
            .unwrap_or_default();
        s.consent_buf.len()
    })
}

#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_consent_ptr() -> *const u8 {
    with(|s| s.consent_buf.as_ptr())
}

#[cfg(any(feature = "single", feature = "bus-content"))]
#[unsafe(no_mangle)]
pub extern "C" fn tw_consent_reply(allow: u32) {
    with(|s| {
        if let Some(c) = s.content() {
            c.consent_reply(allow != 0);
        }
    });
}
