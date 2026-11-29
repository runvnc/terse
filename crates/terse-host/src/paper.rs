//! The paper looks (`--look pencil`, `--look engraving`): the picture drawn
//! as ink on light paper. How a host draws is its own choice (SPEC
//! §vector.presentation, §vector.phosphor "The host's choice"); nothing here
//! is machine state, and a program cannot observe it.
//!
//! The renderers draw the picture as they always do (the *light*), with a
//! few changes made for paper: in the phosphor style no afterglow, halo or
//! bloom (MAME's beam stays sharp and light still adds where lines cross),
//! filled shapes as washes (pencil) or hatching (engraving, [`hatch`]),
//! and the 3D fill's faces shaded as ink (the side away from the light
//! darker). Then one pass over the whole window turns the light into ink
//! on paper, pixel by pixel ([`ink`]):
//!
//! - **Polarity.** A screen whose picture is light on dark (the phosphor
//!   style always; the clean style when its background is dark, as most
//!   programs are, [`Polarity::of`]) is *inverted*: a line's brightness
//!   becomes the darkness of its ink, so the brightest lines are nearly
//!   black, dim ones light grey, and where light added up (lines crossing)
//!   the ink is darker. A screen whose picture is dark on light (a light
//!   desktop, a painting) is drawn *direct*, as a watercolour: light is
//!   paper, dark is ink, colours as they are.
//! - **Colour.** A saturated line keeps its hue as a tint of its ink.
//! - **Paper.** A warm paper with a faint, fine grain and soft blotches.
//! - **Pencil** ([`Paper::Pencil`]): graphite grain where the paper's tooth
//!   catches it, a gentle pressure that varies slowly over the sheet, and a
//!   tiny wobble of every line (the light is sampled through a small,
//!   smooth displacement). **Engraving**: crisp black ink, no wobble.
//!
//! Every grain, pressure and wobble is a function of the position on the
//! paper alone (hashes of the pixel's coordinates, value noise), never of
//! time or chance: a still picture stays exactly still, a pixel changes
//! only when the light near it changes (so the software renderer's damage
//! tracking stays valid, grown by [`REACH`]), and the GPU and software
//! renderers compute the same pixels ([`wgsl`] is this file's arithmetic).

/// Which paper look, if any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Paper {
    /// Not on paper: the phosphor and clean styles as they are.
    #[default]
    Off,
    /// Pencil on paper: grain, pressure, wobble; fills as light washes.
    Pencil,
    /// Ink on paper: crisp lines; fills, figures and 3D faces hatched.
    Engraving,
}

impl Paper {
    pub fn parse(s: &str) -> Option<Paper> {
        match s {
            "pencil" => Some(Paper::Pencil),
            "engraving" => Some(Paper::Engraving),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Paper::Off => "off",
            Paper::Pencil => "pencil",
            Paper::Engraving => "engraving",
        }
    }

    pub fn on(self) -> bool {
        self != Paper::Off
    }

    /// The number the shaders take: 0 off, 1 pencil, 2 engraving.
    pub fn code(self) -> u32 {
        self as u32
    }
}

/// The paper look the whole host draws in, for the code that draws
/// without a `Look` at hand (the 3D fill, page figures): set once at
/// start, as `fill3d::set`.
static CURRENT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set(p: Paper) {
    CURRENT.store(p as u8, std::sync::atomic::Ordering::Relaxed);
}

pub fn get() -> Paper {
    match CURRENT.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Paper::Pencil,
        2 => Paper::Engraving,
        _ => Paper::Off,
    }
}

/// How a screen's light becomes ink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Polarity {
    /// Light on dark: brightness becomes the darkness of the ink.
    #[default]
    Invert,
    /// Dark on light: light is paper, dark is ink (a watercolour).
    Direct,
}

/// A clean screen whose estimated brightness is above this turns direct,
/// and back to inverted below [`DIRECT_UNTIL`] (the gap keeps a screen
/// near the middle from flipping).
pub const DIRECT_FROM: f32 = 0.42;
pub const DIRECT_UNTIL: f32 = 0.32;

impl Polarity {
    /// The polarity of a machine's screen, given the one it had (`was`):
    /// inverted in the phosphor style; in the clean style from the mean
    /// brightness of its cell backgrounds, its page's background and its
    /// filled shapes, each over what is under it by the share of the
    /// screen it covers ([`clean_brightness`]).
    pub fn of(machine: &terse_core::Machine, terminal: &terse_core::Terminal, was: Polarity) -> Polarity {
        let vector = machine.vector();
        if vector.is_some_and(terse_core::Vector::phosphor) {
            return Polarity::Invert;
        }
        let b = clean_brightness(terminal, machine.page(), vector.map_or(&[][..], terse_core::Vector::list));
        match was {
            Polarity::Invert if b > DIRECT_FROM => Polarity::Direct,
            Polarity::Direct if b < DIRECT_UNTIL => Polarity::Invert,
            p => p,
        }
    }
}

/// The level of a screen's paper (0 to 127, `level / 127`): what light
/// counts as bare paper. On an inverted screen the black point, the
/// brightness of its background (so a dark grey page is paper, not a grey
/// wash), at most [`BLACK_MAX`]; on a direct screen the white point (a light
/// grey desktop is paper), at least [`WHITE_MIN`]. The background: the
/// page's, if it covers much of the screen, else the commonest cell
/// background. The phosphor style's black is black: 0.
pub fn level(machine: &terse_core::Machine, terminal: &terse_core::Terminal, polarity: Polarity, phosphor: bool) -> u8 {
    use terse_core::{COLS, ROWS, SCREEN_HEIGHT, SCREEN_WIDTH};
    if phosphor {
        return 0;
    }
    let palette = terminal.palette();
    let mut counts = [0u16; 256];
    for row in 0..ROWS {
        for col in 0..COLS {
            counts[terminal.cell(col, row).bg as usize] += 1;
        }
    }
    let common = (0..256).max_by_key(|&i| (counts[i], std::cmp::Reverse(i))).unwrap_or(0);
    let mut bg = palette[common];
    if let Some(p) = machine.page() {
        let r = p.region();
        let [pr, pg, pb, pa] = p.background();
        let share = r.w.min(SCREEN_WIDTH as u16) as f32 * r.h.min(SCREEN_HEIGHT as u16) as f32 / (SCREEN_WIDTH as f32 * SCREEN_HEIGHT as f32);
        if r.visible() && share >= 0.4 && pa >= 128 {
            bg = [pr, pg, pb];
        }
    }
    let b = brightness(bg);
    let l = match polarity {
        Polarity::Invert => b.min(BLACK_MAX),
        Polarity::Direct => b.max(WHITE_MIN),
    };
    (l * 127.0).round() as u8
}

/// The highest black point and the lowest white point ([`level`]).
pub const BLACK_MAX: f32 = 0.35;
pub const WHITE_MIN: f32 = 0.55;

/// Light `c` (0–1) as it counts on a screen of `level` ([`level`]): on an
/// inverted screen measured from its black point, on a direct one up to
/// its white point.
#[inline]
pub fn levelled(c: [f32; 3], direct: bool, level: u8) -> [f32; 3] {
    let l = level as f32 / 127.0;
    if direct {
        if level >= 127 { c } else { c.map(|v| (v / l).min(1.0)) }
    } else if level == 0 {
        c
    } else {
        c.map(|v| ((v - l) / (1.0 - l)).max(0.0))
    }
}

/// Text is type, not drawing: the terminal's characters and the page's
/// text are inked crisp, without the pencil's grain, pressure and wobble
/// or the engraving's tooth. The pixels of a window that are text: for each
/// row, its spans (x0..x1), sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextMask {
    pub rows: Vec<Vec<(u32, u32)>>,
}

impl TextMask {
    /// The mask of a window `size` from rectangles (pixels, x0 y0 x1 y1,
    /// clipped to it).
    pub fn from_rects(size: (u32, u32), rects: &[[i32; 4]]) -> TextMask {
        let (w, h) = (size.0 as i32, size.1 as i32);
        let mut rows: Vec<Vec<(u32, u32)>> = vec![Vec::new(); size.1 as usize];
        for r in rects {
            let (x0, x1) = (r[0].clamp(0, w), r[2].clamp(0, w));
            if x0 >= x1 {
                continue;
            }
            for y in r[1].clamp(0, h)..r[3].clamp(0, h) {
                rows[y as usize].push((x0 as u32, x1 as u32));
            }
        }
        for row in &mut rows {
            row.sort_unstable();
            let mut merged: Vec<(u32, u32)> = Vec::with_capacity(row.len());
            for &(a, b) in row.iter() {
                match merged.last_mut() {
                    Some(m) if a <= m.1 => m.1 = m.1.max(b),
                    _ => merged.push((a, b)),
                }
            }
            *row = merged;
        }
        TextMask { rows }
    }

    /// Whether pixel (x, y) is text.
    pub fn is_text(&self, x: u32, y: u32) -> bool {
        self.rows.get(y as usize).is_some_and(|r| r.iter().any(|&(a, b)| x >= a && x < b))
    }

    /// The rows where `self` and `other` differ, as rectangles (whole rows).
    pub fn changed_rows(&self, other: &TextMask, width: u32) -> Vec<[i32; 4]> {
        let n = self.rows.len().max(other.rows.len());
        let empty = Vec::new();
        (0..n)
            .filter(|&y| self.rows.get(y).unwrap_or(&empty) != other.rows.get(y).unwrap_or(&empty))
            .map(|y| [0, y as i32, width as i32, y as i32 + 1])
            .collect()
    }
}

/// The pixel span of cell `i` of `count` across `size` pixels from
/// `origin`: the pixels whose centres fall in it (as the renderers map
/// pixels to cells).
pub fn cell_span(origin: f32, size: f32, count: usize, i: usize) -> (i32, i32) {
    let at = |k: usize| (origin + k as f32 * size / count as f32 - 0.5).ceil() as i32;
    (at(i), at(i + 1))
}

/// The rectangles (pixels) of a terminal's cells that hold a character or
/// the cursor, drawn into the grid rectangle `rect`; a row's neighbouring
/// cells joined.
pub fn text_cell_rects(rect: (f32, f32, f32, f32), terminal: &terse_core::Terminal, out: &mut Vec<[i32; 4]>) {
    use terse_core::{COLS, ROWS};
    let cursor = terminal.cursor_visible().then(|| terminal.cursor());
    for row in 0..ROWS {
        let (y0, y1) = cell_span(rect.1, rect.3, ROWS, row);
        let mut run: Option<usize> = None;
        for col in 0..=COLS {
            let text = col < COLS && {
                let c = terminal.cell(col, row);
                (c.ch != 0x20 && c.ch != 0) || cursor == Some((col as u8, row as u8))
            };
            match (text, run) {
                (true, None) => run = Some(col),
                (false, Some(start)) => {
                    out.push([cell_span(rect.0, rect.2, COLS, start).0, y0, cell_span(rect.0, rect.2, COLS, col - 1).1, y1]);
                    run = None;
                }
                _ => {}
            }
        }
    }
}

/// Perceived brightness of an sRGB colour (bytes), 0 to 1.
pub fn brightness(c: [u8; 3]) -> f32 {
    (0.30 * c[0] as f32 + 0.55 * c[1] as f32 + 0.15 * c[2] as f32) / 255.0
}

/// The estimated mean brightness of a clean screen: its cells'
/// backgrounds, then its page's background over its rectangle, then the
/// filled shapes of its 2D list (each by the share of the screen its box
/// covers, times its opacity).
pub fn clean_brightness(terminal: &terse_core::Terminal, page: Option<&terse_core::Page>, list: &[u8]) -> f32 {
    use terse_core::{COLS, ROWS, SCREEN_HEIGHT, SCREEN_WIDTH};
    let palette = terminal.palette();
    let mut sum = 0.0;
    for row in 0..ROWS {
        for col in 0..COLS {
            sum += brightness(palette[terminal.cell(col, row).bg as usize]);
        }
    }
    let mut b = sum / (COLS * ROWS) as f32;
    let screen = SCREEN_WIDTH as f32 * SCREEN_HEIGHT as f32;
    if let Some(p) = page {
        let r = p.region();
        let [pr, pg, pb, pa] = p.background();
        if r.visible() {
            let share = (r.w.min(SCREEN_WIDTH as u16) as f32 * r.h.min(SCREEN_HEIGHT as u16) as f32 / screen).min(1.0) * pa as f32 / 255.0;
            b += (brightness([pr, pg, pb]) - b) * share;
        }
    }
    let mut shapes = Vec::new();
    crate::display::decode_shapes(list, false, &mut shapes);
    let unit = 16.0f32;
    let (w, h) = (SCREEN_WIDTH as f32 * unit, SCREEN_HEIGHT as f32 * unit);
    for s in &shapes {
        let (bx, rgba) = match *s {
            terse_core::Primitive::Rect { x0, y0, x1, y1, rgba } => ((x0 as f32, y0 as f32, x1 as f32, y1 as f32), rgba),
            terse_core::Primitive::Disc { x, y, radius, rgba } => {
                let r = radius as f32 * 0.886; // the square of the disc's area
                ((x as f32 - r, y as f32 - r, x as f32 + r, y as f32 + r), rgba)
            }
            terse_core::Primitive::Triangle { x0, y0, x1, y1, x2, y2, rgba } => {
                let area = ((x1 as f32 - x0 as f32) * (y2 as f32 - y0 as f32) - (x2 as f32 - x0 as f32) * (y1 as f32 - y0 as f32)).abs() * 0.5;
                let s = area.sqrt();
                ((0.0, 0.0, s, s), rgba)
            }
            _ => continue,
        };
        let (x0, x1) = (bx.0.min(bx.2).clamp(0.0, w), bx.0.max(bx.2).clamp(0.0, w));
        let (y0, y1) = (bx.1.min(bx.3).clamp(0.0, h), bx.1.max(bx.3).clamp(0.0, h));
        let share = (x1 - x0) * (y1 - y0) / (w * h) * rgba[3] as f32 / 255.0;
        b += (brightness([rgba[0], rgba[1], rgba[2]]) - b) * share.min(1.0);
    }
    b
}

/// The paper's colour (sRGB bytes).
pub const PAPER: [u8; 3] = [236, 228, 206];
/// The darkest ink: graphite for the pencil, black-brown for engraving.
pub const PENCIL_INK: [u8; 3] = [58, 58, 68];
pub const ENGRAVING_INK: [u8; 3] = [30, 24, 22];

/// How far (pixels, at a unit of 1) the pencil's wobble moves a line,
/// and the wavelength of the wobble.
pub const WOBBLE: f32 = 0.55;
pub const WOBBLE_WAVE: f32 = 13.0;
/// The wobble is quantised to sixteenths of a pixel (the same on every
/// renderer).
pub const WOBBLE_STEPS: f32 = 16.0;
/// How far a pixel's ink can depend on light away from it, in pixels at
/// a unit of 1 (the wobble and the bilinear sample, rounded up): a damaged
/// region is grown by `REACH × unit`, rounded up, plus one.
pub const REACH: f32 = 1.2;

/// The unit of a window of `w` × `h` pixels: the pixels of a screen unit
/// of a 640 × 480 screen filling it (at least 1). Wobble, pressure and
/// hatching scale with it; grain stays a pixel's.
pub fn unit(w: u32, h: u32) -> f32 {
    (w as f32 / 640.0).min(h as f32 / 480.0).max(1.0)
}

/// Pixels a damaged rectangle grows by for a window of `unit`.
pub fn reach_px(unit: f32) -> i32 {
    (REACH * unit).ceil() as i32 + 1
}

/// An integer hash of a pixel and a seed, 0 to 1 (24 bits).
#[inline]
pub fn hash(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xFF_FFFF) as f32 / 16_777_215.0
}

/// Value noise at (x, y) with lattice spacing `1 / inv`: smooth, 0 to 1.
#[inline]
pub fn vnoise(x: f32, y: f32, inv: f32, seed: u32) -> f32 {
    let (fx, fy) = (x * inv, y * inv);
    let (ix, iy) = (fx.floor(), fy.floor());
    let (mut tx, mut ty) = (fx - ix, fy - iy);
    tx = tx * tx * (3.0 - 2.0 * tx);
    ty = ty * ty * (3.0 - 2.0 * ty);
    let (ix, iy) = (ix as i32 as u32, iy as i32 as u32);
    let a = hash(ix, iy, seed);
    let b = hash(ix.wrapping_add(1), iy, seed);
    let c = hash(ix, iy.wrapping_add(1), seed);
    let d = hash(ix.wrapping_add(1), iy.wrapping_add(1), seed);
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    top + (bottom - top) * ty
}

/// What the paper is at a pixel: its colour (bytes), the wobble (in
/// sixteenths of a pixel, x and y) and how much of the ink the grain and
/// pressure let through (0 to 255).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub paper: [u8; 3],
    pub wobble: (i8, i8),
    pub take: u8,
}

/// Rounds 0–1 to a byte.
#[inline]
fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// The paper at pixel (x, y) of a window of `unit` ([`unit`]).
pub fn sheet(paper: Paper, x: u32, y: u32, unit: f32) -> Sheet {
    let (fx, fy) = (x as f32, y as f32);
    let tone = 1.0 + 0.025 * (vnoise(fx, fy, 1.0 / 2.2, 5) - 0.5) + 0.03 * (vnoise(fx, fy, 1.0 / (45.0 * unit), 6) - 0.5);
    let p = PAPER.map(|c| byte(c as f32 / 255.0 * tone));
    match paper {
        Paper::Pencil => {
            let inv = 1.0 / (WOBBLE_WAVE * unit);
            let a = WOBBLE * unit * 2.0 * WOBBLE_STEPS;
            let wx = ((vnoise(fx, fy, inv, 1) - 0.5) * a).round().clamp(-127.0, 127.0) as i8;
            let wy = ((vnoise(fx, fy, inv, 2) - 0.5) * a).round().clamp(-127.0, 127.0) as i8;
            let grain = 0.55 * hash(x, y, 7) + 0.45 * vnoise(fx, fy, 1.0 / 1.7, 3);
            let pressure = 0.9 + 0.18 * vnoise(fx, fy, 1.0 / (30.0 * unit), 4);
            Sheet { paper: p, wobble: (wx, wy), take: byte(pressure * (1.0 - 0.45 * grain * grain.sqrt())) }
        }
        _ => {
            // Engraving: a hint of the paper's tooth in the ink, no more.
            let grain = hash(x, y, 7);
            Sheet { paper: p, wobble: (0, 0), take: byte(1.0 - 0.08 * grain) }
        }
    }
}

/// An inverted screen's darkness: brightness × DARK_GAIN, to the power
/// DARK_POWER (a full line nearly black, dim ones light grey).
pub const DARK_GAIN: f32 = 1.45;
pub const DARK_POWER: f32 = 0.8;
/// A saturated light keeps its hue in its ink: the share of the ink that
/// is its hue (saturation × TINT, at most TINT_MAX), the hue at HUE_INK of
/// its brightest.
pub const TINT: f32 = 1.6;
pub const TINT_MAX: f32 = 0.9;
pub const HUE_INK: f32 = 0.5;

/// The darkness an inverted screen's light of brightness `e` (0–1) gives.
#[inline]
pub fn darkness(e: f32) -> f32 {
    (e * DARK_GAIN).clamp(0.0, 1.0).powf(DARK_POWER)
}

/// Ink on paper from light `c` (sRGB, 0–1) at a pixel whose paper is
/// `s`, as bytes.
pub fn ink(paper: Paper, polarity: Polarity, level: u8, c: [f32; 3], s: &Sheet) -> [u8; 3] {
    let c = levelled(c, polarity == Polarity::Direct, level);
    let base = if paper == Paper::Pencil { PENCIL_INK } else { ENGRAVING_INK };
    let take = s.take as f32 / 255.0;
    let p = s.paper.map(|v| v as f32 / 255.0);
    let k = base.map(|v| v as f32 / 255.0);
    match polarity {
        Polarity::Invert => {
            let e = 0.30 * c[0] + 0.55 * c[1] + 0.15 * c[2];
            let d = darkness(e) * take;
            let mx = c[0].max(c[1]).max(c[2]);
            let mn = c[0].min(c[1]).min(c[2]);
            let sat = if mx > 0.02 { (mx - mn) / mx } else { 0.0 };
            let t = (sat * TINT).min(TINT_MAX);
            let ink = |i: usize| {
                let hue = if mx > 0.02 { c[i] / mx } else { 0.0 };
                k[i] * (1.0 - t) + hue * HUE_INK * t
            };
            [0, 1, 2].map(|i| byte(p[i] * (1.0 - d) + ink(i) * d))
        }
        Polarity::Direct => {
            let take = direct_take(take);
            [0, 1, 2].map(|i| byte(p[i] - (p[i] - k[i]) * (1.0 - c[i]).clamp(0.0, 1.0) * take))
        }
    }
}

/// Coverage (0–1) of engraved hatching at pixel centre `q` (pixels) for a
/// shape anchored at `anchor` (pixels), its first hatch direction `dir`
/// (a unit vector), wanting darkness `tone` (0–1): parallel lines whose
/// spacing follows the tone (lighter, wider), crossed by a second set in
/// darker tones and a third in the darkest, each line swelling and
/// thinning a little along its length. `unit` as [`unit`].
pub fn hatch(q: (f32, f32), anchor: (f32, f32), dir: (f32, f32), tone: f32, unit: f32) -> f32 {
    Hatch::new(anchor, dir, tone, unit).at(q)
}

/// [`hatch`] for one shape, its constants worked out once.
#[derive(Clone, Copy, Debug)]
pub struct Hatch {
    n: usize,
    w: f32,
    spacing: f32,
    anchor: (f32, f32),
    dirs: [(f32, f32); 3],
    inv: f32,
}

impl Hatch {
    pub fn new(anchor: (f32, f32), dir: (f32, f32), tone: f32, unit: f32) -> Hatch {
        let tone = tone.min(1.0);
        let n = if tone < 0.04 { 0 } else if tone < 0.35 { 1 } else if tone < 0.7 { 2 } else { 3 };
        let each = 1.0 - (1.0 - tone).powf(1.0 / n.max(1) as f32);
        let w = (0.7 * unit).max(1.0);
        let spacing = (w / each).clamp(w * 1.6, 9.0 * unit);
        // The directions: the first, then crossed at 70° and at 35°.
        const TURN: [(f32, f32); 3] = [(1.0, 0.0), (0.342_02, 0.939_69), (0.819_15, 0.573_58)];
        let dirs = TURN.map(|(c, s)| (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c));
        Hatch { n, w, spacing, anchor, dirs, inv: 1.0 / (9.0 * unit) }
    }

    /// The coverage at pixel centre `q`.
    pub fn at(&self, q: (f32, f32)) -> f32 {
        let (px, py) = (q.0 - self.anchor.0, q.1 - self.anchor.1);
        let mut clear = 1.0;
        // A pixel farther than the widest a line swells to is bare.
        let reach = self.w * 1.25 * 0.5 + 0.5;
        for (i, d) in self.dirs.iter().enumerate().take(self.n) {
            // Across the lines (the normal) and along them.
            let across = (px * -d.1 + py * d.0) / self.spacing;
            let line = (across + 0.5).floor();
            let dist = (across - line).abs() * self.spacing;
            if dist >= reach {
                continue;
            }
            let along = px * d.0 + py * d.1;
            let swell = 0.75 + 0.5 * vnoise(along, line, self.inv, 11 + i as u32);
            let cov = (self.w * swell * 0.5 + 0.5 - dist).clamp(0.0, 1.0);
            clear *= 1.0 - cov;
        }
        1.0 - clear
    }
}

/// [`fill_light`] for one shape, its hatching worked out once.
pub struct FillPlan {
    paper: Paper,
    polarity: Polarity,
    rgb: [u8; 3],
    hatch: Hatch,
}

impl FillPlan {
    pub fn new(paper: Paper, polarity: Polarity, rgb: [u8; 3], anchor: (f32, f32), dir: (f32, f32), unit: f32) -> FillPlan {
        let tone = match polarity {
            Polarity::Invert => darkness(brightness(rgb)),
            Polarity::Direct => 1.0 - brightness(rgb),
        };
        FillPlan { paper, polarity, rgb, hatch: Hatch::new(anchor, dir, tone, unit) }
    }

    pub fn light(&self, q: (f32, f32)) -> [u8; 3] {
        let rgb = self.rgb;
        match (self.paper, self.polarity) {
            (Paper::Off, _) | (Paper::Pencil, Polarity::Direct) => rgb,
            (Paper::Pencil, Polarity::Invert) => rgb.map(|v| (v as f32 * WASH + 0.5) as u8),
            (Paper::Engraving, Polarity::Invert) => {
                let cov = self.hatch.at(q);
                let mx = rgb[0].max(rgb[1]).max(rgb[2]).max(1) as f32;
                rgb.map(|v| (v as f32 / mx * 255.0 * cov + 0.5) as u8)
            }
            (Paper::Engraving, Polarity::Direct) => {
                let cov = self.hatch.at(q);
                rgb.map(|v| (255.0 - (255.0 - v as f32 * 0.4) * cov + 0.5) as u8)
            }
        }
    }
}

/// A hatch direction from an angle index seed: one of eight angles
/// between 20° and 160° (never level or upright, as an engraver hatches).
pub fn seeded_dir(seed: u32) -> (f32, f32) {
    let a = (20.0 + 20.0 * (hash(seed, 0x51, 9) * 8.0).floor().min(7.0)).to_radians();
    (a.cos(), a.sin())
}

/// How a filled shape of colour `rgb` is drawn in the light with the
/// paper look, at pixel centre `q`, given its hatching anchor and
/// direction (engraving): the light it gives there (sRGB bytes). Pencil:
/// a light wash (inverted) or as it is (direct); engraving: lines of full
/// ink in its hue where [`hatch`] covers, paper between.
pub fn fill_light(paper: Paper, polarity: Polarity, rgb: [u8; 3], q: (f32, f32), anchor: (f32, f32), dir: (f32, f32), unit: f32) -> [u8; 3] {
    FillPlan::new(paper, polarity, rgb, anchor, dir, unit).light(q)
}

/// A direct screen's dark areas are washes, not lines: they take only
/// this share of the grain (so a dark panel is not sandpaper).
pub const DIRECT_GRAIN: f32 = 0.25;

#[inline]
fn direct_take(take: f32) -> f32 {
    1.0 - (1.0 - take) * DIRECT_GRAIN
}

/// The pencil's wash: an inverted screen's fills keep this share of their
/// light (a light grey where they were bright).
pub const WASH: f32 = 0.45;

/// The anchor (sixteenths) and direction of a filled shape's hatching,
/// from what does not change as it moves: a triangle's longest edge (the
/// two triangles of a quadrilateral share their diagonal, so they hatch
/// alike), hatched parallel to it from its first end; a rectangle and a
/// disc at a seeded angle from their corner or centre.
pub fn hatch_frame(p: &terse_core::Primitive) -> Option<((f32, f32), (f32, f32))> {
    use terse_core::Primitive as P;
    match *p {
        P::Triangle { x0, y0, x1, y1, x2, y2, .. } => {
            let v = [(x0 as f32, y0 as f32), (x1 as f32, y1 as f32), (x2 as f32, y2 as f32)];
            let len = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).powi(2) + (b.1 - a.1).powi(2);
            let edges = [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])];
            let (mut a, mut b) = edges.into_iter().fold(edges[0], |m, e| if len(e.0, e.1) > len(m.0, m.1) + 1e-3 { e } else { m });
            if (b.0, b.1) < (a.0, a.1) {
                std::mem::swap(&mut a, &mut b);
            }
            let l = len(a, b).sqrt().max(1e-3);
            Some((a, ((b.0 - a.0) / l, (b.1 - a.1) / l)))
        }
        P::Rect { x0, y0, x1, y1, .. } => {
            let seed = ((x1 as i32 - x0 as i32).unsigned_abs()) ^ ((y1 as i32 - y0 as i32).unsigned_abs() << 16);
            Some(((x0.min(x1) as f32, y0.min(y1) as f32), seeded_dir(seed)))
        }
        P::Disc { x, y, radius, .. } => Some(((x as f32, y as f32), seeded_dir(radius as u32 ^ 0xD15C))),
        _ => None,
    }
}

/// This file's arithmetic in WGSL, for the GPU renderer's paper pass and
/// its fills: `paper_hash`, `paper_vnoise`, `paper_sheet_*`,
/// `paper_darkness`, `paper_ink`, `paper_hatch`, `paper_fill_light`.
pub fn wgsl() -> String {
    format!(
        r#"
const PAPER_RGB: vec3<f32> = vec3<f32>({p0:.1}, {p1:.1}, {p2:.1});
const PENCIL_INK_RGB: vec3<f32> = vec3<f32>({k0:.1}, {k1:.1}, {k2:.1});
const ENGRAVING_INK_RGB: vec3<f32> = vec3<f32>({e0:.1}, {e1:.1}, {e2:.1});
const PAPER_WOBBLE: f32 = {wobble};
const PAPER_WOBBLE_WAVE: f32 = {wave};
const PAPER_WOBBLE_STEPS: f32 = {steps};
const PAPER_WASH: f32 = {wash};
const PAPER_DIRECT_GRAIN: f32 = {direct_grain};
const PAPER_DARK_GAIN: f32 = {gain};
const PAPER_DARK_POWER: f32 = {power};
const PAPER_TINT: f32 = {tint};
const PAPER_TINT_MAX: f32 = {tint_max};
const PAPER_HUE_INK: f32 = {hue_ink};

fn paper_hash(x: u32, y: u32, seed: u32) -> f32 {{
    var h = (x * 0x8da6b343u) ^ (y * 0xd8163841u) ^ (seed * 0x9e3779b9u);
    h = h ^ (h >> 13u);
    h = h * 0x5bd1e995u;
    h = h ^ (h >> 15u);
    return f32(h & 0xFFFFFFu) / 16777215.0;
}}

fn paper_vnoise(x: f32, y: f32, inv: f32, seed: u32) -> f32 {{
    let fx = x * inv;
    let fy = y * inv;
    let ixf = floor(fx);
    let iyf = floor(fy);
    var tx = fx - ixf;
    var ty = fy - iyf;
    tx = tx * tx * (3.0 - 2.0 * tx);
    ty = ty * ty * (3.0 - 2.0 * ty);
    let ix = bitcast<u32>(i32(ixf));
    let iy = bitcast<u32>(i32(iyf));
    let a = paper_hash(ix, iy, seed);
    let b = paper_hash(ix + 1u, iy, seed);
    let c = paper_hash(ix, iy + 1u, seed);
    let d = paper_hash(ix + 1u, iy + 1u, seed);
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    return top + (bottom - top) * ty;
}}

fn paper_byte(v: f32) -> f32 {{
    return floor(clamp(v, 0.0, 1.0) * 255.0 + 0.5) / 255.0;
}}

// The paper's colour at pixel (x, y), 0-1 (sRGB), as bytes.
fn paper_sheet_colour(x: u32, y: u32, unit: f32) -> vec3<f32> {{
    let fx = f32(x);
    let fy = f32(y);
    let tone = 1.0 + 0.025 * (paper_vnoise(fx, fy, 1.0 / 2.2, 5u) - 0.5) + 0.03 * (paper_vnoise(fx, fy, 1.0 / (45.0 * unit), 6u) - 0.5);
    let p = PAPER_RGB / 255.0 * tone;
    return vec3<f32>(paper_byte(p.x), paper_byte(p.y), paper_byte(p.z));
}}

// The wobble at (x, y) in pixels (pencil; quantised as paper.rs does).
fn paper_sheet_wobble(x: u32, y: u32, unit: f32) -> vec2<f32> {{
    let fx = f32(x);
    let fy = f32(y);
    let inv = 1.0 / (PAPER_WOBBLE_WAVE * unit);
    let a = PAPER_WOBBLE * unit * 2.0 * PAPER_WOBBLE_STEPS;
    let wx = clamp(round((paper_vnoise(fx, fy, inv, 1u) - 0.5) * a), -127.0, 127.0);
    let wy = clamp(round((paper_vnoise(fx, fy, inv, 2u) - 0.5) * a), -127.0, 127.0);
    return vec2<f32>(wx, wy) / PAPER_WOBBLE_STEPS;
}}

// How much ink the paper takes at (x, y): 1 pencil, 2 engraving.
fn paper_sheet_take(look: u32, x: u32, y: u32, unit: f32) -> f32 {{
    let fx = f32(x);
    let fy = f32(y);
    if look == 1u {{
        let grain = 0.55 * paper_hash(x, y, 7u) + 0.45 * paper_vnoise(fx, fy, 1.0 / 1.7, 3u);
        let pressure = 0.9 + 0.18 * paper_vnoise(fx, fy, 1.0 / (30.0 * unit), 4u);
        return paper_byte(pressure * (1.0 - 0.45 * grain * sqrt(grain)));
    }}
    return paper_byte(1.0 - 0.08 * paper_hash(x, y, 7u));
}}

fn paper_darkness(e: f32) -> f32 {{
    return pow(clamp(e * PAPER_DARK_GAIN, 0.0, 1.0), PAPER_DARK_POWER);
}}

// Ink on paper (0-1 sRGB) from light c (0-1 sRGB); direct: the polarity.
fn paper_levelled(c: vec3<f32>, direct: bool, level: u32) -> vec3<f32> {{
    let l = f32(level) / 127.0;
    if direct {{
        if level >= 127u {{
            return c;
        }}
        return min(c / l, vec3<f32>(1.0));
    }}
    if level == 0u {{
        return c;
    }}
    return max((c - vec3<f32>(l)) / (1.0 - l), vec3<f32>(0.0));
}}

fn paper_ink(look: u32, direct: bool, level: u32, c_in: vec3<f32>, paper: vec3<f32>, take: f32) -> vec3<f32> {{
    let c = paper_levelled(c_in, direct, level);
    var k = ENGRAVING_INK_RGB / 255.0;
    if look == 1u {{
        k = PENCIL_INK_RGB / 255.0;
    }}
    if direct {{
        let t = 1.0 - (1.0 - take) * PAPER_DIRECT_GRAIN;
        return paper - (paper - k) * clamp(vec3<f32>(1.0) - c, vec3<f32>(0.0), vec3<f32>(1.0)) * t;
    }}
    let e = 0.30 * c.x + 0.55 * c.y + 0.15 * c.z;
    let d = paper_darkness(e) * take;
    let mx = max(c.x, max(c.y, c.z));
    let mn = min(c.x, min(c.y, c.z));
    var sat = 0.0;
    var hue = vec3<f32>(0.0);
    if mx > 0.02 {{
        sat = (mx - mn) / mx;
        hue = c / mx;
    }}
    let t = min(sat * PAPER_TINT, PAPER_TINT_MAX);
    let ink = k * (1.0 - t) + hue * PAPER_HUE_INK * t;
    return paper * (1.0 - d) + ink * d;
}}

fn paper_hatch(q: vec2<f32>, anchor: vec2<f32>, dir: vec2<f32>, tone_in: f32, unit: f32) -> f32 {{
    if tone_in < 0.04 {{
        return 0.0;
    }}
    let tone = min(tone_in, 1.0);
    var n = 3u;
    if tone < 0.35 {{
        n = 1u;
    }} else if tone < 0.7 {{
        n = 2u;
    }}
    let each = 1.0 - pow(1.0 - tone, 1.0 / f32(n));
    let w = max(0.7 * unit, 1.0);
    let spacing = clamp(w / each, w * 1.6, 9.0 * unit);
    let p = q - anchor;
    var clear = 1.0;
    var turn = array<vec2<f32>, 3>(vec2<f32>(1.0, 0.0), vec2<f32>(0.34202, 0.93969), vec2<f32>(0.81915, 0.57358));
    for (var i = 0u; i < n; i = i + 1u) {{
        let cs = turn[i];
        let d = vec2<f32>(dir.x * cs.x - dir.y * cs.y, dir.x * cs.y + dir.y * cs.x);
        let across = (p.x * -d.y + p.y * d.x) / spacing;
        let along = p.x * d.x + p.y * d.y;
        let line = floor(across + 0.5);
        let dist = abs(across - line) * spacing;
        let swell = 0.75 + 0.5 * paper_vnoise(along, line, 1.0 / (9.0 * unit), 11u + i);
        let cov = clamp(w * swell * 0.5 + 0.5 - dist, 0.0, 1.0);
        clear = clear * (1.0 - cov);
    }}
    return 1.0 - clear;
}}

fn paper_brightness(c: vec3<f32>) -> f32 {{
    return 0.30 * c.x + 0.55 * c.y + 0.15 * c.z;
}}

// A fill's light (0-1, sRGB) at q: as paper.rs's fill_light.
fn paper_fill_light(look: u32, direct: bool, rgb: vec3<f32>, q: vec2<f32>, anchor: vec2<f32>, dir: vec2<f32>, unit: f32) -> vec3<f32> {{
    if look == 0u || (look == 1u && direct) {{
        return rgb;
    }}
    if look == 1u {{
        return floor(rgb * 255.0 * PAPER_WASH + 0.5) / 255.0;
    }}
    if direct {{
        let cov = paper_hatch(q, anchor, dir, 1.0 - paper_brightness(rgb), unit);
        return floor(255.0 - (255.0 - rgb * 255.0 * 0.4) * cov + 0.5) / 255.0;
    }}
    let cov = paper_hatch(q, anchor, dir, paper_darkness(paper_brightness(rgb)), unit);
    let mx = max(max(rgb.x, max(rgb.y, rgb.z)), 1.0 / 255.0);
    return floor(rgb / mx * 255.0 * cov + 0.5) / 255.0;
}}
"#,
        p0 = PAPER[0] as f32,
        p1 = PAPER[1] as f32,
        p2 = PAPER[2] as f32,
        k0 = PENCIL_INK[0] as f32,
        k1 = PENCIL_INK[1] as f32,
        k2 = PENCIL_INK[2] as f32,
        e0 = ENGRAVING_INK[0] as f32,
        e1 = ENGRAVING_INK[1] as f32,
        e2 = ENGRAVING_INK[2] as f32,
        wobble = fmt_f(WOBBLE),
        wave = fmt_f(WOBBLE_WAVE),
        steps = fmt_f(WOBBLE_STEPS),
        wash = fmt_f(WASH),
        direct_grain = fmt_f(DIRECT_GRAIN),
        gain = fmt_f(DARK_GAIN),
        power = fmt_f(DARK_POWER),
        tint = fmt_f(TINT),
        tint_max = fmt_f(TINT_MAX),
        hue_ink = fmt_f(HUE_INK),
    )
}

fn fmt_f(v: f32) -> String {
    let s = format!("{v:?}");
    if s.contains('.') || s.contains('e') { s } else { format!("{s}.0") }
}

/// The software renderer's paper: the [`Sheet`] of every pixel of a
/// window, made once per size and look.
pub struct Sheets {
    pub paper: Paper,
    pub size: (u32, u32),
    pub unit: f32,
    pub sheets: Vec<Sheet>,
    /// [`darkness`] of brightness i / 1023.
    pub dark: Vec<f32>,
}

impl Sheets {
    pub fn new(paper: Paper, size: (u32, u32), pool: &crate::soft::base::Pool) -> Sheets {
        let unit = unit(size.0, size.1);
        let (w, h) = (size.0 as usize, size.1 as usize);
        let mut sheets = vec![Sheet { paper: PAPER, wobble: (0, 0), take: 255 }; w * h];
        let rows: Vec<(usize, &mut [Sheet])> = sheets.chunks_mut(w.max(1)).enumerate().collect();
        let bands: Vec<Vec<(usize, &mut [Sheet])>> = {
            let mut bands: Vec<Vec<(usize, &mut [Sheet])>> = Vec::new();
            for (i, r) in rows.into_iter() {
                if i % 32 == 0 {
                    bands.push(Vec::new());
                }
                bands.last_mut().unwrap().push((i, r));
            }
            bands
        };
        pool.each(bands, |band| {
            for (y, row) in band {
                for (x, s) in row.iter_mut().enumerate() {
                    *s = sheet(paper, x as u32, y as u32, unit);
                }
            }
        });
        let dark = (0..1024).map(|i| darkness(i as f32 / 1023.0)).collect();
        Sheets { paper, size, unit, sheets, dark }
    }

    /// Ink on paper for the pixels `x0..x1` of row `y` of `out` (a frame
    /// row), from the light in `light` (the whole frame, its pixels' top
    /// byte bit 0 set for a direct screen's). Most pixels have no light
    /// near them and are bare paper: those cost four loads.
    pub fn ink_row(&self, light: &[u32], stride: usize, y: usize, x0: usize, x1: usize, text: &[(u32, u32)], out: &mut [u32]) {
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let k = if self.paper == Paper::Pencil { PENCIL_INK } else { ENGRAVING_INK };
        let kf = k.map(|v| v as f32 / 255.0);
        let row = &self.sheets[y * w as usize..(y + 1) * w as usize];
        let mut spans = text.iter().peekable();
        for (x, o) in (x0..x1).zip(out.iter_mut()) {
            while spans.peek().is_some_and(|s| (s.1 as usize) <= x) {
                spans.next();
            }
            // Text: crisp, no wobble and the paper's tooth not in it.
            let is_text = spans.peek().is_some_and(|s| s.0 as usize <= x);
            let crisp;
            let s = if is_text {
                crisp = Sheet { paper: row[x].paper, wobble: (0, 0), take: 255 };
                &crisp
            } else {
                &row[x]
            };
            let centre = light[y * stride + x];
            let direct = centre >> 24 & 1 != 0;
            let level = (centre >> 25) as u8;
            let blank = if direct { 0xFF_FFFF } else { 0 };
            let paper_px = (s.paper[0] as u32) << 16 | (s.paper[1] as u32) << 8 | s.paper[2] as u32;
            let (a, b, c, d, tx, ty) = if s.wobble == (0, 0) {
                (centre & 0xFF_FFFF, blank, blank, blank, 0.0, 0.0)
            } else {
                // The light, sampled through the wobble (bilinear).
                let (wx, wy) = (s.wobble.0 as i32, s.wobble.1 as i32);
                let steps = WOBBLE_STEPS as i32;
                let (fx, fy) = (x as i32 + wx.div_euclid(steps), y as i32 + wy.div_euclid(steps));
                let (xa, xb) = (fx.clamp(0, w - 1) as usize, (fx + 1).clamp(0, w - 1) as usize);
                let (ya, yb) = (fy.clamp(0, h - 1) as usize * stride, (fy + 1).clamp(0, h - 1) as usize * stride);
                let m = 0xFF_FFFF;
                (
                    light[ya + xa] & m,
                    light[ya + xb] & m,
                    light[yb + xa] & m,
                    light[yb + xb] & m,
                    wx.rem_euclid(steps) as f32 / WOBBLE_STEPS,
                    wy.rem_euclid(steps) as f32 / WOBBLE_STEPS,
                )
            };
            if a == b && a == c && a == d {
                // Light the screen's level makes bare paper.
                let bare = a == blank || {
                    let l = level as u32 * 255 / 127;
                    let chs = [a >> 16 & 255, a >> 8 & 255, a & 255];
                    if direct { level < 127 && chs.iter().all(|&v| v >= l + 1) } else { level > 0 && chs.iter().all(|&v| v + 1 <= l) }
                };
                if bare {
                    *o = paper_px;
                    continue;
                }
            }
            let ch = |p: u32, sh: u32| ((p >> sh) & 255) as f32;
            let lerp = |sh: u32| {
                let top = ch(a, sh) + (ch(b, sh) - ch(a, sh)) * tx;
                let bottom = ch(c, sh) + (ch(d, sh) - ch(c, sh)) * tx;
                (top + (bottom - top) * ty) / 255.0
            };
            let col = levelled([lerp(16), lerp(8), lerp(0)], direct, level);
            let take = s.take as f32 / 255.0;
            let p = s.paper.map(|v| v as f32 / 255.0);
            let rgb = if direct {
                let take = direct_take(take);
                [0, 1, 2].map(|i| byte(p[i] - (p[i] - kf[i]) * (1.0 - col[i]).clamp(0.0, 1.0) * take))
            } else {
                let e = 0.30 * col[0] + 0.55 * col[1] + 0.15 * col[2];
                let d = self.dark[(e.clamp(0.0, 1.0) * 1023.0 + 0.5) as usize] * take;
                let mx = col[0].max(col[1]).max(col[2]);
                let mn = col[0].min(col[1]).min(col[2]);
                let (t, inv) = if mx > 0.02 { (((mx - mn) / mx * TINT).min(TINT_MAX), 1.0 / mx) } else { (0.0, 0.0) };
                [0, 1, 2].map(|i| byte(p[i] * (1.0 - d) + (kf[i] * (1.0 - t) + col[i] * inv * HUE_INK * t) * d))
            };
            *o = (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_parse() {
        assert_eq!(Paper::parse("pencil"), Some(Paper::Pencil));
        assert_eq!(Paper::parse("engraving"), Some(Paper::Engraving));
        assert_eq!(Paper::parse("ink"), None);
    }

    /// Black light is bare paper; the brightest light is nearly the ink;
    /// two lines crossing are darker than one; a dim line lighter.
    #[test]
    fn brightness_becomes_darkness() {
        let s = Sheet { paper: PAPER, wobble: (0, 0), take: 255 };
        let i = |v: f32| ink(Paper::Engraving, Polarity::Invert, 0, [v; 3], &s);
        assert_eq!(i(0.0), PAPER);
        let lum = |c: [u8; 3]| brightness(c);
        assert!(lum(i(1.0)) < 0.15, "{:?}", i(1.0));
        assert!(lum(i(0.7)) < lum(i(0.5)), "a crossing is darker");
        assert!(lum(i(0.2)) > 0.5, "a dim line is light grey: {:?}", i(0.2));
        // Direct: white is paper, black the ink.
        assert_eq!(ink(Paper::Pencil, Polarity::Direct, 127, [1.0; 3], &s), PAPER);
        assert_eq!(ink(Paper::Pencil, Polarity::Direct, 127, [0.0; 3], &s), PENCIL_INK);
        // Colour is kept as a tint: a blue line's ink is bluer than a grey one's.
        // A screen's level: its dark grey background is bare paper, its
        // white text still black ink; a light grey desktop is paper too.
        assert_eq!(ink(Paper::Engraving, Polarity::Invert, 25, [0.18; 3], &s), PAPER);
        assert!(brightness(ink(Paper::Engraving, Polarity::Invert, 25, [1.0; 3], &s)) < 0.15);
        assert_eq!(ink(Paper::Pencil, Polarity::Direct, 100, [100.0 / 127.0; 3], &s), PAPER);
        let blue = ink(Paper::Engraving, Polarity::Invert, 0, [0.3, 0.55, 0.9], &s);
        assert!(blue[2] as i32 - blue[0] as i32 > 8, "{blue:?}");
    }

    /// The sheet is a function of the position alone: the same twice, and
    /// it varies over the paper.
    #[test]
    fn the_paper_is_still_and_seeded_by_position() {
        let a: Vec<Sheet> = (0..200).map(|i| sheet(Paper::Pencil, i * 7, i * 3, 2.0)).collect();
        let b: Vec<Sheet> = (0..200).map(|i| sheet(Paper::Pencil, i * 7, i * 3, 2.0)).collect();
        assert_eq!(a, b);
        assert!(a.iter().any(|s| s.wobble != a[0].wobble));
        assert!(a.iter().any(|s| s.take != a[0].take));
        let reach = WOBBLE * 2.0 * WOBBLE_STEPS;
        assert!(a.iter().all(|s| (s.wobble.0 as f32).abs() <= reach && (s.wobble.1 as f32).abs() <= reach));
        // The wobble never reaches further than REACH (pixels at unit 1).
        assert!(WOBBLE <= REACH - 0.5);
    }

    /// Hatching: none for a black fill, more ink for a darker tone, about
    /// as much ink as the tone asks for.
    #[test]
    fn hatching_follows_the_tone() {
        let mean = |tone: f32| {
            let mut s = 0.0;
            for y in 0..64 {
                for x in 0..64 {
                    s += hatch((x as f32 + 0.5, y as f32 + 0.5), (0.0, 0.0), seeded_dir(3), tone, 2.0);
                }
            }
            s / 4096.0
        };
        assert_eq!(mean(0.0), 0.0);
        let (a, b, c) = (mean(0.15), mean(0.5), mean(0.9));
        assert!(a < b && b < c, "{a} {b} {c}");
        assert!((a - 0.15).abs() < 0.12 && (b - 0.5).abs() < 0.2 && c > 0.6, "{a} {b} {c}");
    }

    /// The two triangles of a quadrilateral share their diagonal, and so
    /// their hatching; a moved rectangle keeps its angle.
    #[test]
    fn hatching_frames() {
        use terse_core::Primitive as P;
        let rgba = [255; 4];
        let t1 = P::Triangle { x0: 0, y0: 0, x1: 400, y1: 0, x2: 400, y2: 300, rgba };
        let t2 = P::Triangle { x0: 0, y0: 0, x1: 400, y1: 300, x2: 0, y2: 300, rgba };
        assert_eq!(hatch_frame(&t1), hatch_frame(&t2));
        let r1 = P::Rect { x0: 0, y0: 0, x1: 100, y1: 50, rgba };
        let r2 = P::Rect { x0: 30, y0: 70, x1: 130, y1: 120, rgba };
        assert_eq!(hatch_frame(&r1).unwrap().1, hatch_frame(&r2).unwrap().1);
    }

}
