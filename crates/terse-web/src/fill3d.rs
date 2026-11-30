//! Host-only 3D face fill, studio lighting, and cast shadows for `terse-web`
//! (no Terse v0 spec changes; mirrors `terse-host/src/fill3d.rs`).

use std::sync::atomic::{AtomicU8, Ordering};

use terse_core::vector3::{
    EYE_DISTANCE, EYE_X, EYE_Y, Figure, MAX_EYE_OFFSET, NEAR_Z, State, Transform, decode, to_glass,
};
use terse_core::Primitive;

type Rgba = [u8; 4];

const FLAG_FILL: u8 = 1;
const FLAG_SHADE: u8 = 2;
const FLAG_SHADOWS: u8 = 4;

// Enabled by default on the web try page; toggled via `tw_set_fill3d`.
static FLAGS: AtomicU8 = AtomicU8::new(FLAG_FILL | FLAG_SHADE | FLAG_SHADOWS);

/// The page's paper look (try.js: 0 off, 1 pencil, 2 engraving): faces are
/// shaded as ink, the side away from the light darker (as terse-host does).
static PAPER: AtomicU8 = AtomicU8::new(0);

pub fn set_paper(code: u8) {
    PAPER.store(code, Ordering::Relaxed);
}

pub fn get_paper() -> u8 {
    PAPER.load(Ordering::Relaxed)
}

fn paper() -> bool {
    PAPER.load(Ordering::Relaxed) != 0
}

pub fn set_enabled(on: bool) {
    FLAGS.store(if on { FLAG_FILL | FLAG_SHADE | FLAG_SHADOWS } else { 0 }, Ordering::Relaxed);
}

fn eye_point(eye: (f32, f32), screen: (f64, f64)) -> (f64, f64) {
    let m = MAX_EYE_OFFSET;
    (screen.0 * 0.5 + eye.0.clamp(-m, m) as f64, screen.1 * 0.5 + eye.1.clamp(-m, m) as f64)
}

#[inline]
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[inline]
fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = dot(v, v).sqrt();
    if l < 1e-12 { [0.0, 0.0, -1.0] } else { [v[0] / l, v[1] / l, v[2] / l] }
}

fn ray_hits_tri(orig: [f64; 3], dir: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> bool {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let h = cross(dir, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-9 {
        return false;
    }
    let inv = 1.0 / det;
    let s = sub(orig, a);
    let u = dot(s, h) * inv;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = cross(s, e1);
    let v = dot(dir, q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    dot(e2, q) * inv > 0.75
}

fn clip_tri_near(v: [[f64; 3]; 3]) -> Vec<[f64; 3]> {
    let near = NEAR_Z + 1.0;
    let mut out = Vec::with_capacity(4);
    for i in 0..3 {
        let a = v[i];
        let b = v[(i + 1) % 3];
        let da = a[2] - near;
        let db = b[2] - near;
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, near]);
        }
    }
    out
}

fn to_unit16(v: f64) -> i16 {
    (v * 16.0).round().clamp(i16::MIN as f64, i16::MAX as f64) as i16
}

fn push_tri_projected(a: [f64; 3], b: [f64; 3], c: [f64; 3], eye_xy: (f64, f64), rgba: Rgba, out: &mut Vec<Primitive>) {
    let poly = clip_tri_near([a, b, c]);
    if poly.len() < 3 {
        return;
    }
    let g: Vec<(i16, i16)> = poly
        .iter()
        .map(|&p| {
            let (gx, gy) = to_glass(p, eye_xy);
            (to_unit16(gx), to_unit16(gy))
        })
        .collect();
    for i in 1..(g.len() - 1) {
        out.push(Primitive::Triangle {
            x0: g[0].0,
            y0: g[0].1,
            x1: g[i].0,
            y1: g[i].1,
            x2: g[i + 1].0,
            y2: g[i + 1].1,
            rgba,
        });
    }
}

struct FacePoly {
    v: [[f64; 3]; 4],
    len: usize,
    proj: [(f64, f64); 4],
    bb_min: (f64, f64),
    bb_max: (f64, f64),
    fallback: Rgba,
    centroid: [f64; 3],
    normal: [f64; 3],
}

fn poly2d_overlap_point(a: &[(f64, f64)], b: &[(f64, f64)]) -> Option<(f64, f64)> {
    let mut area_b = 0.0;
    for i in 0..b.len() {
        let p = b[i];
        let q = b[(i + 1) % b.len()];
        area_b += p.0 * q.1 - q.0 * p.1;
    }
    if area_b.abs() < 1e-3 {
        return None;
    }
    let sign = if area_b > 0.0 { 1.0 } else { -1.0 };

    let mut cur = [(0.0, 0.0); 12];
    let mut cur_n = a.len().min(12);
    cur[..cur_n].copy_from_slice(&a[..cur_n]);
    let mut nxt = [(0.0, 0.0); 12];

    for i in 0..b.len() {
        if cur_n < 3 {
            return None;
        }
        let p = b[i];
        let q = b[(i + 1) % b.len()];
        let ex = q.0 - p.0;
        let ey = q.1 - p.1;
        let side = |r: (f64, f64)| sign * (ex * (r.1 - p.1) - ey * (r.0 - p.0));

        let mut nxt_n = 0usize;
        for j in 0..cur_n {
            let s = cur[j];
            let e = cur[(j + 1) % cur_n];
            let ds = side(s);
            let de = side(e);
            let ins = ds >= 0.0;
            let ine = de >= 0.0;
            if ins && nxt_n < 12 {
                nxt[nxt_n] = s;
                nxt_n += 1;
            }
            if ins != ine && nxt_n < 12 {
                let denom = ds - de;
                if denom.abs() > 1e-12 {
                    let t = (ds / denom).clamp(0.0, 1.0);
                    nxt[nxt_n] = (s.0 + (e.0 - s.0) * t, s.1 + (e.1 - s.1) * t);
                    nxt_n += 1;
                }
            }
        }
        cur[..nxt_n].copy_from_slice(&nxt[..nxt_n]);
        cur_n = nxt_n;
    }
    if cur_n < 3 {
        return None;
    }
    let mut area = 0.0;
    let (mut sx, mut sy) = (0.0, 0.0);
    for i in 0..cur_n {
        let p = cur[i];
        let q = cur[(i + 1) % cur_n];
        area += p.0 * q.1 - q.0 * p.1;
        sx += p.0;
        sy += p.1;
    }
    if area.abs() < 1e-2 {
        return None;
    }
    Some((sx / cur_n as f64, sy / cur_n as f64))
}

fn depth_sort_faces(faces: &[FacePoly], eye3: [f64; 3]) -> Vec<usize> {
    let n = faces.len();
    if n <= 1 {
        return (0..n).collect();
    }
    if n > 600 {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| faces[b].centroid[2].total_cmp(&faces[a].centroid[2]).then(a.cmp(&b)));
        return order;
    }

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut indeg: Vec<u32> = vec![0; n];

    for i in 0..n {
        let a = &faces[i];
        for j in (i + 1)..n {
            let b = &faces[j];
            if a.bb_max.0 <= b.bb_min.0 + 0.05
                || b.bb_max.0 <= a.bb_min.0 + 0.05
                || a.bb_max.1 <= b.bb_min.1 + 0.05
                || b.bb_max.1 <= a.bb_min.1 + 0.05
            {
                continue;
            }
            let Some((sx, sy)) = poly2d_overlap_point(&a.proj[..a.len], &b.proj[..b.len]) else {
                continue;
            };
            let dir = [sx - eye3[0], sy - eye3[1], EYE_DISTANCE];
            let da = dot(dir, a.normal);
            let db = dot(dir, b.normal);
            if da.abs() < 1e-6 || db.abs() < 1e-6 {
                continue;
            }
            let ta = dot(sub(a.v[0], eye3), a.normal) / da;
            let tb = dot(sub(b.v[0], eye3), b.normal) / db;
            if ta > tb + 4e-4 {
                adj[i].push(j);
                indeg[j] += 1;
            } else if tb > ta + 4e-4 {
                adj[j].push(i);
                indeg[i] += 1;
            } else {
                adj[i].push(j);
                indeg[j] += 1;
            }
        }
    }

    let mut emitted = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for _ in 0..n {
        let mut best: Option<usize> = None;
        for i in 0..n {
            if !emitted[i] && indeg[i] == 0 {
                if best.map_or(true, |b| faces[i].centroid[2] > faces[b].centroid[2]) {
                    best = Some(i);
                }
            }
        }
        let pick = match best {
            Some(i) => i,
            None => (0..n)
                .filter(|&i| !emitted[i])
                .max_by(|&a, &b| faces[a].centroid[2].total_cmp(&faces[b].centroid[2]).then(b.cmp(&a)))
                .unwrap(),
        };
        emitted[pick] = true;
        order.push(pick);
        for &next in &adj[pick] {
            indeg[next] = indeg[next].saturating_sub(1);
        }
    }
    order
}

fn dominant_edge_colour(fp: &FacePoly, lines: &[([f64; 3], [f64; 3], Rgba)]) -> Option<Rgba> {
    let mut votes: Vec<(Rgba, u32)> = Vec::new();
    let close = |p: [f64; 3], q: [f64; 3]| {
        let d = sub(p, q);
        dot(d, d) < 1.5
    };
    let touches_vertex = |p: [f64; 3]| fp.v[..fp.len].iter().any(|&v| close(p, v));
    for &(a, b, rgba) in lines {
        if rgba[3] == 0 {
            continue;
        }
        if touches_vertex(a) && touches_vertex(b) {
            if let Some(e) = votes.iter_mut().find(|(c, _)| *c == rgba) {
                e.1 += 1;
            } else {
                votes.push((rgba, 1));
            }
        }
    }
    votes.into_iter().max_by_key(|&(_, n)| n).map(|(c, _)| c)
}

fn depth_cue(z: f64) -> f64 {
    let f = (EYE_DISTANCE / (EYE_DISTANCE + z.max(-400.0))).clamp(0.45, 1.15);
    0.55 + 0.45 * f
}

pub fn emit_filled_faces(list: &[u8], eye: (f32, f32), view: &Transform, out: &mut Vec<Primitive>) {
    emit_filled_faces_in(list, eye, (640.0, 480.0), view, out);
}

pub fn emit_filled_faces_in(list: &[u8], eye: (f32, f32), screen: (f64, f64), view: &Transform, out: &mut Vec<Primitive>) {
    let f = FLAGS.load(Ordering::Relaxed);
    if f & FLAG_FILL == 0 || list.is_empty() {
        return;
    }
    let shade = f & FLAG_SHADE != 0;
    let shadows = f & FLAG_SHADOWS != 0;

    let eye_xy = eye_point(eye, screen);
    let eye3 = [eye_xy.0, eye_xy.1, -EYE_DISTANCE];
    let moved = *view != Transform::IDENTITY;

    let mut state = State::default();
    let mut faces: Vec<FacePoly> = Vec::new();
    let mut lines: Vec<([f64; 3], [f64; 3], Rgba)> = Vec::new();

    for cmd in decode(list) {
        let Some(fig) = state.step(&cmd) else { continue };
        match fig {
            Figure::Line(a, b) => {
                let (a, b) = if moved { (view.apply(a), view.apply(b)) } else { (a, b) };
                lines.push((a, b, state.rgba));
            }
            Figure::Face(corners) => {
                let len = corners.len().min(4);
                if len < 3 {
                    continue;
                }
                let mut v = [[0.0; 3]; 4];
                for i in 0..len {
                    v[i] = if moved { view.apply(corners[i]) } else { corners[i] };
                }
                let mut n_raw = cross(sub(v[1], v[0]), sub(v[2], v[0]));
                if dot(n_raw, n_raw) < 1e-12 && len == 4 {
                    n_raw = cross(sub(v[2], v[0]), sub(v[3], v[0]));
                }
                if dot(n_raw, n_raw) < 1e-12 {
                    continue;
                }
                let inv = 1.0 / len as f64;
                let mut centroid = [0.0; 3];
                let mut proj = [(0.0, 0.0); 4];
                let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
                let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
                for i in 0..len {
                    centroid[0] += v[i][0] * inv;
                    centroid[1] += v[i][1] * inv;
                    centroid[2] += v[i][2] * inv;
                    let p = if v[i][2] >= NEAR_Z + 1.0 {
                        to_glass(v[i], eye_xy)
                    } else {
                        to_glass([v[i][0], v[i][1], NEAR_Z + 1.0], eye_xy)
                    };
                    proj[i] = p;
                    min_x = min_x.min(p.0);
                    max_x = max_x.max(p.0);
                    min_y = min_y.min(p.1);
                    max_y = max_y.max(p.1);
                }
                let to_eye = sub(eye3, centroid);
                let mut normal = norm(n_raw);
                if dot(normal, to_eye) < 0.0 {
                    normal = [-normal[0], -normal[1], -normal[2]];
                }
                faces.push(FacePoly {
                    v,
                    len,
                    proj,
                    bb_min: (min_x, min_y),
                    bb_max: (max_x, max_y),
                    fallback: state.rgba,
                    centroid,
                    normal,
                });
            }
            _ => {}
        }
    }

    if faces.is_empty() {
        return;
    }

    let light = norm([-0.42, -0.64, -0.64]);

    if shadows {
        let shadow_lights = [
            (norm([-0.46, -0.70, -0.55]), 14u8),
            (norm([-0.38, -0.58, -0.72]), 22u8),
        ];
        for (l_dir, alpha) in shadow_lights {
            let rgba = if paper() { [255, 255, 255, alpha.saturating_mul(2)] } else { [0, 0, 0, alpha] };
            for fp in &faces {
                if fp.centroid[2] >= -1.0 || dot(fp.normal, light) <= 0.35 {
                    continue;
                }
                let proj = |p: [f64; 3]| -> [f64; 3] {
                    if p[2] >= 0.0 {
                        p
                    } else {
                        let t = -p[2] / (-l_dir[2]);
                        [p[0] - l_dir[0] * t, p[1] - l_dir[1] * t, 0.0]
                    }
                };
                push_tri_projected(proj(fp.v[0]), proj(fp.v[1]), proj(fp.v[2]), eye_xy, rgba, out);
                if fp.len == 4 {
                    push_tri_projected(proj(fp.v[0]), proj(fp.v[2]), proj(fp.v[3]), eye_xy, rgba, out);
                }
            }
        }
    }

    let order = depth_sort_faces(&faces, eye3);

    for idx in order {
        let fp = &faces[idx];
        let edge_col = dominant_edge_colour(fp, &lines);
        let base = edge_col.unwrap_or(fp.fallback);
        let solid_only = edge_col.is_none();

        let diff = dot(fp.normal, light).max(0.0);
        let mut k = if shade {
            let hemi = 0.5 - 0.5 * fp.normal[1];
            if solid_only {
                0.32 + 0.88 * diff + 0.22 * hemi
            } else {
                0.22 + 0.60 * diff + 0.14 * hemi
            }
        } else if solid_only {
            1.0
        } else {
            0.70
        };

        if shadows && !solid_only && diff > 0.02 {
            const UV9: [(f64, f64); 9] = [
                (0.12, 0.41), (0.22, 0.78), (0.31, 0.12),
                (0.41, 0.59), (0.50, 0.22), (0.59, 0.88),
                (0.69, 0.31), (0.78, 0.69), (0.88, 0.50),
            ];
            let mut hits = 0u32;
            for &(ru, rv) in &UV9 {
                let pt = if fp.len == 4 {
                    let w0 = (1.0 - ru) * (1.0 - rv);
                    let w1 = ru * (1.0 - rv);
                    let w2 = ru * rv;
                    let w3 = (1.0 - ru) * rv;
                    [
                        w0 * fp.v[0][0] + w1 * fp.v[1][0] + w2 * fp.v[2][0] + w3 * fp.v[3][0],
                        w0 * fp.v[0][1] + w1 * fp.v[1][1] + w2 * fp.v[2][1] + w3 * fp.v[3][1],
                        w0 * fp.v[0][2] + w1 * fp.v[1][2] + w2 * fp.v[2][2] + w3 * fp.v[3][2],
                    ]
                } else {
                    let (u, v) = if ru + rv > 1.0 { (1.0 - ru, 1.0 - rv) } else { (ru, rv) };
                    let w0 = 1.0 - u - v;
                    [
                        w0 * fp.v[0][0] + u * fp.v[1][0] + v * fp.v[2][0],
                        w0 * fp.v[0][1] + u * fp.v[1][1] + v * fp.v[2][1],
                        w0 * fp.v[0][2] + u * fp.v[1][2] + v * fp.v[2][2],
                    ]
                };
                let orig = [
                    pt[0] + fp.normal[0] * 1.2,
                    pt[1] + fp.normal[1] * 1.2,
                    pt[2] + fp.normal[2] * 1.2,
                ];
                let hit = faces.iter().enumerate().any(|(j, other)| {
                    j != idx
                        && (ray_hits_tri(orig, light, other.v[0], other.v[1], other.v[2])
                            || (other.len == 4 && ray_hits_tri(orig, light, other.v[0], other.v[2], other.v[3])))
                });
                if hit {
                    hits += 1;
                }
            }
            if hits > 0 {
                let occ = hits as f64 / UV9.len() as f64;
                let ramp = (diff / 0.30).min(1.0);
                k *= 1.0 - 0.42 * occ * ramp;
            }
        }

        k *= (if solid_only { 1.0 } else { 0.78 }) * depth_cue(fp.centroid[2]);
        let ch = |v: u8| ((v as f64 * k).round().clamp(0.0, 255.0)) as u8;
        let mut rgba = [ch(base[0]), ch(base[1]), ch(base[2]), base[3]];
        if paper() {
            let lit = if shade { (k / if solid_only { 1.2 } else { 0.75 }).clamp(0.0, 1.0) } else { 0.6 };
            let dark = (0.05 + 0.55 * (1.0 - lit)) * depth_cue(fp.centroid[2]);
            let mx = base[0].max(base[1]).max(base[2]).max(1) as f64;
            let hue = |v: u8| ((v as f64 / mx * 255.0 * dark).round().clamp(0.0, 255.0)) as u8;
            rgba = [hue(base[0]), hue(base[1]), hue(base[2]), base[3]];
        }
        push_tri_projected(fp.v[0], fp.v[1], fp.v[2], eye_xy, rgba, out);
        if fp.len == 4 {
            push_tri_projected(fp.v[0], fp.v[2], fp.v[3], eye_xy, rgba, out);
        }
    }
}
