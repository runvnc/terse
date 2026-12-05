//! The call tables of the reference drivers (DEVICES.md 5.1), one place
//! for every driver that serves these devices: the native drivers
//! (`crates/terse-devices`) and the browser's (`crates/terse-web`) give
//! the core the same tables, so a machine is charged and checked the same
//! whichever serves it.

use terse_core::machine::charge;
use terse_core::terminal::CELL_BYTES;
use terse_core::{COLS, ROWS};

use crate::{CallEntry, access, rule};

/// The terminal (slot 2).
pub fn terminal() -> Vec<CallEntry> {
    terminal_for(COLS, ROWS)
}

/// The terminal of a grid of `cols` × `rows` (a machine whose image hints
/// a larger screen, SPEC §image.hints: its grid fills it): `size` and the
/// cells' bounds are the grid's.
pub fn terminal_for(cols: usize, rows: usize) -> Vec<CallEntry> {
    let cells = cols * rows;
    let e = CallEntry::plain;
    vec![
        // write: the whole buffer, at most 4,096 bytes; its length back, 2 per byte.
        e(0).buffer(0, 1, 1, 0, charge::MAX_WRITE, access::READ | access::ROM).batch(rule::ARGUMENT, 1, 0, 0, 0).per_byte(charge::WRITE_BYTE as u16),
        e(1).batch(rule::CONSTANT, 0, 0, 0, 0).charge_when(0, 1, 3, charge::SCROLL_CLEAR),
        e(2).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(3).sets_a1(),
        e(4).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(5).sets_a1(),
        e(6).buffer(1, 2, 4, 0, (cells * CELL_BYTES) as u32, access::WRITE).check(0, cells as u32 - 1),
        e(7).buffer(1, 2, 4, 0, (cells * CELL_BYTES) as u32, access::READ | access::ROM).check(0, cells as u32 - 1).batch(rule::ARGUMENT, 2, 0, 0, 0).per4(),
        e(8).buffer(1, 2, 3, 0, 768, access::READ | access::ROM).check(0, 255).batch(rule::ARGUMENT, 2, 0, 0, 0).per4(),
        e(9).sets_a1().batch(rule::CONSTANT, 0, cols as u32, rows as u32, 0),
    ]
}

/// The 2D vector display (slot 3): `submit` (1 to 16,384 bytes in RAM;
/// both failures 1), `clear`, `style`, `persistence`, `fill`.
pub fn vector2() -> Vec<CallEntry> {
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
pub fn vector3() -> Vec<CallEntry> {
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

/// The content device (slot 4): `submit`, its 52-byte block read and
/// written, in RAM; answered.
pub fn content() -> Vec<CallEntry> {
    vec![CallEntry::plain(0).fixed(0, terse_core::content::BLOCK_LEN as u32, access::READ | access::WRITE).results(0, 0)]
}

/// The sound device (slot 6).
pub fn sound() -> Vec<CallEntry> {
    use terse_core::sound::{CAPS, MAX_LIST, MAX_SAMPLE, SAMPLE_SLOTS, VOICES, WAVE_LEN, WAVES};
    let e = CallEntry::plain;
    vec![
        // submit: 1 to 4,096 bytes in ROM or RAM, else 1; 2 per byte.
        e(0).buffer(0, 1, 1, 1, MAX_LIST as u32, access::READ | access::ROM).results(1, 1).batch(rule::CONSTANT, 0, 0, 0, 0).per_byte(charge::WRITE_BYTE as u16),
        // wave: 64 bytes at a1, slot a0 below 32.
        e(1).fixed(1, WAVE_LEN as u32, access::READ | access::ROM).check(0, WAVES as u32 - 1).batch(rule::CONSTANT, 0, 0, 0, 0).per4(),
        // sample: a2 bytes (0 to 65,536) at a1, slot a0 below 4.
        e(2).buffer(1, 2, 1, 0, MAX_SAMPLE as u32, access::READ | access::ROM).check(0, SAMPLE_SLOTS as u32 - 1).batch(rule::CONSTANT, 0, 0, 0, 0).per4(),
        // info: 16 voices, the capabilities in a1.
        e(3).sets_a1().batch(rule::CONSTANT, 0, VOICES as u32, CAPS, 0),
    ]
}

/// The page (slot 7).
pub fn page() -> Vec<CallEntry> {
    let e = CallEntry::plain;
    vec![
        e(0).buffer(0, 1, 1, 1, terse_core::page::MAX_DOCUMENT as u32, access::READ | access::ROM).results(1, terse_core::ERR_BUFFER).batch(rule::CONSTANT, 0, 0, 0, 0).per4(),
        e(1).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(2).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(3).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(4).batch(rule::CONSTANT, 0, 0, 0, 0),
        e(5),
        e(6).batch(rule::AT_MOST, 0, terse_core::page::LAYERS as u32 - 1, 0, 0),
    ]
}
