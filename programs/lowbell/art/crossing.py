"""The crossing: you row facing astern, so each picture looks back over
Ines's skiff at the town. The skiff from the rowing thwart: the
gunwales running back to the transom, its ribs, the stern sheets; your
own hands on the oar grips at the bottom, the oars out over the water.
Over the transom, the town on the horizon, smaller each time, its lights
with their roads on the water.

Composition: the eye enters at the hands, goes up the converging
gunwales to the transom and over it to the town and the tower; the
water is drawn only near the horizon, under the lights and beside the
boat."""

import math
import random

from art.lib import Pic, spline, arc, clip, flare, road, water_rows, star_cross, glow, rect_poly

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
OAK_D = (80, 60, 40)
SKIN = (232, 206, 176)
SLEEVE = (150, 146, 150)
STONE = (150, 150, 150)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
FLAME = (255, 190, 60)
AMBER = (255, 176, 64)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
LAKE = (60, 120, 210)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)

BOAT = [(194, 256), (262, 206), (378, 206), (446, 256)]
HANDS = ((280, 244), (360, 244))
LOCKS = ((214, 238), (426, 238))


def boat(P):
    b = P.L('stern', PLANK, 'bold')
    gl = spline([(194, 256), (214, 236), (238, 219), (262, 206)])
    gr = spline([(446, 256), (426, 236), (402, 219), (378, 206)])
    b.line(gl)
    b.line(gr)
    b.line(spline([(262, 206), (320, 204.4), (378, 206)]))
    s = P.L('strakes', OAK)
    s.line(spline([(206, 256), (224, 238), (246, 222), (267, 211)]))
    s.line(spline([(434, 256), (416, 238), (394, 222), (373, 211)]))
    s.line(spline([(267, 211), (320, 209.6), (373, 211)]))
    s.lines([[(267, 211), (274, 224)], [(373, 211), (366, 224)], [(274, 224), (366, 224)]])
    # The stern sheets (the seat across the stern), the bottom boards.
    s.lines([[(270, 216), (370, 216)], [(271, 219), (369, 219)]])
    f = P.L('ribs', OAK_D, 'fine')
    f.lines([[(250, 256), (292, 224)], [(320, 256), (320, 224)], [(390, 256), (348, 224)]])
    for t in (0.3, 0.55, 0.8):
        xl = 206 + (267 - 206) * t
        yl = 256 + (211 - 256) * t
        f.line(spline([(xl, yl), (xl + 8 * (1 - t) + 3, yl + 8 + 6 * (1 - t)), (xl + 12 * (1 - t) + 6, yl + 14 + 8 * (1 - t))]))
        xr = 640 - xl
        f.line(spline([(xr, yl), (xr - 8 * (1 - t) - 3, yl + 8 + 6 * (1 - t)), (xr - 12 * (1 - t) - 6, yl + 14 + 8 * (1 - t))]))


def oars_and_hands(P, sweep=0.0):
    """The oars from your hands through the oarlocks and out over the
    water; your fists on the grips, the coat's cuffs."""
    o = P.L('oars', PLANK)
    bl = P.L('blades', PLANK, 'bold')
    for (hx, hy), (lx, ly), sgn in zip(HANDS, LOCKS, (-1, 1)):
        dx, dy = lx - hx, ly - hy
        L = math.hypot(dx, dy)
        ux, uy = dx / L, dy / L
        ux, uy = ux * math.cos(sweep) - uy * math.sin(sweep) * sgn, uy * math.cos(sweep) + ux * math.sin(sweep) * sgn
        nx, ny = -uy, ux
        tip = (hx + ux * 220, hy + uy * 220)
        root = (hx + ux * 182, hy + uy * 182)
        # The loom (two lines) from the grip, past the lock, the shaft out.
        for d in (-1.3, 1.3):
            o.line([(hx + ux * 9 + nx * d, hy + uy * 9 + ny * d), (root[0] + nx * d * 0.7, root[1] + ny * d * 0.7)])
        o.line([(hx - ux * 9, hy - uy * 9), (hx - ux * 12, hy - uy * 12)])
        # The blade: a long leaf.
        bl.line([root] + [(root[0] + ux * t * 38 + nx * 4.2 * math.sin(math.pi * t) , root[1] + uy * t * 38 + ny * 4.2 * math.sin(math.pi * t)) for t in (0.2, 0.5, 0.8)]
                + [tip] + [(root[0] + ux * t * 38 - nx * 3 * math.sin(math.pi * t), root[1] + uy * t * 38 - ny * 3 * math.sin(math.pi * t)) for t in (0.8, 0.5, 0.2)] + [root])
        # The oarlock.
        o.line([(lx - 3, ly - 3), (lx - 3, ly + 1), (lx + 3, ly + 1), (lx + 3, ly - 3)])
    # The fists.
    h = P.L('hands', SKIN, 'bold')
    hd = P.L('knuckles', (170, 140, 116), 'fine')
    sl = P.L('cuffs', SLEEVE, 'bold')
    for (hx, hy), m in zip(HANDS, (1, -1)):
        def q(px, py):
            return (hx + px * m * 1.35, hy + py * 1.35)
        h.line(spline([q(-8, 6), q(-9, 1), q(-8, -4.6), q(-4, -7), q(1, -7.4), q(6, -6), q(9, -2.4), q(9, 2.4), q(7, 6)]))
        hd.lines([[q(-4, -7), q(-4, -3)], [q(0, -7.4), q(0, -3.4)], [q(4, -6.6), q(4, -3)], spline([q(7.6, 1), q(2, 2.4), q(-3, 1.4)])])
        sl.line(spline([q(-12, 7), q(-10, 4.6), q(-1, 3.8), q(9, 5.4), q(11, 7)]))
        sl.lines([[q(-12, 7), q(-14, 7)], [q(11, 7), q(13, 7)]])


def town(P, rng, cx, hy, s, lights_only=False, name=''):
    """The town on the horizon at (cx, hy): hills, roofs climbing to the
    tower, the quay with the ferry, lights with their roads."""
    def p(x, y):
        return (cx + x * s, hy + y * s)
    hills = P.L('hills', FAR if not lights_only else DIM)
    hills.line(spline([p(-280, -8), p(-200, -24), p(-90, -34), p(-10, -38), p(80, -32), p(180, -22), p(280, -10)], step=8))
    if lights_only:
        peg = P.L('tower', DIM)
        peg.line([p(-20, -2), p(-20, -62), p(-1, -80), p(16, -62), p(16, -2)])
    if not lights_only:
        t = P.L('town', STONE)
        # Roofs: gables stepping up the lane to the tower, and down to the quay.
        roofs = [p(-210, 0), p(-210, -6), p(-200, -12), p(-190, -6), p(-170, -6), p(-170, -10), p(-158, -18), p(-146, -10),
                 p(-120, -12), p(-120, -16), p(-108, -24), p(-96, -16), p(-70, -18), p(-62, -26), p(-54, -26), p(-46, -18),
                 p(-20, -20)]
        roofs2 = [p(14, -20), p(30, -18), p(30, -24), p(44, -32), p(58, -24), p(58, -18), p(84, -14), p(96, -22), p(108, -14),
                  p(140, -10), p(140, -14), p(152, -20), p(164, -14), p(200, -6), p(220, -4)]
        t.line(roofs)
        t.line(roofs2)
        t.lines([[p(-150, -16), p(-150, -21), p(-147, -21), p(-147, -14)], [p(48, -29), p(48, -35), p(51, -35), p(51, -27)]])
        tw = P.L('tower', STONE, 'bold')
        tw.line([p(-20, -2), p(-20, -62), p(-1, -80), p(16, -62), p(16, -2)])
        tw.line([p(-20, -62), p(16, -62)])
        tw.line(spline([p(-8, -46), p(-8, -54), p(-2, -58), p(4, -54), p(4, -46)]))   # the belfry's opening
        q = P.L('quay_line', STONE)
        q.line([p(-240, 2), p(260, 3)])
        f = P.L('ferry_hull', FAR)
        f.line([p(70, 0), p(150, 0), p(144, 5), p(76, 5), p(70, 0)])
        f.line([p(110, 0), p(110, -24)])
    # The lights.
    lights = [(-170, 0), (-120, -2), (-46, -10), (-104, -14), (76, -3), (150, -3), (190, -2)]
    if lights_only:
        lights = [(-170, 0), (-104, -8), (-46, -6), (76, -2), (150, -2)]
    fl = P.L('town_lights', FLAME, 'flicker')
    for x, y in lights:
        a, b = p(x, y)
        fl.lines([[(a - 1.4, b), (a + 1.4, b)], [(a, b - 1), (a, b + 1)]])
    if not lights_only:
        # Lit windows, small, in the houses climbing the lane.
        wn = P.L('windows', (200, 140, 60))
        for x, y in ((-196, -3), (-160, -6), (-132, -8), (-84, -12), (-56, -16), (34, -12), (60, -10), (96, -10), (154, -8)):
            a, b = p(x, y)
            wn.line([(a - 1, b), (a + 1, b)])
    of = P.L('office', AMBER)
    a, b = p(-60, -6)
    of.line([(a - 3 * s - 0.5, b - 2 * s), (a + 3 * s + 0.5, b - 2 * s), (a + 3 * s + 0.5, b + 2 * s), (a - 3 * s - 0.5, b + 2 * s), (a - 3 * s - 0.5, b - 2 * s)])
    lg = P.L('light_flares', GLOW, 'fine')
    rd = P.L('reflections', GLOW, 'flicker fine')
    for x, y in lights[:5] + [(-60, -6)]:
        a, b = p(x, y)
        lg.lines(flare(a, b, 2.4 + 3 * s, 1.2 + 1.2 * s)[:1])
        if y > -8 or x == -60:
            rd.lines(road(rng, a, hy + 6 * s + 3, hy + 6 * s + 20 + 30 * s, 1, 4 + 8 * s, int(4 + 6 * s), wob=1.5))


def water(P, rng, hy, near=True, rows_far=4):
    w = P.L('lake_far', LAKE_FAR, 'fine')
    w.lines(water_rows(rng, 6, 634, hy + 4, hy + 30, rows_far, power=1.5, dash0=30, dash1=20, gap0=0.8, gap1=1.6))
    if near:
        wn = P.L('water', LAKE, 'fine drift 8 0 300')
        rows = water_rows(rng, 14, 626, 178, 246, 5, power=1.0, dash0=30, dash1=44, gap0=1.6, gap1=2.4)
        wn.lines(clip(rows, [[(186, 256), (258, 200), (382, 200), (454, 256)]]))


def stars(P, pts, dots):
    st = P.L('stars', (220, 220, 235))
    for x, y, r in pts:
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots(dots)
