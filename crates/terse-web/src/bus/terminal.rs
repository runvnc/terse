//! The terminal (SPEC §terminal, slot 2, and full text, slot 10) as a
//! browser driver: per machine, terse-core's `Terminal` for the state, as
//! `terse-dev-terminal` keeps it, and two layers drawn as the page draws
//! them in one module (`draw`): the cell backgrounds (z 10) and the
//! characters and cursor (z 40). It shows the core's status line (a fault)
//! over the bottom row, and in light mode (the phosphor style) leaves the
//! backgrounds out.

use std::collections::HashMap;

use terse_core::machine::{charge, copy_charge};
use terse_core::terminal::CELL_BYTES;
use terse_core::{COLS, ERR_BUFFER, ERR_UNKNOWN, ROWS, Terminal};
use terse_proto::device::{Begin, CallIn, Device, Inputs, Mem, Present, PresentOut, Reply, Session};
use terse_proto::{DeviceInfo, LayerDecl, Open, SlotInfo, info_flags, property, z};

use super::Pictures;
use crate::draw::{self, Ops};

const SLOT: u8 = 2;
const FULL_TEXT: u8 = 10;
const BG: u8 = 0;
const FG: u8 = 1;

struct Inst {
    t: Terminal,
    status: String,
    light: bool,
    screen: (u16, u16),
}

#[derive(Default)]
pub struct TerminalDriver {
    inst: HashMap<u32, Inst>,
    pub pictures: Pictures,
}

impl Device for TerminalDriver {
    fn info(&mut self, session: &Session) -> DeviceInfo {
        let layers = if session.presents() { vec![LayerDecl { id: BG, z: z::TERMINAL_BACKGROUNDS }, LayerDecl { id: FG, z: z::TERMINAL_CHARACTERS }] } else { Vec::new() };
        DeviceInfo {
            name: "terse-web terminal".into(),
            flags: info_flags::DRAWS_LATE,
            native: (0, 0),
            slots: vec![
                SlotInfo { slot: SLOT, version: 0, layers, table: terse_proto::tables::terminal() },
                SlotInfo { slot: FULL_TEXT, version: 0, layers: Vec::new(), table: Vec::new() },
            ]
            .into_iter()
            .filter(|s| session.asks(s.slot))
            .collect(),
            subscribes: vec![property::STATUS.into(), property::LIGHT.into()],
            ..Default::default()
        }
    }

    fn open(&mut self, instance: u32, open: &Open, _: &Session) -> Result<(), String> {
        let full_text = open.listed.iter().any(|&(s, _)| s == FULL_TEXT);
        let screen = open.screen.unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
        // As terse-core's devices compiled in: the grid fills the screen.
        let t = Terminal::with_size(screen.0 as usize / 8, screen.1 as usize / 16, full_text);
        self.pictures.close(instance);
        self.inst.insert(instance, Inst { t, status: String::new(), light: false, screen });
        Ok(())
    }

    fn close(&mut self, instance: u32) {
        self.inst.remove(&instance);
        self.pictures.close(instance);
    }

    fn reset(&mut self, instance: u32) {
        if let Some(i) = self.inst.get_mut(&instance) {
            i.t = Terminal::with_size(i.t.cols(), i.t.rows(), i.t.full_text());
        }
    }

    fn call(&mut self, instance: u32, c: &CallIn, mem: &mut dyn Mem) -> Reply {
        let Some(i) = self.inst.get_mut(&instance) else { return Reply { a0: ERR_UNKNOWN, ..Default::default() } };
        let t = &mut i.t;
        let [a0, a1, a2, ..] = c.args;
        let mut units = 0;
        let mut r1 = None;
        let r0 = match c.function {
            0 if c.buf.len() == a1 as usize => {
                t.write(c.buf);
                units = a1 * charge::WRITE_BYTE;
                a1
            }
            0 => ERR_BUFFER,
            1 => {
                if a0 < 0x100 {
                    units = t.command(a0 as u8) * charge::SCROLL_CLEAR;
                }
                0
            }
            2 => {
                t.set_cursor(a0, a1);
                0
            }
            3 => {
                let (col, row) = t.cursor();
                r1 = Some(row as u32);
                col as u32
            }
            4 => {
                let (fg, bg) = t.colors();
                t.set_colours(u8::try_from(a0).unwrap_or(fg), u8::try_from(a1).unwrap_or(bg));
                0
            }
            5 => {
                let (fg, bg) = t.colors();
                r1 = Some(bg as u32);
                fg as u32
            }
            6 if (a0 as usize) < t.cols() * t.rows() && a2 as usize <= t.cols() * t.rows() => {
                let mut out = vec![0; a2 as usize * CELL_BYTES];
                t.cells_read(a0 as usize, &mut out);
                if !out.is_empty() {
                    mem.write(a1, &out);
                }
                units = copy_charge(out.len());
                a2
            }
            7 if (a0 as usize) < t.cols() * t.rows() && c.buf.len() == a2 as usize * CELL_BYTES => {
                t.cells_write(a0 as usize, c.buf);
                units = copy_charge(c.buf.len());
                a2
            }
            8 if a0 < 256 && c.buf.len() == a2 as usize * 3 => {
                t.palette_set(a0 as usize, c.buf);
                units = copy_charge(c.buf.len());
                a2
            }
            6..=8 => ERR_BUFFER,
            9 => {
                r1 = Some(t.rows() as u32);
                t.cols() as u32
            }
            _ => ERR_UNKNOWN,
        };
        Reply { a0: r0, a1: r1, charge: units }
    }

    fn begin(&mut self, _: u32, _: &Begin, _: &mut dyn Mem) -> Inputs {
        Inputs::default()
    }

    fn end(&mut self, _: u32, _: u32, _: bool) {}

    fn state(&self, instance: u32, _: u8) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some(i) = self.inst.get(&instance) {
            i.t.write_state(&mut out);
        }
        out
    }

    fn restore(&mut self, instance: u32, _: u8, bytes: &[u8]) -> Option<usize> {
        let i = self.inst.get_mut(&instance)?;
        let mut t = Terminal::default();
        let mut r = terse_core::snapshot::Reader::new(bytes);
        t.restore(&mut r).ok()?;
        let n = r.position();
        let mut again = Vec::new();
        t.write_state(&mut again);
        (again == bytes[..n]).then_some(())?;
        i.t = t;
        Some(n)
    }

    fn set(&mut self, instance: u32, name: &str, value: &[u8]) {
        let Some(i) = self.inst.get_mut(&instance) else { return };
        match name {
            property::STATUS => i.status = String::from_utf8_lossy(value).into_owned(),
            property::LIGHT => i.light = value.first().is_some_and(|&v| v != 0),
            _ => {}
        }
    }

    fn tables(&self, instance: u32) -> Vec<(u8, Vec<terse_proto::CallEntry>)> {
        match self.inst.get(&instance) {
            Some(i) if (i.t.cols(), i.t.rows()) != (COLS, ROWS) => vec![(SLOT, terse_proto::tables::terminal_for(i.t.cols(), i.t.rows()))],
            _ => Vec::new(),
        }
    }

    fn present(&mut self, instance: u32, p: &Present, _: &Session) -> PresentOut {
        self.pictures.ask(instance, p);
        PresentOut::default()
    }
}

impl TerminalDriver {
    /// Draws what PRESENT asked for since the last call (its worker calls
    /// it when idle); the layers are then in `pictures`.
    pub fn draw(&mut self) {
        for (instance, p) in std::mem::take(&mut self.pictures.asked) {
            self.draw_one(instance, &p);
        }
    }

    fn draw_one(&mut self, instance: u32, p: &Present) {
        let Some(i) = self.inst.get(&instance) else { return };
        let shown = if i.status.is_empty() { std::borrow::Cow::Borrowed(&i.t) } else { std::borrow::Cow::Owned(draw::with_status(i.t.clone(), &i.status)) };
        let mut bg = Ops::default();
        if !i.light {
            draw::terminal_backgrounds(&mut bg, &shown);
        }
        let mut fg = Ops::default();
        draw::terminal_characters(&mut fg, &shown);
        self.pictures.layer(instance, SLOT, BG, z::TERMINAL_BACKGROUNDS, 0, 0, p, i.screen, bg);
        self.pictures.layer(instance, SLOT, FG, z::TERMINAL_CHARACTERS, 0, 0, p, i.screen, fg);
    }
}
