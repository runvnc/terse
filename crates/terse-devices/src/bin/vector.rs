//! `terse-dev-vector`: the 2D and 3D vector displays (SPEC §vector, slot 3;
//! SPEC §vector3d, slot 9) as one driver (DEVICES.md 1.1: one process serves
//! both slots, because device 9's `style` and `persistence` are device
//! 3's, SPEC §vector3d.calls, one section of the state). terse-core's `Vector` and
//! `Vector3` for the state; per machine two layers drawn with terse-host's
//! shapes in the clean style: the 2D list (z 30) and the 3D list's
//! segments seen from the eye (z 35). It publishes the figures-as-outlines
//! flag the page needs, device 9's list, which the core needs for device 8
//! and the shell's scene, and device 3's state, which the core needs for
//! the system ink and the phosphor style's beam; it subscribes to the eye,
//! to the view of the shell's scene, to the ink caps the core gives the
//! machine (SPEC §machines.ink) and to light mode, in which it leaves its
//! layers empty: the core draws the beam (DEVICES.md 7.1, 7.2).
//!
//! It draws in the background (DEVICES.md 7, "Pictures drawn in the
//! background"): the shapes are taken from the lists when PRESENT comes,
//! and drawn on a thread of their own into the layers' other files, while
//! the reply tells of the picture finished before.

use std::collections::HashMap;

use terse_bus::driver::{Background, Begin, CallIn, Device, DoubleLayer, Inputs, Mem, Present, PresentOut, Reply, Session};
use terse_bus::proto::{CallEntry, DeviceInfo, LayerDecl, Open, SlotInfo, access, info_flags, property, rule, z};
use terse_core::content::ram_range;
use terse_core::machine::copy_charge;
use terse_core::vector3::{SLOT as SLOT3, SceneView, Transform};
use terse_core::{ERR_UNKNOWN, Vector, Vector3};
use terse_devices::{clear, over4, rect, scissor, union};
use terse_host::display::decode_shapes_within;
use terse_host::soft::base::IRect;
use terse_host::soft::shapes::{Geom, Mode, Shape, visit};

const LAYER: u8 = 0;
/// The screen of every machine on the bus, in screen units.
const SCREEN: (u16, u16) = (640, 480);

fn table2() -> Vec<CallEntry> {
    let e = CallEntry::plain;
    vec![
        e(0).buffer(0, 1, 1, 1, terse_core::vector::MAX_LIST as u32, access::READ).results(1, 1).batch(rule::CONSTANT, 0, 0, 0, 0).per4(),
        e(1).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(2).batch(rule::AT_MOST, 0, 1, 0, 0),
        e(3).batch(rule::AT_MOST, 0, 255, 0, 0),
        e(4).batch(rule::AT_MOST, 0, 1, 0, 0),
    ]
}

/// Device 9 (SPEC §vector3d.calls): `submit` (1 to 16,384 bytes in RAM; both
/// failures 1), `clear`, and `style` and `persistence`, device 3's; and
/// version 1's answered calls (spec/vector3d.md §vector3d.v1.calls): `keep`
/// (its list the buffer: 1 to 16,384 bytes in RAM, both failures 1; the
/// slot and the store are the driver's), `measure` and `submit_measure`
/// (the records the buffer, `a3` × 32 bytes written, `a1` at most 16,384;
/// the list, which the driver reads, and its RAM are the driver's).
fn table3() -> Vec<CallEntry> {
    let e = CallEntry::plain;
    let max = terse_core::vector3::MAX_LIST as u32;
    let records = (terse_core::vector3_v1::MAX_RECORDS * terse_core::vector3_v1::RECORD) as u32;
    let measure = |f| e(f).buffer(2, 3, terse_core::vector3_v1::RECORD as u32, 0, records, access::WRITE).check(1, max).since(1);
    vec![
        e(0).buffer(0, 1, 1, 1, max, access::READ).results(1, 1).batch(rule::CONSTANT, 0, 0, 0, 0).per4(),
        e(1).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(2).batch(rule::AT_MOST, 0, 1, 0, 0),
        e(3).batch(rule::AT_MOST, 0, 255, 0, 0),
        e(4).buffer(1, 2, 1, 1, max, access::READ).results(1, 1).since(1),
        measure(5),
        measure(6),
    ]
}

/// A layer and the shapes drawn in it.
struct Drawn {
    picture: (u32, u32),
    screen: (f32, f32, f32, f32),
    layer: DoubleLayer,
    shapes: Vec<Shape>,
    bounds: Vec<IRect>,
}

/// What a machine's layers hold, drawn in the background: each display's
/// layer, and the number of the picture drawn last.
struct Layers {
    drawn: [Option<Drawn>; 2],
    number: u16,
    /// What the last picture was drawn from (its lists, size and screen).
    from: Option<(Vec<Lists>, (u32, u32), (f32, f32, f32, f32))>,
}

/// What a display's layer is drawn from, taken when PRESENT comes: its
/// list and how it is seen. Its shapes are made where it is drawn.
#[derive(Clone, PartialEq)]
struct Lists {
    k: usize,
    slot: u8,
    light: bool,
    list: Vec<u8>,
    outlines: bool,
    caps: (u64, f64),
    eye: (f32, f32),
    view: SceneView,
}

impl Lists {
    /// The shapes (0: the 2D list's; 1: the 3D segments seen from the eye).
    fn shapes(&self) -> Vec<Shape> {
        let mut out = Vec::new();
        match self.k {
            _ if self.light => {}
            0 => decode_shapes_within(&self.list, self.outlines, self.caps.0, &mut out),
            _ => {
                if !self.list.is_empty() {
                    terse_core::vector3::project_scene_within(&self.list, self.eye, &self.view, &mut out, &mut Vec::new(), &mut Vec::new(), self.caps.1);
                }
            }
        }
        out.iter().map(|s| Shape::new(s, 0)).collect()
    }
}

/// One machine's displays.
struct Inst {
    /// Device 3, there for the shared style also when only 9 is listed.
    v: Vector,
    v3: Option<Vector3>,
    lists2: bool,
    eye: (f32, f32),
    view: SceneView,
    /// The ink caps (`core.caps`): 2D, 3D.
    caps: (u64, f64),
    /// Light mode (`core.light`): the layers stay empty.
    light: bool,
    layers: Background<Layers>,
}

impl Inst {
    fn outlines(&self) -> bool {
        self.v.outlined() || self.v.phosphor()
    }

    /// What layer `k` is drawn from (0: the 2D list; 1: the 3D list).
    fn lists(&self, k: usize, slot: u8) -> Lists {
        let list = match k {
            _ if self.light => Vec::new(),
            0 => self.v.list().to_vec(),
            _ => self.v3.as_ref().map_or(Vec::new(), |v| v.list().to_vec()),
        };
        Lists { k, slot, light: self.light, list, outlines: self.outlines(), caps: self.caps, eye: self.eye, view: self.view }
    }
}

struct VectorDriver {
    presents: bool,
    slots: Vec<u8>,
    inst: HashMap<u32, Inst>,
}

/// Where a layer is drawn: its files' directory, the instance, two files
/// or one.
#[derive(Clone)]
struct Place {
    dir: std::path::PathBuf,
    instance: u32,
    double: bool,
}


/// Draws `shapes` into a layer, where they or the last ones were.
fn draw(drawn: &mut Option<Drawn>, p: &Present, at: &Place, slot: u8, shapes: Vec<Shape>) -> Result<(), String> {
    let d = drawn.get_or_insert_with(|| Drawn {
        picture: (0, 0),
        screen: (0.0, 0.0, 0.0, 0.0),
        layer: DoubleLayer::new(&at.dir, at.instance, slot, LAYER, at.double),
        shapes: Vec::new(),
        bounds: Vec::new(),
    });
    let new_file = d.layer.fresh(p.picture)?;
    let fresh = new_file || d.picture != p.picture || d.screen != p.screen;
    if !fresh && shapes == d.shapes {
        return Ok(());
    }
    let geom = Geom::for_rect(p.screen);
    let bounds: Vec<IRect> = shapes.iter().map(|s| s.bounds(&geom, false)).collect();
    let clip_all = scissor(p.screen, p.picture);
    let mut damage = if fresh { IRect::of_size(p.picture) } else { IRect::EMPTY };
    for b in d.bounds.iter().chain(&bounds) {
        damage = union(damage, *b);
    }
    let damage = damage.intersect(&IRect::of_size(p.picture));
    let w = p.picture.0 as usize;
    if !damage.is_empty() {
        let px = d.layer.pixels(&[rect(damage)]);
        clear(px, w, damage);
        let clip = damage.intersect(&clip_all);
        for (s, b) in shapes.iter().zip(&bounds) {
            if b.intersect(&clip).is_empty() {
                continue;
            }
            let [r, g, bl, a] = s.rgba();
            if a == 0 {
                continue;
            }
            let c = [r as f32, g as f32, bl as f32];
            let alpha = a as f32 / 255.0;
            visit(s, &geom, Mode::Cover, clip, |x, y, v| {
                let q = &mut px[y as usize * w + x as usize];
                *q = over4(*q, c, alpha * v);
            });
        }
    }
    d.picture = p.picture;
    d.screen = p.screen;
    d.shapes = shapes;
    d.bounds = bounds;
    Ok(())
}

/// Draws each display's shapes into its layer.
fn draw_all(l: &mut Layers, p: &Present, at: &Place, jobs: Vec<Lists>) {
    if let Some(d) = terse_bus::driver::slow_draw() {
        std::thread::sleep(d);
    }
    for j in &jobs {
        if let Err(e) = draw(&mut l.drawn[j.k], p, at, j.slot, j.shapes()) {
            eprintln!("terse-dev-vector: {e}");
        }
    }
    l.number = p.number;
    l.from = Some((jobs, p.picture, p.screen));
}

/// The reply: each layer's news; the picture they hold if it is not the
/// one asked.
fn told(l: &mut Layers, asked: u16) -> PresentOut {
    let layers: Vec<_> = l.drawn.iter_mut().flatten().map(|d| d.layer.take()).collect();
    let news = layers.iter().any(|o| o.new_file.is_some() || o.swap || !o.damage.is_empty());
    PresentOut { layers, picture: (news && l.number != asked).then_some(l.number) }
}

/// The devices' own ink caps (SPEC §vector.ink-cap, §vector3d.caps).
const FULL_CAPS: (u64, f64) = (terse_core::vector::INK_CAP, terse_core::vector3::INK_CAP);

/// The ink caps from `core.caps`: the 2D cap (u64) and the 3D cap (f64),
/// each at most the device's own; empty or malformed: the devices' own.
fn decode_caps(b: &[u8]) -> (u64, f64) {
    if b.len() != 16 {
        return FULL_CAPS;
    }
    let c2 = u64::from_le_bytes(b[..8].try_into().unwrap());
    let c3 = f64::from_le_bytes(b[8..].try_into().unwrap());
    (c2.min(FULL_CAPS.0), if c3.is_nan() { FULL_CAPS.1 } else { c3.clamp(0.0, FULL_CAPS.1) })
}

/// The view of the shell's scene from its property: which Screens, then
/// the transform as 12 f64 (rows, then the translation).
fn decode_view(b: &[u8]) -> SceneView {
    if b.len() != 1 + 12 * 8 {
        return SceneView::LISTED;
    }
    let f = |i: usize| f64::from_le_bytes(b[1 + 8 * i..9 + 8 * i].try_into().unwrap());
    let m = [[f(0), f(1), f(2)], [f(3), f(4), f(5)], [f(6), f(7), f(8)]];
    SceneView { screens: b[0], view: Transform { m, t: [f(9), f(10), f(11)] } }
}

impl Device for VectorDriver {
    fn info(&mut self, session: &Session) -> DeviceInfo {
        self.presents = session.presents();
        self.slots = session.hello.slots.clone();
        let layer = |zv| if self.presents { vec![LayerDecl { id: LAYER, z: zv }] } else { Vec::new() };
        let mut slots = Vec::new();
        if session.asks(3) {
            slots.push(SlotInfo { slot: 3, version: 0, layers: layer(z::VECTOR), table: table2() });
        }
        if session.asks(SLOT3) {
            // Version 1, which gives version 0 too (SPEC §image).
            slots.push(SlotInfo { slot: SLOT3, version: 1, layers: layer(z::VECTOR3), table: table3() });
        }
        DeviceInfo {
            name: "terse-dev-vector (Rust)".into(),
            native: (0, 0),
            slots,
            publishes: vec![property::OUTLINES.into(), property::LIST3.into(), property::LIST2.into()],
            subscribes: vec![property::EYE.into(), property::VIEW.into(), property::CAPS.into(), property::LIGHT.into()],
            services: Vec::new(),
            flags: if session.late() { info_flags::DRAWS_LATE } else { 0 },
            ..Default::default()
        }
    }

    fn open(&mut self, instance: u32, open: &Open, _: &Session) -> Result<(), String> {
        if open.lists(SLOT3) && !self.slots.contains(&3) {
            return Err("device 9 needs this driver to serve device 3 too (SPEC §vector3d.calls)".into());
        }
        let inst = Inst {
            v: Vector::default(),
            v3: open.listed.iter().find(|l| l.0 == SLOT3).map(|l| Vector3::new(l.1, SCREEN)),
            lists2: open.lists(3),
            eye: (0.0, 0.0),
            view: SceneView::LISTED,
            caps: FULL_CAPS,
            light: false,
            layers: Background::new(Layers { drawn: [None, None], number: 0, from: None }),
        };
        self.inst.insert(instance, inst);
        Ok(())
    }

    fn close(&mut self, instance: u32) {
        self.inst.remove(&instance);
    }

    fn reset(&mut self, instance: u32) {
        if let Some(i) = self.inst.get_mut(&instance) {
            i.v = Vector::default();
            if let Some(v3) = &mut i.v3 {
                *v3 = Vector3::new(v3.version(), SCREEN);
            }
        }
    }

    fn call(&mut self, instance: u32, c: &CallIn, mem: &mut dyn Mem) -> Reply {
        let Some(i) = self.inst.get_mut(&instance) else { return Reply { a0: ERR_UNKNOWN, ..Default::default() } };
        let (a0, charge) = match (c.slot, c.function) {
            (3, 0) => {
                let r = i.v.submit(c.buf);
                (r, if r == 0 { copy_charge(c.buf.len()) } else { 0 })
            }
            (3, 1) => {
                i.v.clear();
                (0, 0)
            }
            (SLOT3, 0) if i.v3.is_some() => {
                let r = i.v3.as_mut().unwrap().submit(c.buf);
                (r, if r == 0 { copy_charge(c.buf.len()) } else { 0 })
            }
            (SLOT3, 1) if i.v3.is_some() => {
                i.v3.as_mut().unwrap().clear();
                (0, 0)
            }
            // Version 1 (the core has checked the buffer and `a1`).
            (SLOT3, 4) if i.v3.as_ref().is_some_and(|v| v.version() >= 1) => {
                let r = i.v3.as_mut().unwrap().keep(c.args[0], c.buf);
                (r, if r == 0 { copy_charge(c.buf.len()) } else { 0 })
            }
            (SLOT3, 5 | 6) if i.v3.as_ref().is_some_and(|v| v.version() >= 1) => {
                let v = i.v3.as_mut().unwrap();
                let [at, len, out, max, ..] = c.args;
                let list = (len >= 1).then(|| ram_range(mem.ram_len(), at, len as usize)).flatten().and_then(|_| mem.read(at, len as usize));
                match list {
                    None => (terse_core::ERR_BUFFER, 0),
                    Some(list) => {
                        if c.function == 6 {
                            v.submit(&list);
                        }
                        let mut records = vec![0; max as usize * terse_core::vector3_v1::RECORD];
                        let m = v.measure(&list, &mut records, max as usize);
                        mem.write(out, &records);
                        (m.written, copy_charge(list.len()) + copy_charge(records.len()) + m.work)
                    }
                }
            }
            // The style and persistence are device 3's (SPEC §vector3d.calls).
            (3 | SLOT3, 2) => (i.v.set_style(c.args[0]), 0),
            (3 | SLOT3, 3) => (i.v.set_persistence(c.args[0]), 0),
            (3, 4) => (i.v.set_fill(c.args[0]), 0),
            _ => (ERR_UNKNOWN, 0),
        };
        Reply { a0, a1: None, charge }
    }

    fn begin(&mut self, _: u32, _: &Begin, _: &mut dyn Mem) -> Inputs {
        Inputs::default()
    }

    fn end(&mut self, _: u32, _: u32, _: bool) {}

    fn state(&self, instance: u32, slot: u8) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some(i) = self.inst.get(&instance) {
            match slot {
                3 => i.v.write_state(&mut out),
                _ => {
                    if let Some(v3) = &i.v3 {
                        v3.write_state(&mut out);
                    }
                }
            }
        }
        out
    }

    fn restore(&mut self, instance: u32, slot: u8, bytes: &[u8]) -> Option<usize> {
        let i = self.inst.get_mut(&instance)?;
        let mut r = terse_core::snapshot::Reader::new(bytes);
        match slot {
            3 => {
                let mut v = Vector::default();
                v.restore(&mut r).ok()?;
                // Without device 3 the fill mode and the 2D list cannot be set.
                if !i.lists2 && (!v.fill() || !v.list().is_empty()) {
                    return None;
                }
                let n = r.position();
                let mut again = Vec::new();
                v.write_state(&mut again);
                (again == bytes[..n]).then_some(())?;
                i.v = v;
                Some(n)
            }
            _ => {
                let v3 = i.v3.as_mut()?;
                let mut v = Vector3::new(v3.version(), SCREEN);
                v.restore(&mut r).ok()?;
                *v3 = v;
                Some(r.position())
            }
        }
    }

    fn get(&mut self, instance: u32, name: &str) -> Option<Vec<u8>> {
        let i = self.inst.get(&instance)?;
        match name {
            property::OUTLINES => Some(vec![i.outlines() as u8]),
            property::LIST3 => Some(i.v3.as_ref().map_or(Vec::new(), |v| v.list().to_vec())),
            property::LIST2 => {
                let mut out = Vec::new();
                i.v.write_state(&mut out);
                Some(out)
            }
            _ => None,
        }
    }

    fn set(&mut self, instance: u32, name: &str, value: &[u8]) {
        let Some(i) = self.inst.get_mut(&instance) else { return };
        match name {
            property::EYE if value.len() == 8 => {
                let f = |k: usize| f32::from_le_bytes(value[k..k + 4].try_into().unwrap());
                i.eye = (f(0), f(4));
            }
            property::VIEW => i.view = decode_view(value),
            property::CAPS => i.caps = decode_caps(value),
            property::LIGHT => i.light = value.first().is_some_and(|&v| v != 0),
            _ => {}
        }
    }

    fn present(&mut self, instance: u32, p: &Present, session: &Session) -> PresentOut {
        let Some(i) = self.inst.get_mut(&instance) else { return PresentOut::default() };
        if !self.presents {
            return PresentOut::default();
        }
        // Still drawing an earlier picture: the layers hold the one told
        // last, and this one is asked again at the next PRESENT.
        if p.late && i.layers.ready().is_none() {
            return PresentOut::default();
        }
        let mut jobs = Vec::new();
        for (k, slot, on) in [(0, 3u8, i.lists2 && self.slots.contains(&3)), (1, SLOT3, i.v3.is_some())] {
            if on {
                jobs.push(i.lists(k, slot));
            }
        }
        let at = Place { dir: session.dir().to_path_buf(), instance, double: session.late() };
        let l = i.layers.wait();
        let todo = l.from.as_ref().is_none_or(|(j, picture, screen)| *j != jobs || *picture != p.picture || *screen != p.screen);
        if !p.late {
            if todo {
                draw_all(l, p, &at, jobs);
            }
            return told(l, p.number);
        }
        // The picture finished before is told; this one is drawn in the
        // background.
        let out = told(l, p.number);
        if todo {
            let p = *p;
            i.layers.run(move |l| draw_all(l, &p, &at, jobs));
        }
        out
    }
}

fn main() -> std::process::ExitCode {
    terse_bus::driver::run(&mut VectorDriver { presents: false, slots: Vec::new(), inst: HashMap::new() }, "terse-dev-vector")
}
