"""The Net Sheds: three tarred sheds below the quay, their doors propped
open, nets hanging inside like grey curtains with their floats; bales of
oily fleece stacked under the eaves at the right; the lake dim beyond.
The focal point is the fleece (the thing to take) and the nets' folds."""

import random

from art.lib import Pic, spline, arc, strokes, clip, water_rows, star_cross, rect_poly

TAR = (120, 110, 100)
TAR_D = (80, 74, 68)
NET = (150, 150, 150)
NET_D = (96, 96, 100)
SAIL = (210, 200, 180)
SAIL_D = (150, 142, 126)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
OAK = (118, 90, 56)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)

SHEDS = [(20, 160, 90, 60), (200, 360, 80, 50), (400, 540, 90, 60)]


def net_curtain(x0, x1, y0, y1, rng):
    """A net hung from a rail: its folds as long curves, sagging between
    the hooks, a row of floats along the top."""
    folds = []
    n = max(3, int((x1 - x0) / 9))
    for k in range(n + 1):
        x = x0 + (x1 - x0) * k / n
        sway = rng.uniform(-3, 3)
        folds.append(spline([(x, y0 + 4), (x + sway * 0.5, (y0 + y1) / 2), (x + sway, y1 - 2)]))
    sag = []
    for k in range(n):
        xa = x0 + (x1 - x0) * k / n
        xb = x0 + (x1 - x0) * (k + 1) / n
        sag.append(spline([(xa, y0 + 4), ((xa + xb) / 2, y0 + 8), (xb, y0 + 4)]))
    # A few swags where the net is caught up and gathered.
    mesh = []
    for k in range(2):
        ya = y0 + 26 + k * 34 + rng.uniform(-4, 4)
        mesh.append(spline([(x0 + 2, ya), ((x0 + x1) / 2, ya + 14), (x1 - 2, ya + 2)]))
    floats = [(x0 + (x1 - x0) * (k + 0.5) / n, y0 + 6) for k in range(n)]
    return folds, sag, mesh, floats


def draw():
    rng = random.Random(14)
    P = Pic()
    # The fleece bales under the eaves at the right: the thing to take.
    fl = P.L('fleece', SAIL, 'bold')
    for x, y, w, h in ((552, 200, 64, 20), (560, 180, 48, 20)):
        fl.line(spline([(x, y + h), (x - 1.4, y + h / 2), (x, y), ('c', x + 2, y - 1), (x + w - 2, y - 1), ('c', x + w, y),
                        (x + w + 1.4, y + h / 2), (x + w, y + h)]) + [(x, y + h)])
    fd = P.L('fleece_wool', SAIL_D, 'fine')
    for x, y, w, h in ((552, 200, 64, 20), (560, 180, 48, 20)):
        for k in range(1, 4):
            fd.line(spline([(x + 2, y + h * k / 4), (x + w * 0.3, y + h * k / 4 - 1.4), (x + w * 0.6, y + h * k / 4 + 1), (x + w - 2, y + h * k / 4)]))
        fd.lines([[(x + w / 2, y), (x + w / 2, y + h)]])
    # The sheds: walls, eaves, board joints; the doors propped open.
    s = P.L('sheds', TAR, 'bold')
    e = P.L('eaves', TAR)
    b = P.L('boards', TAR_D, 'fine')
    nets = P.L('nets', NET)
    nd = P.L('net_mesh', NET_D, 'fine')
    fls = P.L('floats', SAIL)
    dr = P.L('doors', DIM)
    for x0, x1, ridge, wall_top in ((20, 160, 60, 90), (200, 360, 50, 80), (400, 540, 60, 90)):
        mx = (x0 + x1) / 2
        s.line([(x0, 220), (x0, wall_top), (mx, ridge), (x1, wall_top), (x1, 220)])
        e.line([(x0 - 8, wall_top + 4), (mx, ridge - 4), (x1 + 8, wall_top + 4)])
        dw = (x1 - x0) * 0.4
        dx0, dx1 = mx - dw / 2, mx + dw / 2
        dtop = wall_top + 40
        dr.line([(dx0, 220), (dx0, dtop), (dx1, dtop), (dx1, 220)])
        # The door leaf propped open, seen edge-on at an angle.
        dr.line([(dx1, dtop), (dx1 + 18, dtop + 8), (dx1 + 18, 224), (dx1, 220)])
        dr.line([(dx1 + 16, 224), (dx1 + 26, 222)])                    # the prop
        for x in (x0 + 20, x1 - 20):
            b.line([(x, 220), (x, wall_top + (ridge - wall_top) * (1 - abs(x - mx) / (mx - x0)) + 6)])
        folds, sag, mesh, fpts = net_curtain(dx0 + 2, dx1 - 2, dtop, 218, rng)
        nets.lines(folds + sag)
        nd.lines(mesh)
        for x, y in fpts:
            fls.line(arc(x, y, 1.4, n=6))
    # The ground, the path up to the quay; the lake beyond.
    g = P.L('ground', DIM)
    g.lines([[(0, 222), (640, 222)], [(280, 256), (300, 222)], [(340, 256), (330, 222)]])
    g.lines([[(60, 238), (100, 236)], [(420, 240), (470, 241)], [(170, 248), (210, 246)]])
    lk = P.L('lake_far', LAKE_FAR, 'fine')
    lk.lines(clip(water_rows(rng, 0, 640, 150, 176, 4, power=1.3, dash0=26, dash1=34, gap0=1.0, gap1=1.6),
                  [rect_poly(18, 50, 144, 175), rect_poly(198, 40, 164, 185), rect_poly(398, 50, 144, 175)]))
    sk = P.L('far', FAR)
    sk.lines(clip([spline([(0, 146), (120, 140), (260, 144), (400, 138), (640, 142)], step=10)],
                  [rect_poly(10, 40, 160, 185), rect_poly(190, 30, 180, 195), rect_poly(390, 40, 160, 185)]))
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((180, 30, 1.6), (380, 20, 1.8), (600, 40, 1.4)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(100, 24), (300, 28), (470, 22), (560, 70), (180, 70), (380, 100), (620, 110)])
    return P
