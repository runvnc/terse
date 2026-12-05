//! Device 9 version 1 (spec/vector3d.md §vector3d.v1): `keep`, `measure`
//! and `submit_measure` from a program, the records to the bit, their
//! charges, what a machine of version 0 sees of them, and the kept lists in
//! a snapshot's round trip (STATE.md 1.11).

mod common;

use terse_core::{DeviceReq, Machine, Snapshot};

const V0: DeviceReq = DeviceReq::new(9, 0);
const V1: DeviceReq = DeviceReq::new(9, 1);

/// The kept list (slot 2): Mark 6 at (16, 0, 0).
const KEPT: [u8; 8] = [0x12, 6, 16, 0, 0, 0, 0, 0];

/// The measured list: Mark 3 at box point (320, 240, 0); a Body 1 of
/// radius 100, 125 units deep; Call 2; a Frame 7 an eighth of a turn about
/// y (between a Push and a Pop); a Ray 5 along z, reach 10,000, 10 thick.
fn list() -> Vec<u8> {
    let mut l = vec![0x12, 3, 0x00, 0x14, 0x00, 0x0F, 0, 0];
    l.extend([0x07, 0x09, 0, 0, 0, 0, 0xD0, 0x07, 0x14, 1, 100, 0, 1, 0x08]);
    l.extend([0x18, 2]);
    l.extend([0x07, 0x0A, 1, 0x00, 0x20, 0x13, 7, 0x08]);
    l.extend([0x15, 5, 0x10, 0x27, 0, 0, 10, 0, 1]);
    l
}

/// The program: the lists copied into RAM (the kept one at +512), then
/// `keep` (2), `measure` (8 records at +2048), `submit_measure` (8 at
/// +3072), `keep` of slot 128, `measure` of 257 records and `device` 9,
/// each result kept from +1024; `measure_call` is the a7 of the measure
/// (an unknown call, for the charge).
fn program(measure_call: u32) -> String {
    let l = list();
    let mut data = String::from("data:\n");
    for b in l.iter().chain([0u8; 0].iter()) {
        data.push_str(&format!("    .byte {b}\n"));
    }
    data.push_str("kept:\n");
    for b in KEPT {
        data.push_str(&format!("    .byte {b}\n"));
    }
    let copy = |label: &str, to: u32, n: usize| {
        format!(
            "    la t0, {label}\n    li t1, {n}\n    li t2, {to}\n    add t2, t2, s0\n0:  lbu t3, 0(t0)\n    sb t3, 0(t2)\n    addi t0, t0, 1\n    addi t2, t2, 1\n    addi t1, t1, -1\n    bnez t1, 0b\n"
        )
    };
    let call = |args: &str, a7: u32, at: u32| format!("{args}    li a7, {a7}\n    ecall\n    li t0, {at}\n    add t0, t0, s0\n    sw a0, 0(t0)\n");
    let mut s = String::from("    lui s0, 0x100\n");
    s += &copy("data", 0, l.len());
    s += &copy("kept", 512, KEPT.len());
    s += &call(&format!("    li a0, 2\n    addi a1, s0, 512\n    li a2, {}\n", KEPT.len()), 0x904, 1024);
    s += &call(&format!("    mv a0, s0\n    li a1, {}\n    li a2, 2048\n    add a2, a2, s0\n    li a3, 8\n", l.len()), measure_call, 1028);
    s += &call(&format!("    mv a0, s0\n    li a1, {}\n    li a2, 3072\n    add a2, a2, s0\n    li a3, 8\n", l.len()), 0x906, 1032);
    s += &call(&format!("    li a0, 128\n    addi a1, s0, 512\n    li a2, {}\n", KEPT.len()), 0x904, 1036);
    s += &call(&format!("    mv a0, s0\n    li a1, {}\n    li a2, 2048\n    add a2, a2, s0\n    li a3, 257\n", l.len()), 0x905, 1040);
    s += &call("    li a0, 9\n", 0x109, 1044);
    s += "    li a7, 0x100\n    ecall\n1:  j 1b\n";
    s += &data;
    s
}

fn word(m: &Machine, at: usize) -> u32 {
    u32::from_le_bytes(m.ram()[at..at + 4].try_into().unwrap())
}

/// A record: id, kind, flags, other, then 7 words.
fn record(id: u8, kind: u8, flags: u8, other: u8, words: [i64; 7]) -> Vec<u8> {
    let mut r = vec![id, kind, flags, other];
    for w in words {
        r.extend((w as u32).to_le_bytes());
    }
    r
}

fn want_records() -> Vec<u8> {
    let (valid, front, on, hit) = (0x80, 0x01, 0x02, 0x40);
    let mut want = vec![0u8; 8 * 32];
    let mut put = |r: Vec<u8>| {
        let id = r[0] as usize;
        want[id * 32..id * 32 + 32].copy_from_slice(&r);
    };
    // Mark 3: on the glass where the 2D layers put it; 400 units from the box's origin.
    put(record(3, 0, valid | front | on, 0, [5120, 3840, 0, 5120, 3840, 15360, 6400]));
    // Body 1, 125 units deep: 5,120 + ⌊−5,120 × 15,360 / 17,360⌋ = 589.
    put(record(1, 0, valid | front | on, 0, [0, 0, 2000, 589, 442, 17360, 2000]));
    // The kept list's Mark 6.
    put(record(6, 0, valid | front | on, 0, [16, 0, 0, 16, 0, 15360, 16]));
    // Frame 7: an eighth of a turn about y, orthonormal (columns x', y', z').
    let mut f = vec![7, 1, valid, 0];
    for v in [11585i16, 0, 11586, 0, 16384, 0, -11585, 0, 11586] {
        f.extend(v.to_le_bytes());
    }
    f.resize(32, 0);
    put(f);
    // Ray 5 meets Body 1 2,000 along, on the ray.
    put(record(5, 2, valid | hit, 1, [2000, 0, 0, 0, 2000, 0, 0]));
    want
}

#[test]
fn version_1_calls_write_exact_records() {
    if !common::have_tools() {
        return;
    }
    let rom = common::assemble(&program(0x905));
    let mut m = Machine::new(&common::program(&rom, 1, &[V1]));
    common::frame(&mut m);
    let results: Vec<u32> = (0..6).map(|i| word(&m, 1024 + 4 * i)).collect();
    assert_eq!(results, [0, 5, 5, 1, 0xFFFF_FFFE, 1], "keep, measure, submit_measure, keep 128, 257 records, device 9");
    let want = want_records();
    assert_eq!(&m.ram()[2048..2048 + 256], &want[..], "measure's records");
    assert_eq!(&m.ram()[3072..3072 + 256], &want[..], "submit_measure's");
    let v = m.vector3().unwrap();
    assert_eq!((v.version(), v.submitted(), v.kept()[2].as_slice()), (1, &list()[..], &KEPT[..]));
    assert!(v.list().is_empty(), "nothing in it draws");
}

/// The answered calls' 64, the list's and the records' bytes and the
/// work (§vector3d.v1.charges); a machine of version 0 has none of them.
#[test]
fn version_1_charges_and_version_0() {
    if !common::have_tools() {
        return;
    }
    let used = |call: u32, v: DeviceReq| {
        let mut m = Machine::new(&common::program(&common::assemble(&program(call)), 1, &[v]));
        (common::frame(&mut m).used, m)
    };
    let (with, _) = used(0x905, V1);
    let (without, _) = used(0x9FF, V1);
    // 12 commands at 3; 12 more for each Mark, the Body and the Rotate,
    // 42 for the Frame; the Ray's 4 and its one body.
    let work = 12 * 3 + 4 * 12 + 42 + 4 + 1;
    let list = list().len() as u64;
    assert_eq!(with - without, 64 + list.div_ceil(4) + 8 * 8 + work - 4);
    // Version 0: every one of them unknown, at 4; `device` says 0.
    let (_, m) = used(0x905, V0);
    let results: Vec<u32> = (0..6).map(|i| word(&m, 1024 + 4 * i)).collect();
    assert_eq!(results, [u32::MAX, u32::MAX, u32::MAX, u32::MAX, u32::MAX, 0]);
    let (a, _) = used(0x905, V0);
    let (b, _) = used(0x9FF, V0);
    assert_eq!(a, b, "an unknown call either way");
}

/// The kept lists are state (STATE.md 1.11): a snapshot holds them and
/// restores the same machine, and a malformed section is refused.
#[test]
fn version_1_state_and_snapshots() {
    // At reset: the empty list, then no kept list.
    let lone = common::program(&[0x01, 0x00], 1, &[V1]);
    let s = Machine::new(&lone).state();
    assert_eq!(&s[s.len() - 5..], &[0, 0, 0, 0, 0]);
    if !common::have_tools() {
        return;
    }
    let image = common::program(&common::assemble(&program(0x905)), 1, &[V1]);
    let mut m = Machine::new(&image);
    common::frame(&mut m);
    let state = m.state();
    let l = list().len();
    let mut tail = (l as u32).to_le_bytes().to_vec();
    tail.extend(list());
    tail.extend([1, 2, KEPT.len() as u8, 0]);
    tail.extend(KEPT);
    assert_eq!(&state[state.len() - tail.len()..], &tail[..]);
    let snapshot = Snapshot::of(&m);
    let r = snapshot.restore(&image).unwrap();
    assert_eq!((r.state(), r.state_hash()), (m.state(), m.state_hash()));
    assert_eq!(r.vector3().unwrap().kept(), m.vector3().unwrap().kept());
    assert_eq!(r.vector3().unwrap().list(), m.vector3().unwrap().list());
    // Slot 128, an empty kept list, and a count past the end are refused.
    let n = state.len();
    for (at, b) in [(n - KEPT.len() - 3, 128u8), (n - KEPT.len() - 2, 0), (n - KEPT.len() - 4, 2)] {
        let mut bad = state.clone();
        bad[at] = b;
        if at == n - KEPT.len() - 2 {
            bad[at + 1] = 0;
        }
        assert!(Machine::restore(&image, &bad).is_err(), "byte {at} = {b}");
    }
}

/// A shown list that calls kept lists, places with Place and View, culls
/// facets and clips: drawn as version 0 commands, the same after a
/// restore, and changed by a later `keep`.
#[test]
fn version_1_lists_are_drawn() {
    if !common::have_tools() {
        return;
    }
    // Slot 0: a front facet with its edges; the list: Clip, Place 1,000
    // units deep, Call 0, then a back facet that is not drawn.
    let mut facet = vec![0x19, 3, 0b111];
    for p in [[0i16, 0, 0], [0, 1600, 0], [1600, 0, 0]] {
        for x in p {
            facet.extend(x.to_le_bytes());
        }
    }
    let mut shown = vec![0x1A, 0, 0, 0, 0, 0x80, 2, 0xE0, 1];
    shown.push(0x10);
    for v in [5120i32, 3840, 16000] {
        shown.extend(v.to_le_bytes());
    }
    for v in [16384i16, 0, 0, 0, 16384, 0, 0, 0, 16384] {
        shown.extend(v.to_le_bytes());
    }
    shown.extend([0x18, 0]);
    let mut back = vec![0x19, 3, 0b111];
    for p in [[0i16, 0, 0], [1600, 0, 0], [0, 1600, 0]] {
        for x in p {
            back.extend(x.to_le_bytes());
        }
    }
    shown.extend(&back);
    let data = |name: &str, b: &[u8]| {
        let mut s = format!("{name}:\n");
        for x in b {
            s += &format!("    .byte {x}\n");
        }
        s
    };
    let src = format!(
        "    lui s0, 0x100\n\
         \x20   la t0, facet\n    li t1, {}\n    mv t2, s0\n0:  lbu t3, 0(t0)\n    sb t3, 0(t2)\n    addi t0, t0, 1\n    addi t2, t2, 1\n    addi t1, t1, -1\n    bnez t1, 0b\n\
         \x20   la t0, shown\n    li t1, {}\n    addi t2, s0, 256\n0:  lbu t3, 0(t0)\n    sb t3, 0(t2)\n    addi t0, t0, 1\n    addi t2, t2, 1\n    addi t1, t1, -1\n    bnez t1, 0b\n\
         \x20   li a0, 0\n    mv a1, s0\n    li a2, {}\n    li a7, 0x904\n    ecall\n\
         \x20   addi a0, s0, 256\n    li a1, {}\n    li a7, 0x900\n    ecall\n\
         \x20   li a7, 0x100\n    ecall\n\
         \x20   li a0, 0\n    mv a1, s0\n    li a2, 9\n    li a7, 0x904\n    ecall\n\
         \x20   li a7, 0x100\n    ecall\n1:  j 1b\n{}{}",
        facet.len(),
        shown.len(),
        facet.len(),
        shown.len(),
        data("facet", &facet),
        data("shown", &shown)
    );
    let image = common::program(&common::assemble(&src), 1, &[V1]);
    let mut m = Machine::new(&image);
    common::frame(&mut m);
    let p = terse_core::vector3::counts(m.vector3().unwrap().list(), 0);
    assert_eq!((p.faces, p.counted), (1, 3), "the front facet and its edges; not the back one");
    let r = Snapshot::of(&m).restore(&image).unwrap();
    assert_eq!(r.vector3().unwrap().list(), m.vector3().unwrap().list());
    // A keep of the facet's first 9 bytes (cut off: it ends at once)
    // changes what the shown list draws.
    common::frame(&mut m);
    let p = terse_core::vector3::counts(m.vector3().unwrap().list(), 0);
    assert_eq!((p.faces, p.counted), (0, 0));
}
