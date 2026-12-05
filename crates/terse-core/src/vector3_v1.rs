//! Device 9 version 1 (spec/vector3d.md §vector3d.v1): the commands that
//! place things by matrices and a camera, record results and ask
//! questions (Matrix, Place, View, Mark, Frame, Body, Ray, Near, Pick),
//! kept lists and Call, one-sided Facets and Clip.
//!
//! Two halves, sharing [`walk`], which runs a list with its Calls:
//!
//! - [`measure`] is the exact integer arithmetic of §vector3d.v1.exact: it
//!   writes the 32-byte result records, the same bits on every host, and
//!   counts the work the call is charged (§vector3d.v1.charges).
//! - [`lower`] draws: it turns a list that uses the version 1 commands into
//!   a list of version 0 commands that every renderer draws as the
//!   version 1 list must be drawn (§vector3d.v1.drawing): every point
//!   placed in the box, facets culled, clipping done, circles as chords.

use crate::vector3::{CIRCLE_CHORDS, EYE_DISTANCE, FACE_CAP, MAX_LIST, NEAR_Z, SEGMENT_CAP, STACK_DEPTH, Transform, op as v0};

/// The opcodes of version 1 (spec/vector3d.md §vector3d.v1.list).
pub mod op {
    pub const MATRIX: u8 = 0x0F;
    pub const PLACE: u8 = 0x10;
    pub const VIEW: u8 = 0x11;
    pub const MARK: u8 = 0x12;
    pub const FRAME: u8 = 0x13;
    pub const BODY: u8 = 0x14;
    pub const RAY: u8 = 0x15;
    pub const NEAR: u8 = 0x16;
    pub const PICK: u8 = 0x17;
    pub const CALL: u8 = 0x18;
    pub const FACET: u8 = 0x19;
    pub const CLIP: u8 = 0x1A;
}

/// Kept lists: slots, and the bytes they hold together (§vector3d.v1.calls).
pub const SLOTS: usize = 128;
pub const KEPT_BYTES: usize = 49_152;
/// Commands one list runs, its Calls' commands included.
pub const MAX_RUN: usize = 32_768;
/// Records one `measure` writes at most (its `a3`).
pub const MAX_RECORDS: usize = 256;
/// Bytes of a record.
pub const RECORD: usize = 32;
/// Bodies a list adds, and queries it asks, at most: later ones are not.
pub const MAX_BODIES: usize = 256;
pub const MAX_QUERIES: usize = 256;

/// Record flags.
pub const FRONT: u8 = 0x01;
pub const ON_SCREEN: u8 = 0x02;
pub const HIT: u8 = 0x40;
pub const VALID: u8 = 0x80;

/// Record kinds.
pub mod kind {
    pub const POINT: u8 = 0;
    pub const FRAME: u8 = 1;
    pub const RAY: u8 = 2;
    pub const NEAR: u8 = 3;
    pub const PICK: u8 = 4;
}

/// The work units of `measure` (§vector3d.v1.charges). Provisional.
pub mod work {
    /// Each command run, a Call's commands included.
    pub const COMMAND: u32 = 3;
    /// More for Matrix, Place, View, Rotate, Mark and Body.
    pub const TRANSFORM: u32 = 12;
    /// More for a Frame.
    pub const FRAME: u32 = 42;
    /// Each query answered, and each body of its camera it looks at.
    pub const QUERY: u32 = 4;
    pub const BODY_TESTED: u32 = 1;
}

/// One in a matrix (Q14).
const ONE: i64 = 16_384;

/// Operand bytes of a command of version 1, or `None` where a list ends at
/// it (End, an unknown opcode, a Face or Facet whose n is not 3 or 4).
fn operands(opcode: u8, first: Option<u8>) -> Option<usize> {
    Some(match opcode {
        v0::FACE => match first? {
            n @ (3 | 4) => 1 + 6 * n as usize,
            _ => return None,
        },
        op::FACET => match first? {
            n @ (3 | 4) => 2 + 6 * n as usize,
            _ => return None,
        },
        v0::COLOUR => 4,
        v0::WIDTH | v0::CIRCLE | v0::SCALE => 2,
        v0::MOVE | v0::LINE | v0::TRANSLATE => 6,
        v0::POINT | v0::PUSH | v0::POP => 0,
        v0::ROTATE | v0::SCREEN => 3,
        v0::SURFACE => 10,
        op::MATRIX => 18,
        op::PLACE => 30,
        op::VIEW => 36,
        op::MARK => 7,
        op::FRAME | op::CALL => 1,
        op::BODY => 4,
        op::RAY | op::PICK => 8,
        op::NEAR => 6,
        op::CLIP => 8,
        _ => return None,
    })
}

/// Whether a list has a command of version 1 before it ends (as its
/// commands' lengths say): only such a list needs [`lower`].
pub fn uses_v1(list: &[u8]) -> bool {
    let mut at = 0;
    while let Some(&c) = list.get(at) {
        let Some(n) = operands(c, list.get(at + 1).copied()) else { return false };
        if at + 1 + n > list.len() {
            return false;
        }
        if c >= op::MATRIX {
            return true;
        }
        at += 1 + n;
    }
    false
}

/// A step of a run: a command of the list or of a kept list it calls,
/// with its operands, or the Push before a kept list and the Pops after it
/// that a Call implies (`implied`: not commands of the list, not counted).
pub struct Step<'a> {
    pub opcode: u8,
    pub operands: &'a [u8],
    pub implied: bool,
}

/// Runs `list` with the kept lists `kept` (§vector3d.v1.list): each
/// command it runs goes to `f` in order, a Call as the Push it implies,
/// the kept list's commands and the Pops that bring the stack back.
/// Returns the commands run (a Call and its kept list's included).
pub fn walk<'a>(list: &'a [u8], kept: &'a [Vec<u8>], f: &mut impl FnMut(Step<'a>)) -> usize {
    let (mut depth, mut run) = (0, 0);
    walk_one(list, kept, None, &mut depth, &mut run, f);
    run
}

/// Runs one list: the top one (`base` None) or a kept list run with the
/// stack at `base` after its Call's Push. Returns false when the whole
/// list ends (a Push with 8 saved, a Pop of the top list with none, the
/// top list's end rules, 32,768 commands run).
fn walk_one<'a>(list: &'a [u8], kept: &'a [Vec<u8>], base: Option<usize>, depth: &mut usize, run: &mut usize, f: &mut impl FnMut(Step<'a>)) -> bool {
    let top = base.is_none();
    let mut at = 0;
    // Where this list ends: the whole list from the top, only the kept
    // list from a Call.
    let ends = !top;
    while let Some(&c) = list.get(at) {
        let Some(len) = operands(c, list.get(at + 1).copied()) else { return ends };
        let Some(o) = list.get(at + 1..at + 1 + len) else { return ends };
        at += 1 + len;
        match c {
            v0::PUSH if *depth == STACK_DEPTH => return false,
            v0::POP if *depth == base.unwrap_or(0) => return ends,
            v0::ROTATE if o[0] > 2 => return ends,
            v0::SCREEN if !(1..=8).contains(&o[0]) => return ends,
            op::CALL if !top => return true,
            op::CALL if o[0] as usize >= SLOTS || *depth == STACK_DEPTH => return false,
            _ => {}
        }
        if *run == MAX_RUN {
            return false;
        }
        *run += 1;
        match c {
            v0::PUSH => *depth += 1,
            v0::POP => *depth -= 1,
            op::CALL => {
                *depth += 1;
                f(Step { opcode: v0::PUSH, operands: &[], implied: true });
                let b = *depth;
                let body = kept.get(o[0] as usize).map_or(&[][..], |k| &k[..]);
                let go = walk_one(body, kept, Some(b), depth, run, f);
                while *depth >= b {
                    *depth -= 1;
                    f(Step { opcode: v0::POP, operands: &[], implied: true });
                }
                if !go {
                    return false;
                }
                continue;
            }
            _ => {}
        }
        f(Step { opcode: c, operands: o, implied: false });
    }
    true
}

fn i16_at(o: &[u8], i: usize) -> i16 {
    i16::from_le_bytes([o[i], o[i + 1]])
}
fn u16_at(o: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([o[i], o[i + 1]])
}
fn i32_at(o: &[u8], i: usize) -> i32 {
    i32::from_le_bytes([o[i], o[i + 1], o[i + 2], o[i + 3]])
}
fn u32_at(o: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([o[i], o[i + 1], o[i + 2], o[i + 3]])
}
/// A matrix operand: 9 `i16`, rows.
fn mat_at(o: &[u8], i: usize) -> [[i64; 3]; 3] {
    std::array::from_fn(|r| std::array::from_fn(|c| i16_at(o, i + 2 * (3 * r + c)) as i64))
}
fn xyz_at(o: &[u8], i: usize) -> [i64; 3] {
    std::array::from_fn(|k| i16_at(o, i + 2 * k) as i64)
}
fn xyz32_at(o: &[u8], i: usize) -> [i64; 3] {
    std::array::from_fn(|k| i32_at(o, i + 4 * k) as i64)
}

// ---------------------------------------------------------------- exact

/// r14(x) = ⌊(x + 8,192) / 16,384⌋: a Q14 product rounded, halves up.
fn r14(x: i128) -> i64 {
    ((x + 8192) >> 14) as i64
}
/// x clamped to the `i32` range.
fn sat(x: i64) -> i64 {
    x.clamp(i32::MIN as i64, i32::MAX as i64)
}
/// ⌊√n⌋.
pub fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x = (n as f64).sqrt() as u128;
    while x * x > n {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    x
}
/// ⌊a / b⌋ for b > 0.
fn floor_div(a: i128, b: i128) -> i128 {
    a.div_euclid(b)
}
/// rdiv(a, b) = ⌊(2a + b) / 2b⌋ for b > 0: a / b rounded, halves up.
fn rdiv(a: i128, b: i128) -> i128 {
    floor_div(2 * a + b, 2 * b)
}
fn sq(v: [i64; 3]) -> i128 {
    v.iter().map(|&x| x as i128 * x as i128).sum()
}

type Mat = [[i64; 3]; 3];

/// L ∘ R, each entry r14 of the products' sum, saturated.
fn mul_mm(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| sat(r14((0..3).map(|k| a[i][k] as i128 * b[k][j] as i128).sum()))))
}
/// r14(L·v), not saturated (at most 2^50 in size).
fn mul_mv(a: &Mat, v: &[i64; 3]) -> [i64; 3] {
    std::array::from_fn(|i| r14((0..3).map(|k| a[i][k] as i128 * v[k] as i128).sum()))
}
fn add_sat(t: [i64; 3], d: [i64; 3]) -> [i64; 3] {
    std::array::from_fn(|k| sat(t[k] + d[k]))
}

/// round(16,384 cos θ), round(16,384 sin θ) for θ = 2πa / 65,536. No value
/// lies within 10⁻⁷ of a half (`rotation_values_are_not_near_a_half`
/// checks all 65,536), so every correct floating-point library rounds them
/// alike.
pub fn cos_sin(a: u16) -> (i64, i64) {
    let (s, c) = (a as f64 / 65_536.0 * std::f64::consts::TAU).sin_cos();
    ((c * 16384.0).round() as i64, (s * 16384.0).round() as i64)
}
/// The Q14 matrix of Rotate axis, a (§vector3d.v1.exact).
pub fn rotation(axis: u8, a: u16) -> Mat {
    let (c, s) = cos_sin(a);
    match axis {
        0 => [[ONE, 0, 0], [0, c, -s], [0, s, c]],
        1 => [[c, 0, s], [0, ONE, 0], [-s, 0, c]],
        _ => [[c, -s, 0], [s, c, 0], [0, 0, ONE]],
    }
}

/// N(v): v scaled to length 16,384, each value rounded; `unit` itself if v
/// is 0.
fn norm(v: [i64; 3], unit: [i64; 3]) -> [i64; 3] {
    let len = isqrt(sq(v) as u128) as i128;
    if len == 0 {
        return unit;
    }
    v.map(|x| rdiv(x as i128 * ONE as i128, len) as i64)
}
/// u × v, each value r14 of its two products' difference.
fn cross(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    let m = |x: i64, y: i64, z: i64, w: i64| r14(x as i128 * y as i128 - z as i128 * w as i128);
    [m(a[1], b[2], a[2], b[1]), m(a[2], b[0], a[0], b[2]), m(a[0], b[1], a[1], b[0])]
}

/// A body (§vector3d.v1.exact Body).
struct Body {
    id: u8,
    camera: u32,
    centre: [i64; 3],
    r: i64,
    mask: u8,
    front: bool,
    s: [i64; 2],
    depth: i64,
}

/// A query, answered when the list has run.
enum Query {
    Ray { id: u8, camera: u32, origin: [i64; 3], d: [i64; 3], reach: i64, thick: i64, mask: u8 },
    Near { id: u8, camera: u32, p: [i64; 3], r: i64, mask: u8 },
    Pick { id: u8, camera: u32, x: i64, y: i64, r: i64, mask: u8 },
}

/// What [`measure`] did: the records it wrote (one written twice counts
/// twice) and the work it is charged (§vector3d.v1.charges).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Measured {
    pub written: u32,
    pub work: u32,
}

/// The run's transform: the linear part L (Q14), the translation t, the
/// box origin o of its camera and the camera's number.
#[derive(Clone, Copy)]
struct Frame3 {
    l: Mat,
    t: [i64; 3],
    o: [i64; 3],
    camera: u32,
}

/// Runs `list` (its Calls with the kept lists `kept`) and writes its
/// records into `out`, which holds `max` records of 32 bytes (at most
/// [`MAX_RECORDS`]): all of them are set to zero first, then each lands at
/// its id; one whose id is `max` or more is not written. `screen` is the
/// machine's screen (w, h) in screen units: the reference eye is over its
/// centre.
pub fn measure(list: &[u8], kept: &[Vec<u8>], screen: (u16, u16), out: &mut [u8], max: usize) -> Measured {
    out[..max * RECORD].fill(0);
    let start = Frame3 { l: [[ONE, 0, 0], [0, ONE, 0], [0, 0, ONE]], t: [0; 3], o: [0; 3], camera: 0 };
    let mut cur = start;
    let mut stack: Vec<Frame3> = Vec::with_capacity(STACK_DEPTH);
    let mut cameras = 0u32;
    let mut bodies: Vec<Body> = Vec::new();
    let mut queries: Vec<Query> = Vec::new();
    let (mut written, mut extra) = (0u32, 0u32);
    let ex = screen.0 as i64 * 8;
    let ey = screen.1 as i64 * 8;
    let (sw, sh) = (screen.0 as i64 * 16, screen.1 as i64 * 16);
    let ed = (EYE_DISTANCE * 16.0) as i64;
    let near = (NEAR_Z * 16.0) as i64;
    let mut put = |id: u8, rec: &[u8; RECORD], written: &mut u32| {
        if (id as usize) < max {
            out[id as usize * RECORD..][..RECORD].copy_from_slice(rec);
            *written += 1;
        }
    };
    // The point record of camera-space point q, seen through box origin o.
    let point = |id: u8, q: [i64; 3], o: [i64; 3]| -> ([u8; RECORD], bool, [i64; 2], i64) {
        let b = [o[0] + q[0], o[1] + q[1], o[2] + q[2]];
        let depth = b[2] + ed;
        let front = b[2] > near;
        let s = if front {
            [
                ex + floor_div((b[0] - ex) as i128 * ed as i128, depth as i128) as i64,
                ey + floor_div((b[1] - ey) as i128 * ed as i128, depth as i128) as i64,
            ]
        } else {
            [0, 0]
        };
        let on = front && (0..sw).contains(&s[0]) && (0..sh).contains(&s[1]);
        let dist = isqrt(sq(q) as u128).min(u32::MAX as u128) as u32;
        let mut r = [0u8; RECORD];
        r[0] = id;
        r[1] = kind::POINT;
        r[2] = VALID | if front { FRONT } else { 0 } | if on { ON_SCREEN } else { 0 };
        for k in 0..3 {
            r[4 + 4 * k..8 + 4 * k].copy_from_slice(&(q[k] as i32).to_le_bytes());
        }
        r[16..20].copy_from_slice(&(sat(s[0]) as i32).to_le_bytes());
        r[20..24].copy_from_slice(&(sat(s[1]) as i32).to_le_bytes());
        r[24..28].copy_from_slice(&(sat(depth) as i32).to_le_bytes());
        r[28..32].copy_from_slice(&dist.to_le_bytes());
        (r, front, s, depth)
    };
    let run = walk(list, kept, &mut |step| {
        let a = step.operands;
        match step.opcode {
            v0::PUSH => stack.push(cur),
            v0::POP => cur = stack.pop().unwrap_or(start),
            v0::TRANSLATE => cur.t = add_sat(cur.t, mul_mv(&cur.l, &xyz_at(a, 0))),
            v0::ROTATE => {
                extra += work::TRANSFORM;
                cur.l = mul_mm(&cur.l, &rotation(a[0], u16_at(a, 1)));
            }
            v0::SCALE => {
                let s = u16_at(a, 0) as i64;
                cur.l = cur.l.map(|row| row.map(|x| sat((x * s + 128) >> 8)));
            }
            op::MATRIX => {
                extra += work::TRANSFORM;
                cur.l = mul_mm(&cur.l, &mat_at(a, 0));
            }
            op::PLACE => {
                extra += work::TRANSFORM;
                cur.t = add_sat(cur.t, mul_mv(&cur.l, &xyz32_at(a, 0)));
                cur.l = mul_mm(&cur.l, &mat_at(a, 12));
            }
            op::VIEW => {
                extra += work::TRANSFORM;
                let r = mat_at(a, 18);
                cur.l = std::array::from_fn(|i| std::array::from_fn(|j| r[j][i]));
                let c = xyz32_at(a, 6).map(|x| -x);
                cur.t = mul_mv(&cur.l, &c).map(sat);
                cur.o = xyz_at(a, 0);
                cameras += 1;
                cur.camera = cameras;
            }
            op::MARK => {
                extra += work::TRANSFORM;
                let q = add_sat(cur.t, mul_mv(&cur.l, &xyz_at(a, 1)));
                put(a[0], &point(a[0], q, cur.o).0, &mut written);
            }
            op::BODY => {
                extra += work::TRANSFORM;
                let (r, front, s, depth) = point(a[0], cur.t, cur.o);
                put(a[0], &r, &mut written);
                if bodies.len() < MAX_BODIES {
                    bodies.push(Body { id: a[0], camera: cur.camera, centre: cur.t, r: u16_at(a, 1) as i64, mask: a[3], front, s, depth });
                }
            }
            op::FRAME => {
                extra += work::FRAME;
                let l = &cur.l;
                let col = |j: usize| [l[0][j], l[1][j], l[2][j]];
                let z = norm(col(2), [0, 0, ONE]);
                let x = norm(cross(col(1), z), [ONE, 0, 0]);
                let y = norm(cross(z, x), [0, ONE, 0]);
                let mut r = [0u8; RECORD];
                r[0] = a[0];
                r[1] = kind::FRAME;
                r[2] = VALID;
                for i in 0..3 {
                    for (j, v) in [x, y, z].iter().enumerate() {
                        let at = 4 + 2 * (3 * i + j);
                        r[at..at + 2].copy_from_slice(&(v[i].clamp(-32768, 32767) as i16).to_le_bytes());
                    }
                }
                put(a[0], &r, &mut written);
            }
            op::RAY if queries.len() < MAX_QUERIES => {
                let l = &cur.l;
                let d = norm([l[0][2], l[1][2], l[2][2]], [0, 0, ONE]);
                queries.push(Query::Ray { id: a[0], camera: cur.camera, origin: cur.t, d, reach: u32_at(a, 1) as i64, thick: u16_at(a, 5) as i64, mask: a[7] });
            }
            op::NEAR if queries.len() < MAX_QUERIES => {
                queries.push(Query::Near { id: a[0], camera: cur.camera, p: cur.t, r: u32_at(a, 1) as i64, mask: a[5] });
            }
            op::PICK if queries.len() < MAX_QUERIES => {
                queries.push(Query::Pick { id: a[0], camera: cur.camera, x: i16_at(a, 1) as i64, y: i16_at(a, 3) as i64, r: u16_at(a, 5) as i64, mask: a[7] });
            }
            _ => {}
        }
    });
    for q in &queries {
        extra += work::QUERY;
        let camera = match *q {
            Query::Ray { camera, .. } | Query::Near { camera, .. } | Query::Pick { camera, .. } => camera,
        };
        let seen = bodies.iter().filter(|b| b.camera == camera);
        extra += work::BODY_TESTED * seen.clone().count() as u32;
        let mut r = [0u8; RECORD];
        r[2] = VALID;
        let id = match *q {
            Query::Ray { id, origin, d, reach, thick, mask, .. } => {
                r[1] = kind::RAY;
                let mut best: Option<(i64, i128, &Body)> = None;
                for b in seen.filter(|b| b.mask & mask != 0) {
                    let v = [b.centre[0] - origin[0], b.centre[1] - origin[1], b.centre[2] - origin[2]];
                    let along = r14((0..3).map(|k| v[k] as i128 * d[k] as i128).sum());
                    if along < 0 || along > reach {
                        continue;
                    }
                    let perp2 = (sq(v) - along as i128 * along as i128).max(0);
                    let lim = (b.r + thick) as i128;
                    if perp2 <= lim * lim && best.is_none_or(|(a, ..)| along < a) {
                        best = Some((along, perp2, b));
                    }
                }
                if let Some((along, perp2, b)) = best {
                    r[2] |= HIT;
                    r[3] = b.id;
                    r[4..8].copy_from_slice(&(sat(along) as i32).to_le_bytes());
                    r[8..12].copy_from_slice(&(isqrt(perp2 as u128).min(u32::MAX as u128) as u32).to_le_bytes());
                    for k in 0..3 {
                        let p = sat(origin[k] + r14(d[k] as i128 * along as i128));
                        r[12 + 4 * k..16 + 4 * k].copy_from_slice(&(p as i32).to_le_bytes());
                    }
                }
                id
            }
            Query::Near { id, p, r: radius, mask, .. } => {
                r[1] = kind::NEAR;
                let mut best: Option<(i128, &Body)> = None;
                for b in seen.filter(|b| b.mask & mask != 0) {
                    let d2 = sq([b.centre[0] - p[0], b.centre[1] - p[1], b.centre[2] - p[2]]);
                    if d2 <= radius as i128 * radius as i128 && best.is_none_or(|(a, _)| d2 < a) {
                        best = Some((d2, b));
                    }
                }
                if let Some((d2, b)) = best {
                    r[2] |= HIT;
                    r[3] = b.id;
                    r[4..8].copy_from_slice(&(isqrt(d2 as u128).min(u32::MAX as u128) as u32).to_le_bytes());
                    for k in 0..3 {
                        r[8 + 4 * k..12 + 4 * k].copy_from_slice(&(b.centre[k] as i32).to_le_bytes());
                    }
                }
                id
            }
            Query::Pick { id, x, y, r: radius, mask, .. } => {
                r[1] = kind::PICK;
                let mut best: Option<(i64, i128, &Body)> = None;
                for b in seen.filter(|b| b.mask & mask != 0 && b.front) {
                    let (dx, dy) = ((b.s[0] - x) as i128, (b.s[1] - y) as i128);
                    let off2 = dx * dx + dy * dy;
                    if off2 <= radius as i128 * radius as i128 && best.is_none_or(|(d, ..)| b.depth < d) {
                        best = Some((b.depth, off2, b));
                    }
                }
                if let Some((depth, off2, b)) = best {
                    r[2] |= HIT;
                    r[3] = b.id;
                    r[4..8].copy_from_slice(&(sat(depth) as i32).to_le_bytes());
                    r[8..12].copy_from_slice(&(isqrt(off2 as u128).min(u32::MAX as u128) as u32).to_le_bytes());
                }
                id
            }
        };
        r[0] = id;
        put(id, &r, &mut written);
    }
    Measured { written, work: run as u32 * work::COMMAND + extra }
}

// ---------------------------------------------------------------- drawing

fn q14(m: Mat) -> [[f64; 3]; 3] {
    m.map(|r| r.map(|x| x as f64 / 16384.0))
}
fn compose(a: &Transform, b: &Transform) -> Transform {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..3).map(|k| a.m[i][k] * b.m[k][j]).sum();
        }
    }
    Transform { m, t: a.apply(b.t) }
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// A Clip's rectangle on the glass (x0, y0, x1, y1, screen units) and the
/// reference eye: the four planes through the eye and its edges, each ≥ 0
/// on the rectangle's side (§vector3d.v1.drawing).
#[derive(Clone, Copy)]
struct Clip {
    r: [f64; 4],
    eye: (f64, f64),
}

impl Clip {
    fn plane(&self, k: usize, p: [f64; 3]) -> f64 {
        let (ex, ey, d) = (self.eye.0, self.eye.1, EYE_DISTANCE);
        let [x0, y0, x1, y1] = self.r;
        match k {
            0 => d * (p[0] - ex) - (x0 - ex) * (d + p[2]),
            1 => (x1 - ex) * (d + p[2]) - d * (p[0] - ex),
            2 => d * (p[1] - ey) - (y0 - ey) * (d + p[2]),
            _ => (y1 - ey) * (d + p[2]) - d * (p[1] - ey),
        }
    }

    fn inside(&self, p: [f64; 3]) -> bool {
        (0..4).all(|k| self.plane(k, p) >= 0.0)
    }

    fn segment(&self, mut a: [f64; 3], mut b: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
        for k in 0..4 {
            let (fa, fb) = (self.plane(k, a), self.plane(k, b));
            if fa < 0.0 && fb < 0.0 {
                return None;
            }
            if fa < 0.0 {
                a = lerp(a, b, fa / (fa - fb));
            } else if fb < 0.0 {
                b = lerp(a, b, fa / (fa - fb));
            }
        }
        Some((a, b))
    }

    fn polygon(&self, mut poly: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
        for k in 0..4 {
            let mut next = Vec::with_capacity(poly.len() + 1);
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (fa, fb) = (self.plane(k, a), self.plane(k, b));
                if fa >= 0.0 {
                    next.push(a);
                }
                if (fa >= 0.0) != (fb >= 0.0) {
                    next.push(lerp(a, b, fa / (fa - fb)));
                }
            }
            poly = next;
            if poly.is_empty() {
                break;
            }
        }
        poly
    }
}

/// The version 0 list being written by [`lower`]: its current point and
/// what its caps would count so far.
struct Out {
    bytes: Vec<u8>,
    at: Option<[i16; 3]>,
    segments: usize,
    faces: usize,
}

/// The sixteenths of a box point, and the power of two k (at most 2^14)
/// it is divided by to fit `i16`.
fn sixteenths(points: &[[f64; 3]]) -> (u32, Vec<[i16; 3]>) {
    let most = points.iter().flatten().fold(0.0f64, |m, &x| m.max((x * 16.0).abs()));
    let mut m = 0;
    while m < 14 && most / (1u32 << m) as f64 > 32_767.0 {
        m += 1;
    }
    let k = (1u32 << m) as f64;
    (m, points.iter().map(|p| p.map(|x| (x * 16.0 / k).round().clamp(-32768.0, 32767.0) as i16)).collect())
}

impl Out {
    /// The list's caps can count nothing more: the rest is not drawn.
    fn full(&self) -> bool {
        self.segments > SEGMENT_CAP || self.faces > FACE_CAP
    }

    fn xyz(&mut self, c: u8, p: [i16; 3]) {
        self.bytes.push(c);
        for x in p {
            self.bytes.extend_from_slice(&x.to_le_bytes());
        }
    }

    /// Scales the transform by 2^m (two Scales of at most 2^7).
    fn scale_up(&mut self, m: u32) {
        let first = m.min(7);
        for e in [first, m - first] {
            if e > 0 {
                self.bytes.push(v0::SCALE);
                self.bytes.extend_from_slice(&((256u32 << e) as u16).to_le_bytes());
            }
        }
    }

    /// Move or Line to box point `p`: as it is if its sixteenths fit `i16`,
    /// else given smaller under Scales between a Push and a Pop.
    fn point(&mut self, c: u8, p: [f64; 3]) {
        let (m, q) = sixteenths(&[p]);
        if m == 0 {
            self.xyz(c, q[0]);
            self.at = Some(q[0]);
        } else {
            self.bytes.push(v0::PUSH);
            self.scale_up(m);
            self.xyz(c, q[0]);
            self.bytes.push(v0::POP);
            self.at = None;
        }
    }

    fn is_at(&self, p: [f64; 3]) -> bool {
        let (m, q) = sixteenths(&[p]);
        m == 0 && self.at == Some(q[0])
    }

    /// A line from a to b (box points), cut by the clip.
    fn segment(&mut self, clip: Option<&Clip>, a: [f64; 3], b: [f64; 3]) {
        let (a, b) = match clip {
            None => (a, b),
            Some(c) => match c.segment(a, b) {
                Some(s) => s,
                None => return,
            },
        };
        if !self.is_at(a) {
            self.point(v0::MOVE, a);
        }
        self.point(v0::LINE, b);
        self.segments += 1;
    }

    /// A dot at box point p, unless the clip leaves it out.
    fn dot(&mut self, clip: Option<&Clip>, p: [f64; 3]) {
        if clip.is_some_and(|c| !c.inside(p)) {
            return;
        }
        if !self.is_at(p) {
            self.point(v0::MOVE, p);
        }
        self.bytes.push(v0::POINT);
        self.segments += 1;
    }

    /// A face of 3 or 4 box corners, cut by the clip: whole if it lies
    /// within, else what is left of each of its triangles as triangles.
    fn face(&mut self, clip: Option<&Clip>, corners: &[[f64; 3]]) {
        let whole = clip.is_none_or(|c| corners.iter().all(|&p| c.inside(p)));
        if whole {
            self.face_as_is(corners);
            return;
        }
        let clip = clip.unwrap();
        let tris: &[[usize; 3]] = if corners.len() == 4 { &[[0, 1, 2], [0, 2, 3]] } else { &[[0, 1, 2]] };
        for t in tris {
            let poly = clip.polygon(t.iter().map(|&i| corners[i]).collect());
            for i in 1..poly.len().saturating_sub(1) {
                self.face_as_is(&[poly[0], poly[i], poly[i + 1]]);
            }
        }
    }

    fn face_as_is(&mut self, corners: &[[f64; 3]]) {
        let (m, q) = sixteenths(corners);
        if m > 0 {
            self.bytes.push(v0::PUSH);
            self.scale_up(m);
        }
        self.bytes.push(v0::FACE);
        self.bytes.push(q.len() as u8);
        for p in q {
            for x in p {
                self.bytes.extend_from_slice(&x.to_le_bytes());
            }
        }
        if m > 0 {
            self.bytes.push(v0::POP);
        }
        self.faces += 1;
    }

    /// A Screen or Surface (`cmd`, its operands) placed by `t`, a transform
    /// of version 0 commands alone: a rotation and a uniform scale, then a
    /// translation. Written as Translate, Rotates about z, y and x and the
    /// command with its width scaled, between a Push and a Pop.
    fn panel(&mut self, t: &Transform, cmd: u8, operands: &[u8]) {
        let col = |j: usize| [t.m[0][j], t.m[1][j], t.m[2][j]];
        let s = col(0).iter().map(|x| x * x).sum::<f64>().sqrt();
        let width_at = if cmd == v0::SCREEN { 1 } else { 8 };
        let w = (u16_at(operands, width_at) as f64 * s).round();
        if !w.is_finite() || w > 65_535.0 {
            return;
        }
        let r: [[f64; 3]; 3] = if s > 0.0 { t.m.map(|row| row.map(|x| x / s)) } else { Transform::IDENTITY.m };
        let (m, q) = sixteenths(&[t.t]);
        if m > 8 {
            return;
        }
        self.bytes.push(v0::PUSH);
        if m > 0 {
            self.scale_up(m);
        }
        self.xyz(v0::TRANSLATE, q[0]);
        if m > 0 {
            self.bytes.push(v0::SCALE);
            self.bytes.extend_from_slice(&((256u32 >> m) as u16).to_le_bytes());
        }
        // R = Rz(a) Ry(b) Rx(c), as Rotate composes (M ∘ R).
        let b = (-r[2][0]).clamp(-1.0, 1.0).asin();
        let (a, c) = if b.cos() > 1e-9 { (r[1][0].atan2(r[0][0]), r[2][1].atan2(r[2][2])) } else { ((-r[0][1]).atan2(r[1][1]), 0.0) };
        for (axis, angle) in [(2u8, a), (1, b), (0, c)] {
            let turn = (angle / std::f64::consts::TAU * 65_536.0).round().rem_euclid(65_536.0) as u16;
            if turn != 0 {
                self.bytes.push(v0::ROTATE);
                self.bytes.push(axis);
                self.bytes.extend_from_slice(&turn.to_le_bytes());
            }
        }
        self.bytes.push(cmd);
        self.bytes.extend_from_slice(&operands[..width_at]);
        self.bytes.extend_from_slice(&(w as u16).to_le_bytes());
        self.bytes.push(v0::POP);
    }
}

/// The drawing state of a version 1 list: the transform in screen units,
/// whether only version 0 commands built it, and the current point.
#[derive(Clone, Copy)]
struct Pen {
    m: Transform,
    plain: bool,
}

/// `list` drawn as version 0 commands (§vector3d.v1.drawing): every point
/// placed in the box, a Facet a Face and its edges or nothing, what a Clip
/// leaves out cut away, circles as their chords, Screens and Surfaces
/// whose transform has no Matrix, Place or View kept (as a Translate,
/// Rotates and the command). The machine's screen is `screen` (w, h): the
/// reference eye is over its centre. It stops where the caps could count
/// nothing more.
pub fn lower(list: &[u8], kept: &[Vec<u8>], screen: (u16, u16)) -> Vec<u8> {
    let eye = (screen.0 as f64 / 2.0, screen.1 as f64 / 2.0);
    let mut out = Out { bytes: Vec::with_capacity(list.len() * 2), at: Some([0; 3]), segments: 0, faces: 0 };
    let start = Pen { m: Transform::IDENTITY, plain: true };
    let mut pen = start;
    let mut stack: Vec<Pen> = Vec::with_capacity(STACK_DEPTH);
    let mut point = [0.0f64; 3];
    let mut clip: Option<Clip> = None;
    let units = |p: [i64; 3]| p.map(|x| x as f64 / 16.0);
    let unit_circle: [(f64, f64); CIRCLE_CHORDS] = std::array::from_fn(|k| (k as f64 / CIRCLE_CHORDS as f64 * std::f64::consts::TAU).sin_cos());
    walk(list, kept, &mut |step| {
        if out.full() {
            return;
        }
        let a = step.operands;
        let c = step.opcode;
        match c {
            op::CLIP => {
                let r = [u16_at(a, 0), u16_at(a, 2), u16_at(a, 4), u16_at(a, 6)].map(|x| x as f64);
                clip = (r[2] > 0.0 && r[3] > 0.0).then_some(Clip { r: [r[0], r[1], r[0] + r[2], r[1] + r[3]], eye });
            }
            v0::COLOUR | v0::WIDTH => {
                out.bytes.push(c);
                out.bytes.extend_from_slice(a);
            }
            v0::MOVE => point = pen.m.apply(units(xyz_at(a, 0))),
            v0::LINE => {
                let from = point;
                point = pen.m.apply(units(xyz_at(a, 0)));
                out.segment(clip.as_ref(), from, point);
            }
            v0::POINT => out.dot(clip.as_ref(), point),
            v0::CIRCLE => {
                let r = u16_at(a, 0) as f64 / 16.0;
                let ring: Vec<[f64; 3]> = unit_circle
                    .iter()
                    .map(|&(s, co)| {
                        let v = pen.m.linear([r * co, r * s, 0.0]);
                        [point[0] + v[0], point[1] + v[1], point[2] + v[2]]
                    })
                    .collect();
                for k in 0..ring.len() {
                    if out.full() {
                        break;
                    }
                    out.segment(clip.as_ref(), ring[k], ring[(k + 1) % ring.len()]);
                }
            }
            v0::PUSH => stack.push(pen),
            v0::POP => pen = stack.pop().unwrap_or(start),
            v0::TRANSLATE => pen.m.translate(units(xyz_at(a, 0))),
            v0::ROTATE => pen.m.rotate(a[0], u16_at(a, 1) as f64 / 65_536.0),
            v0::SCALE => pen.m.scale(u16_at(a, 0) as f64 / 256.0),
            op::MATRIX => {
                pen.m = compose(&pen.m, &Transform { m: q14(mat_at(a, 0)), t: [0.0; 3] });
                pen.plain = false;
            }
            op::PLACE => {
                let p = xyz32_at(a, 0).map(|x| x as f64 / 16.0);
                pen.m = compose(&pen.m, &Transform { m: q14(mat_at(a, 12)), t: p });
                pen.plain = false;
            }
            op::VIEW => {
                let r = q14(mat_at(a, 18));
                let rt: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| r[j][i]));
                let turned = Transform { m: rt, t: [0.0; 3] };
                let c = xyz32_at(a, 6).map(|x| -(x as f64) / 16.0);
                let o = units(xyz_at(a, 0));
                pen.m = Transform { m: rt, t: { let t = turned.apply(c); [t[0] + o[0], t[1] + o[1], t[2] + o[2]] } };
                pen.plain = false;
            }
            v0::FACE | op::FACET => {
                let (n, edges, at) = if c == v0::FACE { (a[0] as usize, 0, 1) } else { (a[0] as usize, a[1], 2) };
                let k: Vec<[f64; 3]> = (0..n).map(|i| pen.m.apply(units(xyz_at(a, at + 6 * i)))).collect();
                if c == op::FACET {
                    let (e1, e2) = (sub(k[1], k[0]), sub(k[2], k[0]));
                    let normal = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
                    let to_eye = sub([eye.0, eye.1, -EYE_DISTANCE], k[0]);
                    if normal[0] * to_eye[0] + normal[1] * to_eye[1] + normal[2] * to_eye[2] <= 0.0 {
                        return;
                    }
                }
                out.face(clip.as_ref(), &k);
                for i in 0..n {
                    if edges & 1 << i != 0 && !out.full() {
                        out.segment(clip.as_ref(), k[i], k[(i + 1) % n]);
                    }
                }
            }
            v0::SCREEN | v0::SURFACE if pen.plain => out.panel(&pen.m, c, a),
            _ => {}
        }
    });
    out.bytes
}

/// A kept list is at most this long, and so is a list `measure` runs.
pub const MAX_KEPT_LIST: usize = MAX_LIST;

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(out: &[u8], id: usize) -> &[u8] {
        &out[id * RECORD..][..RECORD]
    }
    fn i32s(r: &[u8], at: usize) -> i32 {
        i32::from_le_bytes(r[at..at + 4].try_into().unwrap())
    }
    const VGA: (u16, u16) = (640, 480);

    #[test]
    fn rotation_values_are_not_near_a_half() {
        for a in 0..=u16::MAX {
            let t = a as f64 / 65_536.0 * std::f64::consts::TAU;
            for v in [t.cos() * 16384.0, t.sin() * 16384.0] {
                let f = v - v.floor();
                assert!((f - 0.5).abs() > 1e-7, "angle {a}: {v}");
            }
        }
    }

    #[test]
    fn mark_projects_from_the_reference_eye() {
        // Box point (320, 240, 0) lands on the glass at its own place.
        let list = [op::MARK, 3, 0x00, 0x14, 0x00, 0x0F, 0, 0];
        let mut out = vec![0u8; 4 * RECORD];
        let m = measure(&list, &[], VGA, &mut out, 4);
        assert_eq!(m.written, 1);
        let r = rec(&out, 3);
        assert_eq!(r[2], VALID | FRONT | ON_SCREEN);
        assert_eq!((i32s(r, 16), i32s(r, 20), i32s(r, 24)), (5120, 3840, 15360));
        // On a larger screen the eye is over its centre.
        let list = [op::MARK, 0, 0x00, 0x20, 0x00, 0x18, 0, 0];
        measure(&list, &[], (1024, 768), &mut out, 1);
        assert_eq!((i32s(&out, 16), i32s(&out, 20)), (8192, 6144));
    }

    #[test]
    fn a_ray_finds_the_nearest_body() {
        let mut l = Vec::new();
        for (id, z) in [(1u8, 4000i16), (2, 2000)] {
            l.extend([v0::PUSH, v0::TRANSLATE, 0, 0, 0, 0]);
            l.extend(z.to_le_bytes());
            l.extend([op::BODY, id, 100, 0, 1, v0::POP]);
        }
        l.extend([op::RAY, 5]);
        l.extend(10_000u32.to_le_bytes());
        l.extend([10, 0, 1]);
        let mut out = vec![0u8; 8 * RECORD];
        let m = measure(&l, &[], VGA, &mut out, 8);
        let r = rec(&out, 5);
        assert_eq!((r[1], r[2], r[3], i32s(r, 4)), (kind::RAY, VALID | HIT, 2, 2000));
        // 9 commands, 2 Bodies, 2 Translates (no extra), 1 query of 2 bodies.
        assert_eq!(m.work, 9 * work::COMMAND + 2 * work::TRANSFORM + work::QUERY + 2 * work::BODY_TESTED);
    }

    #[test]
    fn frame_of_a_rotation_is_orthonormal() {
        let list = [v0::ROTATE, 1, 0x00, 0x20, op::FRAME, 0];
        let mut out = vec![0u8; RECORD];
        measure(&list, &[], VGA, &mut out, 1);
        let m: Vec<i16> = (0..9).map(|i| i16::from_le_bytes([out[4 + 2 * i], out[5 + 2 * i]])).collect();
        // An eighth of a turn about y.
        assert_eq!(m, vec![11585, 0, 11586, 0, 16384, 0, -11585, 0, 11586]);
    }

    #[test]
    fn calls_run_kept_lists_between_a_push_and_a_pop() {
        let mut kept = vec![Vec::new(); SLOTS];
        // Slot 2: translate and mark, then a stray Pop that ends it.
        kept[2] = vec![v0::TRANSLATE, 16, 0, 0, 0, 0, 0, op::MARK, 1, 0, 0, 0, 0, 0, 0, v0::POP, op::MARK, 9, 0, 0, 0, 0, 0, 0];
        let list = [op::CALL, 2, op::MARK, 2, 0, 0, 0, 0, 0, 0, op::CALL, 7];
        let mut out = vec![0u8; 10 * RECORD];
        let m = measure(&list, &kept, VGA, &mut out, 10);
        assert_eq!(m.written, 2, "mark 9 is after the kept list's end");
        assert_eq!(i32s(rec(&out, 1), 4), 16);
        assert_eq!(i32s(rec(&out, 2), 4), 0, "the transform is back after the Call");
        // A Call of a slot above 127 ends the list.
        assert_eq!(walk(&[op::CALL, 128, v0::POINT], &kept, &mut |_| {}), 0);
    }

    #[test]
    fn a_list_runs_at_most_32768_commands() {
        let kept = vec![vec![v0::POINT; 16_384]; 4];
        let list: Vec<u8> = [op::CALL, 0].repeat(4).into_iter().chain([v0::POINT]).collect();
        assert_eq!(walk(&list, &kept, &mut |_| {}), MAX_RUN);
    }

    #[test]
    fn far_points_are_drawn_where_they_are() {
        // A Place 10,000 units deep: the lowered list reaches it by Scales.
        let mut l = vec![op::PLACE];
        for v in [0i32, 0, 160_000] {
            l.extend(v.to_le_bytes());
        }
        for v in [16384i16, 0, 0, 0, 16384, 0, 0, 0, 16384] {
            l.extend(v.to_le_bytes());
        }
        l.extend([v0::MOVE, 0, 0, 0, 0, 0, 0, v0::POINT]);
        let low = lower(&l, &[], VGA);
        let mut st = crate::vector3::State::default();
        let mut dots = Vec::new();
        for c in crate::vector3::decode(&low) {
            if let Some(crate::vector3::Figure::Point(p)) = st.step(&c) {
                dots.push(p);
            }
        }
        assert_eq!(dots, [[0.0, 0.0, 10_000.0]]);
    }

    #[test]
    fn facets_show_their_front_and_clip_cuts() {
        let tri = |a: [i16; 3], b: [i16; 3], c: [i16; 3]| {
            let mut v = vec![op::FACET, 3, 0b111];
            for p in [a, b, c] {
                for x in p {
                    v.extend(x.to_le_bytes());
                }
            }
            v
        };
        // Anticlockwise on the glass (y down): the front.
        let front = tri([0, 0, 0], [0, 160, 0], [160, 0, 0]);
        let back = tri([0, 0, 0], [160, 0, 0], [0, 160, 0]);
        let p = crate::vector3::counts(&lower(&front, &[], VGA), 0);
        assert_eq!((p.faces, p.counted), (1, 3));
        let p = crate::vector3::counts(&lower(&back, &[], VGA), 0);
        assert_eq!((p.faces, p.counted), (0, 0));
        // A clip through the middle of the face: one corner is cut off.
        let mut clipped = vec![op::CLIP, 0, 0, 0, 0, 5, 0, 100, 0];
        clipped.extend(&front);
        let p = crate::vector3::counts(&lower(&clipped, &[], VGA), 0);
        assert_eq!((p.faces, p.counted), (2, 3), "a quad left of the triangle: 2 triangles; 3 edges cut");
    }

    #[test]
    fn panels_under_plain_transforms_keep_their_corners() {
        let mut l = vec![v0::TRANSLATE, 0, 10, 0, 20, 0, 30, v0::ROTATE, 1, 0, 0x10, v0::ROTATE, 2, 0x34, 0x12, v0::SCALE, 0x80, 0x01];
        l.extend([v0::SURFACE, 0, 0, 0, 0, 128, 2, 224, 1, 0, 40, op::MATRIX]);
        l.extend([0u8; 18]);
        let mut corners = |list: &[u8]| {
            let mut st = crate::vector3::State::default();
            crate::vector3::decode(list).filter_map(|c| st.step(&c)).filter_map(|f| if let crate::vector3::Figure::Surface(_, _, k) = f { Some(k) } else { None }).collect::<Vec<_>>()
        };
        let want = corners(&l);
        let got = corners(&lower(&l, &[], VGA));
        assert_eq!(got.len(), 1);
        for (a, b) in want[0].iter().zip(&got[0]) {
            for k in 0..3 {
                assert!((a[k] - b[k]).abs() < 0.1, "{want:?} {got:?}");
            }
        }
    }
}
