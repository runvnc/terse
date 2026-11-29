"""Drawing helpers for Low Bell's pictures (art/make.py writes them into
the story). Everything is lines and dots in the picture's 640 x 256 units,
y down.

The pictures are drawn for three looks: the phosphor display (light on
black, where a line's brightness is light), and the coming pencil and
engraving looks (dark on paper, where brightness becomes the darkness of
the ink and close hatching reads as shadow). What works in all three:

- a weight hierarchy: the outlines that carry the picture `bold`, the
  rest normal, hatching and texture `fine` and dimmer;
- tone as the density of parallel strokes, used sparingly and only where
  the eye goes (a lit face, a lamp's glow, the water under a light);
- horizontal strokes for water and glow: the cheapest ink (the device
  counts a line's length as |dx| + |dy|);
- detail where the story is (faces, hands, the bell, the lights), not on
  filler; empty black (empty paper) for shadow and distance.
"""

import math
import random

W, H = 640, 256
SIMPLIFY = 0.22      # units: a polyline's points closer than this to a straight run are dropped


def r2(v):
    return round(v * 2) / 2


def hexc(r, g, b):
    c = lambda v: max(0, min(255, int(round(v))))
    return '%02x%02x%02x' % (c(r), c(g), c(b))


def clamp_pt(p):
    return (r2(min(W, max(0, p[0]))), r2(min(H, max(0, p[1]))))


class Layer:
    def __init__(self, name, colour, extra='', relative=False):
        self.name = name
        self.colour = colour if isinstance(colour, str) else hexc(*colour)
        self.extra = extra
        self.relative = relative
        self.shapes = []   # ('line', pts) | ('dots', pts)

    def _pt(self, p):
        if self.relative:
            return (r2(max(-200, min(200, p[0]))), r2(max(-200, min(200, p[1]))))
        return clamp_pt(p)

    def line(self, *pts):
        if len(pts) == 1:
            pts = pts[0]
        out = []
        for p in pts:
            p = self._pt(p)
            if not out or out[-1] != p:
                out.append(p)
        if len(out) > 2:
            # Fewer points where they add nothing (a spline is drawn
            # finely; the display does not need it to be).
            out = [self._pt(p) for p in simplify(out, SIMPLIFY)]
            out = [p for i, p in enumerate(out) if i == 0 or p != out[i - 1]]
        if len(out) == 1:
            self.shapes.append(('dots', out))
        elif out:
            self.shapes.append(('line', out))
        return self

    def lines(self, pls):
        for pl in pls:
            if len(pl) >= 1:
                self.line(pl)
        return self

    def dots(self, pts):
        pts = [self._pt(p) for p in pts]
        if pts:
            self.shapes.append(('dots', pts))
        return self

    def text(self, ind=4):
        sp = ' ' * ind
        out = [f'{sp}layer {self.name} colour {self.colour}{(" " + self.extra) if self.extra else ""}']
        f = lambda v: ('%g' % v)
        for kind, pts in self.shapes:
            if kind == 'line':
                i = 0
                while i < len(pts) - 1:
                    chunk = pts[i:i + 255]
                    out.append(sp + '  line ' + ' '.join(f'{f(x)} {f(y)}' for x, y in chunk))
                    i += 254
            else:
                for i in range(0, len(pts), 120):
                    out.append(sp + '  dots ' + ' '.join(f'{f(x)} {f(y)}' for x, y in pts[i:i + 120]))
        return '\n'.join(out)

    def segments(self):
        n = 0
        for kind, pts in self.shapes:
            n += len(pts) - 1 if kind == 'line' else len(pts)
        return n


class Pic:
    """A picture: its layers in the order they are listed, which is the
    order of importance (a list past its limits loses its end)."""

    def __init__(self, relative=False):
        self.layers = []
        self.relative = relative

    def L(self, name, colour, extra=''):
        lay = Layer(name, colour, extra, self.relative)
        self.layers.append(lay)
        return lay

    def text(self, ind=4):
        return '\n'.join(l.text(ind) for l in self.layers if l.shapes)

    def segments(self):
        return sum(l.segments() for l in self.layers)


# --- Geometry ----------------------------------------------------------------

def rot(p, a, c=(0, 0)):
    s, co = math.sin(a), math.cos(a)
    x, y = p[0] - c[0], p[1] - c[1]
    return (c[0] + x * co - y * s, c[1] + x * s + y * co)


def bez(p0, p1, p2, p3=None, n=8):
    pts = []
    for i in range(n + 1):
        t = i / n
        if p3 is None:
            x = (1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0]
            y = (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]
        else:
            x = (1 - t) ** 3 * p0[0] + 3 * (1 - t) ** 2 * t * p1[0] + 3 * (1 - t) * t * t * p2[0] + t ** 3 * p3[0]
            y = (1 - t) ** 3 * p0[1] + 3 * (1 - t) ** 2 * t * p1[1] + 3 * (1 - t) * t * t * p2[1] + t ** 3 * p3[1]
        pts.append((x, y))
    return pts


def spline(pts, step=2.5, closed=False):
    """A smooth curve through the points (Catmull-Rom), about `step` units
    a segment. A point given as ('c', x, y) is a corner: the curve is cut
    there and starts again."""
    # Split at corners.
    runs, cur = [], []
    for p in pts:
        if len(p) == 3:
            q = (p[1], p[2])
            cur.append(q)
            runs.append(cur)
            cur = [q]
        else:
            cur.append(p)
    runs.append(cur)
    out = []
    for run in runs:
        if len(run) < 2:
            continue
        if len(run) == 2:
            seg = [run[0], run[1]]
        else:
            P = list(run)
            if closed and len(runs) == 1:
                ext = [P[-2]] + P + [P[1]]
            else:
                ext = [(2 * P[0][0] - P[1][0], 2 * P[0][1] - P[1][1])] + P + [(2 * P[-1][0] - P[-2][0], 2 * P[-1][1] - P[-2][1])]
            seg = [P[0]]
            for i in range(1, len(ext) - 2):
                p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
                d = math.hypot(p2[0] - p1[0], p2[1] - p1[1])
                n = max(1, int(round(d / step)))
                for k in range(1, n + 1):
                    t = k / n
                    t2, t3 = t * t, t * t * t
                    x = 0.5 * ((2 * p1[0]) + (-p0[0] + p2[0]) * t + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2 + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3)
                    y = 0.5 * ((2 * p1[1]) + (-p0[1] + p2[1]) * t + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2 + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3)
                    seg.append((x, y))
        if out:
            out.extend(seg[1:])
        else:
            out.extend(seg)
    return out


def arc(cx, cy, rx, ry=None, a0=0, a1=360, n=None):
    """Degrees, 0 east, 90 up (as the story's arcs)."""
    ry = rx if ry is None else ry
    if n is None:
        n = max(6, int(abs(a1 - a0) / 360 * max(10, (rx + ry) * 1.1)))
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
             cy - ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def resample(pl, step):
    out = [pl[0]]
    acc = 0
    for a, b in zip(pl, pl[1:]):
        d = math.hypot(b[0] - a[0], b[1] - a[1])
        t = step - acc
        while t <= d:
            out.append((a[0] + (b[0] - a[0]) * t / d, a[1] + (b[1] - a[1]) * t / d))
            t += step
        acc = (acc + d) % step
    if out[-1] != pl[-1]:
        out.append(pl[-1])
    return out


def y_on(pl, x):
    """The y of a polyline (x increasing) at x."""
    for a, b in zip(pl, pl[1:]):
        if a[0] <= x <= b[0] and b[0] != a[0]:
            return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
    return pl[0][1] if x < pl[0][0] else pl[-1][1]


def inside(poly, p):
    x, y = p
    c = False
    n = len(poly)
    for i in range(n):
        x0, y0 = poly[i]
        x1, y1 = poly[(i + 1) % n]
        if (y0 > y) != (y1 > y) and x < x0 + (y - y0) * (x1 - x0) / (y1 - y0):
            c = not c
    return c


def rect_poly(x, y, w, h):
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]


def xf(pts, x=0, y=0, s=1.0, flip=False, sy=None):
    """Points moved: scaled by s (sy for y), mirrored left-right, then put at (x, y)."""
    sy = s if sy is None else sy
    return [(x + (-p[0] if flip else p[0]) * s, y + p[1] * sy) for p in pts]


def xfs(pls, *a, **k):
    return [xf(pl, *a, **k) for pl in pls]


def _seg_params(a, b, poly):
    ts = []
    n = len(poly)
    for i in range(n):
        c, d = poly[i], poly[(i + 1) % n]
        den = (b[0] - a[0]) * (d[1] - c[1]) - (b[1] - a[1]) * (d[0] - c[0])
        if abs(den) < 1e-12:
            continue
        t = ((c[0] - a[0]) * (d[1] - c[1]) - (c[1] - a[1]) * (d[0] - c[0])) / den
        u = ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])) / den
        if 0 < t < 1 and 0 <= u <= 1:
            ts.append(t)
    return ts


def clip(pls, polys, keep_inside=False):
    """Polylines with the parts inside any of the polygons removed (or,
    keep_inside, only those parts kept): what is behind a figure or a
    hull is not drawn (nothing on a vector display hides anything)."""
    if polys and isinstance(polys[0][0], (int, float)):
        polys = [polys]
    out = []
    for pl in pls:
        if len(pl) == 1:
            ins = any(inside(pg, pl[0]) for pg in polys)
            if ins == keep_inside:
                out.append(pl)
            continue
        cur = []
        for a, b in zip(pl, pl[1:]):
            ts = sorted(set([0.0, 1.0] + [t for pg in polys for t in _seg_params(a, b, pg)]))
            for t0, t1 in zip(ts, ts[1:]):
                if t1 - t0 < 1e-6:
                    continue
                tm = (t0 + t1) / 2
                m = (a[0] + (b[0] - a[0]) * tm, a[1] + (b[1] - a[1]) * tm)
                ins = any(inside(pg, m) for pg in polys)
                p0 = (a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0)
                p1 = (a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1)
                if ins == keep_inside:
                    if not cur:
                        cur = [p0]
                    cur.append(p1)
                elif cur:
                    out.append(cur)
                    cur = []
        if cur:
            out.append(cur)
    return [pl for pl in out if len(pl) > 1 and sum(math.hypot(q[0] - p[0], q[1] - p[1]) for p, q in zip(pl, pl[1:])) > 0.6]


def simplify(pl, tol=0.35):
    """Fewer points along a polyline (Douglas-Peucker)."""
    if len(pl) < 3:
        return pl
    a, b = pl[0], pl[-1]
    if math.hypot(b[0] - a[0], b[1] - a[1]) < 1e-6:
        # A closed loop: simplified in two halves, from the start to the
        # point farthest from it, and back.
        k = max(range(len(pl)), key=lambda i: math.hypot(pl[i][0] - a[0], pl[i][1] - a[1]))
        if k == 0:
            return [a]
        return simplify(pl[:k + 1], tol)[:-1] + simplify(pl[k:], tol)
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = math.hypot(dx, dy) or 1e-9
    i_max, d_max = 0, -1
    for i in range(1, len(pl) - 1):
        d = abs((pl[i][0] - a[0]) * dy - (pl[i][1] - a[1]) * dx) / L
        if d > d_max:
            i_max, d_max = i, d
    if d_max <= tol:
        return [a, b]
    return simplify(pl[:i_max + 1], tol)[:-1] + simplify(pl[i_max:], tol)


# --- Hatching ----------------------------------------------------------------

def hatch(poly, angle=0, spacing=3, density=None, piece=3.0, serp=True, holes=(), jitter=0.0, rng=None):
    """Parallel lines filling a polygon (or several, even-odd), at `angle`
    degrees, `spacing` apart; `density(x, y)` 0..1 thins them (an ordered
    dither along each line). Serpentine: rows are joined at the edge, so a
    fill is a few long polylines."""
    polys = poly if poly and isinstance(poly[0][0], (tuple, list)) else [poly]
    polys = list(polys) + list(holes)
    a = math.radians(angle)
    rp = [[rot(p, -a) for p in pg] for pg in polys]
    ys = [p[1] for pg in rp for p in pg]
    y0, y1 = min(ys), max(ys)
    spacing = max(0.6, spacing)
    BAY = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
    rows = []
    k = 0
    y = y0 + spacing / 2
    while y < y1:
        xs = []
        for pg in rp:
            n = len(pg)
            for i in range(n):
                ax, ay = pg[i]
                bx, by = pg[(i + 1) % n]
                if (ay > y) != (by > y):
                    xs.append(ax + (y - ay) * (bx - ax) / (by - ay))
        xs.sort()
        segs = []
        for i in range(0, len(xs) - 1, 2):
            sx0, sx1 = xs[i], xs[i + 1]
            if sx1 - sx0 < 0.8:
                continue
            if density is None:
                segs.append((sx0, sx1))
            else:
                thr = (BAY[k % 16] + 0.5) / 16
                cur = None
                n = max(1, int((sx1 - sx0) / piece))
                for j in range(n):
                    px0 = sx0 + (sx1 - sx0) * j / n
                    px1 = sx0 + (sx1 - sx0) * (j + 1) / n
                    cx, cy = rot(((px0 + px1) / 2, y), a)
                    if density(cx, cy) > thr:
                        if cur is None:
                            cur = [px0, px1]
                        else:
                            cur[1] = px1
                    elif cur is not None:
                        segs.append(tuple(cur))
                        cur = None
                if cur is not None:
                    segs.append(tuple(cur))
        jy = rng.uniform(-jitter, jitter) if (rng and jitter) else 0
        rows.append([(s0, s1, y + jy) for s0, s1 in segs if s1 - s0 >= 0.8])
        y += spacing
        k += 1
    out = []
    prev = None
    flip = False
    for row in rows:
        if serp and prev is not None and len(row) == 1 and len(prev) == 1:
            s0, s1, yy = row[0]
            pl = out[-1]
            start = (s1, yy) if flip else (s0, yy)
            other = (s0, yy) if flip else (s1, yy)
            if abs(pl[-1][0] - start[0]) <= spacing * 2.2:
                pl.append(start)
                pl.append(other)
                prev = row
                flip = not flip
                continue
        if len(row) == 1:
            s0, s1, yy = row[0]
            out.append([(s0, yy), (s1, yy)] if not flip else [(s1, yy), (s0, yy)])
            prev = row
            flip = not flip
        else:
            for s0, s1, yy in row:
                out.append([(s0, yy), (s1, yy)])
            prev = None
            flip = False
    return [[rot(p, a) for p in pl] for pl in out]


def strokes(poly, angle=0, spacing=3, holes=(), shorten=0.0):
    """Unjoined parallel strokes across a polygon (hatching as a hand
    draws it: each stroke lifted, not a serpentine)."""
    out = []
    for pl in hatch(poly, angle, spacing, serp=False, holes=holes):
        if shorten:
            (x0, y0), (x1, y1) = pl[0], pl[-1]
            L = math.hypot(x1 - x0, y1 - y0)
            if L <= 2 * shorten:
                continue
            ux, uy = (x1 - x0) / L, (y1 - y0) / L
            pl = [(x0 + ux * shorten, y0 + uy * shorten), (x1 - ux * shorten, y1 - uy * shorten)]
        out.append(pl)
    return out


# --- Night, water, light ------------------------------------------------------

def star_cross(x, y, r):
    return [[(x - r, y), (x + r, y)], [(x, y - r), (x, y + r)]]


def water_rows(rng, x0, x1, y0, y1, rows, power=1.8, dash0=34, dash1=12, gap0=0.3, gap1=1.4, xr=None, mask=None):
    """Engraved water, sparse: rows packed toward the horizon (y0), opening
    toward the viewer, broken more and more. xr(y) -> (a, b) narrows a row;
    mask(x, y, xe) refuses a stroke."""
    out = []
    for i in range(rows):
        t = (i + 0.5) / rows
        y = y0 + (y1 - y0) * t ** power
        a, b = xr(y) if xr else (x0, x1)
        dash = dash0 + (dash1 - dash0) * t
        gap = gap0 + (gap1 - gap0) * t
        x = a + rng.uniform(0, dash)
        while x < b:
            l = dash * rng.uniform(0.4, 1.4)
            xe = min(b, x + l)
            if xe - x > 1.2 and (mask is None or mask(x, y, xe)):
                out.append([(r2(x), r2(y)), (r2(xe), r2(y))])
            x = xe + dash * gap * rng.uniform(0.5, 1.6)
    return out


def road(rng, x, y0, y1, w0, w1, rows, wob=0.0, power=1.3):
    """A light's road on rippled water: horizontal strokes in a column,
    narrow at the light, wider toward the viewer, broken."""
    out = []
    for i in range(rows):
        t = i / max(1, rows - 1)
        y = y0 + (y1 - y0) * t ** power + rng.uniform(-0.6, 0.6) * t
        w = w0 + (w1 - w0) * t
        cx = x + rng.uniform(-wob, wob) * t
        l = w * rng.uniform(0.45, 1.0)
        if l > 6 and rng.random() < 0.55:
            # Broken by a ripple: two strokes with a gap.
            g = l * rng.uniform(0.15, 0.35)
            a = rng.uniform(0.3, 0.7) * (l - g)
            x0 = cx - l / 2
            out.append([(r2(x0), r2(y)), (r2(x0 + a), r2(y))])
            out.append([(r2(x0 + a + g), r2(y)), (r2(cx + l / 2), r2(y))])
        else:
            out.append([(r2(cx - l / 2), r2(y)), (r2(cx + l / 2), r2(y))])
    return out


def flare(x, y, long, short=None):
    """A light as the eye sees it at night: a horizontal and a vertical
    stroke through it, the horizontal longer, and a short diagonal pair."""
    short = long * 0.45 if short is None else short
    d = short * 0.7
    return [[(x - long, y), (x + long, y)], [(x, y - long * 0.55), (x, y + long * 0.55)],
            [(x - d, y - d), (x + d, y + d)], [(x - d, y + d), (x + d, y - d)]]


def glow(cx, cy, rx, ry, spacing, hole=None):
    """A glow as horizontal strokes, each as long as the glow is wide there
    (falling off from the light), with a hole for the light itself."""
    out = []
    y = cy - ry + spacing / 2
    while y < cy + ry:
        dy = (y - cy) / ry
        half = rx * max(0.0, 1 - dy * dy) ** 1.5
        if half > 1:
            x0, x1 = cx - half, cx + half
            if hole and hole[1] <= y <= hole[3]:
                if x0 < hole[0]:
                    out.append([(x0, y), (hole[0], y)])
                if x1 > hole[2]:
                    out.append([(hole[2], y), (x1, y)])
            else:
                out.append([(x0, y), (x1, y)])
        y += spacing
    return out


def stone_blob(rng, cx, cy, w, h, n=7):
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.25, 0.25)
        rr = rng.uniform(0.82, 1.0)
        pts.append((cx + w / 2 * rr * math.cos(a), cy + h / 2 * rr * math.sin(a)))
    pts.append(pts[0])
    return pts


def reed(rng, x, y, h, lean, leaves=True):
    top = (x + lean, y - h)
    mid = (x + lean * 0.3, y - h * 0.55)
    stem = bez((x, y), mid, top, n=4)
    out = [stem]
    if leaves and rng.random() < 0.6:
        t = rng.uniform(0.25, 0.6)
        k = int(t * (len(stem) - 1))
        bx, by = stem[k]
        d = rng.choice([-1, 1])
        ll = h * rng.uniform(0.25, 0.45)
        out.append(bez((bx, by), (bx + d * ll * 0.5, by - ll * 0.6), (bx + d * ll, by - ll * 0.15), n=3))
    return out


def cattail(x, y, h=5, w=1.6):
    return [[(x - w / 2, y), (x - w / 2, y - h), (x, y - h - 1), (x + w / 2, y - h), (x + w / 2, y), (x - w / 2, y)], [(x, y - h - 1), (x, y - h - 3)]]


# --- Lettering ----------------------------------------------------------------

# A small stroke alphabet in a 4 x 6 box (y down), for painted boards.
GLYPHS = {
    'A': [[(0, 6), (2, 0), (4, 6)], [(0.8, 3.8), (3.2, 3.8)]],
    'C': [[(4, 0.6), (3, 0), (1, 0), (0, 1), (0, 5), (1, 6), (3, 6), (4, 5.4)]],
    'D': [[(0, 0), (0, 6), (2.6, 6), (4, 4.6), (4, 1.4), (2.6, 0), (0, 0)]],
    'E': [[(4, 0), (0, 0), (0, 6), (4, 6)], [(0, 3), (3, 3)]],
    'H': [[(0, 0), (0, 6)], [(4, 0), (4, 6)], [(0, 3), (4, 3)]],
    'L': [[(0, 0), (0, 6), (4, 6)]],
    'M': [[(0, 6), (0, 0), (2, 3), (4, 0), (4, 6)]],
    'N': [[(0, 6), (0, 0), (4, 6), (4, 0)]],
    'R': [[(0, 6), (0, 0), (3, 0), (4, 1), (4, 2), (3, 3), (0, 3)], [(2, 3), (4, 6)]],
    '.': [[(1.6, 6)]],
    ',': [[(1.6, 5.6), (1, 7)]],
    ' ': [],
}


def lettering(text, x, y, h, gap=None):
    """Text in the stroke alphabet, top left at (x, y), capitals h tall."""
    s = h / 6
    gap = 1.6 * s if gap is None else gap
    out = []
    cx = x
    for ch in text:
        for pl in GLYPHS[ch]:
            out.append([(cx + px * s, y + py * s) for px, py in pl])
        cx += (4 * s if ch not in '., ' else 2.4 * s) + gap
    return out


def text_width(text, h, gap=None):
    s = h / 6
    gap = 1.6 * s if gap is None else gap
    return sum((4 * s if ch not in '., ' else 2.4 * s) + gap for ch in text) - gap
