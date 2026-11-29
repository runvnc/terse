"""The Hillside (dark: seen only in the beam): a steep sheep track
climbing between boulders behind the lamp hut, the roof of the lantern
house below at the left. The boulders are stones with lit tops and a
facet or two; the chalk arrows the beam finds on them are the story's
`reveal` layer, kept."""

TILE = True  # dark: drawn only in the beam, so split by place (make.py)

import random

from art.lib import Pic, spline, arc, strokes

STONE = (150, 150, 150)
STONE_HI = (196, 196, 200)
STONE_D = (92, 92, 100)
DIM = (70, 70, 80)
REED_FAR = (72, 92, 58)
STAR = (140, 140, 168)

BOULDERS = [
    [(94, 230), (95, 218), (100, 204), (108, 194), (124, 186), (136, 189), (144, 198), (148, 210), (146, 226), (138, 234), (94, 230)],
    [(238, 184), (239, 172), (246, 160), (256, 154), (268, 152), (278, 158), (282, 172), (278, 184), (238, 184)],
    [(394, 128), (395, 114), (402, 100), (412, 92), (424, 88), (436, 92), (444, 104), (446, 116), (442, 128), (394, 128)],
    [(542, 74), (544, 62), (552, 53), (564, 50), (574, 56), (578, 66), (576, 76), (542, 74)],
]


def draw():
    rng = random.Random(19)
    P = Pic()
    b = P.L('boulders', STONE, 'bold')
    for pts in BOULDERS:
        b.line(spline(pts, step=4))
    t = P.L('boulder_tops', STONE_HI, 'fine')
    t.lines([spline([(102, 200), (112, 192), (126, 188)]), spline([(244, 164), (254, 156), (266, 154)]),
             spline([(400, 106), (410, 95), (424, 90)]), spline([(548, 60), (556, 53), (566, 51)])])
    f = P.L('facets', STONE_D)
    f.lines([[(140, 194), (142, 214), (136, 232)], [(250, 172), (246, 184)], [(404, 112), (400, 126)], [(436, 112), (438, 126)],
             [(558, 50), (556, 66)]])
    sh = P.L('boulder_shade', STONE_D, 'fine')
    sh.lines(strokes([(130, 200), (146, 206), (146, 226), (132, 232)], 75, 2.6, shorten=0.3))
    sh.lines(strokes([(268, 160), (280, 168), (278, 184), (266, 184)], 75, 2.6, shorten=0.3))
    sh.lines(strokes([(430, 98), (444, 106), (442, 126), (428, 126)], 75, 2.6, shorten=0.3))
    # The slope, the track up it, tufts and small stones.
    s = P.L('slope', STONE)
    s.lines([spline([(0, 246), (96, 219)]), spline([(146, 205), (200, 190), (240, 172)]), spline([(281, 155), (360, 120), (396, 106)]),
             spline([(445, 88), (520, 60), (545, 54)]), spline([(577, 47), (640, 30)])])
    tr = P.L('track', DIM)
    tr.line(spline([(300, 256), (262, 214), (330, 162), (372, 140), (460, 128), (500, 96), (590, 84), (620, 50)], step=8))
    tr.line(spline([(340, 256), (300, 214), (362, 166), (398, 146), (470, 136), (512, 104), (600, 92), (626, 54)], step=8))
    pb = P.L('pebbles', DIM, 'fine')
    for x, y in ((290, 236), (318, 222), (300, 200), (346, 160), (384, 142), (420, 136), (486, 116), (540, 92), (604, 74)):
        w = 3 + (y / 256) * 3
        pb.line(spline([(x - w / 2, y + 0.6), (x, y - w * 0.3), (x + w / 2, y + 0.6)]))
    tf = P.L('tufts', REED_FAR, 'fine')
    for x, y in ((36, 250), (420, 206), (556, 158), (200, 200), (180, 250), (470, 180), (600, 120), (80, 240)):
        tf.lines([[(x, y), (x - 2, y - 7)], [(x + 2, y), (x + 3, y - 8)], [(x + 4, y), (x + 8, y - 5)]])
    # The roof of the lantern house below.
    r = P.L('roof', STONE)
    r.line(spline([(150, 256), (172, 242), (186, 236), (200, 242), (222, 256)]))
    r.lines([[(186, 236), (186, 228)], [(164, 248), (208, 248)]])
    r.line(arc(186, 226, 2, n=6))
    P.L('stars', STAR).dots([(40, 40), (110, 90), (160, 30), (30, 150), (220, 80), (280, 40), (380, 30), (330, 100), (460, 30)])
    return P
