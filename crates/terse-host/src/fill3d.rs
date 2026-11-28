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

struct FaceTri {
    v: [[f64; 3]; 3],
    fallback: Rgba,
    centroid: [f64; 3],
    normal: [f64; 3],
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

    // 1. Walk the v0 display list to collect faces and coloured line segments.
    let mut state = State::default();
    let mut tris: Vec<FaceTri> = Vec::new();
    let mut lines: Vec<([f64; 3], [f64; 3], Rgba)> = Vec::new();

    for cmd in decode(list) {
        let Some(fig) = state.step(&cmd) else { continue };
        match fig {
            Figure::Line(a, b) => {
                let (a, b) = if moved { (view.apply(a), view.apply(b)) } else { (a, b) };
                lines.push((a, b, state.rgba));
            }
            Figure::Face(corners) => {
                let corners: Vec<[f64; 3]> = if moved { corners.into_iter().map(|p| view.apply(p)).collect() } else { corners };
                let mut add_tri = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| {
                    let n_raw = cross(sub(b, a), sub(c, a));
                    if dot(n_raw, n_raw) < 1e-12 {
                        return;
                    }
                    let centroid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
                    let to_eye = sub(eye3, centroid);
                    let mut normal = norm(n_raw);
                    // v0 faces are double-sided: orient normal towards the eye.
                    if dot(normal, to_eye) < 0.0 {
                        normal = [-normal[0], -normal[1], -normal[2]];
                    }
                    tris.push(FaceTri { v: [a, b, c], fallback: state.rgba, centroid, normal });
                };
                if corners.len() >= 3 {
                    add_tri(corners[0], corners[1], corners[2]);
                }
                if corners.len() >= 4 {
                    add_tri(corners[0], corners[2], corners[3]);
                }
            }
            _ => {}
        }
    }

    if tris.is_empty() {
        return;
    }

    // 3. Default studio key light (upper-left-front in Terse's +x right, +y down, +z away).
    let light = norm([-0.42, -0.64, -0.64]);

    // 3b. Soft planar cast shadows onto the glass plane (z = 0) for elevated (z < 0) 3D shapes.
    if opts.shadows {
        let shadow_lights = [
            (norm([-0.46, -0.70, -0.55]), 14u8),
            (norm([-0.38, -0.58, -0.72]), 22u8),
        ];
        for (l_dir, alpha) in shadow_lights {
            let rgba = [0, 0, 0, alpha];
            for ft in &tris {
                if ft.centroid[2] >= -1.0 || dot(ft.normal, light) <= 0.35 {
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
                push_tri_projected(proj(ft.v[0]), proj(ft.v[1]), proj(ft.v[2]), eye_xy, rgba, out);
            }
        }
    }

    // 4. Sort triangles far-to-near along the view axis (Z depth; ties keep submission order).
    let mut order: Vec<usize> = (0..tris.len()).collect();
    order.sort_by(|&a, &b| tris[b].centroid[2].total_cmp(&tris[a].centroid[2]).then(a.cmp(&b)));

    // 5. Infer dominant edge colour, compute lighting & optional ray-tested shadows, emit Triangles.
    for idx in order {
        let ft = &tris[idx];
        let edge_col = dominant_edge_colour(ft, &lines);
        let base = edge_col.unwrap_or(ft.fallback);
        let solid_only = edge_col.is_none();

        let mut k = if opts.shade {
            let diff = dot(ft.normal, light).max(0.0);
            let hemi = 0.5 - 0.5 * ft.normal[1];
            if solid_only {
                0.64 + 0.44 * diff + 0.16 * hemi
            } else {
                0.22 + 0.60 * diff + 0.14 * hemi
            }
        } else if solid_only {
            1.0
        } else {
            0.70
        };

        if opts.shadows && !solid_only {
            let orig = [
                ft.centroid[0] + ft.normal[0] * 0.5,
                ft.centroid[1] + ft.normal[1] * 0.5,
                ft.centroid[2] + ft.normal[2] * 0.5,
            ];
            let shadowed = tris.iter().enumerate().any(|(j, other)| {
                j != idx && ray_hits_tri(orig, light, other.v[0], other.v[1], other.v[2])
            });
            if shadowed {
                k *= 0.42;
            }
        }

        // Slightly dim wireframe-outlined fills relative to edges + apply depth cue.
        k *= (if solid_only { 1.0 } else { 0.78 }) * depth_cue(ft.centroid[2]);
        let ch = |v: u8| ((v as f64 * k).round().clamp(0.0, 255.0)) as u8;
        let rgba = [ch(base[0]), ch(base[1]), ch(base[2]), base[3]];
        push_tri_projected(ft.v[0], ft.v[1], ft.v[2], eye_xy, rgba, out);
    }
}

/// Finds the dominant line colour among segments whose endpoints match vertices of `ft`.
fn dominant_edge_colour(ft: &FaceTri, lines: &[([f64; 3], [f64; 3], Rgba)]) -> Option<Rgba> {
    const EPS2: f64 = 1.5; // within ~1.2 screen units of a face vertex
    let mut counts: [(Rgba, u16); 6] = [([0; 4], 0); 6];
    let mut used = 0usize;

    let touches_vertex = |p: [f64; 3]| {
        dist2(p, ft.v[0]) <= EPS2 || dist2(p, ft.v[1]) <= EPS2 || dist2(p, ft.v[2]) <= EPS2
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
