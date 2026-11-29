"""The Lamp Room (dark: seen only in the beam, or by the Lamp once lit): a
ring of glass, the lamp in the middle of it (brass: the font on its
three legs, the burner, the great lens round the flame), the keeper's
log on the shelf by the stair. The cover over the lens, its knot, the
flame and the beam when lit, and the rings worn in the boards the beam
finds, are the story's layers, kept."""

TILE = True  # dark: drawn only in the beam, so split by place (make.py)

import math
import random

from art.lib import Pic, spline, arc, strokes

BRONZE = (196, 146, 72)
BRONZE_HI = (236, 196, 120)
BRONZE_D = (130, 96, 48)
GLASS = (150, 156, 176)
GLASS_D = (90, 96, 116)
STONE = (150, 150, 150)
OAK = (118, 90, 56)
OAK_D = (84, 64, 42)
PLANK = (170, 130, 80)
SAIL = (210, 200, 180)
STAR = (140, 140, 168)


def draw():
    rng = random.Random(18)
    P = Pic()
    # The lamp: the font on its legs, the burner, the lens round it.
    lm = P.L('lamp', BRONZE, 'bold')
    lm.line(spline([(282, 152), (280, 160), (280, 192), (284, 200)]) + [(356, 200)] + spline([(356, 200), (360, 192), (360, 160), (358, 152)]) + [(282, 152)])
    lm.line(arc(320, 152, 38, 4, 0, 360, n=20))
    lm.lines([[(290, 200), (278, 232)], [(350, 200), (362, 232)], [(320, 202), (320, 228)]])
    lm.lines([[(272, 232), (284, 232)], [(356, 232), (368, 232)], [(314, 228), (326, 228)]])
    ld = P.L('lamp_detail', BRONZE)
    ld.line(arc(320, 168, 40, 4, 180, 360, n=16))
    ld.line(arc(320, 192, 40, 4, 180, 360, n=16))
    ld.line([(304, 150), (304, 140), (336, 140), (336, 150)])           # the burner's gallery
    ld.lines([[(308, 140), (308, 136), (332, 136), (332, 140)]])
    ld.line([(340, 150), (340, 144), (348, 144), (348, 150)])           # the filler
    hi = P.L('lamp_light', BRONZE_HI, 'fine')
    hi.lines([[(288, 158), (288, 196)], [(293, 158), (293, 196)]])
    sh = P.L('lamp_shade', BRONZE_D, 'fine')
    sh.lines(strokes([(340, 156), (358, 156), (358, 198), (340, 198)], 70, 3, shorten=0.5))
    # The great lens: its rings round the flame.
    lens = P.L('lens', STONE)
    for rx, ry in ((36, 36), (27, 27), (18, 17)):
        lens.line(arc(320, 100, rx, ry, n=24))
    lens.lines([[(284, 100), (356, 100)]])
    # The ring of glass: its bars, the curved sill and head, the lattice.
    gl = P.L('glass', GLASS)
    gl.line(spline([(40, 24), (180, 36), (320, 40), (460, 36), (600, 24)], step=10))
    gl.line(spline([(40, 196), (180, 182), (320, 178), (460, 182), (600, 196)], step=10))
    for x, y0, y1 in ((40, 24, 196), (110, 31, 188), (180, 36, 182), (250, 39, 179), (390, 39, 179), (460, 36, 182), (530, 31, 188), (600, 24, 196)):
        gl.line([(x, y0), (x, y1)])
    gd = P.L('lattice', GLASS_D, 'fine')
    xs = [40, 110, 180, 250]
    for a, b in zip(xs, xs[1:]):
        gd.lines([[(a, 70), (b, 130)], [(a, 130), (b, 70)]])
    xs = [390, 460, 530, 600]
    for a, b in zip(xs, xs[1:]):
        gd.lines([[(a, 70), (b, 130)], [(a, 130), (b, 70)]])
    # The floor: boards running away, the stair's hatch at the right.
    fl = P.L('floor', OAK)
    fl.lines([[(100, 256), (193, 190)], [(500, 256), (516, 232), (586, 232), (610, 256)], [(506, 232), (447, 190)]])
    fd = P.L('boards', OAK_D, 'fine')
    fd.lines([[(170, 256), (240, 190)], [(400, 256), (380, 190)], [(30, 256), (150, 190)]])
    # The shelf by the stair with the log on it.
    s = P.L('shelf', PLANK)
    s.lines([[(500, 150), (580, 150)], [(500, 153), (580, 153)]])
    s.lines([[(510, 153), (516, 162)], [(570, 153), (564, 162)]])
    lg = P.L('log', SAIL)
    lg.line([(520, 150), (520, 138), (554, 137), (556, 149)])
    lg.lines([[(524, 138), (524, 150)], [(528, 142), (550, 141.6)], [(528, 145), (548, 144.6)]])
    # The night outside the glass.
    P.L('stars', STAR).dots([(70, 60), (120, 120), (220, 56), (410, 52), (520, 70), (566, 118), (96, 160), (548, 100), (150, 90), (480, 140)])
    return P
