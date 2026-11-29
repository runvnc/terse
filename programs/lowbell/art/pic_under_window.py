"""Under the office window: the back of the harbour office, its one lit
window high on the wall with Oake's shadow crossing the blind, his voice
reading figures. The light falls down the wall onto the mud; the reeds
and the dark lake are at the right.

Oake is only a shadow on the blind (square-shouldered, a heavy jaw, a pen
held up in his hand), drifting across it and back (`drift`)."""

import random

from art.lib import Pic, spline, glow, strokes, clip, water_rows, star_cross, reed, rect_poly, xf, xfs

STONE = (150, 150, 150)
STONE_D = (88, 88, 96)
FAR = (96, 96, 106)
OAK = (118, 90, 56)
PLANK = (170, 130, 80)
AMBER = (255, 176, 64)
BLIND = (170, 112, 40)
SHADOW = (120, 66, 20)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
REED = (120, 150, 90)
REED_LIT = (170, 160, 90)
REED_FAR = (72, 92, 58)
LAKE_FAR = (34, 68, 122)
DIM = (70, 70, 80)
STAR = (140, 140, 168)

WX0, WY0, WX1, WY1 = 160, 70, 240, 130


def oake():
    """His shadow, facing left, the pen held up: (outline, inner lines)."""
    out = [spline([(19, 0), (19, -27), (16, -32), (8, -35), (7, -38), (7.6, -43), (8.4, -48), (4, -53.6), (-2, -53.8),
                   (-5.6, -51), (-7, -47.4), ('c', -6.8, -46), (-9.6, -43.6), ('c', -7.4, -43), (-7.8, -41.2),
                   (-7.4, -38.6), (-5, -36.8), (-3.4, -35.4), (-4, -34), (-10, -32.4), (-15, -30.4), (-21, -24),
                   (-26.4, -16.4), ('c', -27, -14.4), (-24.4, -13.6), (-20, -18.6), (-17, -21.6), (-17, 0)]),
           # The forearm up to the hand, the pen.
           spline([(-26.4, -16.4), (-28.6, -23), (-28.4, -27.2), (-26, -27.6), (-24.6, -24.4), (-24.4, -19)]),
           [(-27.6, -27.4), (-31, -36.6)]]
    inner = [[(-4, -34), (8, -35)], [(-2.6, -46.4), (-1.2, -46.6)]]
    return out, inner


def draw():
    rng = random.Random(3)
    P = Pic()
    # The window: its lit blind, the sash, the sill, Oake's shadow.
    w = P.L('window', AMBER, 'flicker bold')
    w.line([(WX0, WY0), (WX1, WY0), (WX1, WY1), (WX0, WY1), (WX0, WY0)])
    b = P.L('blind', BLIND, 'fine')
    for y in range(WY0 + 4, WY1, 6):
        b.line([(WX0 + 2, y), (WX1 - 2, y)])
    b.line(spline([(WX0 + 30, WY0 + 4), (WX0 + 40, WY0 + 7), (WX0 + 50, WY0 + 4)]))     # the blind's pull
    s = P.L('sash', OAK)
    s.lines([[(200, WY0), (200, WY1)], [(WX0, 100), (WX1, 100)], [(WX0 - 6, WY1 + 4), (WX1 + 6, WY1 + 4)],
             [(WX0 - 6, WY1 + 8), (WX1 + 6, WY1 + 8)], [(WX0 - 4, WY0 - 4), (WX1 + 4, WY0 - 4)]])
    o, inner = oake()
    S, OX = 0.8, 186
    sh = P.L('shadow', SHADOW, 'bold drift 40 0 360')
    sh.lines(xfs(o, OX, WY1, S))
    fill = clip(strokes(xf([(19, 0), (19, -27), (8, -35), (8.4, -48), (4, -53.6), (-2, -53.8), (-7, -47.4), (-9.6, -43.6),
                            (-7.4, -38.6), (-4, -34), (-15, -30.4), (-17, -21.6), (-17, 0)], OX, WY1, S), 45, 2.6),
                [rect_poly(WX0 - 50, WY0, 400, WY1 - WY0)], keep_inside=True)
    P.L('shadow_fill', SHADOW, 'fine drift 40 0 360').lines(fill + xfs(inner, OX, WY1, S))
    # Light from the window, falling down the wall and onto the mud.
    g = P.L('window_glow', GLOW, 'fine')
    g.lines(glow(200, 100, 64, 46, 4, hole=(WX0 - 8, WY0 - 6, WX1 + 8, WY1 + 10)))
    g2 = P.L('light_below', GLOW2, 'fine')
    # The light thrown down the wall: a widening wedge of broken strokes.
    for i, y in enumerate(range(146, 222, 7)):
        t = (y - 146) / 76
        x0, x1 = WX0 - 6 - 34 * t, WX1 + 6 + 34 * t
        x = x0 + rng.uniform(0, 8)
        while x < x1:
            l = rng.uniform(10, 30) * (1 - 0.5 * t)
            if rng.random() > 0.35 + 0.4 * t:
                g2.line([(x, y), (min(x1, x + l), y)])
            x += l + rng.uniform(4, 10)
    g2.lines([[(110, 230), (300, 229)], [(130, 236), (270, 235)], [(160, 242), (240, 242)]])
    # The office's back wall, its eaves, the pipe and the water butt.
    wall = P.L('wall', STONE, 'bold')
    wall.line([(0, 30), (384, 30), (384, 222)])
    wall.line([(0, 222), (384, 222)])
    wd = P.L('wall_detail', STONE)
    wd.lines([[(0, 18), (390, 18)], [(0, 8), (392, 8)], [(384, 30), (390, 18)], [(390, 18), (392, 8)]])
    wd.line([(326, 18), (330, 24), (340, 26), (340, 222)])
    wd.line([(344, 26), (344, 214)])
    for y in (60, 120, 180):
        wd.line([(337, y), (347, y)])
    bt = P.L('butt', PLANK)
    bt.line(spline([(278, 222), (276, 196), (278, 172)]) + [(322, 172)] + spline([(322, 172), (324, 196), (322, 222)]))
    bt.line([(278, 172), (300, 169), (322, 172)])
    bt.lines([[(276.6, 182), (323.4, 182)], [(276.4, 210), (323.6, 210)]])
    co = P.L('courses', STONE_D, 'fine')
    co.lines([[(130, 46), (270, 46)], [(190, 30), (190, 46)], [(40, 110), (96, 110)], [(68, 110), (68, 150)],
              [(40, 150), (96, 150)], [(300, 110), (330, 110)], [(20, 190), (80, 190)], [(50, 190), (50, 222)]])

    # The mud, the lake, the reeds at the right, a few catching the light.
    m = P.L('mud', DIM)
    m.line(spline([(384, 230), (460, 234), (540, 233), (640, 236)], step=8))
    m.line([(0, 240), (384, 236)])
    m.lines([[(400, 244), (440, 246)], [(470, 250), (520, 250)], [(30, 250), (90, 249)]])
    lk = P.L('far', LAKE_FAR, 'fine')
    lk.line([(384, 150), (640, 150)])
    lk.lines(water_rows(rng, 388, 640, 156, 214, 5, power=1.4, dash0=24, dash1=30, gap0=1.0, gap1=1.6))
    rf = P.L('reeds', REED)
    for x in range(408, 640, 13):
        h = rng.uniform(26, 66)
        rf.lines(reed(rng, x + rng.uniform(-4, 4), 234 + rng.uniform(0, 3), h, rng.uniform(-8, 8), leaves=rng.random() < 0.4))
    rl = P.L('reeds_far', REED_FAR, 'fine')
    for x in range(392, 640, 10):
        rl.line([(x, 206 + rng.uniform(-4, 4)), (x + rng.uniform(-2, 2), 186 + rng.uniform(-8, 6))])
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((470, 40, 1.6), (590, 70, 1.4)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(420, 60), (520, 30), (560, 100), (610, 30), (440, 110), (500, 84)])
    return P
