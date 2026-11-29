"""Caught: Harbourmaster Oake come out of his office door at the noise,
square-shouldered in his shirtsleeves and waistcoat, holding up a lamp
and looking down at the reeds, where you are, with the skiff."""

import random

from art.lib import Pic, spline, arc, glow, flare, strokes, reed, clip, water_rows, rect_poly
from art.people import place

STONE = (150, 150, 150)
FAR = (96, 96, 106)
AMBER = (255, 176, 64)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
REED = (120, 150, 90)
REED_FAR = (72, 92, 58)
TAR = (110, 100, 92)
LAKE_FAR = (34, 68, 122)


def oake():
    """Oake standing, facing left, the lamp held up and out in his right
    hand; 100 units tall."""
    head = [spline([(-2, -86), (-1, -94), (4, -99), (10, -98), (14, -94), (14.4, -88), (13, -84)]),
            spline([(-2, -86), (-4.6, -84.6), ('c', -4, -83.4), (-5.4, -81), ('c', -3.6, -80.4), (-4, -78.6), (-3.6, -76), (0, -73.6),
                    (5, -73.6), (10, -76.6), (13, -84)])]
    body = [
        spline([(-1, -73), (-8, -71), (-15, -67), (-17, -60), (-16, -44), (-14, -30)]),          # the near side, shoulder to hip
        spline([(11, -76), (17, -72), (20, -64), (19, -46), (17, -30)]),
        spline([(-14, -30), (-15, -14), (-16, 0)]), spline([(-3, -30), (-4, -14), (-5, 0)]),
        spline([(1, -30), (2, -14), (3, 0)]), spline([(17, -30), (16, -14), (15, 0)]),
        [(-16, 0), (-22, 2), (-22, 3), (-5, 3), (-5, 0)], [(3, 0), (1, 3), (16, 3), (15, 0)],
        # The arm out and up with the lamp.
        spline([(-15, -67), (-22, -70), (-30, -76), (-36, -82)]), spline([(-16, -60), (-24, -64), (-32, -71), (-38, -77)]),
        spline([(-36, -82), (-39, -83), (-41, -80), (-38, -77)]),
        # The other hand at his side.
        spline([(19, -46), (19, -36), (16, -32), (14, -36), (15, -46)]),
    ]
    detail = [spline([(-1, -73), (2, -64), (3, -56)]), spline([(8, -74), (5, -64), (3, -56)]),       # the waistcoat's V
              [(-14, -40), (17, -40)], [(-14, -30), (17, -30)],                                        # its hem, the belt
              [(3, -52), (3, -52)], [(3, -46), (3, -46)],
              spline([(-2, -88), (5, -89), (12, -90)]),                                               # the hairline
              [(-1.4, -84.4), (0.6, -84.6)],
              spline([(10, -87), (12, -85), (11, -82)])]
    shade = strokes([(6, -70), (18, -70), (17, -32), (6, -32)], 60, 2.6, shorten=0.5)
    return body, head, detail, shade


def draw():
    rng = random.Random(23)
    P = Pic()
    LX, LY = 330 - 39 * 1.0, 212 - 86
    # The lamp he holds up, its light.
    lp = P.L('lamp', FLAME, 'flicker')
    lp.line(spline([(LX, LY + 3), (LX - 1.4, LY), (LX, LY - 3), (LX + 1.4, LY), (LX, LY + 3)]))
    lc = P.L('lamp_case', STONE)
    lc.line([(LX - 4, LY + 5), (LX - 4, LY - 4), (LX, LY - 7), (LX + 4, LY - 4), (LX + 4, LY + 5), (LX - 4, LY + 5)])
    lg = P.L('lamp_glow', GLOW, 'fine')
    lg.lines(flare(LX, LY, 12, 5))
    lg.lines(glow(LX, LY, 40, 26, 3.4, hole=(LX - 12, LY - 12, LX + 50, LY + 100)))
    # The light falling on the reeds and the skiff below.
    lf = P.L('light_below', GLOW2, 'fine')
    for k, y in enumerate(range(196, 250, 7)):
        lf.line([(LX - 120 + k * 4, y), (LX - 20 - k * 4, y)])
    place(P, 'oake', oake(), 330, 212, 1.0)
    # The office door behind him, lit; the wall, the window.
    of = P.L('office', FAR)
    of.lines([[(360, 0), (360, 214), (640, 214)], [(360, 40), (640, 40)]])
    dr = P.L('door', AMBER, 'flicker')
    dr.line([(372, 214), (372, 120), (410, 120), (410, 214)])
    w = P.L('office_window', AMBER)
    w.line([(440, 60), (490, 60), (490, 100), (440, 100), (440, 60)])
    w.line([(465, 60), (465, 100)])
    wg = P.L('window_glow', GLOW, 'fine')
    wg.lines([[(436, 106), (494, 106)], [(430, 112), (500, 112)], [(376, 220), (420, 220)], [(380, 226), (440, 226)]])
    # The skiff in the reeds, the reeds, the lake.
    sk = P.L('skiff', TAR, 'bold')
    sk.line(spline([(150, 230), (170, 242), (220, 245), (280, 243), (300, 226)]))
    sk.line(spline([(150, 230), (220, 229), (300, 226)]))
    rd = P.L('reeds', REED)
    for x in list(range(20, 140, 11)) + list(range(500, 640, 12)):
        rd.lines(reed(rng, x + rng.uniform(-3, 3), 256, rng.uniform(56, 96), rng.uniform(-8, 8)))
    rf = P.L('reeds_far', REED_FAR, 'fine')
    for x in range(8, 340, 9):
        if 140 < x < 350:
            continue
        rf.line([(x, 256), (x + rng.uniform(-3, 3), 196 + rng.uniform(-8, 8))])
    lk = P.L('lake', LAKE_FAR, 'fine')
    lk.line([(0, 150), (300, 150)])
    lk.lines(water_rows(rng, 0, 340, 156, 210, 4, power=1.2, dash0=24, dash1=30, gap0=1.0, gap1=1.6))
    return P
