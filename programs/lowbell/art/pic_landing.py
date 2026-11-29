"""The Landing (dark: seen only in the beam): a shingle beach under a low
black bank, Ines's skiff drawn up on it, a path climbing to the squat
lamp hut on the slope above, the lake lapping at the foot. Detail is
spread where the beam goes: the skiff, the path, the hut, the shingle."""

TILE = True  # dark: drawn only in the beam, so split by place (make.py)

import random

from art.lib import Pic, spline, arc, strokes, water_rows, stone_blob

STONE = (150, 150, 150)
STONE_D = (92, 92, 100)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
PLANK = (170, 130, 80)
OAK = (118, 90, 56)
TAR = (110, 100, 92)
LAKE = (60, 120, 210)
LAKE_FAR = (34, 68, 122)
REED_FAR = (72, 92, 58)


def draw():
    rng = random.Random(16)
    P = Pic()
    # The skiff on the shingle, bow up the beach.
    h = P.L('skiff', TAR, 'bold')
    sheer = spline([(112, 204), (130, 212), (170, 215), (220, 214), (256, 208), (266, 204)])
    h.line(sheer)
    h.line(spline([(112, 204), (118, 214), (132, 222), (180, 225), (240, 223), ('c', 262, 220)]) + [(266, 204)])
    sd = P.L('skiff_boards', OAK, 'fine')
    sd.line(spline([(117, 210), (136, 217), (180, 219.6), (240, 218), (263, 213)]))
    sd.lines([[(150, 214.6), (150, 210)], [(214, 214.6), (214, 210)]])
    o = P.L('skiff_oars', PLANK)
    o.lines([[(138, 210), (238, 204)], [(142, 213), (244, 207.6)], [(238, 204), (254, 202), (256, 205), (244, 207.6)]])
    # The bank, black above the beach; the ridge; the hut up the slope.
    b = P.L('bank', STONE)
    b.line(spline([(0, 120), (80, 110), (160, 118), (240, 100), (330, 108), (420, 96)], step=8))
    b.line(spline([(500, 96), (520, 110), (640, 104)], step=8))
    b.line(spline([(0, 176), (120, 168), (260, 172), (360, 168)], step=8))
    b.line(spline([(400, 166), (520, 170), (640, 166)], step=8))
    r = P.L('ridge', FAR)
    r.line(spline([(0, 84), (230, 58), (420, 30)], step=10))
    r.line([(524, 36), (640, 46)])
    hut = P.L('hut', STONE, 'bold')
    hut.line([(420, 96), (420, 60), (460, 40), (500, 60), (500, 96)])
    hut.line([(452, 96), (452, 74), (468, 74), (468, 96)])
    hut.line([(446, 40), (446, 26), (474, 26), (474, 40)])
    hut.line([(443, 26), (460, 15), (477, 26), (443, 26)])
    hd = P.L('hut_detail', STONE_D, 'fine')
    hd.lines([[(424, 82), (446, 82)], [(474, 82), (496, 82)], [(424, 70), (440, 70)], [(480, 70), (496, 70)], [(455, 26), (455, 40)], [(465, 26), (465, 40)]])
    # The path climbing to it, with stepping stones.
    pa = P.L('path', DIM)
    pa.line(spline([(300, 256), (330, 200), (380, 150), (430, 100)], step=8))
    pa.line(spline([(360, 256), (380, 200), (410, 150), (450, 100)], step=8))
    ps = P.L('path_stones', STONE_D)
    for x, y, w in ((335, 236, 16), (352, 208, 14), (372, 182, 12), (392, 160, 11), (410, 138, 10), (428, 118, 9)):
        ps.line(stone_blob(rng, x, y, w, w * 0.45, n=6))
    # The shingle: pebbles, more toward the viewer.
    sh = P.L('shingle', DIM, 'fine')
    for _ in range(34):
        x = rng.uniform(10, 630)
        y = rng.uniform(180, 244)
        if 104 < x < 272 and 198 < y < 228 or 290 < x < 390 and y > 190:
            continue
        w = 2 + (y - 180) / 64 * 5
        sh.line(spline([(x - w / 2, y + 0.6), (x, y - w * 0.3), (x + w / 2, y + 0.6)]))
    tufts = P.L('tufts', REED_FAR, 'fine')
    for x, y in ((40, 172), (90, 169), (210, 171), (530, 170), (590, 167), (300, 106), (200, 104)):
        tufts.lines([[(x, y), (x - 2, y - 6)], [(x + 1.5, y), (x + 2, y - 7)], [(x + 3, y), (x + 6, y - 5)]])
    # The lake lapping at the foot of the beach.
    w = P.L('water', LAKE, 'fine')
    w.lines([spline([(0, 250), (40, 248), (80, 249), (120, 246)]), spline([(520, 252), (580, 249), (640, 248)])])
    w.lines(water_rows(rng, 0, 640, 248, 255, 2, power=1.0, dash0=24, dash1=30, gap0=1.6, gap1=2.0))
    ws = P.L('wash', LAKE_FAR, 'fine')
    ws.line(spline([(130, 252), (180, 254), (240, 253)]))
    return P
