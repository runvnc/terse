//! Host-only 3D face fill, lighting, and shadow presentation for v0 Device 9
//! display lists (`--3d-fill`, `--no-3d-shade`, `--3d-shadows`).
//!
//! No spec or display-list changes: derives outward surface normals from
//! existing `v3_face3`/`v3_face4` triangles, infers each face's base colour
//! from the dominant colour of edges touching its vertices (or active
//! `v3_colour`), shades with a default studio key light, and optionally casts
//! ray-tested shadows between faces and behind elevated panels.

use std::sync::atomic::{AtomicU8, Ordering};

use terse_core::Primitive;
use terse_core::vector::Rgba;
use terse_core::vector3::{EYE_DISTANCE, Figure, NEAR_Z, Panel, State, Transform, decode, depth_cue, to_glass};

use crate::display::{Eye, eye_point};

/// Host-only 3D solid presentation options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fill3d {
    /// Fill `v3_face3`/`v3_face4` triangles using dominant edge colour.
    pub fill: bool,
    /// Apply studio key-light + hemisphere shading (implied by `fill` unless overridden).
    pub shade: bool,
    /// Cast ray-tested shadows between faces and soft drop shadows behind panels.
    pub shadows: bool,
}

static FLAGS: AtomicU8 = AtomicU8::new(0);

impl Fill3d {
    pub fn enabled(self) -> bool {
        self.fill || self.shadows
    }

    pub fn bits(self) -> u8 {
        (self.fill as u8) | ((self.shade as u8) << 1) | ((self.shadows as u8) << 2)
    }

    fn from_bits(b: u8) -> Self {
        Fill3d { fill: b & 1 != 0, shade: b & 2 != 0, shadows: b & 4 != 0 }
    }
}

pub fn set(opts: Fill3d) {
    FLAGS.store(opts.bits(), Ordering::Relaxed);
}

pub fn get() -> Fill3d {
    Fill3d::from_bits(FLAGS.load(Ordering::Relaxed))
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

#[inline]
fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub(a, b);
    dot(d, d)
}

/// Möller–Trumbore ray-triangle intersection (returns `true` if hit at `t > 0.5`).
fn ray_hits_tri(orig: [f64; 3], dir: [f64; 3], v0: [f64; 3], v1: [f64; 3], v2: [f64; 3]) -> bool {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let pvec = cross(dir, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-9 {
        return false;
    }
    let inv_det = 1.0 / det;
    let tvec = sub(orig, v0);
    let u = dot(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let qvec = cross(tvec, e1);
    let v = dot(dir, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let t = dot(e2, qvec) * inv_det;
    t > 0.5
}

/// Clip triangle `(v0, v1, v2)` against `z >= NEAR_CLIP`, returning 0, 3, or 4 vertices.
fn clip_near(tri: [[f64; 3]; 3]) -> ([ [f64; 3]; 4 ], usize) {
    const NEAR_CLIP: f64 = NEAR_Z + 1.0;
    let mut out = [[0.0; 3]; 4];
    let mut n = 0usize;
    for i in 0..3 {
        let a = tri[i];
        let b = tri[(i + 1) % 3];
        let ia = a[2] >= NEAR_CLIP;
        let ib = b[2] >= NEAR_CLIP;
        if ia && n < 4 {
            out[n] = a;
            n += 1;
        }
        if ia != ib && n < 4 {
            let t = (NEAR_CLIP - a[2]) / (b[2] - a[2]);
            out[n] = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, NEAR_CLIP];
            n += 1;
        }
    }
    (out, n)
}

#[inline]
fn to_i16_sixteenths(v: f64) -> i16 {
    (v * 16.0).round().clamp(i16::MIN as f64, i16::MAX as f64) as i16
}

fn push_tri_projected(v0: [f64; 3], v1: [f64; 3], v2: [f64; 3], eye_xy: (f64, f64), rgba: Rgba, out: &mut Vec<Primitive>) {
    let (clipped, n) = clip_near([v0, v1, v2]);
    if n < 3 {
        return;
    }
    let proj = |p: [f64; 3]| {
        let (gx, gy) = to_glass(p, eye_xy);
        (to_i16_sixteenths(gx), to_i16_sixteenths(gy))
    };
    let (x0, y0) = proj(clipped[0]);
    for i in 1..n - 1 {
        let (x1, y1) = proj(clipped[i]);
        let (x2, y2) = proj(clipped[i + 1]);
        out.push(Primitive::Triangle { x0, y0, x1, y1, x2, y2, rgba });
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

/// Returns a 2D point strictly inside the intersection of two convex 2D polygons
/// (`a` and `b`, each 3 or 4 vertices), or `None` if their interiors do not overlap.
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

/// Topologically sorts `faces` far-to-near using exact 3D ray-plane depth at
/// 2D polygon overlaps, falling back to `centroid[2]` for disjoint faces or cycles.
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
                // Coplanar overlapping faces (e.g. ship exhaust/cockpit decals, UI labels):
                // preserve program emission order (i < j => draw i before j).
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
            None => {
                // Break any rare cyclic overlap by choosing the farthest remaining face.
                (0..n)
                    .filter(|&i| !emitted[i])
                    .max_by(|&a, &b| faces[a].centroid[2].total_cmp(&faces[b].centroid[2]).then(b.cmp(&a)))
                    .unwrap()
            }
        };
        emitted[pick] = true;
        order.push(pick);
        for &next in &adj[pick] {
            indeg[next] = indeg[next].saturating_sub(1);
        }
    }
    order
}

/// Emits soft drop shadows behind elevated front-facing panels (drawn BEFORE panels).
pub fn emit_panel_shadows(panels: &[Panel], eye: Eye, out: &mut Vec<Primitive>) {
    let opts = get();
    if !opts.shadows || panels.is_empty() {
        return;
    }
    let eye_xy = eye_point(eye);
    for p in panels {
        if !p.front {
            continue;
        }
        let c = p.corners;
        let avg_z = (c[0][2] + c[1][2] + c[2][2] + c[3][2]) * 0.25;
        let elev = (-avg_z).max(0.0);
        let shift = if elev > 0.5 { (elev * 0.22).clamp(2.5, 14.0) } else { 3.0 };
        // Two concentric soft shadow layers (outer faint penumbra, inner umbra).
        for &(scale, pad, alpha) in &[(1.25, 2.5, 18u8), (0.85, 0.5, 34u8)] {
            let dx = shift * 0.72 * scale;
            let dy = shift * 1.00 * scale;
            let ctr = [
                (c[0][0] + c[1][0] + c[2][0] + c[3][0]) * 0.25,
                (c[0][1] + c[1][1] + c[2][1] + c[3][1]) * 0.25,
                avg_z,
            ];
            let sh = c.map(|pt| {
                let vx = pt[0] - ctr[0];
                let vy = pt[1] - ctr[1];
                let len = (vx * vx + vy * vy).sqrt().max(1.0);
                [pt[0] + dx + vx / len * pad, pt[1] + dy + vy / len * pad, pt[2] + 2.0]
            });
            let rgba = [0, 0, 0, alpha];
            push_tri_projected(sh[0], sh[1], sh[2], eye_xy, rgba, out);
            push_tri_projected(sh[0], sh[2], sh[3], eye_xy, rgba, out);
        }
    }
}

/// Emits painter-sorted filled/shaded `Primitive::Triangle`s for all `v3_face3`/`v3_face4`
/// commands in `list`, BEFORE the wireframe segments.
pub fn emit_filled_faces(list: &[u8], eye: Eye, view: &Transform, out: &mut Vec<Primitive>) {
    let opts = get();
    if !opts.fill || list.is_empty() {
        return;
    }

    let eye_xy = eye_point(eye);
    let eye3 = [eye_xy.0, eye_xy.1, -EYE_DISTANCE];
    let moved = *view != Transform::IDENTITY;

    // 1. Walk the v0 display list to collect convex faces (tris/quads) and coloured line segments.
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
                // v0 faces are double-sided: orient normal towards the eye.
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

    // 3. Default studio key light (upper-left-front in Terse's +x right, +y down, +z away).
    let light = norm([-0.42, -0.64, -0.64]);

    // 3b. Planar drop shadows onto the glass plane (z = 0) for elevated
    // (z < 0) shapes, from one light, each offset in proportion to its
    // height. Faces that face the viewer are gathered into objects: a face
    // whose footprint lies within an object's (a button on a title bar, a
    // bevel round a cap, a swatch on a menu) and no farther back than it
    // belongs to that object, which casts one shadow, its footprint at its
    // own height; so stacked faces do not each cast a shadow of their own
    // at another offset, darkening one another. Other faces cast their own.
    if opts.shadows {
        let l_dir = norm([-0.42, -0.64, -0.64]);
        // On paper a shadow is ink: light, which the paper look turns dark.
        let rgba = if crate::paper::get().on() { [255, 255, 255, 72u8] } else { [0, 0, 0, 36u8] };
        let proj = |p: [f64; 3]| -> [f64; 3] {
            if p[2] >= 0.0 {
                p
            } else {
                let t = -p[2] / (-l_dir[2]);
                [p[0] - l_dir[0] * t, p[1] - l_dir[1] * t, 0.0]
            }
        };
        let casts = |fp: &FacePoly| fp.centroid[2] < -1.0;
        let flat = |fp: &FacePoly| fp.normal[2].abs() > 0.5;
        let foot = |fp: &FacePoly| {
            fp.v[..fp.len].iter().fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, p| {
                (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1]))
            })
        };
        // Within this many units of an object's footprint, and of its depth.
        const SLACK: f64 = 4.0;
        let mut flats: Vec<usize> = (0..faces.len()).filter(|&i| casts(&faces[i]) && flat(&faces[i])).collect();
        let area = |b: (f64, f64, f64, f64)| (b.2 - b.0) * (b.3 - b.1);
        flats.sort_by(|&a, &b| area(foot(&faces[b])).total_cmp(&area(foot(&faces[a]))).then(a.cmp(&b)));
        // Each object: its footprint, its height (its first face's), its first face, how many faces.
        let mut objects: Vec<((f64, f64, f64, f64), f64, usize, usize)> = Vec::new();
        for &i in &flats {
            let f = foot(&faces[i]);
            let z = faces[i].centroid[2];
            let within = objects.iter_mut().find(|o| {
                let b = o.0;
                f.0 >= b.0 - SLACK && f.1 >= b.1 - SLACK && f.2 <= b.2 + SLACK && f.3 <= b.3 + SLACK && z <= o.1 + SLACK
            });
            match within {
                Some(o) => {
                    o.0 = (o.0.0.min(f.0), o.0.1.min(f.1), o.0.2.max(f.2), o.0.3.max(f.3));
                    o.3 += 1;
                }
                None => objects.push((f, z, i, 1)),
            }
        }
        for &(b, z, first, n) in &objects {
            if n == 1 {
                let fp = &faces[first];
                push_tri_projected(proj(fp.v[0]), proj(fp.v[1]), proj(fp.v[2]), eye_xy, rgba, out);
                if fp.len == 4 {
                    push_tri_projected(proj(fp.v[0]), proj(fp.v[2]), proj(fp.v[3]), eye_xy, rgba, out);
                }
            } else {
                let c = [[b.0, b.1, z], [b.2, b.1, z], [b.2, b.3, z], [b.0, b.3, z]].map(proj);
                push_tri_projected(c[0], c[1], c[2], eye_xy, rgba, out);
                push_tri_projected(c[0], c[2], c[3], eye_xy, rgba, out);
            }
        }
        for fp in faces.iter().filter(|fp| casts(fp) && !flat(fp)) {
            if dot(fp.normal, light) <= 0.35 {
                continue;
            }
            push_tri_projected(proj(fp.v[0]), proj(fp.v[1]), proj(fp.v[2]), eye_xy, rgba, out);
            if fp.len == 4 {
                push_tri_projected(proj(fp.v[0]), proj(fp.v[2]), proj(fp.v[3]), eye_xy, rgba, out);
            }
        }
    }

    // 4. Sort faces far-to-near using exact 2D-overlap + 3D ray-plane depth ordering.
    let order = depth_sort_faces(&faces, eye3);

    // Each face's box seen along the light (coordinates across it): a ray
    // towards the light can only hit a face whose box holds its origin's.
    let lu = norm(cross(light, [0.0, 0.0, 1.0]));
    let lv = cross(light, lu);
    let across = |p: [f64; 3]| (dot(p, lu), dot(p, lv));
    let light_boxes: Vec<(f64, f64, f64, f64)> = if opts.shadows {
        faces
            .iter()
            .map(|f| {
                f.v[..f.len].iter().fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, &p| {
                    let (u, v) = across(p);
                    (b.0.min(u), b.1.min(v), b.2.max(u), b.3.max(v))
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    // 5. Infer dominant edge colour, compute lighting & optional ray-tested shadows, emit Triangles.
    for idx in order {
        let fp = &faces[idx];
        let edge_col = dominant_edge_colour(fp, &lines);
        let base = edge_col.unwrap_or(fp.fallback);
        let solid_only = edge_col.is_none();

        let diff = dot(fp.normal, light).max(0.0);
        let mut k = if opts.shade {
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

        if opts.shadows && !solid_only && diff > 0.02 {
            // 9-point stratified (Latin-hypercube) soft shadow sampling so vertical/angled
            // shadow edges cross one sample at a time instead of flipping in big steps.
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
                let (ou, ov) = across(orig);
                let hit = faces.iter().enumerate().any(|(j, other)| {
                    let bx = light_boxes[j];
                    j != idx
                        && ou >= bx.0 - 1e-6
                        && ou <= bx.2 + 1e-6
                        && ov >= bx.1 - 1e-6
                        && ov <= bx.3 + 1e-6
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

        // Slightly dim wireframe-outlined fills relative to edges + apply depth cue.
        k *= (if solid_only { 1.0 } else { 0.78 }) * depth_cue(fp.centroid[2]);
        let ch = |v: u8| ((v as f64 * k).round().clamp(0.0, 255.0)) as u8;
        let mut rgba = [ch(base[0]), ch(base[1]), ch(base[2]), base[3]];
        if crate::paper::get().on() {
            // On paper (paper.rs) light becomes ink, so the face is shaded
            // as an engraver shades it: the side away from the light
            // darker, in the hue of its edges, fainter with distance.
            let lit = if opts.shade { (k / if solid_only { 1.2 } else { 0.75 }).clamp(0.0, 1.0) } else { 0.6 };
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

/// Finds the dominant line colour among segments whose endpoints match vertices of `fp`.
fn dominant_edge_colour(fp: &FacePoly, lines: &[([f64; 3], [f64; 3], Rgba)]) -> Option<Rgba> {
    const EPS2: f64 = 1.5; // within ~1.2 screen units of a face vertex
    let mut counts: [(Rgba, u16); 6] = [([0; 4], 0); 6];
    let mut used = 0usize;

    let touches_vertex = |p: [f64; 3]| {
        fp.v[..fp.len].iter().any(|&v| dist2(p, v) <= EPS2)
    };

    for &(a, b, rgba) in lines {
        if touches_vertex(a) && touches_vertex(b) {
            if let Some(slot) = counts[..used].iter_mut().find(|(c, _)| *c == rgba) {
                slot.1 += 1;
            } else if used < counts.len() {
                counts[used] = (rgba, 1);
                used += 1;
            }
        }
    }
    counts[..used].iter().max_by_key(|(_, n)| *n).map(|(c, _)| *c)
}
