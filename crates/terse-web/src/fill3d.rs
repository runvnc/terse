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

pub fn set_enabled(on: bool) {
    FLAGS.store(if on { FLAG_FILL | FLAG_SHADE | FLAG_SHADOWS } else { 0 }, Ordering::Relaxed);
}

fn eye_point(eye: (f32, f32)) -> (f64, f64) {
    let m = MAX_EYE_OFFSET;
    (EYE_X + eye.0.clamp(-m, m) as f64, EYE_Y + eye.1.clamp(-m, m) as f64)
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

struct FaceTri {
    v: [[f64; 3]; 3],
    fallback: Rgba,
    centroid: [f64; 3],
    normal: [f64; 3],
}

fn dominant_edge_colour(tri: &FaceTri, lines: &[([f64; 3], [f64; 3], Rgba)]) -> Option<Rgba> {
    let mut votes: Vec<(Rgba, u32)> = Vec::new();
    let close = |p: [f64; 3], q: [f64; 3]| {
        let d = sub(p, q);
        dot(d, d) < 1.5
    };
    for &(a, b, rgba) in lines {
        if rgba[3] == 0 {
            continue;
        }
        let touches = tri.v.iter().filter(|&&c| close(c, a) || close(c, b)).count();
        if touches >= 2 {
            if let Some(e) = votes.iter_mut().find(|(c, _)| *c == rgba) {
                e.1 += 3;
            } else {
                votes.push((rgba, 3));
            }
        } else if touches == 1 {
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
    let f = FLAGS.load(Ordering::Relaxed);
    if f & FLAG_FILL == 0 || list.is_empty() {
        return;
    }
    let shade = f & FLAG_SHADE != 0;
    let shadows = f & FLAG_SHADOWS != 0;

    let eye_xy = eye_point(eye);
    let eye3 = [eye_xy.0, eye_xy.1, -EYE_DISTANCE];
    let moved = *view != Transform::IDENTITY;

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

    let light = norm([-0.42, -0.64, -0.64]);

    if shadows {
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

    let mut order: Vec<usize> = (0..tris.len()).collect();
    order.sort_by(|&a, &b| tris[b].centroid[2].total_cmp(&tris[a].centroid[2]).then(a.cmp(&b)));

    for idx in order {
        let ft = &tris[idx];
        let edge_col = dominant_edge_colour(ft, &lines);
        let base = edge_col.unwrap_or(ft.fallback);
        let solid_only = edge_col.is_none();

        let mut k = if shade {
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

        if shadows && !solid_only {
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

        k *= (if solid_only { 1.0 } else { 0.78 }) * depth_cue(ft.centroid[2]);
        let ch = |v: u8| ((v as f64 * k).round().clamp(0.0, 255.0)) as u8;
        let rgba = [ch(base[0]), ch(base[1]), ch(base[2]), base[3]];
        push_tri_projected(ft.v[0], ft.v[1], ft.v[2], eye_xy, rgba, out);
    }
}
