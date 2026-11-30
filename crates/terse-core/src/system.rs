//! Device 1, System (SPEC §events, §controllers): events, the frame counter, the clock,
//! random bytes and controllers.

use std::collections::VecDeque;

pub const QUEUE_CAPACITY: usize = 64;
/// Screen size in screen units (SPEC §screen).
/// Minimum (and default) screen size in screen units (SPEC §screen).
pub const SCREEN_WIDTH: u16 = 640;
pub const SCREEN_HEIGHT: u16 = 480;
/// Maximum screen size a host may grant via `--hint screen=<W>x<H>`.
pub const MAX_SCREEN_WIDTH: u16 = 1024;
pub const MAX_SCREEN_HEIGHT: u16 = 768;
/// Number of game controllers (SPEC §controllers).
pub const CONTROLLERS: usize = 4;

/// One input event (SPEC §events): a type byte and three parameter bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: u8,
    pub a: u8,
    pub b: u8,
    pub c: u8,
}

pub mod modifiers {
    pub const SHIFT: u8 = 1 << 0;
    pub const CONTROL: u8 = 1 << 1;
    pub const ALT: u8 = 1 << 2;
    pub const META: u8 = 1 << 3;
}

pub mod buttons {
    pub const PRIMARY: u8 = 1 << 0;
    pub const SECONDARY: u8 = 1 << 1;
    pub const MIDDLE: u8 = 1 << 2;
}

impl Event {
    pub const KEY_DOWN: u8 = 0x01;
    pub const KEY_UP: u8 = 0x02;
    pub const TEXT: u8 = 0x03;
    pub const POINTER: u8 = 0x04;
    pub const CONTENT_DONE: u8 = 0x05;
    pub const WHEEL: u8 = 0x06;
    pub const FEEDS_UPDATED: u8 = 0x07;
    pub const PAGE_LAID_OUT: u8 = 0x08;
    pub const PAGE_ANCHOR: u8 = 0x09;
    pub const MACHINE_CHANGED: u8 = 0x0A;
    pub const HOME: u8 = 0x0B;
    pub const MACHINE_PRESSED: u8 = 0x0C;
    pub const PAGE_LOCATED: u8 = 0x0D;
    pub const PAGE_LOCATED_Y: u8 = 0x0E;
    pub const OPEN_REQUESTED: u8 = 0x0F;
    pub const SNAPSHOT_DONE: u8 = 0x10;

    /// `key` is a USB HID keyboard usage ID.
    pub fn key_down(key: u8, modifiers: u8) -> Self {
        Event { kind: Self::KEY_DOWN, a: key, b: modifiers, c: 0 }
    }

    pub fn key_up(key: u8, modifiers: u8) -> Self {
        Event { kind: Self::KEY_UP, a: key, b: modifiers, c: 0 }
    }

    pub fn text(ch: char) -> Self {
        let v = ch as u32;
        Event { kind: Self::TEXT, a: v as u8, b: (v >> 8) as u8, c: (v >> 16) as u8 }
    }

    /// A pointer position in screen units (SPEC §events, §screen), clamped to 0-639 and
    /// 0-479, and the button bits (`buttons::*`).
    pub fn pointer(x: u16, y: u16, buttons: u8) -> Self {
        Self::pointer_in(x, y, SCREEN_WIDTH, SCREEN_HEIGHT, buttons)
    }

    /// A pointer position in a screen of `width × height` units (up to 1024 × 768).
    /// Bit 6 of `c` carries bit 9 of `y` (0 for all y < 512, backwards-compatible).
    pub fn pointer_in(x: u16, y: u16, width: u16, height: u16, buttons: u8) -> Self {
        let w = width.clamp(1, MAX_SCREEN_WIDTH);
        let h = height.clamp(1, MAX_SCREEN_HEIGHT);
        let (x, y) = (x.min(w - 1), y.min(h - 1));
        let c = (x >> 8) as u8 & 0x03
            | ((y >> 8) as u8 & 0x01) << 2
            | (buttons & 0x07) << 3
            | ((y >> 9) as u8 & 0x01) << 6;
        Event { kind: Self::POINTER, a: x as u8, b: y as u8, c }
    }

    /// The position and buttons of a pointer event (the inverse of `pointer`/`pointer_in`).
    pub fn pointer_parts(&self) -> (u16, u16, u8) {
        let x = self.a as u16 | ((self.c & 0x03) as u16) << 8;
        let y = self.b as u16 | ((self.c >> 2 & 0x01) as u16) << 8 | ((self.c >> 6 & 0x01) as u16) << 9;
        (x, y, self.c >> 3 & 0x07)
    }

    /// Wheel steps; positive is down (towards later content) and right.
    pub fn wheel(vertical: i8, horizontal: i8) -> Self {
        Event { kind: Self::WHEEL, a: vertical as u8, b: horizontal as u8, c: 0 }
    }

    /// The host stored new feed entries since the previous frame (SPEC §content.events, §content.feeds).
    pub fn feeds_updated() -> Self {
        Event { kind: Self::FEEDS_UPDATED, a: 0, b: 0, c: 0 }
    }

    /// The page's height in screen units (SPEC §page.events), at most 24 bits.
    pub fn page_laid_out(height: u32) -> Self {
        let h = height.min(0xFF_FFFF);
        Event { kind: Self::PAGE_LAID_OUT, a: h as u8, b: (h >> 8) as u8, c: (h >> 16) as u8 }
    }

    /// A pointer button was pressed over text or a figure with anchor `id`
    /// (SPEC §page.events): the buttons (`buttons::*`) in bits 3-5 of `c`, as in a
    /// pointer event; the other bits zero.
    pub fn page_anchor(id: u16, buttons: u8) -> Self {
        Event { kind: Self::PAGE_ANCHOR, a: id as u8, b: (id >> 8) as u8, c: (buttons & 0x07) << 3 }
    }

    /// The buttons of a page anchor event (the inverse of `page_anchor`).
    pub fn anchor_buttons(&self) -> u8 {
        self.c >> 3 & 0x07
    }

    /// The answer to a `locate` of anchor `id` (SPEC §page.events), as the pair of
    /// events that carries it: the anchor and the line's height (at most
    /// 255), then its y (at most 24 bits). `None`: the document has no such
    /// anchor (height 0, y FFFFFFh).
    pub fn page_located(id: u16, at: Option<(u32, u32)>) -> [Self; 2] {
        let (y, h) = at.map_or((0xFF_FFFF, 0), |(y, h)| (y.min(0xFF_FFFF), h.min(255)));
        [
            Event { kind: Self::PAGE_LOCATED, a: id as u8, b: (id >> 8) as u8, c: h as u8 },
            Event { kind: Self::PAGE_LOCATED_Y, a: y as u8, b: (y >> 8) as u8, c: (y >> 16) as u8 },
        ]
    }

    /// Machine `handle` is now in `state` (SPEC §machines.input), for the shell.
    pub fn machine_changed(handle: u8, state: u8) -> Self {
        Event { kind: Self::MACHINE_CHANGED, a: handle, b: state, c: 0 }
    }

    /// The host's home key was pressed (SPEC §machines.input). Also the host's input
    /// to [`crate::System`] for that key.
    pub fn home() -> Self {
        Event { kind: Self::HOME, a: 0, b: 0, c: 0 }
    }

    /// A window key the host keeps for the shell (SPEC §machines.input): the
    /// home key's event with the key's usage and modifiers.
    pub fn home_key(usage: u8, modifiers: u8) -> Self {
        Event { kind: Self::HOME, a: usage, b: modifiers, c: 0 }
    }

    /// A pointer button was pressed over machine `handle`'s picture (SPEC §machines.input).
    pub fn machine_pressed(handle: u8, buttons: u8) -> Self {
        Event { kind: Self::MACHINE_PRESSED, a: handle, b: buttons & 0x07, c: 0 }
    }

    /// Machine `handle` asked the shell to open something (SPEC §machines.input).
    pub fn open_requested(handle: u8) -> Self {
        Event { kind: Self::OPEN_REQUESTED, a: handle, b: 0, c: 0 }
    }

    /// The snapshot for `slot` was stored (status 1) or not (3) (SPEC §machines.input).
    pub fn snapshot_done(slot: u8, status: u8) -> Self {
        Event { kind: Self::SNAPSHOT_DONE, a: slot, b: status, c: 0 }
    }

    /// A content request finished (SPEC §content.submit).
    pub fn content_done(handle: u8, status: u8) -> Self {
        Event { kind: Self::CONTENT_DONE, a: handle, b: status, c: 0 }
    }
}

/// One game controller's state for a frame (SPEC §controllers).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controller {
    pub connected: bool,
    /// Byte 1 in bits 0-7 (`pad::UP` …) and byte 2 in bits 8-15
    /// (`pad::L1` …).
    pub buttons: u16,
    /// Sticks, x then y; −127 is left or up, 127 right or down (−128 reads as −127).
    pub left: (i8, i8),
    pub right: (i8, i8),
}

/// Controller button bits for `Controller::buttons` (SPEC §controllers, bytes 1 and 2).
pub mod pad {
    pub const UP: u16 = 1 << 0;
    pub const DOWN: u16 = 1 << 1;
    pub const LEFT: u16 = 1 << 2;
    pub const RIGHT: u16 = 1 << 3;
    pub const A: u16 = 1 << 4;
    pub const B: u16 = 1 << 5;
    pub const X: u16 = 1 << 6;
    pub const Y: u16 = 1 << 7;
    pub const L1: u16 = 1 << 8;
    pub const R1: u16 = 1 << 9;
    pub const L2: u16 = 1 << 10;
    pub const R2: u16 = 1 << 11;
    pub const SELECT: u16 = 1 << 12;
    pub const START: u16 = 1 << 13;
    pub const L3: u16 = 1 << 14;
    pub const R3: u16 = 1 << 15;
}

impl Controller {
    /// The eight bytes the `controller` call writes; all zero when not connected.
    pub fn bytes(&self) -> [u8; 8] {
        if !self.connected {
            return [0; 8];
        }
        let axis = |v: i8| v.max(-127) as u8;
        let [lo, hi] = self.buttons.to_le_bytes();
        [1, lo, hi, axis(self.left.0), axis(self.left.1), axis(self.right.0), axis(self.right.1), 0]
    }
}

pub struct System {
    queue: VecDeque<Event>,
    frame: u32,
    time: u32,
    random: Vec<u8>,
    random_used: usize,
    /// Controller bytes latched for this frame (SPEC §controllers).
    controllers: [[u8; 8]; CONTROLLERS],
}

impl Default for System {
    fn default() -> Self {
        System {
            queue: VecDeque::new(),
            frame: 0,
            time: 0,
            random: Vec::new(),
            random_used: 0,
            controllers: [[0; 8]; CONTROLLERS],
        }
    }
}

impl System {
    /// Appends an event; returns false if it was dropped because the queue is full.
    pub fn push_event(&mut self, event: Event) -> bool {
        if self.queue.len() >= QUEUE_CAPACITY {
            return false;
        }
        self.queue.push_back(event);
        true
    }

    /// Removes and returns the event at the head of the queue.
    pub fn pop_event(&mut self) -> Option<Event> {
        self.queue.pop_front()
    }

    /// Latches the clock, this frame's random bytes and the controllers
    /// (SPEC §frames step 1).
    pub fn latch(&mut self, unix_time: u32, random: &[u8], controllers: &[Controller; CONTROLLERS]) {
        self.controllers = controllers.map(|c| c.bytes());
        self.time = unix_time;
        self.random.clear();
        self.random.extend_from_slice(random);
        self.random_used = 0;
    }

    /// Fills `out` with the next of this frame's random bytes; once the
    /// host's bytes are used up, with zeros.
    pub fn random(&mut self, out: &mut [u8]) {
        let from = self.random_used.min(self.random.len());
        let n = out.len().min(self.random.len() - from);
        out[..n].copy_from_slice(&self.random[from..from + n]);
        out[n..].fill(0);
        self.random_used += out.len();
    }

    /// Random bytes consumed this frame (never more than were supplied).
    pub fn random_used(&self) -> usize {
        self.random_used.min(self.random.len())
    }

    /// Controller `n`'s eight bytes for this frame (SPEC §controllers); zeros for a
    /// controller that is not connected or does not exist.
    pub fn controller(&self, n: u32) -> [u8; 8] {
        self.controllers.get(n as usize).copied().unwrap_or([0; 8])
    }

    pub fn end_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }

    pub fn queue(&self) -> impl ExactSizeIterator<Item = &Event> {
        self.queue.iter()
    }

    pub fn frame(&self) -> u32 {
        self.frame
    }

    /// The Unix time latched at the start of the frame.
    pub fn time(&self) -> u32 {
        self.time
    }

    /// The frame counter, then the system section as `write_state` wrote
    /// it (STATE.md 4).
    pub fn restore(&mut self, frame: u32, r: &mut crate::snapshot::Reader) -> Result<(), crate::snapshot::RestoreError> {
        self.frame = frame;
        self.time = r.u32()?;
        let n = r.u8()? as usize;
        if n > QUEUE_CAPACITY {
            return Err(crate::snapshot::bad("event queue"));
        }
        for _ in 0..n {
            let [kind, a, b, c] = r.array()?;
            self.queue.push_back(Event { kind, a, b, c });
        }
        for c in &mut self.controllers {
            *c = r.array()?;
        }
        Ok(())
    }

    /// The latches and the event queue (STATE.md, system section). This
    /// frame's random bytes are an input consumed within the frame and are
    /// not included.
    pub fn write_state(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.time.to_le_bytes());
        out.push(self.queue.len() as u8);
        for e in &self.queue {
            out.extend_from_slice(&[e.kind, e.a, e.b, e.c]);
        }
        for c in &self.controllers {
            out.extend_from_slice(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_head_and_remove() {
        let mut s = System::default();
        assert_eq!(s.pop_event(), None);
        s.push_event(Event::key_down(0x29, modifiers::SHIFT));
        s.push_event(Event::text('你'));
        assert_eq!(s.pop_event(), Some(Event { kind: 1, a: 0x29, b: 1, c: 0 }));
        let cp = '你' as u32;
        assert_eq!(s.pop_event(), Some(Event { kind: 3, a: cp as u8, b: (cp >> 8) as u8, c: 0 }));
        assert_eq!(s.pop_event(), None);
    }

    #[test]
    fn text_event_above_bmp() {
        let e = Event::text('😀'); // U+1F600
        assert_eq!((e.a, e.b, e.c), (0x00, 0xF6, 0x01));
    }

    #[test]
    fn queue_overflow_drops_new_events() {
        let mut s = System::default();
        for i in 0..QUEUE_CAPACITY {
            assert!(s.push_event(Event::key_down(i as u8, 0)));
        }
        assert!(!s.push_event(Event::key_down(0xEE, 0)));
        assert_eq!(s.queue().len(), QUEUE_CAPACITY);
        assert_eq!(s.queue().last().unwrap().a, (QUEUE_CAPACITY - 1) as u8);
        assert_eq!(s.pop_event().unwrap().a, 0, "head is the oldest event");
    }

    #[test]
    fn counters_time_and_random() {
        let mut s = System::default();
        s.latch(0x1234_5678, &[0xAB, 0xCD, 0xEF], &Default::default());
        s.end_frame();
        s.end_frame();
        assert_eq!((s.frame(), s.time()), (2, 0x1234_5678));
        let mut b = [9; 2];
        s.random(&mut b);
        assert_eq!(b, [0xAB, 0xCD]);
        let mut b = [9; 3];
        s.random(&mut b);
        assert_eq!(b, [0xEF, 0, 0], "zeros once the host's bytes are used up");
        assert_eq!(s.random_used(), 3);
        s.latch(0, &[], &Default::default());
        assert_eq!(s.random_used(), 0);
    }

    #[test]
    fn pointer_packing_at_the_extremes() {
        let cases = [
            ((0, 0, 0), (0x00, 0x00, 0x00)),
            ((639, 479, 0b111), (0x7F, 0xDF, 0x02 | 0x04 | 0x38)),
            ((256, 256, buttons::PRIMARY), (0x00, 0x00, 0x01 | 0x04 | 0x08)),
            ((255, 255, buttons::MIDDLE), (0xFF, 0xFF, 0x20)),
            ((512, 0, buttons::SECONDARY), (0x00, 0x00, 0x02 | 0x10)),
            ((767, 300, 0), (0x7F, 0x2C, 0x02 | 0x04)), // x clamped to 639
            ((u16::MAX, u16::MAX, 0xFF), (0x7F, 0xDF, 0x02 | 0x04 | 0x38)),
        ];
        for ((x, y, b), (a, bb, c)) in cases {
            let e = Event::pointer(x, y, b);
            assert_eq!((e.kind, e.a, e.b, e.c), (Event::POINTER, a, bb, c), "({x}, {y}, {b})");
            assert_eq!(e.pointer_parts(), (x.min(639), y.min(479), b & 7));
        }
    }

    /// SPEC §events, §page.events: a page anchor event carries the buttons in bits 3-5 of
    /// `c`, the same bits as a pointer event; bits 0-2 and 6-7 are zero
    /// (and a pointer event's bits 6-7 are zero too).
    #[test]
    fn anchor_buttons_are_pointer_bits() {
        for b in 0..=0xFFu8 {
            let e = Event::page_anchor(0xBEEF, b);
            assert_eq!((e.kind, e.a, e.b), (Event::PAGE_ANCHOR, 0xEF, 0xBE));
            assert_eq!(e.c, Event::pointer(0, 0, b).c, "buttons {b:#x}");
            assert_eq!(e.c & !0x38, 0);
            assert_eq!(e.anchor_buttons(), b & 7);
            assert_eq!(Event::pointer(639, 479, b).c & 0xC0, 0);
        }
        assert_eq!(Event::page_anchor(1, buttons::SECONDARY).c, 0x10);
    }

    #[test]
    fn wheel_and_feeds_updated() {
        let e = Event::wheel(-3, 1);
        assert_eq!((e.kind, e.a, e.b, e.c), (0x06, 0xFD, 0x01, 0));
        let e = Event::wheel(127, -128);
        assert_eq!((e.a, e.b), (0x7F, 0x80));
        let e = Event::feeds_updated();
        assert_eq!((e.kind, e.a, e.b, e.c), (0x07, 0, 0, 0));
    }

    #[test]
    fn controllers_are_latched_per_frame() {
        let mut s = System::default();
        let mut pads = [Controller::default(); CONTROLLERS];
        pads[0] = Controller { connected: true, buttons: pad::UP | pad::A | pad::START, left: (-128, 127), right: (5, -5) };
        pads[2] = Controller { connected: true, buttons: 0xFFFF, left: (0, 0), right: (0, 0) };
        pads[3] = Controller { connected: false, buttons: 0xFFFF, left: (9, 9), right: (9, 9) };
        s.latch(0, &[], &pads);
        assert_eq!(s.controller(0), [1, 0x11, 0x20, 0x81, 0x7F, 5, 0xFB, 0]);
        assert_eq!(s.controller(2), [1, 0xFF, 0xFF, 0, 0, 0, 0, 0]);
        assert_eq!(s.controller(1), [0; 8]);
        assert_eq!(s.controller(3), [0; 8], "not connected, whatever the rest");
        assert_eq!(s.controller(4), [0; 8]);
        assert_eq!(s.controller(u32::MAX), [0; 8]);
        // The host's state changes within the frame: nothing changes until
        // the next latch.
        pads[0].buttons = pad::DOWN;
        assert_eq!(s.controller(0)[1], 0x11);
        s.latch(0, &[], &pads);
        assert_eq!(s.controller(0)[1], 0x02);
    }
}
