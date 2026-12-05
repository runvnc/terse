//! What the page draws after a frame, as a list of drawing commands the
//! page's script plays on a canvas (`try.js`): each machine's screen in
//! its own screen units, then how the screens are put together (SPEC
//! §machines.screens). The canvas draws the text with the browser's fonts
//! and the shapes with its paths; everything about where things are comes
//! from here, from terse-core.
//!
//! A machine's screen is combined as SPEC §vector.layers says: the
//! terminal's cell backgrounds, the page (its background, its text and
//! figures as the reference layout places them, SPEC §page.reference),
//! the vector displays (device 3's shapes, then device 9's segments seen
//! from the reference eye), the terminal's characters and cursor. In the
//! phosphor style the backgrounds are not drawn and nothing is filled
//! (SPEC §vector.phosphor).
//!
//! Commands (little-endian; f32 coordinates; a colour is 4 bytes r g b a):
//!
//! - `01` screen: u32 key (the machine's serial; the shell is 0), u8
//!   flags (1: changed since last frame, 2: phosphor style), u8
//!   persistence; if changed, drawing commands follow up to `02`. A screen
//!   that did not change has no commands: the page keeps its last ones.
//! - `02` end.
//! - drawing: `0A` rect x y w h colour; `0B` line x0 y0 x1 y1 width
//!   colour; `0C` circle x y r width colour; `0D` disc x y r colour; `0E`
//!   triangle x0 y0 x1 y1 x2 y2 colour; `0F` text x baseline width size,
//!   u8 font (0 the terminal's, 1 sans, 2 serif, 3 mono), u8 flags (1
//!   bold, 2 italic), colour, u16 length, UTF-8; `10` clip x y w h; `11`
//!   unclip; `12` path: u8 filled, fill colour, u8 stroked, stroke colour,
//!   width, u16 count, then each segment: u8 kind (0 move, 1 line, 2
//!   quad, 3 cubic, 4 close) and its points.
//! - composing, in drawing order: `14` the screen of key over the whole
//!   picture; `15` flat: key, x y w h (shell units); `16` panel: key (0: a
//!   plate seen from behind), source x y w h (the machine's units), its
//!   four corners on the glass x y each (shell units); `17` drawing
//!   commands over the picture in shell units, up to `02`; `18` one of
//!   the shell's own Surfaces among the panels: key (0), then a surface
//!   (below), from the shell's 2D layers (its screen before `19`).
//!
//! A machine whose 3D list has Surfaces in effect (SPEC §vector3d.presentation) has, after
//! its screen's `02`, `19` surfaces: u8 n, n sources x y w h (left black
//! on the glass), u8 m, m surfaces far to near, then the drawing commands
//! of its 3D lines up to `02`. A surface: u8 front, its source x y w h,
//! u8 columns (m), u8 rows (n), then (m + 1) × (n + 1) points x y on the
//! glass, row by row from the top left: the panel cut into m × n cells,
//! each small enough that drawing it as the affine image of its part of
//! the source that fits its four corners best is as good as the
//! perspective (a point behind the near plane is NaN: its cells are
//! not drawn). The page draws the 2D layers (the screen's commands before
//! `19`), the glass from them with the sources black, each surface's
//! cells from the layers, then the lines. The shell's own Surfaces when
//! Screens are in effect come as `18` among the panels, and its `19` has
//! the sources and no surfaces or lines.

use std::borrow::Cow;
use std::collections::HashMap;

use terse_core::page::{FigurePath, LayerBudget, LayerState, Layout, Segment, face};
use terse_core::system_ink::Share;
use terse_core::vector::{decode_in, decode_outlines_in};
use terse_core::vector3::{self, Panel, SceneView};
use terse_core::{Machine, Primitive, Terminal};

use crate::host::Host;

pub const SCREEN: u8 = 0x01;
pub const END: u8 = 0x02;
const RECT: u8 = 0x0A;
const LINE: u8 = 0x0B;
const CIRCLE: u8 = 0x0C;
const DISC: u8 = 0x0D;
const TRIANGLE: u8 = 0x0E;
const TEXT: u8 = 0x0F;
const CLIP: u8 = 0x10;
const UNCLIP: u8 = 0x11;
const PATH: u8 = 0x12;
pub const SHOW: u8 = 0x14;
pub const FLAT: u8 = 0x15;
pub const PANEL: u8 = 0x16;
pub const DIRECT: u8 = 0x17;
pub const SHELL_SURFACE: u8 = 0x18;
pub const SURFACES: u8 = 0x19;
/// A frame (SPEC §machines.calls `stack`): the shell's screen again within the
/// rectangle (x, y, w, h in the shell's units), over what is below.
pub const COVER: u8 = 0x1A;

/// The fonts of [`TEXT`].
const FONT_TERMINAL: u8 = 0;

/// A cell of the terminal in screen units (SPEC §screen: 80 × 30 cells of
/// 8 × 16 units).
const CELL_W: f32 = 8.0;
const CELL_H: f32 = 16.0;

/// The eye 3D lists are seen from: the reference eye (no parallax yet).
const EYE: (f32, f32) = (0.0, 0.0);

#[derive(Default)]
pub struct Ops {
    pub buf: Vec<u8>,
}

impl Ops {
    pub fn op(&mut self, op: u8) {
        self.buf.push(op);
    }
    pub fn f(&mut self, v: f32) {
        self.buf.extend(v.to_le_bytes());
    }
    pub fn fs(&mut self, vs: &[f32]) {
        for &v in vs {
            self.f(v);
        }
    }
    pub fn u32(&mut self, v: u32) {
        self.buf.extend(v.to_le_bytes());
    }
    pub fn colour(&mut self, c: [u8; 4]) {
        self.buf.extend(c);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: [u8; 4]) {
        self.op(RECT);
        self.fs(&[x, y, w, h]);
        self.colour(c);
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: [u8; 4]) {
        self.op(LINE);
        self.fs(&[x0, y0, x1, y1, width]);
        self.colour(c);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, x: f32, baseline: f32, width: f32, size: f32, font: u8, flags: u8, c: [u8; 4], text: &str) {
        let bytes = &text.as_bytes()[..text.len().min(u16::MAX as usize)];
        self.op(TEXT);
        self.fs(&[x, baseline, width, size]);
        self.buf.extend([font, flags]);
        self.colour(c);
        self.buf.extend((bytes.len() as u16).to_le_bytes());
        self.buf.extend(bytes);
    }
    pub fn clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.op(CLIP);
        self.fs(&[x, y, w, h]);
    }
}

/// Draws what the system shows after its last frame into `out`, using and
/// updating `last` (each screen's commands as last given).
pub fn frame(host: &Host, last: &mut HashMap<u32, Vec<u8>>, out: &mut Ops) {
    frame_with_eye(host, EYE, last, out);
}

/// [`frame`] seen from `eye` (for pointer parallax).
pub fn frame_with_eye(host: &Host, eye: (f32, f32), last: &mut HashMap<u32, Vec<u8>>, out: &mut Ops) {
    out.buf.clear();
    let system = &host.system;
    let shares = system.shares();
    let scene = system.scene(eye);
    let pictures = system.pictures();
    let serial_of = |h: u8| system.child(h).map(|c| c.serial);

    // The screens shown: the shell's, then each machine's with a picture or a panel.
    let panels: Vec<&Panel> = scene.iter().flat_map(|s| s.panels.iter()).collect();
    // The shell's 3D lines and the sources of its own Surfaces, when Screens are in effect.
    let mut segments = Vec::new();
    let (sw, sh) = system.shell().screen_size();
    let shell_rects: Vec<[u16; 4]> = match &scene {
        Some(scene) => vector3::project_scene_in(
            &system.shell().list3(),
            eye,
            &scene.view,
            (sw as f64, sh as f64),
            &mut segments,
            &mut Vec::new(),
            &mut Vec::new(),
            vector3::INK_CAP,
        )
        .surface_rects()
        .to_vec(),
        None => Vec::new(),
    };
    let mut shown: Vec<(u32, &Machine, Option<&Share>, Three)> =
        vec![(0, system.shell(), None, if scene.is_none() { Three::Own } else { Three::Scene(&shell_rects) })];
    for (h, child) in system.children() {
        let Some(m) = &child.machine else { continue };
        if pictures.iter().any(|p| p.0 == h) || panels.iter().any(|p| p.handle != 0 && p.handle == h) {
            shown.push((child.serial, m, shares.of(h), Three::Own));
        }
    }
    let mut screen = Ops::default();
    let mut keep = HashMap::new();
    for (key, machine, share, three) in shown {
        screen.buf.clear();
        let hint_look = host.look_of(key);
        let prev_paper = crate::fill3d::get_paper();
        if hint_look != 0 && prev_paper == 0 {
            crate::fill3d::set_paper(hint_look);
        }
        draw_screen(&mut screen, machine, host.layout(key).as_deref(), share, three, eye);
        if hint_look != 0 && prev_paper == 0 {
            crate::fill3d::set_paper(prev_paper);
        }
        let phosphor = machine.vector().is_some_and(|v| v.phosphor());
        let changed = last.get(&key) != Some(&screen.buf);
        out.op(SCREEN);
        out.u32(key);
        out.buf.push(changed as u8 | (phosphor as u8) << 1 | (hint_look & 3) << 2);
        out.buf.push(machine.vector().map_or(0, |v| v.persistence()));
        if changed {
            out.buf.extend_from_slice(&screen.buf);
        }
        keep.insert(key, std::mem::take(&mut screen.buf));
    }
    *last = keep;

    // Put together (SPEC §machines.screens).
    out.op(SHOW);
    out.u32(0);
    if let Some(scene) = &scene {
        let ep = eye_point(eye);
        for p in &panels {
            if p.is_surface() {
                out.op(SHELL_SURFACE);
                out.u32(0);
                surface(out, p, ep);
                continue;
            }
            let key = if p.front { serial_of(p.handle).unwrap_or(0) } else { 0 };
            out.op(PANEL);
            out.u32(key);
            out.fs(&p.source.map(|v| v as f32));
            for c in p.corners {
                let (x, y) = vector3::to_glass([c[0], c[1], c[2].max(vector3::NEAR_Z + 1.0)], ep);
                out.fs(&[x as f32, y as f32]);
            }
        }
        // The shell's 3D lines, over the panels, which hide what is behind them.
        let list = system.shell().list3();
        let mut filled = Vec::new();
        crate::fill3d::emit_filled_faces(&list, eye, &scene.view.view, &mut filled);
        segments.splice(0..0, filled);
        out.op(DIRECT);
        for p in &segments {
            primitive(out, p);
        }
        out.op(END);
    }
    // In the stacking order: each frame, then its picture (SPEC §machines.screens).
    for l in system.stacked() {
        if let Some(r) = l.frame {
            out.op(COVER);
            out.fs(&[r.x as f32, r.y as f32, r.w as f32, r.h as f32]);
        }
        let (Some(r), Some(key)) = (l.picture, serial_of(l.handle)) else { continue };
        out.op(FLAT);
        out.u32(key);
        out.fs(&[r.x as f32, r.y as f32, r.w as f32, r.h as f32]);
    }
}

/// The eye at an offset from the reference eye (SPEC §vector3d.space).
pub fn eye_point(eye: (f32, f32)) -> (f64, f64) {
    let m = vector3::MAX_EYE_OFFSET;
    (vector3::EYE_X + eye.0.clamp(-m, m) as f64, vector3::EYE_Y + eye.1.clamp(-m, m) as f64)
}

/// The terminal a machine shows: its own (a blank one without the
/// device), with a fault on its bottom row, as terse-host shows it.
fn displayed_terminal(machine: &Machine) -> Cow<'_, Terminal> {
    let t = match machine.terminal() {
        Some(t) => Cow::Borrowed(t),
        None => Cow::Owned(Terminal::default()),
    };
    match machine.fault() {
        Some(fault) => Cow::Owned(with_status(t.into_owned(), &format!("fault: {fault}"))),
        None => t,
    }
}

/// The terminal with `status` (a fault) over its bottom row, as terse-host
/// shows it (colours 15 on 1).
pub fn with_status(t: Terminal, status: &str) -> Terminal {
    let mut t = t;
    t.set_colours(15, 1);
    let last = t.rows() as u32 - 1;
    t.set_cursor(0, last);
    t.command(0x04);
    t.write(format!(" {status}").as_bytes());
    t.command(0x06);
    t
}

fn rgb(c: [u8; 3]) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

/// How a screen's 3D list is drawn.
#[derive(Clone, Copy)]
pub enum Three<'a> {
    /// In the screen: in its vector layer, or with its Surfaces (SPEC
    /// §vector3d.presentation) if it has any in effect.
    Own,
    /// In the shell's scene (SPEC §machines.screens): not in the screen,
    /// which leaves these sources of the shell's own Surfaces black.
    Scene(&'a [[u16; 4]]),
}

/// One machine's screen in its own units, up to and with its `02` (and its
/// `19` surfaces, if it has any).
fn draw_screen(out: &mut Ops, machine: &Machine, layout: Option<&Layout>, share: Option<&Share>, three: Three, eye: (f32, f32)) {
    let (sw, sh) = machine.screen_size();
    if share.is_some_and(|s| s.plate) {
        // SPEC §machines.ink: a picture that did not fit is a plain plate.
        out.rect(0.0, 0.0, sw as f32, sh as f32, [24, 24, 28, 255]);
        out.op(END);
        return;
    }
    let phosphor = machine.vector().is_some_and(|v| v.phosphor());
    let term = displayed_terminal(machine);

    // 1. The cell backgrounds, in runs.
    if !phosphor {
        terminal_backgrounds(out, &term);
    }

    // 2. The page.
    if let (Some(page), Some(layout)) = (machine.page(), layout)
        && page.region().visible()
        && page.document().is_some()
    {
        draw_page(out, page, layout, phosphor);
    }

    // 3. The vector displays.
    // The caps are the same on every screen; ink is counted on this one
    // (SPEC §vector.ink-cap, §vector3d.caps).
    let cap2 = share.map_or(terse_core::vector::INK_CAP, |s| s.cap2);
    let cap3 = share.map_or(vector3::INK_CAP, |s| s.cap3);
    let mut shapes = vector2_shapes(machine.vector(), cap2, (sw, sh), phosphor);
    let three = vector3_shapes(machine.vector3().map(|v| v.list()).unwrap_or(&[]), three, cap3, (sw, sh), phosphor, eye);
    shapes.extend_from_slice(&three.shapes);
    for p in &shapes {
        primitive(out, p);
    }

    // 4. The characters and the cursor.
    terminal_characters(out, &term);
    out.op(END);

    // 5. Its Surfaces and its 3D lines over them (SPEC §vector3d.presentation).
    surfaces_block(out, &three.rects, &three.own, &three.lines, eye);
}

/// A machine's Surfaces and the 3D lines over them (`19`, SPEC
/// §vector3d.presentation), if it has any in effect.
pub fn surfaces_block(out: &mut Ops, rects: &[[u16; 4]], own: &[Panel], lines: &[Primitive], eye: (f32, f32)) {
    if rects.is_empty() {
        return;
    }
    out.op(SURFACES);
    out.buf.push(rects.len() as u8);
    for r in rects {
        out.fs(&r.map(|v| v as f32));
    }
    let ep = eye_point(eye);
    out.buf.push(own.len() as u8);
    for p in own {
        surface(out, p, ep);
    }
    for p in lines {
        primitive(out, p);
    }
    out.op(END);
}

/// The terminal's cell backgrounds (its layer at z 10), in runs; nothing
/// for black.
pub fn terminal_backgrounds(out: &mut Ops, term: &Terminal) {
    let (cols, rows) = (term.cols(), term.rows());
    let palette = term.palette();
    for r in 0..rows {
        let mut c = 0;
        while c < cols {
            let bg = term.cell(c, r).bg;
            let start = c;
            while c < cols && term.cell(c, r).bg == bg {
                c += 1;
            }
            let colour = rgb(palette[bg as usize]);
            if colour != [0, 0, 0, 255] {
                out.rect(start as f32 * CELL_W, r as f32 * CELL_H, (c - start) as f32 * CELL_W, CELL_H, colour);
            }
        }
    }
}

/// The 2D vector display's shapes (its layer at z 30), within the cap:
/// outlined in the phosphor style or with fill mode 1.
pub fn vector2_shapes(v: Option<&terse_core::Vector>, cap2: u64, screen: (u16, u16), phosphor: bool) -> Vec<Primitive> {
    let mut shapes = Vec::new();
    if let Some(v) = v {
        if phosphor || v.outlined() {
            shapes.extend(decode_outlines_in(v.list(), cap2, screen));
        } else {
            shapes.extend(decode_in(v.list(), cap2, screen));
        }
    }
    shapes
}

/// What a screen's 3D list draws.
#[derive(Default)]
pub struct ThreeShapes {
    /// Its filled faces, and its lines when no Surface is in effect (the
    /// screen's layer, z 35).
    pub shapes: Vec<Primitive>,
    /// Its lines over its Surfaces, when some are in effect.
    pub lines: Vec<Primitive>,
    /// Its own Surfaces, far to near.
    pub own: Vec<Panel>,
    /// The sources the glass leaves black.
    pub rects: Vec<[u16; 4]>,
}

/// A 3D list as a screen shows it, seen from `eye`: in its own layer, or
/// (in the shell's scene) not at all, the sources of the shell's own
/// Surfaces left black.
pub fn vector3_shapes(list: &[u8], three: Three, cap3: f64, screen: (u16, u16), phosphor: bool, eye: (f32, f32)) -> ThreeShapes {
    let (sw, sh) = screen;
    let mut t = ThreeShapes::default();
    // The 3D lines, and the Surfaces they are drawn over if any are in
    // effect; the filled faces stay on the glass, under the Surfaces.
    match three {
        Three::Own => {
            if !list.is_empty() {
                if !phosphor {
                    crate::fill3d::emit_filled_faces_in(list, eye, (sw as f64, sh as f64), &vector3::Transform::IDENTITY, &mut t.shapes);
                }
                let p = vector3::project_scene_in(list, eye, &SceneView::LISTED, (sw as f64, sh as f64), &mut t.lines, &mut Vec::new(), &mut t.own, cap3);
                t.rects = p.surface_rects().to_vec();
                if t.rects.is_empty() {
                    t.shapes.append(&mut t.lines);
                }
            }
        }
        Three::Scene(r) => t.rects = r.to_vec(),
    }
    t
}

/// The terminal's characters and cursor (its layer at z 40).
pub fn terminal_characters(out: &mut Ops, term: &Terminal) {
    let (cols, rows) = (term.cols(), term.rows());
    let palette = term.palette();
    let cells: Vec<_> = (0..rows).map(|r| (0..cols).map(|c| term.cell(c, r)).collect::<Vec<_>>()).collect();
    for (r, row) in cells.iter().enumerate() {
        let baseline = r as f32 * CELL_H + 12.5;
        let mut c = 0;
        while c < cols {
            let wide = c + 1 < cols && row[c + 1].ch == terse_core::CONTINUATION;
            if wide {
                let s = cell_char(row[c].ch).to_string();
                out.text(c as f32 * CELL_W, baseline, 2.0 * CELL_W, 13.0, FONT_TERMINAL, 0, rgb(palette[row[c].fg as usize]), &s);
                c += 2;
                continue;
            }
            let fg = row[c].fg;
            let start = c;
            let mut s = String::new();
            while c < cols
                && row[c].fg == fg
                && row[c].ch != terse_core::CONTINUATION
                && !(c + 1 < cols && row[c + 1].ch == terse_core::CONTINUATION)
            {
                s.push(cell_char(row[c].ch));
                c += 1;
            }
            if start == c {
                // A stray continuation cell.
                c += 1;
                continue;
            }
            let trimmed = s.trim_end_matches(' ');
            let lead = trimmed.len() - trimmed.trim_start_matches(' ').len();
            let n = trimmed.chars().count() - lead;
            if n > 0 {
                let x = (start + lead) as f32 * CELL_W;
                out.text(x, baseline, n as f32 * CELL_W, 13.0, FONT_TERMINAL, 0, rgb(palette[fg as usize]), &trimmed[lead..]);
            }
        }
    }
    if term.shows_cursor() {
        let (c, r) = term.cursor();
        let cell = term.cell(c as usize, r as usize);
        out.rect(c as f32 * CELL_W, r as f32 * CELL_H + CELL_H - 2.0, CELL_W, 2.0, rgb(palette[cell.fg as usize]));
    }
}

/// Where the glass shows its part of a perspective image no further off
/// than this (screen units) when a cell of it is drawn as an affine image.
const SURFACE_ERROR: f64 = 0.25;
/// The most cells along a side of a surface.
const MAX_CELLS: usize = 24;

/// A Surface seen from the eye at `eye` (a surface of `19`): cut into
/// cells small enough to be drawn as affine images.
pub fn surface(out: &mut Ops, p: &Panel, eye: (f64, f64)) {
    out.buf.push(p.front as u8);
    out.fs(&p.source.map(|v| v as f32));
    let c = p.corners;
    let near = |q: [f64; 3]| q[2] > vector3::NEAR_Z;
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let at = |u: f64, v: f64| lerp(lerp(c[0], c[3], v), lerp(c[1], c[2], v), u);
    let glass = |u: f64, v: f64| {
        let q = at(u, v);
        vector3::to_glass([q[0], q[1], q[2].max(vector3::NEAR_Z + 1.0)], eye)
    };
    // How far off the glass a cell of m × n puts its parts, drawn as the
    // affine image that fits its four corners best (its centre at their
    // mean): its centre, and each corner (a quarter of the cell's twist
    // from a parallelogram); the most of the cells along the panel's edges
    // (the cells far in, between them in depth and shape, are no further
    // off).
    let off = |m: usize, n: usize| {
        let mut e = 0.0f64;
        let mut cell = |i: usize, j: usize| {
            let (u0, u1) = (i as f64 / m as f64, (i + 1) as f64 / m as f64);
            let (v0, v1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
            let (a, b, c, d) = (glass(u0, v0), glass(u1, v0), glass(u1, v1), glass(u0, v1));
            let q = glass((u0 + u1) / 2.0, (v0 + v1) / 2.0);
            let mean = ((a.0 + b.0 + c.0 + d.0) / 4.0, (a.1 + b.1 + c.1 + d.1) / 4.0);
            let twist = (a.0 - b.0 + c.0 - d.0).hypot(a.1 - b.1 + c.1 - d.1) / 4.0;
            e = e.max((mean.0 - q.0).hypot(mean.1 - q.1)).max(twist);
        };
        for i in 0..m {
            cell(i, 0);
            cell(i, n - 1);
        }
        for j in 0..n {
            cell(0, j);
            cell(m - 1, j);
        }
        e
    };
    // Cells across (m) and down (n): one more along whichever side brings
    // the error down further, until it is small enough.
    let (mut m, mut n) = (MAX_CELLS, MAX_CELLS);
    if c.iter().all(|&q| near(q)) {
        (m, n) = (1, 1);
        let mut e = off(m, n);
        while e > SURFACE_ERROR && (m < MAX_CELLS || n < MAX_CELLS) {
            let across = if m < MAX_CELLS { off(m + 1, n) } else { f64::INFINITY };
            let down = if n < MAX_CELLS { off(m, n + 1) } else { f64::INFINITY };
            // Per cell added: m + 1 columns add n cells, n + 1 rows add m.
            if (e - across) / n as f64 >= (e - down) / m as f64 {
                m += 1;
                e = across;
            } else {
                n += 1;
                e = down;
            }
        }
    }
    let (ku, kv) = (m, n);
    out.buf.extend([ku as u8, kv as u8]);
    for j in 0..=kv {
        let v = j as f64 / kv as f64;
        let (l, r) = (lerp(c[0], c[3], v), lerp(c[1], c[2], v));
        for i in 0..=ku {
            let q = lerp(l, r, i as f64 / ku as f64);
            if near(q) {
                let (x, y) = vector3::to_glass(q, eye);
                out.fs(&[x as f32, y as f32]);
            } else {
                out.fs(&[f32::NAN, f32::NAN]);
            }
        }
    }
}

/// The character a cell shows: its code, a space for a control character
/// or none, U+FFFD for a surrogate.
fn cell_char(ch: u16) -> char {
    match ch {
        0..0x20 | 0x7F..0xA0 => ' ',
        c => char::from_u32(c as u32).unwrap_or('\u{FFFD}'),
    }
}

/// A shape of a vector list (coordinates in sixteenths of a unit).
pub fn primitive(out: &mut Ops, p: &Primitive) {
    let u = |v: i16| v as f32 / 16.0;
    let w = |v: u8| v.max(1) as f32 / 16.0;
    match *p {
        Primitive::Line { x0, y0, x1, y1, width, rgba } => out.line(u(x0), u(y0), u(x1), u(y1), w(width), rgba),
        Primitive::Beam { x0, y0, x1, y1, width, rgba, fade, .. } => {
            let a = (rgba[3] as u32 * (fade[0] as u32 + fade[1] as u32) / 510) as u8;
            out.line(u(x0), u(y0), u(x1), u(y1), w(width), [rgba[0], rgba[1], rgba[2], a]);
        }
        Primitive::Circle { x, y, radius, width, rgba } => {
            out.op(CIRCLE);
            out.fs(&[u(x), u(y), radius as f32 / 16.0, w(width)]);
            out.colour(rgba);
        }
        Primitive::Disc { x, y, radius, rgba } => {
            out.op(DISC);
            out.fs(&[u(x), u(y), radius as f32 / 16.0]);
            out.colour(rgba);
        }
        Primitive::Rect { x0, y0, x1, y1, rgba } => {
            let (l, t) = (u(x0.min(x1)), u(y0.min(y1)));
            out.rect(l, t, u(x0.max(x1)) - l, u(y0.max(y1)) - t, rgba);
        }
        Primitive::Triangle { x0, y0, x1, y1, x2, y2, rgba } => {
            out.op(TRIANGLE);
            out.fs(&[u(x0), u(y0), u(x1), u(y1), u(x2), u(y2)]);
            out.colour(rgba);
        }
    }
}

fn font_of(f: u8) -> u8 {
    match f {
        face::SERIF => 2,
        face::MONO => 3,
        _ => 1,
    }
}

/// The page (SPEC §page): its background (not in the phosphor style), then
/// the visible lines of the reference layout, clipped to its rectangle.
pub fn draw_page(out: &mut Ops, page: &terse_core::Page, layout: &Layout, phosphor: bool) {
    let r = page.region();
    let (rx, ry, rw, rh) = (r.x as f32, r.y as f32, r.w as f32, r.h as f32);
    if !phosphor {
        let bg = page.background();
        if bg[3] != 0 {
            out.rect(rx, ry, rw, rh, bg);
        }
    }
    out.clip(rx, ry, rw, rh);
    let scroll = page.scroll_for(layout.height);
    // The figures, in document order: the nth figure line shows the nth.
    let figures: Vec<_> = match page.document() {
        Some(doc) => terse_core::page::parse(doc).into_iter().filter_map(|p| p.figure).collect(),
        None => Vec::new(),
    };
    let mut nth = 0;
    let mut layer_budget = LayerBudget::default();
    let layers = page.layers();
    for line in &layout.lines {
        let is_figure = line.figure.is_some();
        let visible = line.y < scroll + r.h as u32 && line.y + line.height.max(1) > scroll;
        if !visible {
            if is_figure && let Some(f) = figures.get(nth) {
                let _ = f.groups(&mut layer_budget);
            }
            nth += is_figure as usize;
            continue;
        }
        let top = ry + line.y as f32 - scroll as f32;
        if let Some(c) = line.rule {
            match line.rule_span {
                Some(s) => {
                    let a = if s.faint { terse_core::page::FAINT_RULE_ALPHA } else { 255 };
                    out.line(rx + s.x0 as f32 / 2.0, top, rx + s.x1 as f32 / 2.0, top, 1.0, [c[0], c[1], c[2], a]);
                }
                None => {
                    let y = top + line.height as f32 / 2.0;
                    out.line(rx, y, rx + rw, y, 1.0, rgb(c));
                }
            }
        }
        if let Some(b) = line.figure {
            if let Some(f) = figures.get(nth) {
                let fx = rx + b.x as f32;
                out.clip(fx, top, b.shown as f32, b.height as f32);
                for g in f.groups(&mut layer_budget) {
                    let ls = g.layer.map(|id| layers[id as usize]);
                    if ls.is_some_and(|s| !s.shown) {
                        continue;
                    }
                    for p in &g.paths {
                        figure_path(out, p, fx, top, ls, phosphor);
                    }
                }
                out.op(UNCLIP);
            }
            nth += 1;
        }
        for s in &line.spans {
            let size = s.style.size as f32;
            let baseline = top + line.height as f32 / 2.0 + 0.35 * size;
            let flags = s.style.bold as u8 | (s.style.italic as u8) << 1;
            let x = rx + s.x0 as f32 / 2.0;
            let w = (s.x1 - s.x0) as f32 / 2.0;
            out.text(x, baseline, w, size, font_of(s.style.face), flags, rgb(s.style.rgb), &s.text);
        }
    }
    out.op(UNCLIP);
}

/// A figure's path at (fx, fy); its points are in sixteenths of a unit,
/// transformed by `layer` when part of a layered group (SPEC §page.layers).
/// In the phosphor style it is outlined (SPEC §vector.phosphor).
fn figure_path(out: &mut Ops, p: &FigurePath, fx: f32, fy: f32, layer: Option<LayerState>, phosphor: bool) {
    let (mut fill, mut stroke) = (p.fill, p.stroke);
    if phosphor && let Some(f) = fill.take() {
        stroke.get_or_insert(([f[0], f[1], f[2], 255], 16));
    }
    let (ox, oy, sx, sy) = match layer {
        Some(ls) => {
            let s = ls.scale as f32 / 256.0;
            (fx + ls.x as f32 / 16.0, fy + ls.y as f32 / 16.0, if ls.mirrored { -s } else { s }, s)
        }
        None => (fx, fy, 1.0, 1.0),
    };
    out.op(PATH);
    out.buf.push(fill.is_some() as u8);
    out.colour(fill.unwrap_or_default());
    out.buf.push(stroke.is_some() as u8);
    out.colour(stroke.map_or([0; 4], |s| s.0));
    out.f(stroke.map_or(0.0, |s| s.1 as f32 / 16.0 * sy));
    out.buf.extend((p.segments.len().min(u16::MAX as usize) as u16).to_le_bytes());
    let pt = |out: &mut Ops, x: i16, y: i16| out.fs(&[ox + sx * (x as f32 / 16.0), oy + sy * (y as f32 / 16.0)]);
    for s in p.segments.iter().take(u16::MAX as usize) {
        match *s {
            Segment::Move(x, y) => {
                out.buf.push(0);
                pt(out, x, y);
            }
            Segment::Line(x, y) => {
                out.buf.push(1);
                pt(out, x, y);
            }
            Segment::Quad(a, b, x, y) => {
                out.buf.push(2);
                pt(out, a, b);
                pt(out, x, y);
            }
            Segment::Cubic(a, b, c, d, x, y) => {
                out.buf.push(3);
                pt(out, a, b);
                pt(out, c, d);
                pt(out, x, y);
            }
            Segment::Close => out.buf.push(4),
        }
    }
}

/// The text of what the screens show, for tests: each screen's text
/// commands in order.
pub fn texts(ops: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    walk(ops, |t| out.push(t.to_string()), |_| {});
    out
}

/// A Surface in a draw list (`19` or `18`), for tests.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    /// The screen whose 2D layers it shows.
    pub key: u32,
    pub front: bool,
    pub source: [f32; 4],
    /// Cells across and down.
    pub cols: usize,
    pub rows: usize,
    /// The (cols + 1) × (rows + 1) points on the glass, row by row.
    pub points: Vec<(f32, f32)>,
}

impl Drawn {
    /// Its corners: top left, top right, bottom right, bottom left.
    pub fn corners(&self) -> [(f32, f32); 4] {
        let (m, n) = (self.cols, self.rows);
        [self.points[0], self.points[m], self.points[(m + 1) * (n + 1) - 1], self.points[n * (m + 1)]]
    }
}

/// The Surfaces a draw list draws, for tests: the sources each screen
/// leaves black (key, sources) and the surfaces, in order.
pub fn surfaces(ops: &[u8]) -> (Vec<(u32, Vec<[f32; 4]>)>, Vec<Drawn>) {
    let mut sources = Vec::new();
    let mut drawn = Vec::new();
    walk(ops, |_| {}, |s| match s {
        Found::Sources(k, r) => sources.push((k, r)),
        Found::Surface(d) => drawn.push(d),
    });
    (sources, drawn)
}

enum Found {
    Sources(u32, Vec<[f32; 4]>),
    Surface(Drawn),
}

/// Walks a draw list, giving its texts and its Surfaces.
fn walk(ops: &[u8], mut text: impl FnMut(&str), mut found: impl FnMut(Found)) {
    let f = |at: usize| f32::from_le_bytes(ops[at..at + 4].try_into().unwrap());
    let u32_at = |at: usize| u32::from_le_bytes(ops[at..at + 4].try_into().unwrap());
    // A surface at `at` of the screen `key`: it and its length.
    let surface = |at: usize, key: u32| {
        let (cols, rows) = (ops[at + 17] as usize, ops[at + 18] as usize);
        let n = (cols + 1) * (rows + 1);
        let points = (0..n).map(|i| (f(at + 19 + 8 * i), f(at + 23 + 8 * i))).collect();
        let d = Drawn { key, front: ops[at] != 0, source: [f(at + 1), f(at + 5), f(at + 9), f(at + 13)], cols, rows, points };
        (d, 19 + 8 * n)
    };
    let mut key = 0;
    let mut at = 0;
    while at < ops.len() {
        let op = ops[at];
        at += 1;
        at += match op {
            SCREEN => {
                key = u32_at(at);
                6
            }
            END | UNCLIP => 0,
            RECT => 20,
            LINE => 24,
            CIRCLE => 20,
            DISC => 16,
            TRIANGLE => 28,
            TEXT => {
                let len = u16::from_le_bytes([ops[at + 22], ops[at + 23]]) as usize;
                text(&String::from_utf8_lossy(&ops[at + 24..at + 24 + len]));
                24 + len
            }
            CLIP => 16,
            PATH => {
                let n = u16::from_le_bytes([ops[at + 14], ops[at + 15]]) as usize;
                let mut k = at + 16;
                for _ in 0..n {
                    let kind = ops[k];
                    k += 1 + 8 * [1, 1, 2, 3, 0][kind as usize];
                }
                k - at
            }
            SHOW => 4,
            FLAT => 20,
            COVER => 16,
            PANEL => 4 + 16 + 32,
            DIRECT => 0,
            SHELL_SURFACE => {
                let (d, len) = surface(at + 4, u32_at(at));
                found(Found::Surface(d));
                4 + len
            }
            SURFACES => {
                let n = ops[at] as usize;
                let rects = (0..n).map(|i| [0, 4, 8, 12].map(|o| f(at + 1 + 16 * i + o))).collect();
                found(Found::Sources(key, rects));
                let mut k = at + 1 + 16 * n;
                let m = ops[k] as usize;
                k += 1;
                for _ in 0..m {
                    let (d, len) = surface(k, key);
                    found(Found::Surface(d));
                    k += len;
                }
                k - at
            }
            _ => panic!("unknown command {op:#x} at {}", at - 1),
        };
    }
}
