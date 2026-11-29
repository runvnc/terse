"""The Reed Bank: reeds higher than your head standing in black water at
the lake's edge, the mud underfoot; back up the bank the office window
throws a square of yellow on the reeds (the one light, upper left); open
water east. The drag line and the boot prints the lantern finds are the
story's `reveal` layer, kept; Ines's skiff is fig_skiff.py."""

import random

from art.lib import Pic, spline, arc, strokes, clip, water_rows, star_cross, reed, cattail, rect_poly

REED = (120, 150, 90)
REED_LIT = (176, 170, 96)
REED_FAR = (72, 92, 58)
TAR = (120, 110, 100)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
AMBER = (255, 176, 64)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
LAKE = (60, 120, 210)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)


def clump(rng, x0, x1, base, hmin, hmax, step, lit=None):
    stems, lit_stems, heads = [], [], []
    x = x0
    while x < x1:
        h = rng.uniform(hmin, hmax)
        lean = rng.uniform(-10, 10)
        r = reed(rng, x, base + rng.uniform(-2, 2), h, lean, leaves=rng.random() < 0.5)
        if lit and lit(x, base - h * 0.6):
            lit_stems += r
        else:
            stems += r
        if rng.random() < 0.35:
            heads += cattail(x + lean, base - h, 6, 1.8)
        x += step * rng.uniform(0.6, 1.4)
    return stems, lit_stems, heads


def draw():
    rng = random.Random(15)
    P = Pic()
    # The office window up the bank, and its square of light on the reeds.
    w = P.L('office_window', AMBER, 'flicker')
    w.line([(96, 90), (110, 90), (110, 102), (96, 102), (96, 90)])
    w.lines([[(103, 90), (103, 102)], [(96, 96), (110, 96)]])
    lit = lambda x, y: 20 < x < 150 and 120 < y < 220
    stems, lit_stems, heads = clump(rng, 6, 142, 250, 90, 140, 9, lit)
    s2, l2, h2 = clump(rng, 468, 640, 250, 96, 146, 9)
    P.L('reeds_lit', REED_LIT).lines(lit_stems)
    lg = P.L('office_light', GLOW2, 'fine')
    for k, y in enumerate(range(128, 214, 7)):
        x = 30 + rng.uniform(0, 10)
        while x < 128:
            l = rng.uniform(6, 18)
            if rng.random() < 0.6:
                lg.line([(x, y), (min(128, x + l), y)])
            x += l + rng.uniform(4, 9)
    P.L('reeds', REED).lines(stems + s2)
    P.L('heads', TAR, 'fine').lines(heads + h2)
    # The reeds at the back, across the water; the far bank; the water.
    bk = P.L('back_reeds', REED_FAR, 'fine')
    for x in range(146, 466, 7):
        h = rng.uniform(10, 24)
        bk.line([(x, 168), (x + rng.uniform(-2, 2), 168 - h)])
    fb = P.L('far', FAR)
    fb.line(spline([(130, 140), (210, 134), (300, 138), (380, 130), (460, 136)], step=10))
    fb.line([(10, 80), (80, 54), (150, 80), (10, 80)])                 # the office up the bank
    fb.lines([[(16, 80), (16, 110)], [(144, 80), (144, 110)]])
    wl = P.L('water', LAKE, 'fine drift 5 0 300')
    wl.lines(water_rows(rng, 150, 460, 176, 220, 4, power=1.1, dash0=30, dash1=40, gap0=1.2, gap1=1.8))
    wf = P.L('lake_far', LAKE_FAR, 'fine')
    wf.lines(water_rows(rng, 150, 460, 144, 160, 3, power=1.2, dash0=22, dash1=28, gap0=1.0, gap1=1.4))
    # Rings round the stems where they stand in the water.
    rr = P.L('stem_rings', LAKE_FAR, 'fine')
    for x in (150, 182, 436, 456):
        rr.line(arc(x, 214, 6, 1.6, 180, 360, n=8))
    # The mud underfoot.
    m = P.L('mud', DIM)
    m.lines([[(0, 252), (640, 252)], [(150, 238), (190, 236)], [(400, 240), (440, 242)]])
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((260, 20, 1.8), (420, 30, 1.6)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(170, 40), (350, 56), (220, 70), (310, 90), (390, 74), (450, 50)])
    return P
