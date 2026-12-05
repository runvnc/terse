//! The page (SPEC §page, slot 7) as a browser driver, as `terse-dev-page`
//! keeps it: per machine, terse-core's `Page` for the state and the layout
//! events (height, anchor, located) from terse-core's `PageInput`, laid
//! out between frames with the reference layout (SPEC §page.reference),
//! and one layer (z 20) drawn as the page draws it in one module: its
//! background, then its text in the browser's fonts and its figures.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use terse_core::machine::copy_charge;
use terse_core::page::{Layout, Layouter, Page, PageInput, reference_layout};
use terse_core::{ERR_UNKNOWN, Event};
use terse_proto::device::{Begin, CallIn, Device, Inputs, Mem, Present, PresentOut, Reply, Session};
use terse_proto::{DeviceInfo, EVENT_PAIR, LayerDecl, Open, PosEvent, SlotInfo, info_flags, position, property, z};

use super::Pictures;
use crate::draw::{self, Ops};

const SLOT: u8 = 7;

/// The reference layout, keeping what it laid out for the drawing.
struct KeptLayouter {
    layout: Arc<Layout>,
    shown: Arc<Mutex<Arc<Layout>>>,
}

impl Layouter for KeptLayouter {
    fn layout(&mut self, doc: &[u8], width: u16) -> u32 {
        self.layout = Arc::new(reference_layout(doc, width));
        *self.shown.lock().unwrap() = self.layout.clone();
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

struct Inst {
    page: Page,
    input: PageInput,
    shown: Arc<Mutex<Arc<Layout>>>,
    light: bool,
    screen: (u16, u16),
}

#[derive(Default)]
pub struct PageDriver {
    inst: HashMap<u32, Inst>,
    pub pictures: Pictures,
}

impl Device for PageDriver {
    fn info(&mut self, session: &Session) -> DeviceInfo {
        let layers = if session.presents() { vec![LayerDecl { id: 0, z: z::PAGE }] } else { Vec::new() };
        DeviceInfo {
            name: "terse-web page".into(),
            flags: info_flags::DRAWS_LATE,
            native: (0, 0),
            slots: vec![SlotInfo { slot: SLOT, version: 0, layers, table: terse_proto::tables::page() }],
            subscribes: vec![property::OUTLINES.into(), property::LIGHT.into()],
            ..Default::default()
        }
    }

    fn open(&mut self, instance: u32, open: &Open, _: &Session) -> Result<(), String> {
        let shown: Arc<Mutex<Arc<Layout>>> = Arc::default();
        let layouter = KeptLayouter { layout: Arc::default(), shown: shown.clone() };
        let screen = open.screen.unwrap_or((terse_core::SCREEN_WIDTH, terse_core::SCREEN_HEIGHT));
        self.pictures.close(instance);
        self.inst.insert(instance, Inst { page: Page::default(), input: PageInput::new(Box::new(layouter)), shown, light: false, screen });
        Ok(())
    }

    fn close(&mut self, instance: u32) {
        self.inst.remove(&instance);
        self.pictures.close(instance);
    }

    fn reset(&mut self, instance: u32) {
        if let Some(i) = self.inst.get_mut(&instance) {
            i.page = Page::default();
        }
    }

    fn call(&mut self, instance: u32, c: &CallIn, _: &mut dyn Mem) -> Reply {
        let Some(i) = self.inst.get_mut(&instance) else { return Reply { a0: ERR_UNKNOWN, ..Default::default() } };
        let page = &mut i.page;
        let [a0, a1, a2, a3, a4, ..] = c.args;
        let (r, charge) = match c.function {
            0 => {
                let r = page.submit(c.buf);
                (r, if r == 0 { copy_charge(c.buf.len()) } else { 0 })
            }
            1 => {
                page.clear();
                (0, 0)
            }
            2 => {
                page.set_region(a0, a1, a2, a3);
                (0, 0)
            }
            3 => {
                page.set_scroll(a0);
                (0, 0)
            }
            4 => {
                page.set_background(a0);
                (0, 0)
            }
            5 => (page.locate(a0), 0),
            6 => (page.set_layer(a0, a1, a2, a3, a4), 0),
            _ => (ERR_UNKNOWN, 0),
        };
        Reply { a0: r, a1: None, charge }
    }

    fn begin(&mut self, instance: u32, b: &Begin, _: &mut dyn Mem) -> Inputs {
        let Some(i) = self.inst.get_mut(&instance) else { return Inputs::default() };
        // The last frame's locates are the layouter's now.
        i.page.begin_frame();
        let all = i.input.events(Some(&i.page), b.host);
        let mut next_host = 0;
        let mut events = Vec::new();
        for e in all {
            if next_host < b.host.len() && e == b.host[next_host] {
                next_host += 1;
                continue;
            }
            let (position, index) = if next_host == 0 { (position::BEFORE, 0) } else { (position::AFTER_HOST, next_host as u16 - 1) };
            let flags = if e.kind == Event::PAGE_LOCATED { EVENT_PAIR } else { 0 };
            events.push(PosEvent { event: e, position, flags, index });
        }
        Inputs { charge: 0, record: Vec::new(), events }
    }

    fn end(&mut self, instance: u32, _: u32, _: bool) {
        if let Some(i) = self.inst.get_mut(&instance) {
            i.input.after_frame(Some(&i.page));
        }
    }

    fn state(&self, instance: u32, _: u8) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some(i) = self.inst.get(&instance) {
            i.page.write_state(&mut out);
        }
        out
    }

    fn restore(&mut self, instance: u32, _: u8, bytes: &[u8]) -> Option<usize> {
        let i = self.inst.get_mut(&instance)?;
        let mut p = Page::default();
        let mut r = terse_core::snapshot::Reader::new(bytes);
        p.restore(&mut r).ok()?;
        let n = r.position();
        let mut again = Vec::new();
        p.write_state(&mut again);
        (again == bytes[..n]).then_some(())?;
        i.page = p;
        Some(n)
    }

    fn set(&mut self, instance: u32, name: &str, value: &[u8]) {
        let Some(i) = self.inst.get_mut(&instance) else { return };
        if name == property::LIGHT {
            i.light = value.first().is_some_and(|&v| v != 0);
        }
    }

    fn present(&mut self, instance: u32, p: &Present, _: &Session) -> PresentOut {
        self.pictures.ask(instance, p);
        PresentOut::default()
    }
}

impl PageDriver {
    /// Draws what PRESENT asked for since the last call (its worker calls
    /// it when idle); the layers are then in `pictures`.
    pub fn draw(&mut self) {
        for (instance, p) in std::mem::take(&mut self.pictures.asked) {
            self.draw_one(instance, &p);
        }
    }

    fn draw_one(&mut self, instance: u32, p: &Present) {
        let Some(i) = self.inst.get(&instance) else { return };
        let mut ops = Ops::default();
        let layout = i.shown.lock().unwrap().clone();
        if i.page.region().visible() && i.page.document().is_some() {
            draw::draw_page(&mut ops, &i.page, &layout, i.light);
        }
        self.pictures.layer(instance, SLOT, 0, z::PAGE, 0, 0, p, i.screen, ops);
    }
}
