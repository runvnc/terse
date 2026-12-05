//! The 2D and 3D vector displays (SPEC §vector, slot 3; §vector3d, slot 9,
//! version 1) as one browser driver, as `terse-dev-vector` serves them
//! (device 9's style and persistence are device 3's): per machine,
//! terse-core's `Vector` and `Vector3`, and two layers drawn as the page
//! draws them in one module: the 2D list (z 30) and the 3D list seen from
//! the core's eye (z 35: its filled faces and its lines, the lines left
//! to the core where Surfaces or the shell's scene are in effect). In the
//! phosphor style its lines glow and what was drawn fades (the afterglow).

use std::collections::HashMap;

use terse_core::content::ram_range;
use terse_core::machine::copy_charge;
use terse_core::vector3::{SceneView, Transform};
use terse_core::{ERR_UNKNOWN, Vector, Vector3};
use terse_proto::device::{Begin, CallIn, Device, Inputs, Mem, Present, PresentOut, Reply, Session};
use terse_proto::{DeviceInfo, LayerDecl, Open, SlotInfo, info_flags, property, z};

use super::{Pictures, layer_flags, prop};
use crate::draw::{self, Ops, Three};

const SLOT3: u8 = terse_core::vector3::SLOT;
const FULL_CAPS: (u64, f64) = (terse_core::vector::INK_CAP, terse_core::vector3::INK_CAP);

struct Inst {
    v: Vector,
    v3: Option<Vector3>,
    lists2: bool,
    screen: (u16, u16),
    eye: (f32, f32),
    view: SceneView,
    caps: (u64, f64),
    light: bool,
    /// The page's look: 3D fill, afterglow.
    fill: bool,
    trails: bool,
}

impl Inst {
    fn outlines(&self) -> bool {
        self.v.outlined() || self.v.phosphor()
    }
}

#[derive(Default)]
pub struct VectorDriver {
    slots: Vec<u8>,
    inst: HashMap<u32, Inst>,
    pub pictures: Pictures,
}

/// The ink caps from `core.caps`.
fn decode_caps(b: &[u8]) -> (u64, f64) {
    if b.len() != 16 {
        return FULL_CAPS;
    }
    let c2 = u64::from_le_bytes(b[..8].try_into().unwrap());
    let c3 = f64::from_le_bytes(b[8..].try_into().unwrap());
    (c2.min(FULL_CAPS.0), if c3.is_nan() { FULL_CAPS.1 } else { c3.clamp(0.0, FULL_CAPS.1) })
}

/// The view of the shell's scene from `core.view`.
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
        self.slots = session.hello.slots.clone();
        let presents = session.presents();
        let layer = |z| if presents { vec![LayerDecl { id: 0, z }] } else { Vec::new() };
        DeviceInfo {
            name: "terse-web vector".into(),
            flags: info_flags::DRAWS_LATE,
            native: (0, 0),
            slots: vec![
                SlotInfo { slot: 3, version: 0, layers: layer(z::VECTOR), table: terse_proto::tables::vector2() },
                SlotInfo { slot: SLOT3, version: 1, layers: layer(z::VECTOR3), table: terse_proto::tables::vector3() },
            ]
            .into_iter()
            .filter(|s| session.asks(s.slot))
            .collect(),
            publishes: vec![property::OUTLINES.into(), property::LIST3.into(), property::LIST2.into()],
            subscribes: vec![property::EYE.into(), property::VIEW.into(), property::CAPS.into(), property::LIGHT.into(), prop::LOOK.into()],
            ..Default::default()
        }
    }

    fn open(&mut self, instance: u32, open: &Open, _: &Session) -> Result<(), String> {
        if open.lists(SLOT3) && !self.slots.contains(&3) {
            return Err("device 9 needs this driver to serve device 3 too (SPEC §vector3d.calls)".into());
        }
        let screen = open.screen.unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
        let inst = Inst {
            v: Vector::default(),
            v3: open.listed.iter().find(|l| l.0 == SLOT3).map(|l| Vector3::new(l.1, screen)),
            lists2: open.lists(3),
            screen,
            eye: (0.0, 0.0),
            view: SceneView::LISTED,
            caps: FULL_CAPS,
            light: false,
            fill: true,
            trails: true,
        };
        self.pictures.close(instance);
        self.inst.insert(instance, inst);
        Ok(())
    }

    fn close(&mut self, instance: u32) {
        self.inst.remove(&instance);
        self.pictures.close(instance);
    }

    fn reset(&mut self, instance: u32) {
        if let Some(i) = self.inst.get_mut(&instance) {
            i.v = Vector::default();
            i.v3 = i.v3.as_ref().map(|v| Vector3::new(v.version(), i.screen));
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
                if !i.lists2 && (!v.fill() || !v.list().is_empty()) {
                    return None;
                }
                i.v = v;
            }
            _ => {
                let v3 = i.v3.as_mut()?;
                v3.restore(&mut r).ok()?;
            }
        }
        Some(r.position())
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
            prop::LOOK => {
                i.fill = value.first().is_none_or(|&v| v != 0);
                i.trails = value.get(1).is_none_or(|&v| v != 0);
            }
            _ => {}
        }
    }

    fn present(&mut self, instance: u32, p: &Present, _: &Session) -> PresentOut {
        self.pictures.ask(instance, p);
        PresentOut::default()
    }
}

impl VectorDriver {
    /// Draws what PRESENT asked for since the last call (its worker calls
    /// it when idle); the layers are then in `pictures`.
    pub fn draw(&mut self) {
        for (instance, p) in std::mem::take(&mut self.pictures.asked) {
            self.draw_one(instance, &p);
        }
    }

    fn draw_one(&mut self, instance: u32, p: &Present) {
        let Some(i) = self.inst.get(&instance) else { return };
        let phosphor = i.v.phosphor();
        let persistence = i.v.persistence();
        let flags = if phosphor { layer_flags::PHOSPHOR | if i.trails && persistence > 0 { layer_flags::FADE } else { 0 } } else { 0 };
        let mut two = Ops::default();
        for s in draw::vector2_shapes(i.lists2.then_some(&i.v), i.caps.0, i.screen, phosphor) {
            draw::primitive(&mut two, &s);
        }
        self.pictures.layer(instance, 3, 0, z::VECTOR, flags, persistence, p, i.screen, two);
        if let Some(v3) = &i.v3 {
            let mut three = Ops::default();
            // In the shell's scene the core draws the 3D lines over its
            // panels (DEVICES.md 7.1).
            if i.view.screens == 0 {
                crate::fill3d::set_enabled(i.fill);
                let t = draw::vector3_shapes(v3.list(), Three::Own, i.caps.1, i.screen, phosphor, i.eye);
                for s in &t.shapes {
                    draw::primitive(&mut three, s);
                }
            }
            self.pictures.layer(instance, SLOT3, 0, z::VECTOR3, flags, persistence, p, i.screen, three);
        }
    }
}
