//! The core's system on the browser's bus: terse-core's `System` of the
//! shell and the machines it starts (or one machine alone) on
//! [`BusDevices`], run a frame at a time as the page asks, with the input
//! the page gives, as the page's single module runs it (`crate::host`):
//! the same input gathering, random bytes and clock; the images a shell
//! starts got from the content driver's services (DEVICES.md 9) and
//! delivered at the start of the next frame.
//!
//! After a frame it says what the page shows (as `crate::draw` does, but a
//! machine's screen is its drivers' layers, not commands) and asks each
//! machine shown for a picture of the size it is shown at (PRESENT, late:
//! the drivers draw into the page's canvases afterwards).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use terse_core::machines::{ProgramId, StartFailure};
use terse_core::system::{CONTROLLERS, Controller};
use terse_core::system_ink::Share;
use terse_core::vector3::{self, Panel};
use terse_core::{Driver, Event, FrameInput, FrameResult, Image, Machine, System, Who, load_image};
use terse_proto::{property, service};

use super::content::{START, fetched};
use super::core::{Bus, BusDevices, Wanted as Driven};
use super::prop;
use crate::draw::{self, Ops, Three};
use crate::host::{Bundled, Input, RANDOM_PER_FRAME, Start, fill_random, hints_text, look_code};

/// An image wanted in the frame just run: by ID, or a program.
enum Wanted {
    Image([u8; 32]),
    Program(ProgramId, Vec<[u8; 32]>),
}

/// What the system asks of the host, on the bus.
struct BusDriver<'a> {
    random: &'a mut HashMap<u32, Vec<u8>>,
    wanted: &'a mut Vec<(u32, Wanted)>,
    images: &'a mut Vec<(u32, Result<Image, StartFailure>)>,
    copied: &'a mut Option<Vec<u8>>,
    error: &'a mut Option<String>,
    time: u32,
    reproducible: bool,
}

impl Driver<BusDevices> for BusDriver<'_> {
    fn frame(&mut self, who: Who, machine: &mut Machine<BusDevices>, events: Vec<Event>, controllers: [Controller; CONTROLLERS]) -> FrameResult {
        let stopped = FrameResult { stopped: machine.stopped(), used: 0, waited: false, events_dropped: 0, random_used: 0, completions_ignored: 0, calls: 0 };
        if self.error.is_some() {
            return stopped;
        }
        let random = self.random.entry(who.serial).or_insert_with(|| {
            let mut r = vec![0; RANDOM_PER_FRAME];
            fill_random(&mut r);
            r
        });
        let random: &[u8] = if self.reproducible { &[] } else { random };
        let input = FrameInput { events: &events, unix_time: self.time, random, completions: &[], controllers };
        match machine.try_run_frame(&input) {
            Ok(r) => {
                if !self.reproducible
                    && let Some(rand) = self.random.get_mut(&who.serial)
                {
                    fill_random(&mut rand[..r.random_used.min(RANDOM_PER_FRAME)]);
                }
                if let Some(t) = machine.take_copied() {
                    *self.copied = Some(t);
                }
                r
            }
            Err(e) => {
                *self.error = Some(e);
                stopped
            }
        }
    }

    fn want_image(&mut self, serial: u32, image: [u8; 32]) {
        self.wanted.push((serial, Wanted::Image(image)));
    }

    fn want_program(&mut self, serial: u32, program: &ProgramId, builtins: &[[u8; 32]]) {
        if program.is_builtin() {
            self.wanted.push((serial, Wanted::Program(program.clone(), builtins.to_vec())));
        } else {
            self.images.push((serial, Err(StartFailure::not_found("program not found (not on the relay yet?)"))));
        }
    }

    fn removed(&mut self, serial: u32) {
        self.random.remove(&serial);
        self.wanted.retain(|w| w.0 != serial);
        self.images.retain(|i| i.0 != serial);
    }
}

/// The image of what the page asked to start, from the bundle (or `None`:
/// the content driver gets it first, `web.start`).
pub fn bundled_image(bundled: &Bundled, start: &Start) -> Result<Option<(Vec<u8>, bool)>, String> {
    Ok(match start {
        Start::Shell => Some((bundled.shell.clone().ok_or("the bundle has no shell")?, true)),
        Start::Alone(title) => bundled.content.find_builtin(title.as_bytes(), &bundled.builtins).filter(|id| bundled.builtins.contains(id)).and_then(|id| bundled.content.get(&id)).map(|b| (b.to_vec(), false)),
        Start::Image(id) => bundled.content.get(id).map(|b| (b.to_vec(), false)),
        Start::ShellImage(id) => bundled.content.get(id).map(|b| (b.to_vec(), true)),
    })
}

/// What the page shows, and the pictures asked for it.
pub struct Shown {
    /// The commands for the page's script (see [`BusHost::compose`]).
    pub ops: Vec<u8>,
}

pub struct BusHost {
    pub system: System<BusDevices>,
    pub bus: Rc<RefCell<Bus>>,
    pub input: Input,
    random: HashMap<u32, Vec<u8>>,
    wanted: Vec<(u32, Wanted)>,
    images: Vec<(u32, Result<Image, StartFailure>)>,
    pub copied: Option<Vec<u8>>,
    pub error: Option<String>,
    /// Budget units each machine used in the last frame.
    pub used: Vec<(u8, u64)>,
    pub hints: String,
    /// The paper look hinted by each machine's image.
    looks: HashMap<u32, u8>,
    /// A reproducible run (STATE.md 6.1): no random bytes; the page gives
    /// time 0.
    pub reproducible: bool,
    pub eye: (f32, f32),
    pub target_eye: (f32, f32),
    pub parallax: bool,
    /// The page's look: 3D fill, afterglow.
    pub look: [u8; 2],
    /// Pictures asked in the last [`BusHost::compose`]: key, number, size.
    pub presented: Vec<(u32, u16, (u32, u32))>,
}

/// The largest picture asked of a driver, in either direction.
const MAX_PICTURE: f32 = 4096.0;

impl BusHost {
    /// A system of `image` (the shell's if `shell`) on drivers already
    /// started, its identity `identity`.
    pub fn new(bus: Bus, image: &[u8], shell: bool, builtins: Vec<[u8; 32]>, identity: Option<ProgramId>, argument: Option<[u8; 32]>) -> Result<BusHost, String> {
        let image = load_image(image).map_err(|e| e.message)?;
        let bus = Rc::new(RefCell::new(bus));
        let screen = image.screen_hint();
        let mut m = Bus::open_instance(&bus, 0, &image, None, identity.as_ref(), screen.filter(|&s| s != (terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT)))
            .map_err(|e| e.message)?;
        if shell {
            m.grant_machines(builtins);
        }
        let mut system = System::with_machine(m);
        system.set_shell_identity(identity);
        if argument.is_some() {
            system.shell_mut().set_argument(argument);
        }
        let (sw, sh) = system.shell().screen_size();
        let mut input = Input::default();
        input.screen_w = sw;
        input.screen_h = sh;
        let mut looks = HashMap::new();
        if look_code(&image) != 0 {
            looks.insert(0, look_code(&image));
        }
        Ok(BusHost {
            system,
            bus,
            input,
            random: HashMap::new(),
            wanted: Vec::new(),
            images: Vec::new(),
            copied: None,
            error: None,
            used: Vec::new(),
            hints: hints_text(&image),
            looks,
            reproducible: false,
            eye: (0.0, 0.0),
            target_eye: (0.0, 0.0),
            parallax: false,
            look: [1, 1],
            presented: Vec::new(),
        })
    }

    /// The system the page asked for: from the bundle, or once the content
    /// driver has got it (`web.start`); `Ok(None)` while it is being got.
    pub fn start(bus: Bus, bundled: &Bundled, start: &Start) -> Result<Option<BusHost>, String> {
        let mut bus = bus;
        let (image, shell) = match bundled_image(bundled, start)? {
            Some(x) => x,
            None => {
                let what = match start {
                    Start::Image(id) | Start::ShellImage(id) => [&[0][..], id].concat(),
                    Start::Alone(t) => t.as_bytes().to_vec(),
                    Start::Shell => unreachable!(),
                };
                let answer = bus.service(0, START, &what)?;
                match answer.split_first() {
                    Some((&fetched::GOT, b)) => (b.to_vec(), false),
                    Some((&fetched::WAITING, _)) => return Ok(None),
                    Some((_, why)) => return Err(String::from_utf8_lossy(why).into_owned()),
                    None => return Err("no answer".into()),
                }
            }
        };
        let parsed = load_image(&image).map_err(|e| e.message)?;
        let identity = match start {
            Start::Image(_) | Start::ShellImage(_) => None,
            _ => Some(ProgramId { publisher: [0; 32], name: parsed.title.clone() }),
        };
        let argument = matches!(start, Start::Alone("reader")).then_some(bundled.index).flatten();
        let builtins = if shell { bundled.builtins.clone() } else { Vec::new() };
        BusHost::new(bus, &image, shell, builtins, identity, argument).map(Some)
    }

    /// Runs the system's next frame at `unix_time` (seconds, the local
    /// time the machines see); false once the system has stopped.
    pub fn frame(&mut self, unix_time: u32) -> bool {
        let events = self.input.take(self.system.is_system());
        let none = Controller { connected: false, buttons: 0, left: (0, 0), right: (0, 0) };
        self.frame_with(unix_time, &events, [none; CONTROLLERS])
    }

    /// The next frame with these events and controllers (a script's,
    /// STATE.md 6.2) instead of the page's input.
    pub fn frame_with(&mut self, unix_time: u32, events: &[Event], controllers: [Controller; CONTROLLERS]) -> bool {
        if self.system.stopped().is_some() || self.error.is_some() {
            return false;
        }
        for (serial, image) in self.images.drain(..) {
            if let Ok(img) = &image
                && look_code(img) != 0
            {
                self.looks.insert(serial, look_code(img));
            }
            self.system.deliver_image(serial, image);
        }
        let mut driver = BusDriver {
            random: &mut self.random,
            wanted: &mut self.wanted,
            images: &mut self.images,
            copied: &mut self.copied,
            error: &mut self.error,
            time: if self.reproducible { 0 } else { unix_time },
            reproducible: self.reproducible,
        };
        let done = self.system.frame(events, controllers, &mut driver);
        self.used.clear();
        self.used.extend(done.shell.map(|r| (0, r.used)));
        self.used.extend(done.children.iter().map(|(h, r)| (*h, r.used)));
        // The images wanted: from the content driver (DEVICES.md 9), for
        // the start of the next frame; still on their way, asked again then.
        let wanted = std::mem::take(&mut self.wanted);
        for (serial, w) in wanted {
            let request = match &w {
                Wanted::Image(id) => [&serial.to_le_bytes()[..], id].concat(),
                Wanted::Program(p, builtins) => {
                    let mut out = serial.to_le_bytes().to_vec();
                    out.extend_from_slice(&p.publisher);
                    out.extend_from_slice(&(p.name.len() as u16).to_le_bytes());
                    out.extend_from_slice(&p.name);
                    out.push(builtins.len() as u8);
                    for b in builtins {
                        out.extend_from_slice(b);
                    }
                    out
                }
            };
            let name = if matches!(w, Wanted::Image(_)) { service::FETCH_IMAGE } else { service::FETCH_PROGRAM };
            let answer = self.bus.borrow_mut().service(serial, name, &request);
            match answer.as_deref().map(|a| a.split_first()) {
                Ok(Some((&fetched::GOT, b))) => self.images.push((serial, load_image(b))),
                Ok(Some((&fetched::WAITING, _))) => self.wanted.push((serial, w)),
                Ok(_) if matches!(w, Wanted::Program(..)) => self.images.push((serial, Err(StartFailure::not_found("program not found (not on the relay yet?)")))),
                Ok(_) => self.images.push((serial, Err(StartFailure::not_found("image not found")))),
                Err(e) => self.images.push((serial, Err(StartFailure::not_found(e.clone())))),
            }
        }
        // The drivers do their ends of frames now (the page lays out).
        if let Err(e) = self.bus.borrow_mut().flush() {
            self.error.get_or_insert(e);
        }
        if let Some(e) = self.bus.borrow().failed.clone() {
            self.error.get_or_insert(e);
        }
        self.system.stopped().is_none() && self.error.is_none()
    }

    /// The samples of the system frame just run, mixed (SPEC §sound.presentation).
    pub fn take_audio(&mut self, out: &mut [i16; 2 * terse_core::sound::FRAME_SAMPLES]) -> bool {
        self.system.take_audio(out)
    }

    /// The state hash of the shell (or the machine alone), and of each
    /// machine it has (STATE.md 3).
    pub fn hashes(&mut self) -> (String, Vec<(u8, Option<String>)>) {
        let hex = |h: [u8; 32]| h.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let shell = self.system.shell_mut().try_state_hash().map_or_else(|e| format!("error: {e}"), hex);
        let children = self.system.children_mut().map(|(h, c)| (h, c.machine.as_mut().map(|m| m.try_state_hash().map_or_else(|e| format!("error: {e}"), hex)))).collect();
        (shell, children)
    }

    /// What the page shows now, for a view `scale` pixels a shell unit,
    /// and the pictures asked of the drivers for it (PRESENT). Commands:
    ///
    /// - `01` a machine's picture: u32 key (its serial; 0 the shell),
    ///   u8 flags (1 a plate: no layers, a plain rectangle; 2 the phosphor
    ///   style, its 3D lines over its Surfaces glow), u16 the picture's
    ///   width and height in pixels, u16 its screen
    ///   in units (width, height), u8 n and n layers bottom to top (slot,
    ///   id: u8 each); then, if it has Surfaces in effect, `19` as
    ///   `crate::draw` writes it (its sources, its surfaces, its 3D lines);
    /// - then `crate::draw`'s composing commands (`14`, `15`, `16`, `17`,
    ///   `18`, `1A`), by keys.
    pub fn compose(&mut self, scale: f32) -> Vec<u8> {
        let step = |e: f32, t: f32| if (t - e).abs() < 0.05 { t } else { e + (t - e) * 0.25 };
        self.eye = (step(self.eye.0, self.target_eye.0), step(self.eye.1, self.target_eye.1));
        let eye = self.eye;
        let mut out = Ops::default();
        let system = &self.system;
        let shares = shares(system);
        let scene = system.scene(eye);
        let pictures = system.pictures();
        let panels: Vec<&Panel> = scene.iter().flat_map(|s| s.panels.iter()).collect();
        let mut segments = Vec::new();
        let (sw, sh) = system.shell().screen_size();
        let shell_rects: Vec<[u16; 4]> = match &scene {
            Some(scene) => vector3::project_scene_in(&system.shell().list3(), eye, &scene.view, (sw as f64, sh as f64), &mut segments, &mut Vec::new(), &mut Vec::new(), vector3::INK_CAP)
                .surface_rects()
                .to_vec(),
            None => Vec::new(),
        };
        let px = |v: f32| (v * scale).round().clamp(1.0, MAX_PICTURE) as u32;
        // The shown machines: (handle, serial, picture size, share, in the scene).
        let mut shown: Vec<(u8, u32, (u32, u32), Option<Share>, bool)> = vec![(0, 0, (px(sw as f32), px(sh as f32)), None, scene.is_some())];
        let ep = draw::eye_point(eye);
        for (h, child) in system.children() {
            if child.machine.is_none() {
                continue;
            }
            let flat = pictures.iter().find(|p| p.0 == h).map(|p| (px(p.1.w as f32), px(p.1.h as f32)));
            let panel = panels.iter().find(|p| p.handle != 0 && p.handle == h && p.front).map(|p| {
                let pts: Vec<(f64, f64)> = p.corners.iter().map(|c| vector3::to_glass([c[0], c[1], c[2].max(vector3::NEAR_Z + 1.0)], ep)).collect();
                let bw = pts.iter().map(|p| p.0).fold(f64::MIN, f64::max) - pts.iter().map(|p| p.0).fold(f64::MAX, f64::min);
                let bh = pts.iter().map(|p| p.1).fold(f64::MIN, f64::max) - pts.iter().map(|p| p.1).fold(f64::MAX, f64::min);
                let iw = (2.0 * px(sw as f32) as f64).min((bw * scale as f64).max(bh * scale as f64 * 4.0 / 3.0).max(64.0));
                (iw.round() as u32, (iw * 0.75).round() as u32)
            });
            if let Some(size) = flat.or(panel) {
                shown.push((h, child.serial, size, shares.of(h).copied(), false));
            }
        }
        self.presented.clear();
        let view = scene.as_ref().map_or_else(Vec::new, |s| view_bytes(&s.view));
        let look = self.look;
        let mut presents = Vec::new();
        for &(h, key, size, share, in_scene) in &shown {
            let plate = share.is_some_and(|s| s.plate);
            presents.push((h, key, size, share, in_scene, plate));
        }
        let mut failed = None;
        for (h, key, size, share, in_scene, plate) in presents {
            let machine = if h == 0 { Some(self.system.shell_mut()) } else { self.system.child_mut(h).and_then(|c| c.machine.as_mut()) };
            let Some(machine) = machine else { continue };
            let fault = machine.fault().map(|f| format!("fault: {f}")).unwrap_or_default();
            let units = machine.screen_size();
            let d = machine.devices_mut();
            let phosphor = d.vector().is_some_and(|v| v.phosphor());
            out.op(0x01);
            out.u32(key);
            out.buf.push(plate as u8 | (phosphor as u8) << 1);
            let mut number = 0;
            if !plate {
                let eyeb = [eye.0.to_le_bytes(), eye.1.to_le_bytes()].concat();
                d.set_property(property::EYE, &eyeb);
                d.set_property(property::VIEW, if in_scene { &view } else { &[] });
                let caps = share.map_or_else(Vec::new, |s| [s.cap2.to_le_bytes(), s.cap3.to_le_bytes()].concat());
                d.set_property(property::CAPS, &caps);
                d.set_property(property::LIGHT, &[phosphor as u8]);
                d.set_property(property::STATUS, fault.as_bytes());
                d.set_property(prop::LOOK, &look);
                match d.present(size, (0.0, 0.0, size.0 as f32, size.1 as f32), 0, true) {
                    Ok(n) => number = n,
                    Err(e) => failed = Some(e),
                }
                self.presented.push((key, number, size));
            }
            out.buf.extend((size.0 as u16).to_le_bytes());
            out.buf.extend((size.1 as u16).to_le_bytes());
            out.buf.extend(units.0.to_le_bytes());
            out.buf.extend(units.1.to_le_bytes());
            let layers: Vec<(u8, u8)> = if plate { Vec::new() } else { d.layers.iter().map(|(s, l)| (*s, l.id)).collect() };
            out.buf.push(layers.len() as u8);
            for (s, id) in layers {
                out.buf.extend([s, id]);
            }
            // Its own Surfaces and the 3D lines over them: the core's to put
            // together (DEVICES.md 7.1).
            if !plate && !in_scene {
                let cap3 = share.map_or(vector3::INK_CAP, |s| s.cap3);
                let list = machine.list3();
                let t = draw::vector3_shapes(&list, Three::Own, cap3, units, phosphor, eye);
                draw::surfaces_block(&mut out, &t.rects, &t.own, &t.lines, eye);
            } else if in_scene && !shell_rects.is_empty() {
                draw::surfaces_block(&mut out, &shell_rects, &[], &[], eye);
            }
        }
        if let Some(e) = failed {
            self.error.get_or_insert(e);
        }
        let system = &self.system;
        let serial_of = |h: u8| system.child(h).map(|c| c.serial);
        // Put together (SPEC §machines.screens), as `crate::draw` does.
        out.op(draw::SHOW);
        out.u32(0);
        if let Some(scene) = &scene {
            for p in &panels {
                if p.is_surface() {
                    out.op(draw::SHELL_SURFACE);
                    out.u32(0);
                    draw::surface(&mut out, p, ep);
                    continue;
                }
                let key = if p.front { serial_of(p.handle).unwrap_or(0) } else { 0 };
                out.op(draw::PANEL);
                out.u32(key);
                out.fs(&p.source.map(|v| v as f32));
                for c in p.corners {
                    let (x, y) = vector3::to_glass([c[0], c[1], c[2].max(vector3::NEAR_Z + 1.0)], ep);
                    out.fs(&[x as f32, y as f32]);
                }
            }
            let list = system.shell().list3();
            let mut filled = Vec::new();
            crate::fill3d::set_enabled(self.look[0] != 0);
            crate::fill3d::emit_filled_faces(&list, eye, &scene.view.view, &mut filled);
            segments.splice(0..0, filled);
            out.op(draw::DIRECT);
            for p in &segments {
                draw::primitive(&mut out, p);
            }
            out.op(draw::END);
        }
        for l in system.stacked() {
            if let Some(r) = l.frame {
                out.op(draw::COVER);
                out.fs(&[r.x as f32, r.y as f32, r.w as f32, r.h as f32]);
            }
            let (Some(r), Some(key)) = (l.picture, serial_of(l.handle)) else { continue };
            out.op(draw::FLAT);
            out.u32(key);
            out.fs(&[r.x as f32, r.y as f32, r.w as f32, r.h as f32]);
        }
        out.buf
    }

    /// The paper look hinted by machine `serial`'s image.
    pub fn look_of(&self, serial: u32) -> u8 {
        self.looks.get(&serial).copied().unwrap_or(0)
    }
}

/// The machines' shares of the system ink (SPEC §machines.ink), counted
/// with the 2D lists the vector driver publishes (`vector.list`).
pub fn shares(system: &System<BusDevices>) -> terse_core::system_ink::Shares {
    system.shares_with(&|m, cap| m.devices().vector().map_or(0, |v| terse_core::vector::drawn_ink(v.list(), v.outlined(), cap)))
}

/// `core.view`: which Screens are in effect, then the view (DEVICES.md 7.2).
fn view_bytes(v: &terse_core::vector3::SceneView) -> Vec<u8> {
    let mut out = vec![v.screens];
    for row in v.view.m {
        for x in row {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
    for x in v.view.t {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out
}

/// Starts the drivers `drivers` (channels and slots) for a run that
/// presents and takes late pictures.
pub fn start_bus(drivers: Vec<Driven>) -> Result<Bus, String> {
    use terse_proto::hello_flags;
    Bus::start(drivers, hello_flags::PRESENTS | hello_flags::LATE)
}
