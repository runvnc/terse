"""Missed ten: the lane at the tower's foot, the bell hanging still in the
belfry, and the town come out of its doors into the lane with lanterns,
looking up at the silent tower (art/people.py townsman)."""

import random

from art.lib import Pic, spline, arc, glow, flare, strokes, star_cross
from art.people import place, townsman

STONE = (150, 150, 150)
STONE_D = (88, 88, 96)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
BRONZE = (196, 146, 72)
AMBER = (210, 150, 60)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
STAR = (140, 140, 168)

PEOPLE = [(206, 238, 0.34, False, False, False), (246, 230, 0.3, True, True, False), (408, 244, 0.36, False, True, True),
          (384, 228, 0.29, False, False, True), (296, 252, 0.4, True, False, False)]


def draw():
    rng = random.Random(22)
    P = Pic()
    # The people's lanterns (blinking as they move), the open doors.
    lt = P.L('people', FLAME, 'blink 30 10')
    for x, y, s, point, shawl, flip in PEOPLE:
        if not point:
            hx = x + (-2 if flip else 2) * s * 10
            lt.line(arc(hx, y - 50 * s, 1.2, n=6))
    dr = P.L('doors_lit', AMBER, 'flicker')
    dr.lines([[(76, 256), (76, 196), (94, 196), (94, 256)], [(548, 256), (548, 192), (566, 192), (566, 256)]])
    dg = P.L('door_glow', GLOW, 'fine')
    dg.lines([[(70, 250), (40, 256)], [(100, 250), (140, 256)], [(542, 250), (510, 256)], [(572, 250), (610, 256)]])
    for x, y, s, point, shawl, flip in PEOPLE:
        place(P, f'p{x}', townsman(point, shawl), x, y, s, flip=flip)
    # The tower: its belfry with the bell hanging still.
    t = P.L('tower', STONE, 'bold')
    t.line([(260, 256), (260, 70), (320, 30), (380, 70), (380, 256)])
    t.line(spline([(300, 136), (300, 92), (320, 78), (340, 92), (340, 136)]))
    t.line([(296, 136), (344, 136)])
    t.line(spline([(304, 256), (304, 222), (320, 208), (336, 222), (336, 256)]))
    b = P.L('bell', BRONZE, 'bold')
    b.line(spline([(309, 130), (312, 124), (313, 112), (316, 104), (320, 102), (324, 104), (327, 112), (328, 124), (331, 130)]) + [(309, 130)])
    b.line([(320, 102), (320, 92)])
    c = P.L('courses', STONE_D, 'fine')
    c.lines([[(260, 160), (300, 160)], [(340, 160), (380, 160)], [(260, 190), (300, 190)], [(340, 190), (380, 190)],
             [(280, 140), (280, 160)], [(360, 160), (360, 190)], [(272, 190), (272, 220)], [(268, 76), (372, 76)]])
    # The houses each side.
    h = P.L('houses', FAR)
    h.lines([[(0, 120), (60, 100), (120, 118), (120, 256)], [(120, 140), (170, 126), (214, 138), (214, 236)],
             [(640, 112), (580, 96), (520, 116), (520, 256)], [(520, 138), (470, 124), (426, 136), (426, 236)]])
    h.lines([[(140, 160), (156, 160), (156, 176), (140, 176), (140, 160)], [(486, 156), (502, 156), (502, 172), (486, 172), (486, 156)]])
    ln = P.L('lane', DIM)
    ln.lines([[(120, 256), (214, 236), (260, 226)], [(520, 256), (426, 236), (380, 226)]])
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((140, 52, 1.6), (470, 40, 1.8)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(60, 30), (200, 22), (540, 24), (600, 60), (420, 18), (230, 80), (410, 70)])
    return P
