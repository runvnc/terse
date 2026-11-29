"""The Tower Foot: the ground floor, flagstones, a coil of spare rope, the
ladder going up into the dark; the door open on Church Lane, the lane's
lamplight beyond it and its yellow wedge across the floor (the light is
the focal point; the stone is a few courses)."""

import random

from art.lib import Pic, spline, arc, glow, flare, strokes

STONE = (150, 150, 150)
STONE_D = (88, 88, 96)
FAR = (96, 96, 106)
PLANK = (170, 130, 80)
OAK = (118, 90, 56)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
AMBER = (210, 150, 60)
DIM = (70, 70, 80)


def draw():
    rng = random.Random(4)
    P = Pic()
    # The lane through the door: a lamp on its bracket, houses, the light.
    lp = P.L('lane_light', FLAME, 'flicker')
    lp.line(arc(446, 160, 1.4, n=6))
    lg = P.L('lane_glow', GLOW, 'fine')
    lg.lines(flare(446, 160, 9, 4))
    lg.lines(glow(446, 160, 26, 14, 3, hole=(440, 154, 452, 166)))
    ln = P.L('lane', FAR)
    ln.lines([[(380, 152), (398, 144), (418, 148), (436, 138), (460, 142)], [(458, 150), (446, 150), (446, 156)],
              [(442, 156), (441, 163), (451, 163), (450, 156), (442, 156)], [(404, 172), (416, 172), (416, 186), (404, 186), (404, 172)],
              [(386, 214), (454, 214)], [(390, 230), (452, 230)], [(404, 214), (400, 230)], [(428, 214), (430, 230)]])
    # The wedge of lamplight across the floor.
    wd = P.L('doorlight', AMBER, 'fine')
    for i, y in enumerate((248, 250.5, 253, 255.5)):
        wd.line([(380 - 14 * i - 6, y), (460 + 14 * i + 6, y)])
    wd.lines([[(380, 246), (300, 256)], [(460, 246), (548, 256)]])
    # The door: the arched opening, its voussoirs, the leaf open inward.
    d = P.L('door', STONE, 'bold')
    d.line(spline([(380, 246), (380, 100), ('c', 380, 100), (392, 86), (420, 79), (448, 86), ('c', 460, 100), (460, 246)]))
    dd = P.L('door_stones', STONE)
    dd.line(spline([(372, 246), (372, 96), ('c', 372, 96), (388, 76), (420, 69), (452, 76), ('c', 468, 96), (468, 246)]))
    dd.lines([[(386, 92), (379, 86)], [(406, 82), (404, 72)], [(434, 82), (436, 72)], [(454, 92), (461, 86)]])
    lf = P.L('leaf', OAK, 'bold')
    lf.line([(468, 104), (500, 98), (500, 252), (468, 246)])
    lp2 = P.L('leaf_planks', OAK)
    lp2.lines([[(479, 102), (479, 248)], [(490, 100), (490, 250)]])
    st = P.L('straps', STONE)
    st.lines([[(468, 132), (500, 128)], [(468, 220), (500, 222)]])
    st.line(arc(494, 176, 2.4, n=8))
    # The walls, a few courses; the slit window high up.
    w = P.L('walls', STONE)
    w.lines([[(60, 20), (580, 20)], [(60, 20), (60, 246)], [(580, 20), (580, 246)], [(60, 20), (34, 0)], [(580, 20), (606, 0)],
             [(0, 246), (640, 246)]])
    c = P.L('courses', STONE_D, 'fine')
    c.lines([[(190, 60), (289, 60)], [(311, 60), (372, 60)], [(60, 100), (150, 100)], [(190, 100), (372, 100)],
             [(60, 140), (150, 140)], [(500, 140), (580, 140)], [(60, 180), (150, 180)], [(190, 180), (300, 180)],
             [(250, 20), (250, 60)], [(230, 100), (230, 140)], [(90, 140), (90, 180)], [(540, 140), (540, 180)], [(110, 180), (110, 220)],
             [(500, 60), (580, 60)], [(520, 20), (520, 60)], [(500, 220), (580, 220)]])
    sl = P.L('slit', STONE)
    sl.lines([[(297, 56), (297, 94)], [(303, 56), (303, 94)], [(289, 50), (311, 50)], [(289, 100), (311, 100)],
              [(289, 50), (297, 56)], [(311, 50), (303, 56)], [(289, 100), (297, 94)], [(311, 100), (303, 94)]])
    # The ladder up into the dark; the coil of rope.
    l = P.L('ladder', PLANK)
    l.lines([[(150, 20), (150, 246)], [(190, 20), (190, 246)], [(140, 20), (146, 12), (194, 12), (200, 20)]])
    for y in (50, 90, 130, 170, 210):
        l.line([(150, y), (190, y)])
    co = P.L('coil', PLANK)
    for k, (rx, ry, dy) in enumerate(((30, 8, 0), (26, 6.6, -4), (22, 5.4, -7.6), (17, 4.2, -10.6))):
        co.line(arc(270, 236 + dy, rx, ry, n=20))
    co.line(spline([(300, 237), (316, 240), (334, 244)]))
    fl = P.L('flags', DIM, 'fine')
    fl.lines([[(60, 246), (0, 256)], [(200, 246), (180, 256)], [(330, 246), (336, 256)], [(580, 246), (640, 256)]])
    return P
