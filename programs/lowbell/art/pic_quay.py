"""The quay: the harbour office at the left with its one lit window over
the water, Mott (fig_publican.py) rolling a cask down to the ferry, the
ferry along the quay lit fore and aft with Tolly on its deck at the
lashings, the point of land beyond shutting off the lake."""

import random

from art.lib import Pic, spline, arc, glow, strokes, clip, flare, road, water_rows, star_cross, rect_poly, xf
from art.people import place, tolly
from art.ferryboat import ferry_side

STONE = (150, 150, 150)
STONE_D = (90, 90, 98)
FAR = (96, 96, 106)
PLANK = (170, 130, 80)
OAK = (118, 90, 56)
AMBER = (255, 176, 64)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
LAKE = (60, 120, 210)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)
DIM = (70, 70, 80)

QUAY = 190
TOLLY_X, DECK = 440, 146
TS = 0.6


def tolly_cut():
    return [xf([(-22, -101), (8, -101), (37, -66), (37, -57), (13, -57), (13, 2), (-22, 2)], TOLLY_X, DECK, TS)]


def draw():
    rng = random.Random(5)
    P = Pic()
    # The lights first: the office window, the ferry's bow and stern lamps.
    win = P.L('office_window', AMBER, 'flicker')
    win.line([(70, 100), (100, 100), (100, 126), (70, 126), (70, 100)])
    bars = P.L('office_bars', OAK)
    bars.lines([[(85, 100), (85, 126)], [(70, 113), (100, 113)], [(66, 128), (104, 128)]])
    g = P.L('window_glow', GLOW, 'fine')
    g.lines(glow(85, 113, 30, 22, 3, hole=(66, 97, 104, 130)))
    rd = P.L('window_road', GLOW, 'flicker fine')
    rd.lines(road(rng, 85, 216, 252, 6, 26, 10, wob=4, power=1.2))

    ferry_side(P, rng, x0=372, deck=DECK, quay=QUAY, cut=tolly_cut())
    # Tolly on the deck, at the lashings; the bulwark hides his legs.
    place(P, 'tolly', tolly(whistle=False), TOLLY_X, DECK, TS, cut=[rect_poly(372, DECK - 6, 268, 60)])

    # The quay: its edge, the coping, the face over the water.
    q = P.L('quay', STONE, 'bold')
    q.line([(0, QUAY), (640, QUAY)])
    q.line([(0, 212), (640, 212)])
    qc = P.L('quay_courses', STONE_D, 'fine')
    qc.line([(0, 202), (640, 202)])
    for x in (40, 120, 200, 280, 360, 440, 520, 600):
        qc.line([(x, QUAY), (x, 202)])
    for x in (80, 160, 240, 400, 480, 560):
        qc.line([(x, 202), (x, 212)])
    # The bollard and the bow line.
    b = P.L('bollard', STONE)
    b.line(spline([(344, QUAY), (345, 184), (343.6, 181), (349, 179.4), (354.4, 181), (353, 184), (354, QUAY)]))
    b.line([(343.6, 181), (354.4, 181)])
    rope = P.L('bow_line', PLANK, 'fine')
    rope.line(spline([(349, 182), (358, 175), (368, 166), (378, 156)]))

    # The harbour office.
    o = P.L('office', STONE, 'bold')
    o.line([(20, QUAY), (20, 92), (180, 92), (180, QUAY)])
    o.line([(8, 94), (32, 54), (168, 54), (192, 94), (8, 94)])
    o.line([(140, 54), (140, 40), (152, 40), (152, 54)])
    o.line([(34, QUAY), (34, 150), (58, 150), (58, QUAY)])
    od = P.L('office_detail', STONE_D)
    od.lines([[(20, 72), (180, 72)], [(14, 83), (186, 83)], [(138, 40), (154, 40)], [(46, 150), (46, QUAY)], [(30, QUAY - 0.5), (62, QUAY - 0.5)]])
    od.lines([[(20, 140), (180, 140)], [(60, 128), (60, 126)]])
    sm = P.L('smoke', DIM, 'fine')
    sm.lines([spline([(146, 38), (143, 32), (147, 26), (144, 18)]), spline([(149, 37), (152, 30), (150, 24)])])

    # Mott's stack of casks.
    ck = P.L('casks', PLANK)
    for cx, cy in ((276, 180), (298, 180), (287, 161)):
        ck.line(arc(cx, cy, 10, 10, 0, 360, n=14))
        ck.line(arc(cx, cy, 8, 8, 0, 360, n=12))
    # The town skiffs, hauled up and chained.
    sk = P.L('skiffs', (140, 136, 132))
    for x0, yb, l in ((96, QUAY - 1, 50), (150, QUAY - 1, 50)):
        sk.line(spline([(x0, yb - 11), (x0 + 6, yb - 3), (x0 + 16, yb), (x0 + l - 6, yb), ('c', x0 + l, yb - 2), (x0 + l, yb - 9)])
                + [(x0 + l - 2, yb - 9.5)])
        sk.line(spline([(x0, yb - 11), (x0 + l * 0.4, yb - 8), (x0 + l - 2, yb - 9.5)]))
        sk.line(spline([(x0 + 3, yb - 7), (x0 + l * 0.4, yb - 5.4), (x0 + l - 1, yb - 6)]))
    ch = P.L('chain', STONE)
    ch.line(spline([(104, 184), (130, 187), (156, 184), (182, 187), (206, 184)], step=4))

    # The point beyond, the lake under it, stars.
    pt = P.L('point', FAR)
    pt.lines(clip([spline([(192, 124), (300, 123), (360, 112), (430, 104), (500, 110), (560, 116), (640, 114)], step=8)],
                  [rect_poly(550, 96, 90, 60)] + tolly_cut()))
    lf = P.L('lake_far', LAKE_FAR, 'fine')
    lf.lines(water_rows(rng, 196, 370, 126, 140, 3, dash0=20, dash1=14, gap0=0.8, gap1=1.4))
    w = P.L('water', LAKE, 'fine drift 6 0 300')
    # Water: a few rows under the quay wall, more round the window's road.
    rows = water_rows(rng, 8, 632, 216, 252, 4, power=1.2, dash0=26, dash1=34, gap0=1.8, gap1=2.6)
    rows += water_rows(rng, 20, 180, 218, 250, 4, power=1.1, dash0=12, dash1=18, gap0=1.0, gap1=1.6)
    w.lines(clip(rows, [rect_poly(66, 212, 38, 44)]))
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((300, 60, 1.6), (520, 28, 2), (600, 52, 1.4)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(420, 76), (240, 40), (360, 30), (220, 76), (400, 50), (580, 80), (270, 92), (330, 84)])
    return P
