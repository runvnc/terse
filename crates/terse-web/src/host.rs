//! The page's host: a system (SPEC §machines) of the built-in shell and the
//! machines it starts, or one program alone, run one frame at a time as
//! the page asks, with the input the page gives.
//!
//! As `terse run` and `terse-host --screenshot` run them (terse-net's
//! `HeadlessSystem`): every content request and every image a shell starts
//! is finished before the next frame, and each page (device 7) is laid out
//! between frames with the reference layout (SPEC §page.reference), so its
//! height arrives in the frame after a change. Unlike those, the clock is
//! the real one and the random bytes are fresh, as in a window.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use terse_core::page::{Layout, Layouter, PageInput, reference_layout};
use terse_core::{
    CONTROLLERS, Completion, Controller, Driver, Event, FrameInput, FrameResult, Image, Machine,
    ProgramId, StartFailure, System, Who, load_image,
};

use crate::bundle;
use crate::content::Content;

/// The latest layout of a machine's page, shared with the drawing.
pub type Shown = Arc<Mutex<Option<Arc<Layout>>>>;

/// The reference layout, keeping what it laid out for the drawing.
struct KeptLayouter {
    layout: Arc<Layout>,
    shown: Shown,
}

impl Layouter for KeptLayouter {
    fn layout(&mut self, doc: &[u8], width: u16) -> u32 {
        self.layout = Arc::new(reference_layout(doc, width));
        *self.shown.lock().unwrap() = Some(self.layout.clone());
        self.layout.height
    }

    fn anchor_at(&self, x: u32, y: u32) -> u16 {
        self.layout.anchor_at(x, y)
    }

    fn height(&self) -> u32 {
        self.layout.height
    }

    fn locate(&self, id: u16) -> Option<(u32, u32)> {
        self.layout.locate(id)
    }
}

/// What the host keeps for one machine.
struct MachineIo {
    page: PageInput,
    shown: Shown,
    completions: Vec<Completion>,
    /// Random bytes for its next frame; those a frame takes are replaced,
    /// so every byte a program sees is fresh.
    random: Vec<u8>,
    /// The content's `feeds_gen` this machine was last told about.
    feeds_seen: u64,
}

/// Random bytes a machine may take in one frame. SPEC §system allows a
/// frame far more (`MAX_RANDOM_PER_FRAME`, megabytes); a call beyond these
/// gets zeros, which no program here comes near.
pub(crate) const RANDOM_PER_FRAME: usize = 1 << 16;

/// Fills `out` with random bytes: the browser's `crypto.getRandomValues`
/// in the page, zeros elsewhere (the tests, which want them reproducible).
pub fn fill_random(out: &mut [u8]) {
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "env")]
        unsafe extern "C" {
            fn tw_random(ptr: *mut u8, len: usize);
        }
        unsafe { tw_random(out.as_mut_ptr(), out.len()) };
    }
    #[cfg(not(target_arch = "wasm32"))]
    out.fill(0);
}

/// The system's driver: each machine's input besides the routed events,
/// and its requests.
struct WebDriver<'a> {
    io: &'a mut HashMap<u32, MachineIo>,
    content: &'a mut Content,
    /// Images wanted this frame (serial, image ID or failure).
    images: &'a mut Vec<(u32, Result<Image, StartFailure>)>,
    unix_time: u32,
    local_time: u32,
    copied: &'a mut Option<Vec<u8>>,
    /// No random bytes (STATE.md 6.1).
    reproducible: bool,
}

impl Driver for WebDriver<'_> {
    fn frame(&mut self, who: Who, machine: &mut Machine, events: Vec<Event>, controllers: [Controller; CONTROLLERS]) -> FrameResult {
        let io = self.io.entry(who.serial).or_insert_with(|| {
            let shown: Shown = Arc::default();
            let layouter = KeptLayouter { layout: Arc::default(), shown: shown.clone() };
            let mut random = vec![0; RANDOM_PER_FRAME];
            fill_random(&mut random);
            MachineIo { page: PageInput::new(Box::new(layouter)), shown, completions: Vec::new(), random, feeds_seen: 0 }
        });
        let mut events = io.page.events(machine.page(), &events);
        // SPEC §content.feeds: new entries of followed feeds since its last frame.
        if io.feeds_seen != self.content.feeds_gen {
            io.feeds_seen = self.content.feeds_gen;
            events.push(Event::feeds_updated());
        }
        let mut completions = std::mem::take(&mut io.completions);
        completions.extend(self.content.take_ready(who.serial));
        let random: &[u8] = if self.reproducible { &[] } else { &io.random };
        let input = FrameInput { events: &events, unix_time: self.local_time, random, completions: &completions, controllers };
        let result = machine.run_frame(&input);
        fill_random(&mut io.random[..result.random_used.min(RANDOM_PER_FRAME)]);
        io.page.after_frame(machine.page());
        for request in machine.take_content_requests() {
            let handle = request.handle;
            if let Some(outcome) = self.content.submit(who.serial, machine, request, self.unix_time) {
                io.completions.push(Completion { handle, outcome });
            }
        }
        if let Some(t) = machine.take_copied() {
            *self.copied = Some(t);
        }
        result
    }

    /// The image from the page's blobs, else from the relay (delivered by
    /// [`Host::frame`] when it comes).
    fn want_image(&mut self, serial: u32, image: [u8; 32]) {
        if let Some(bytes) = self.content.want_image(serial, image) {
            self.images.push((serial, load_image(&bytes)));
        }
    }

    /// A built-in (SPEC §machines.calls): carried by the bundle, or the
    /// program feed's (its image from the relay if the page has not got it
    /// yet). Programs of other feeds are not looked up from the page.
    fn want_program(&mut self, serial: u32, program: &ProgramId, builtins: &[[u8; 32]]) {
        let found = program.is_builtin().then(|| self.content.find_builtin(&program.name, builtins)).flatten();
        match found {
            Some(id) => self.want_image(serial, id),
            None => self.images.push((serial, Err(StartFailure::not_found("program not found (not on the relay yet?)")))),
        }
    }

    fn removed(&mut self, serial: u32) {
        self.io.remove(&serial);
        self.images.retain(|i| i.0 != serial);
    }
}

/// The page's input, as the window gathers it (terse-host `app.rs`):
/// keys, text and button changes in order, pointer movement and wheel
/// steps at most one event each per frame, pasted text as the queue has
/// room.
#[derive(Default)]
pub struct Input {
    pending: Vec<Event>,
    pointer: Option<(u16, u16)>,
    pointer_sent: Option<(u16, u16)>,
    buttons: u8,
    wheel: (f64, f64),
    paste: std::collections::VecDeque<char>,
    /// The paste key, held back until its text has gone (SPEC §events).
    paste_key: Option<(u8, u8, bool)>,
    home: bool,
    pub screen_w: u16,
    pub screen_h: u16,
}

/// Pasted characters given per frame (the queue holds 64 events).
const PASTE_PER_FRAME: usize = 32;

impl Input {
    pub fn key(&mut self, down: bool, usage: u8, mods: u8) {
        if !down
            && let Some((k, m, _)) = self.paste_key.filter(|p| p.0 == usage)
        {
            if self.paste.is_empty() {
                self.paste_key = None;
                self.pending.push(Event::key_up(k, m));
            } else {
                self.paste_key = Some((k, m, true));
            }
            return;
        }
        self.pending.push(if down { Event::key_down(usage, mods) } else { Event::key_up(usage, mods) });
    }

    pub fn text(&mut self, ch: char) {
        if !ch.is_control() {
            self.pending.push(Event::text(ch));
        }
    }

    /// The paste key `usage` was pressed and `text` is what it pastes.
    pub fn paste(&mut self, usage: u8, mods: u8, text: &str) {
        self.pending.push(Event::key_down(usage, mods));
        let mut prev = '\0';
        for c in text.chars() {
            let out = match c {
                '\r' => Some('\n'),
                '\n' if prev == '\r' => None,
                '\n' | '\t' => Some(c),
                c if c.is_control() => None,
                c => Some(c),
            };
            prev = c;
            if self.paste.len() < 1 << 20 {
                self.paste.extend(out);
            }
        }
        self.paste_key = Some((usage, mods, false));
    }

    pub fn pointer(&mut self, x: u16, y: u16) {
        let (sw, sh) = (self.screen_w.max(640), self.screen_h.max(480));
        self.pointer = Some((x.min(sw - 1), y.min(sh - 1)));
    }

    pub fn buttons(&mut self, buttons: u8) {
        self.buttons = buttons & 7;
        if let Some((x, y)) = self.pointer {
            let (sw, sh) = (self.screen_w.max(640), self.screen_h.max(480));
            self.pending.push(Event::pointer_in(x, y, sw, sh, self.buttons));
            self.pointer_sent = self.pointer;
        }
    }

    /// Wheel travel in steps, positive down and right.
    pub fn wheel(&mut self, v: f64, h: f64) {
        self.wheel.0 += v;
        self.wheel.1 += h;
    }

    pub fn home(&mut self) {
        self.home = true;
    }

    /// The events of the next frame.
    pub(crate) fn take(&mut self, system: bool) -> Vec<Event> {
        if std::mem::take(&mut self.home) && system {
            self.pending.push(Event::home());
        }
        if let Some(p) = self.pointer
            && self.pointer != self.pointer_sent
        {
            let (sw, sh) = (self.screen_w.max(640), self.screen_h.max(480));
            self.pending.push(Event::pointer_in(p.0, p.1, sw, sh, self.buttons));
            self.pointer_sent = self.pointer;
        }
        let steps = |acc: &mut f64| {
            let whole = acc.trunc().clamp(-127.0, 127.0);
            *acc -= whole;
            whole as i8
        };
        let (v, h) = (steps(&mut self.wheel.0), steps(&mut self.wheel.1));
        if v != 0 || h != 0 {
            self.pending.push(Event::wheel(v, h));
        }
        for _ in 0..PASTE_PER_FRAME {
            let Some(c) = self.paste.pop_front() else { break };
            self.pending.push(Event::text(c));
        }
        if self.paste.is_empty()
            && let Some((k, m, true)) = self.paste_key
        {
            self.paste_key = None;
            self.pending.push(Event::key_up(k, m));
        }
        std::mem::take(&mut self.pending)
    }
}

/// What the page asked to run.
pub enum Start<'a> {
    /// The built-in shell with every built-in program.
    Shell,
    /// The built-in program with this title, alone.
    Alone(&'a str),
    /// An image the page was given (a file of the site, or one from the
    /// user's disk), alone: its ID, the image already in the content
    /// ([`Bundled::put_image`]). It has no publisher (as terse-host runs
    /// an image file): its named records are its image's.
    Image([u8; 32]),
    /// An image the page was given, as the shell, with the bundle's
    /// built-in programs (try.html?shell=1#run=<file>.terse, for trying
    /// another shell).
    ShellImage([u8; 32]),
}

pub struct Host {
    pub system: System,
    pub content: Content,
    io: HashMap<u32, MachineIo>,
    images: Vec<(u32, Result<Image, StartFailure>)>,
    pub input: Input,
    /// Text a machine offered the clipboard (SPEC §system `copy`).
    pub copied: Option<Vec<u8>>,
    /// Budget units each machine used in the last frame (handle, units).
    pub used: Vec<(u8, u64)>,
    /// The look hints of the image started (SPEC §image.hints): `key=value`
    /// lines.
    pub hints: String,
    /// Per-machine paper look hint (`0` none, `1` pencil, `2` engraving), keyed
    /// by machine serial (`0` for the shell / alone machine).
    looks: HashMap<u32, u8>,
    /// A reproducible run (STATE.md 6.1): no random bytes (the page gives
    /// time 0).
    pub reproducible: bool,
}

/// An image's look hints as `key=value` lines.
pub(crate) fn hints_text(image: &Image) -> String {
    image.look_hints().iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

/// Paper look code requested by an image's `look` hint (`0` none, `1` pencil, `2` engraving).
pub(crate) fn look_code(image: &Image) -> u8 {
    match image.look_hint("look").as_deref() {
        Some("pencil") => 1,
        Some("engraving") => 2,
        _ => 0,
    }
}

/// What a bundle gives (see [`bundle`]): the content with its blobs, the
/// shell's image, the carried programs' IDs and the manual's index.
pub struct Bundled {
    pub content: Content,
    pub shell: Option<Vec<u8>>,
    pub builtins: Vec<[u8; 32]>,
    pub index: Option<[u8; 32]>,
}

impl Bundled {
    pub fn new(bundle_bytes: &[u8]) -> Result<Bundled, String> {
        let mut content = Content::default();
        // NETWORK 4.4: the page's program feed is the project's.
        content.program_feed = Some(terse_core::content::PROGRAM_FEED);
        let (mut shell, mut builtins, mut index) = (None, Vec::new(), None);
        for (kind, data) in bundle::decode(bundle_bytes)? {
            match kind {
                bundle::SHELL => shell = Some(data),
                bundle::PROGRAM => builtins.push(content.put(data)),
                bundle::MANUAL_INDEX => index = Some(content.put(data)),
                _ => {
                    content.put(data);
                }
            }
        }
        Ok(Bundled { content, shell, builtins, index })
    }

    /// A bundle of nothing: for an image alone that needs no built-in.
    pub fn empty() -> Bundled {
        let mut content = Content::default();
        content.program_feed = Some(terse_core::content::PROGRAM_FEED);
        Bundled { content, shell: None, builtins: Vec::new(), index: None }
    }

    /// Takes `bytes` as an image to run alone ([`Start::Image`]): checked as
    /// any image a host gets (at most the largest image, a valid header
    /// whose devices this host has, SPEC §image), then kept in the content
    /// under its ID (the hash of its bytes; kept in memory only, never
    /// published or sent to a relay).
    pub fn put_image(&mut self, bytes: &[u8]) -> Result<[u8; 32], String> {
        if bytes.len() > crate::content::MAX_IMAGE as usize {
            return Err(format!("not an image: {} bytes, more than the largest image ({})", bytes.len(), crate::content::MAX_IMAGE));
        }
        load_image(bytes).map_err(|e| e.message)?;
        Ok(self.content.put(bytes.to_vec()))
    }

    /// Whether the image `id` is held with every blob it lists (SPEC
    /// §image.blobs): what it needs before it starts alone.
    pub fn image_ready(&self, id: &[u8; 32]) -> bool {
        let Some(bytes) = self.content.get(id) else { return false };
        terse_core::Image::parse(bytes).is_ok_and(|i| i.blob_list().iter().all(|b| self.content.get(&b.id).is_some()))
    }

    /// Whether the program `title` can start alone now: carried, or the
    /// program feed's with its image and listed blobs in the page.
    pub fn ready(&self, title: &str) -> bool {
        self.content.find_builtin(title.as_bytes(), &self.builtins).is_some_and(|id| self.builtins.contains(&id))
            || self.content.has_program(title.as_bytes()).is_some()
    }
}

/// A program started alone that the bundle does not carry (try.html#lowbell):
/// the page gets it from the program feed first (NETWORK 4.4), then starts it.
pub struct Loader {
    pub bundled: Bundled,
    pub title: String,
    /// An image the page was given ([`Start::Image`]): only the blobs it
    /// lists are got.
    pub image: Option<[u8; 32]>,
    since: Option<u32>,
}

/// How long a [`Loader`] waits for its program, in seconds.
const LOAD_WAIT: u32 = 30;

impl Loader {
    pub fn new(bundled: Bundled, title: &str) -> Loader {
        Loader { bundled, title: title.to_string(), image: None, since: None }
    }

    /// A loader for the image `id` the page was given, waiting for the
    /// blobs it lists; `name` names it in messages.
    pub fn for_image(bundled: Bundled, id: [u8; 32], name: &str) -> Loader {
        Loader { bundled, title: name.to_string(), image: Some(id), since: None }
    }


    /// One step at `unix_time`: the host once the program is here (its
    /// image and every blob it lists), an error once it has waited too long.
    pub fn poll(&mut self, unix_time: u32) -> Option<Result<(), String>> {
        let content = &mut self.bundled.content;
        content.tick();
        if let Some(id) = self.image {
            if let Some(image) = content.get(&id).map(<[u8]>::to_vec) {
                content.fetch_listed(&image);
            }
            if self.bundled.image_ready(&id) {
                return Some(Ok(()));
            }
        } else {
            content.download_programs();
            if let Some(id) = content.find_builtin(self.title.as_bytes(), &[])
                && let Some(image) = content.get(&id).map(<[u8]>::to_vec)
            {
                content.fetch_listed(&image);
            }
            if self.bundled.ready(&self.title) {
                return Some(Ok(()));
            }
        }
        let since = *self.since.get_or_insert(unix_time);
        (unix_time.saturating_sub(since) > LOAD_WAIT)
            .then(|| match self.image {
                Some(_) => Err(format!("could not get the blobs {} lists from the relay (is it connected?)", self.title)),
                None => Err(format!("could not get {} from the relay (is it connected, and does it hold the program feed?)", self.title)),
            })
    }
}

impl Host {
    /// A host for the content `bundle` (see [`bundle`]), running `start`.
    pub fn new(bundle_bytes: &[u8], start: Start) -> Result<Host, String> {
        Host::start(Bundled::new(bundle_bytes)?, start)
    }

    /// A host for what a bundle gave, running `start`.
    pub fn start(bundled: Bundled, start: Start) -> Result<Host, String> {
        let Bundled { content, shell, builtins, index } = bundled;
        let (system, identity, hints, root_look, screen) = match start {
            Start::Shell => {
                let image = load_image(&shell.ok_or("the bundle has no shell")?).map_err(|e| e.message)?;
                let identity = ProgramId { publisher: [0; 32], name: image.title.clone() };
                let look = look_code(&image);
                let screen = image.screen_hint().unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
                (System::new_with_screen(&image, true, builtins, screen), Some(identity), hints_text(&image), look, screen)
            }
            Start::Alone(title) => {
                let id = content.find_builtin(title.as_bytes(), &builtins).ok_or(format!("no built-in program {title}"))?;
                let image = load_image(content.get(&id).ok_or(format!("{title}: not downloaded yet"))?).map_err(|e| e.message)?;
                let identity = ProgramId { publisher: [0; 32], name: image.title.clone() };
                let screen = image.screen_hint().unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
                let mut system = System::new_with_screen(&image, false, Vec::new(), screen);
                // The reader alone opens the manual (as M on its timeline would).
                if title == "reader" {
                    system.shell_mut().set_argument(index);
                }
                let hints = hints_text(&image);
                let look = look_code(&image);
                (system, Some(identity), hints, look, screen)
            }
            Start::Image(id) => {
                let image = load_image(content.get(&id).ok_or("the image is not in the page")?).map_err(|e| e.message)?;
                let screen = image.screen_hint().unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
                let system = System::new_with_screen(&image, false, Vec::new(), screen);
                (system, None, hints_text(&image), look_code(&image), screen)
            }
            Start::ShellImage(id) => {
                let image = load_image(content.get(&id).ok_or("the image is not in the page")?).map_err(|e| e.message)?;
                let screen = image.screen_hint().unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
                let system = System::new_with_screen(&image, true, builtins, screen);
                (system, None, hints_text(&image), look_code(&image), screen)
            }
        };
        let mut system = system;
        system.set_shell_identity(identity);
        let mut looks = HashMap::new();
        if root_look != 0 {
            looks.insert(0, root_look);
        }
        let mut input = Input::default();
        input.screen_w = screen.0;
        input.screen_h = screen.1;
        Ok(Host {
            system,
            content,
            io: HashMap::new(),
            images: Vec::new(),
            input,
            copied: None,
            used: Vec::new(),
            hints,
            looks,
            reproducible: false,
        })
    }

    /// Runs the system's next frame at `unix_time`; false once the system
    /// has stopped (the shell, or the machine alone, exited or faulted).
    pub fn frame(&mut self, unix_time: u32, tz_offset_secs: i32) -> bool {
        let events = self.input.take(self.system.is_system());
        let none = Controller { connected: false, buttons: 0, left: (0, 0), right: (0, 0) };
        self.frame_with(unix_time, tz_offset_secs, &events, [none; CONTROLLERS])
    }

    /// The next frame with these events and controllers (a script's,
    /// STATE.md 6.2) instead of the page's input.
    pub fn frame_with(&mut self, unix_time: u32, tz_offset_secs: i32, events: &[Event], controllers: [Controller; CONTROLLERS]) -> bool {
        if self.system.stopped().is_some() {
            return false;
        }
        // Images got from the relay for machines waiting to start.
        for (serial, got) in self.content.take_images() {
            self.images.push((serial, got.map_err(StartFailure::not_found).and_then(|b| load_image(&b))));
        }
        for (serial, image) in self.images.drain(..) {
            if let Ok(ref img) = image {
                let code = look_code(img);
                if code != 0 {
                    self.looks.insert(serial, code);
                }
            }
            self.system.deliver_image(serial, image);
        }
        let local_time = (unix_time as i64 + tz_offset_secs as i64).clamp(0, u32::MAX as i64) as u32;
        let mut driver = WebDriver {
            io: &mut self.io,
            content: &mut self.content,
            images: &mut self.images,
            unix_time,
            local_time,
            copied: &mut self.copied,
            reproducible: self.reproducible,
        };
        let done = self.system.frame(events, controllers, &mut driver);
        self.content.tick();
        self.used.clear();
        self.used.extend(done.shell.map(|r| (0, r.used)));
        self.used.extend(done.children.iter().map(|(h, r)| (*h, r.used)));
        self.system.stopped().is_none()
    }

    /// The layout of machine `serial`'s page as last laid out.
    pub fn layout(&self, serial: u32) -> Option<Arc<Layout>> {
        self.io.get(&serial).and_then(|io| io.shown.lock().unwrap().clone())
    }

    /// The paper look code requested by machine `serial`'s image hints
    /// (`0` none, `1` pencil, `2` engraving).
    pub fn look_of(&self, serial: u32) -> u8 {
        self.looks.get(&serial).copied().unwrap_or(0)
    }

    /// Takes the interleaved stereo PCM samples (48 kHz, 800 pairs) from the
    /// frame just run. Returns `true` if any machine produced audio.
    pub fn take_audio(&mut self, out: &mut [i16; 2 * terse_core::sound::FRAME_SAMPLES]) -> bool {
        self.system.take_audio(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terse_core::Primitive;

    #[test]
    fn desktop_1024x768_backdrop_and_clicks() {
        let desktop = include_bytes!("../../../programs/desktop/desktop.terse");
        let bundle = crate::bundle::encode(&[(crate::bundle::SHELL, desktop.as_slice())]);
        let mut h = Host::new(&bundle, Start::Shell).unwrap();
        assert_eq!(h.system.shell().screen_size(), (1024, 768));
        for _ in 0..5 {
            assert!(h.frame(1_700_000_000, 0));
        }
        // Backdrop dots should reach down near PANEL_Y (698), not stop at 480.
        let list = h.system.shell().vector().unwrap().list();
        let mut max_y = 0i16;
        let mut count = 0usize;
        for p in terse_core::vector::decode(list) {
            if let Primitive::Line { y0, y1, .. } = p {
                max_y = max_y.max(y0 / 16).max(y1 / 16);
                count += 1;
            }
        }
        assert!(max_y >= 650, "dots stopped at y={max_y} (count={count}, list_len={})", list.len());

        // Click the Clock at (192 + 28, 698 + 36) = (220, 734) and verify Clock popup opens.
        h.input.pointer(220, 734);
        h.input.buttons(1);
        assert!(h.frame(1_700_000_001, 0));
        h.input.buttons(0);
        assert!(h.frame(1_700_000_001, 0));
        let txt = h.system.shell().terminal().unwrap().text();
        assert!(txt.contains("Clock"), "Clock popup did not open; terminal:\n{txt}");
    }
}
