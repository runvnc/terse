//! The functions of the browser's bus modules (`site-files/try-bus.js`
//! and `bus-worker.js` call them; no wasm-bindgen). One source, one module
//! per cargo feature: `bus-core` is the core's worker, `bus-terminal`,
//! `bus-vector`, `bus-page`, `bus-content` and `bus-sound` a driver's.
//!
//! Each module imports from `bus` the transport its worker gives it over a
//! SharedArrayBuffer (DEVICES.md, "In the browser"): the core
//! `core_send(driver, ptr, len)`, `core_recv(driver) -> len` (waits) and
//! `core_take(driver, ptr)`; a driver `drv_send(ptr, len)`, `drv_recv() ->
//! len` (waits: DATA after its READ) and `drv_take(ptr)`.

#![allow(clippy::missing_safety_doc)]

#[cfg(any(feature = "bus-terminal", feature = "bus-vector", feature = "bus-page", feature = "bus-content", feature = "bus-sound"))]
pub mod driver {
    use std::cell::RefCell;

    #[cfg(feature = "bus-content")]
    use terse_proto::device::Device;
    use terse_proto::serve::{Link, Server};

    #[link(wasm_import_module = "bus")]
    unsafe extern "C" {
        fn drv_send(ptr: *const u8, len: usize);
        fn drv_recv() -> usize;
        fn drv_take(ptr: *mut u8);
    }

    struct JsLink;

    impl Link for JsLink {
        fn send(&mut self, packet: &[u8]) -> Result<(), String> {
            unsafe { drv_send(packet.as_ptr(), packet.len()) };
            Ok(())
        }

        fn recv(&mut self) -> Result<Vec<u8>, String> {
            let n = unsafe { drv_recv() };
            let mut b = vec![0; n];
            unsafe { drv_take(b.as_mut_ptr()) };
            Ok(b)
        }
    }

    #[cfg(feature = "bus-terminal")]
    type Driver = crate::bus::terminal::TerminalDriver;
    #[cfg(feature = "bus-vector")]
    type Driver = crate::bus::vector::VectorDriver;
    #[cfg(feature = "bus-page")]
    type Driver = crate::bus::page::PageDriver;
    #[cfg(feature = "bus-sound")]
    type Driver = crate::bus::sound::SoundDriver;

    struct Here {
        server: Server,
        #[cfg(not(feature = "bus-content"))]
        device: Driver,
        out: Vec<u8>,
        error: String,
    }

    thread_local! {
        static HERE: RefCell<Here> = RefCell::new(Here {
            server: Server::new(),
            #[cfg(not(feature = "bus-content"))]
            device: Driver::default(),
            out: Vec::new(),
            error: String::new(),
        });
    }

    /// Handles the packet at `ptr` (one or more messages): 0, 1 once the
    /// driver should stop (SHUTDOWN), 2 on an error ([`twd_error`]).
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn twd_packet(ptr: *const u8, len: usize) -> u32 {
        let packet = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
        HERE.with(|h| {
            let h = &mut *h.borrow_mut();
            #[cfg(not(feature = "bus-content"))]
            let r = h.server.packet(&mut h.device, &packet, &mut JsLink);
            #[cfg(feature = "bus-content")]
            let r = crate::with(|s| {
                let d = s.driver.get_or_insert_with(Default::default);
                h.server.packet(d as &mut dyn Device, &packet, &mut JsLink)
            });
            match r {
                Ok(done) => done as u32,
                Err(e) => {
                    h.error = e;
                    2
                }
            }
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn twd_error() -> usize {
        HERE.with(|h| {
            let h = &mut *h.borrow_mut();
            h.out = h.error.as_bytes().to_vec();
            h.out.len()
        })
    }

    /// What [`twd_draws`] or [`twd_error`] wrote last.
    #[unsafe(no_mangle)]
    pub extern "C" fn twd_out() -> *const u8 {
        HERE.with(|h| h.borrow().out.as_ptr())
    }

    /// The layers drawn since the last call (`bus::Pictures::take`): their
    /// length at [`twd_out`].
    #[unsafe(no_mangle)]
    pub extern "C" fn twd_draws() -> usize {
        HERE.with(|h| {
            let h = &mut *h.borrow_mut();
            #[cfg(any(feature = "bus-terminal", feature = "bus-vector", feature = "bus-page"))]
            {
                h.device.draw();
                h.out = h.device.pictures.take();
            }
            #[cfg(not(any(feature = "bus-terminal", feature = "bus-vector", feature = "bus-page")))]
            {
                h.out = 0u32.to_le_bytes().to_vec();
            }
            h.out.len()
        })
    }

    /// The time (UTC seconds) the content device stamps what it publishes
    /// with; 0 in a reproducible run.
    #[unsafe(no_mangle)]
    pub extern "C" fn twd_set_time(unix_time: f64) {
        #[cfg(feature = "bus-content")]
        crate::with(|s| s.driver.get_or_insert_with(Default::default).unix_time = unix_time as u32);
        let _ = unix_time;
    }

    /// The content driver's store from a bundle (the blobs the page
    /// carries), before HELLO: 1, or 0 if the bundle is not one.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn twd_bundle(ptr: *const u8, len: usize) -> u32 {
        #[cfg(feature = "bus-content")]
        {
            let b = unsafe { crate::bytes(ptr, len) };
            let bundled = if b.is_empty() { Ok(crate::host::Bundled::empty()) } else { crate::host::Bundled::new(b) };
            match bundled {
                Ok(b) => {
                    crate::with(|s| s.driver = Some(crate::bus::content::ContentDriver::new(b.content)));
                    1
                }
                Err(_) => 0,
            }
        }
        #[cfg(not(feature = "bus-content"))]
        {
            let _ = (ptr, len);
            0
        }
    }

    /// An image given to the page (`#run=`, `#file`), into the content
    /// driver's store: 1, or 0 if it is not an image.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn twd_put_image(ptr: *const u8, len: usize) -> u32 {
        #[cfg(feature = "bus-content")]
        {
            let b = unsafe { crate::bytes(ptr, len) }.to_vec();
            if b.len() > crate::content::MAX_IMAGE as usize || terse_core::load_image(&b).is_err() {
                return 0;
            }
            crate::with(|s| s.driver.get_or_insert_with(Default::default).content.put(b));
            1
        }
        #[cfg(not(feature = "bus-content"))]
        {
            let _ = (ptr, len);
            0
        }
    }
}

#[cfg(feature = "bus-core")]
pub mod core {
    use std::cell::RefCell;

    use terse_core::script::Script;

    use crate::bus::core::{Chan, Wanted};
    use crate::bus::host::{BusHost, start_bus};
    use crate::host::{Bundled, Start};
    use crate::{bytes, keys};

    #[link(wasm_import_module = "bus")]
    unsafe extern "C" {
        fn core_send(driver: u32, ptr: *const u8, len: usize);
        fn core_recv(driver: u32) -> usize;
        fn core_take(driver: u32, ptr: *mut u8);
    }

    struct JsChan(u32);

    impl Chan for JsChan {
        fn send(&mut self, packet: &[u8]) -> Result<(), String> {
            unsafe { core_send(self.0, packet.as_ptr(), packet.len()) };
            Ok(())
        }

        fn recv(&mut self) -> Result<Vec<u8>, String> {
            let n = unsafe { core_recv(self.0) };
            if n == 0 {
                return Err("the driver has gone".into());
            }
            let mut b = vec![0; n];
            unsafe { core_take(self.0, b.as_mut_ptr()) };
            Ok(b)
        }
    }

    /// What was asked to start, kept while the content driver gets it.
    enum Asked {
        Shell,
        Title(String),
        Image([u8; 32]),
        ShellImage([u8; 32]),
    }

    #[derive(Default)]
    struct Core {
        bus: Option<crate::bus::core::Bus>,
        bundled: Option<Bundled>,
        asked: Option<Asked>,
        host: Option<BusHost>,
        reproducible: bool,
        tz: i32,
        error: String,
        out: Vec<u8>,
        copied: Vec<u8>,
        audio: Vec<i16>,
    }

    thread_local! {
        static CORE: RefCell<Core> = RefCell::new(Core::default());
    }

    fn with<R>(f: impl FnOnce(&mut Core) -> R) -> R {
        CORE.with(|c| f(&mut c.borrow_mut()))
    }

    /// HELLO to the drivers the worker started: `spec` is a count (u8),
    /// then for each, in the order of their channels, the slots it is
    /// asked for (a count, u8, and the slots). 1, or 0 with the reason.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn twc_connect(spec: *const u8, len: usize) -> u32 {
        let spec = unsafe { bytes(spec, len) };
        let mut wanted = Vec::new();
        let mut at = 1;
        for d in 0..spec.first().copied().unwrap_or(0) as u32 {
            let k = spec[at] as usize;
            wanted.push(Wanted { chan: Box::new(JsChan(d)), slots: spec[at + 1..at + 1 + k].to_vec() });
            at += 1 + k;
        }
        with(|c| match start_bus(wanted) {
            Ok(b) => {
                c.bus = Some(b);
                1
            }
            Err(e) => {
                c.error = e;
                0
            }
        })
    }

    /// Starts the system: `kind` 0 the bundle's shell, 1 the program
    /// titled `arg` alone, 2 the image `arg` (also given to the content
    /// driver) alone, 3 the image `arg` as the shell; `reproducible`: time 0, no random bytes. 1 started,
    /// 2 being got from the relay ([`twc_poll`] again), 0 with the reason.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn twc_start(bundle: *const u8, bundle_len: usize, kind: u32, arg: *const u8, arg_len: usize, reproducible: u32) -> u32 {
        let (bundle, arg) = unsafe { (bytes(bundle, bundle_len), bytes(arg, arg_len)) };
        let bundled = if bundle.is_empty() { Ok(Bundled::empty()) } else { Bundled::new(bundle) };
        let asked = match kind {
            0 => Ok(Asked::Shell),
            1 => Ok(Asked::Title(String::from_utf8_lossy(arg).into_owned())),
            k => {
                let mut b = Bundled::empty();
                b.put_image(arg).map(if k == 3 { Asked::ShellImage } else { Asked::Image })
            }
        };
        with(|c| {
            c.reproducible = reproducible != 0;
            match (bundled, asked) {
                (Ok(mut b), Ok(a)) => {
                    if let (Asked::Image(_) | Asked::ShellImage(_), false) = (&a, arg.is_empty()) {
                        let _ = b.put_image(arg);
                    }
                    c.bundled = Some(b);
                    c.asked = Some(a);
                }
                (Err(e), _) | (_, Err(e)) => {
                    c.error = e;
                    return 0;
                }
            }
            poll(c)
        })
    }

    fn poll(c: &mut Core) -> u32 {
        let (Some(bundled), Some(asked)) = (&c.bundled, &c.asked) else { return 0 };
        let start = match asked {
            Asked::Shell => Start::Shell,
            Asked::Title(t) => Start::Alone(t),
            Asked::Image(id) => Start::Image(*id),
            Asked::ShellImage(id) => Start::ShellImage(*id),
        };
        let Some(bus) = c.bus.take() else {
            c.error = "no drivers".into();
            return 0;
        };
        // The bus goes into the host, or back if it waits.
        let mut slot = Some(bus);
        let r = match bundled_or_wait(&mut slot, bundled, &start) {
            Ok(Some(mut h)) => {
                h.reproducible = c.reproducible;
                c.host = Some(h);
                1
            }
            Ok(None) => 2,
            Err(e) => {
                c.error = e;
                0
            }
        };
        if let Some(b) = slot {
            c.bus = Some(b);
        }
        r
    }

    /// [`BusHost::start`], keeping the bus where it waits.
    fn bundled_or_wait(slot: &mut Option<crate::bus::core::Bus>, bundled: &Bundled, start: &Start) -> Result<Option<BusHost>, String> {
        if crate::bus::host::bundled_image(bundled, start)?.is_none() {
            let bus = slot.as_mut().unwrap();
            let what = match start {
                Start::Image(id) | Start::ShellImage(id) => [&[0][..], id].concat(),
                Start::Alone(t) => t.as_bytes().to_vec(),
                Start::Shell => Vec::new(),
            };
            let answer = bus.service(0, crate::bus::content::START, &what)?;
            match answer.split_first() {
                Some((&crate::bus::content::fetched::GOT, _)) => {}
                Some((&crate::bus::content::fetched::WAITING, _)) => return Ok(None),
                Some((_, why)) => return Err(String::from_utf8_lossy(why).into_owned()),
                None => return Err("no answer".into()),
            }
        }
        BusHost::start(slot.take().unwrap(), bundled, start)
    }

    /// Asks again for what is being got ([`twc_start`] gave 2).
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_poll() -> u32 {
        with(poll)
    }

    /// Runs the next frame at `unix_time` (UTC seconds): 1 while the
    /// system runs, 0 once it has stopped or a driver failed ([`tw_error`]).
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_frame(unix_time: f64) -> u32 {
        with(|c| {
            let tz = c.tz;
            let Some(h) = c.host.as_mut() else { return 0 };
            let local = (unix_time as i64 + tz as i64).clamp(0, u32::MAX as i64) as u32;
            let running = h.frame(local);
            let mut out = [0i16; 2 * terse_core::sound::FRAME_SAMPLES];
            c.audio.clear();
            if h.take_audio(&mut out) {
                c.audio.extend_from_slice(&out);
            }
            if let Some(t) = h.copied.take() {
                c.copied = t;
            }
            if let Some(e) = &h.error {
                c.error = e.clone();
            }
            running as u32
        })
    }

    /// What the page shows now for a view of `scale` pixels a unit, and
    /// the pictures asked for it (`BusHost::compose`): their length at
    /// [`twc_out`].
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_compose(scale: f32) -> usize {
        with(|c| {
            c.out = c.host.as_mut().map_or_else(Vec::new, |h| h.compose(scale));
            if let Some(e) = c.host.as_ref().and_then(|h| h.error.clone()) {
                c.error = e;
            }
            c.out.len()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn twc_out() -> *const u8 {
        with(|c| c.out.as_ptr())
    }

    /// A scripted run (STATE.md 6.2) of `frames` frames from where the
    /// system is: the shell's hash after every `every` frames (`<frame>
    /// <hash>` lines), then each machine's at the end (`<handle> <hash>`);
    /// their length at [`twc_out`].
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn twc_script(text: *const u8, len: usize, frames: u32, every: u32) -> usize {
        let text = String::from_utf8_lossy(unsafe { bytes(text, len) }).into_owned();
        with(|c| {
            let mut out = String::new();
            match (Script::parse(&text), c.host.as_mut()) {
                (Ok(s), Some(h)) => {
                    for f in 0..frames {
                        let running = h.frame_with(0, s.events(f), s.controllers(f));
                        if every > 0 && (f + 1) % every == 0 {
                            out.push_str(&format!("{} {}\n", f + 1, h.hashes().0));
                        }
                        if !running {
                            break;
                        }
                    }
                    for (handle, hash) in h.hashes().1 {
                        out.push_str(&format!("{handle} {}\n", hash.as_deref().unwrap_or("-")));
                    }
                    if let Some(e) = &h.error {
                        out.push_str(&format!("error {e}\n"));
                    }
                }
                (Err(e), _) => out = format!("error {e}\n"),
                (_, None) => out = "error not started\n".into(),
            }
            c.out = out.into_bytes();
            c.out.len()
        })
    }

    /// What the core counted of each driver: lines of `requests batched
    /// calls batches name`; their length at [`twc_out`].
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_counts() -> usize {
        with(|c| {
            let mut s = String::new();
            let bus = c.host.as_ref().map(|h| h.bus.clone());
            if let Some(bus) = bus {
                for p in &bus.borrow().procs {
                    let k = p.counts;
                    s.push_str(&format!("{} {} {} {} {}\n", k.requests, k.batched, k.calls, k.batches, p.info.name));
                }
            }
            c.out = s.into_bytes();
            c.out.len()
        })
    }

    /// SHUTDOWN to every driver.
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_shutdown() {
        with(|c| {
            if let Some(h) = &c.host {
                h.bus.borrow_mut().shutdown();
            } else if let Some(b) = &mut c.bus {
                b.shutdown();
            }
        })
    }

    // The page's input, as the single module takes it (`crate` lib.rs).

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn tw_key(down: u32, code: *const u8, len: usize, mods: u32) -> u32 {
        let code = String::from_utf8_lossy(unsafe { bytes(code, len) }).into_owned();
        let Some(usage) = keys::hid_usage(&code) else { return 0 };
        with(|c| {
            if let Some(h) = &mut c.host {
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

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_text(cp: u32) {
        if let Some(ch) = char::from_u32(cp) {
            with(|c| c.host.as_mut().map(|h| h.input.text(ch)));
        }
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn tw_paste(code: *const u8, code_len: usize, mods: u32, text: *const u8, text_len: usize) {
        let code = String::from_utf8_lossy(unsafe { bytes(code, code_len) }).into_owned();
        let text = String::from_utf8_lossy(unsafe { bytes(text, text_len) }).into_owned();
        let Some(usage) = keys::hid_usage(&code) else { return };
        with(|c| c.host.as_mut().map(|h| h.input.paste(usage, mods as u8, &text)));
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_pointer(x: u32, y: u32) {
        let max = terse_core::vector3::MAX_EYE_OFFSET;
        with(|c| {
            if let Some(h) = &mut c.host {
                let (sw, sh) = h.system.shell().screen_size();
                let ux = x.min(sw as u32 - 1);
                let uy = y.min(sh as u32 - 1);
                if h.parallax {
                    let hw = sw as f32 * 0.5;
                    let hh = sh as f32 * 0.5;
                    h.target_eye = (((ux as f32 + 0.5 - hw) / hw * max).clamp(-max, max), ((uy as f32 + 0.5 - hh) / hh * max).clamp(-max, max));
                }
                h.input.pointer(ux as u16, uy as u16);
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_buttons(buttons: u32) {
        with(|c| c.host.as_mut().map(|h| h.input.buttons(buttons as u8)));
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_wheel(v: f64, hz: f64) {
        with(|c| c.host.as_mut().map(|h| h.input.wheel(v, hz)));
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_home() {
        with(|c| c.host.as_mut().map(|h| h.input.home()));
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_tz_offset(secs: i32) {
        with(|c| c.tz = secs);
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_set_parallax(on: u32) {
        with(|c| {
            if let Some(h) = &mut c.host {
                h.parallax = on != 0;
                if !h.parallax {
                    h.target_eye = (0.0, 0.0);
                }
            }
        });
    }

    /// The page's look for the vector display: 3D fill (1) or not, the
    /// afterglow (1) or not.
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_look(fill3d: u32, trails: u32) {
        with(|c| c.host.as_mut().map(|h| h.look = [fill3d.min(1) as u8, trails.min(1) as u8]));
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_screen_w() -> u32 {
        with(|c| c.host.as_ref().map_or(terse_core::SCREEN_WIDTH as u32, |h| h.system.shell().screen_size().0 as u32))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_screen_h() -> u32 {
        with(|c| c.host.as_ref().map_or(terse_core::SCREEN_HEIGHT as u32, |h| h.system.shell().screen_size().1 as u32))
    }

    /// The image's look hints (`key=value` lines), at [`twc_out`].
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_hints() -> usize {
        with(|c| {
            c.out = c.host.as_ref().map_or_else(Vec::new, |h| h.hints.as_bytes().to_vec());
            c.out.len()
        })
    }

    /// The last error, at [`twc_out`].
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_error() -> usize {
        with(|c| {
            c.out = c.error.as_bytes().to_vec();
            c.out.len()
        })
    }

    /// Text a machine offered the clipboard since the last call, at [`twc_out`].
    #[unsafe(no_mangle)]
    pub extern "C" fn twc_copied() -> usize {
        with(|c| {
            c.out = std::mem::take(&mut c.copied);
            c.out.len()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_used() -> f64 {
        with(|c| c.host.as_ref().map_or(0.0, |h| h.used.iter().map(|u| u.1).sum::<u64>() as f64))
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_audio() -> *const i16 {
        with(|c| c.audio.as_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn tw_audio_len() -> usize {
        with(|c| c.audio.len())
    }
}
