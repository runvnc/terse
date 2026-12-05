//! The device bus in the browser (DEVICES.md, "In the browser"): the core
//! (terse-core's machines, the budget, the frame loop, the System and
//! Machines devices, the event queue) in one Web Worker, and each driver in
//! a Web Worker of its own, speaking DEVICES.md's messages over a
//! SharedArrayBuffer (`site-files/try-bus.js`). The same Rust runs in the
//! tests on threads ([`local`]).
//!
//! - [`core`]: terse-core's `Devices` over the drivers;
//! - [`host`]: the system on the bus, its frames, its input, what it shows
//!   and the pictures it asks the drivers for;
//! - [`terminal`], [`vector`], [`page`], [`sound`], [`content`]: the
//!   reference devices as drivers, each drawing its own layers as drawing
//!   commands that its worker plays on an OffscreenCanvas;
//! - [`exports`]: the WebAssembly modules' functions (one module for the
//!   core, one for each driver: cargo features).

pub mod content;
pub mod core;
pub mod host;
pub mod local;
pub mod page;
pub mod sound;
pub mod terminal;
pub mod vector;

#[cfg(target_arch = "wasm32")]
pub mod exports;


use std::collections::HashMap;

use terse_proto::device::Present;

use crate::draw::Ops;

/// A property of the browser's core, besides DEVICES.md 7.2's: the page's
/// look (u8 3D fill, u8 afterglow), for the vector display.
pub mod prop {
    pub const LOOK: &str = "core.look";
}

/// Layer flags for the page's script.
pub mod layer_flags {
    /// Lines are drawn as the phosphor style draws them (with a glow, added).
    pub const PHOSPHOR: u8 = 1;
    /// What was drawn fades instead of being cleared (the afterglow).
    pub const FADE: u8 = 2;
}

/// One layer drawn for a picture: what the driver's worker plays on the
/// layer's OffscreenCanvas.
pub struct Drawn {
    pub instance: u32,
    pub slot: u8,
    pub id: u8,
    pub z: u8,
    pub flags: u8,
    pub persistence: u8,
    pub number: u16,
    pub picture: (u32, u32),
    pub screen: (f32, f32, f32, f32),
    /// The screen in units.
    pub units: (u16, u16),
    /// Drawing commands (`draw` module), up to and with `02`.
    pub ops: Vec<u8>,
}

/// What a driver has drawn for its worker to play, and what each layer
/// showed last (a layer that would show the same again is not drawn).
#[derive(Default)]
pub struct Pictures {
    /// What PRESENT asked for and is not drawn yet, by instance (the
    /// newest only): a driver replies at once and draws afterwards, when
    /// its worker is idle (DEVICES.md 7, "Pictures drawn in the background").
    pub asked: Vec<(u32, Present)>,
    pub pending: Vec<Drawn>,
    last: HashMap<(u32, u8, u8), (Vec<u8>, (u32, u32), u8)>,
}

impl Pictures {
    /// The layer `(slot, id)` of `instance` for `p`, from `ops` (without
    /// its end). A layer whose picture is what it was is left alone, but
    /// one that fades.
    #[allow(clippy::too_many_arguments)]
    pub fn layer(&mut self, instance: u32, slot: u8, id: u8, z: u8, flags: u8, persistence: u8, p: &Present, units: (u16, u16), mut ops: Ops) {
        ops.op(crate::draw::END);
        let key = (instance, slot, id);
        let fades = flags & layer_flags::FADE != 0;
        if !fades && self.last.get(&key).is_some_and(|(o, pic, f)| *o == ops.buf && *pic == p.picture && *f == flags) {
            return;
        }
        self.last.insert(key, (ops.buf.clone(), p.picture, flags));
        self.pending.retain(|d| (d.instance, d.slot, d.id) != key);
        self.pending.push(Drawn { instance, slot, id, z, flags, persistence, number: p.number, picture: p.picture, screen: p.screen, units, ops: ops.buf });
    }

    /// Forgets an instance's layers.
    pub fn close(&mut self, instance: u32) {
        self.last.retain(|k, _| k.0 != instance);
        self.pending.retain(|d| d.instance != instance);
        self.asked.retain(|a| a.0 != instance);
    }

    /// PRESENT for `instance`: kept to draw afterwards (an earlier one not
    /// drawn yet is dropped).
    pub fn ask(&mut self, instance: u32, p: &Present) {
        self.asked.retain(|a| a.0 != instance);
        self.asked.push((instance, *p));
    }

    /// The pictures drawn since the last call, for the worker (`twd_draws`):
    /// a count (u32), then each: instance (u32), slot, id, z, flags,
    /// persistence (u8 each), number (u16), picture width and height
    /// (u16 each), the screen in it (4 f32), its units (2 u16), the
    /// commands (u32 length and bytes).
    pub fn take(&mut self) -> Vec<u8> {
        let mut out = (self.pending.len() as u32).to_le_bytes().to_vec();
        for d in self.pending.drain(..) {
            out.extend(d.instance.to_le_bytes());
            out.extend([d.slot, d.id, d.z, d.flags, d.persistence]);
            out.extend(d.number.to_le_bytes());
            out.extend((d.picture.0 as u16).to_le_bytes());
            out.extend((d.picture.1 as u16).to_le_bytes());
            for v in [d.screen.0, d.screen.1, d.screen.2, d.screen.3] {
                out.extend(v.to_le_bytes());
            }
            out.extend(d.units.0.to_le_bytes());
            out.extend(d.units.1.to_le_bytes());
            out.extend((d.ops.len() as u32).to_le_bytes());
            out.extend_from_slice(&d.ops);
        }
        out
    }
}

