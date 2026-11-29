"""The Cairn: the crest of the hill, the cairn of piled stones with its
niche on the west face (where your lantern can stand), the flat stone in
front of it with the chalk bearing (the story's `reveal` layer, kept);
below, the lamp hut's roof; beyond, the black water and the lights of
Low Bell with the tower. Ines (fig_ines_cairn.py) sits on the edge of
the flat stone when she comes.

Composition: the eye goes from Ines to the niche, then left along the
crest, down to the roof of the lantern house and across the water to the
tower: the line the story is about."""

import random

from art.lib import Pic, spline, arc, clip, flare, glow, water_rows, star_cross, inside, stone_blob, strokes

STONE = (150, 150, 150)
STONE_HI = (196, 196, 200)
STONE_D = (92, 92, 100)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)
REED_FAR = (72, 92, 58)

DROP = ('roof_rays', 'roof_light', 'niche_glow', 'lit_niche')

CAIRN = [(438, 246), (446, 214), (450, 200), (458, 176), (462, 160), (470, 136), (474, 124), (484, 112), (494, 106), (506, 100),
         (518, 101), (528, 98), (540, 104), (548, 112), (556, 122), (562, 136), (570, 150), (576, 170), (584, 192), (590, 214),
         (596, 230), (602, 246)]
NICHE = (494, 140, 524, 164)


def stones(rng):
    out, tops = [], []
    y = 244
    row = 0
    while y > 108:
        h = rng.uniform(8, 12.5)
        cy = y - h / 2
        x = 430 + (row % 2) * 9 + rng.uniform(0, 6)
        while x < 610:
            w = rng.uniform(16, 34)
            cx = x + w / 2
            corners = [(cx - w / 2, cy - h / 2), (cx + w / 2, cy - h / 2), (cx - w / 2, cy + h / 2), (cx + w / 2, cy + h / 2)]
            in_n = NICHE[0] - 6 < cx < NICHE[2] + 6 and NICHE[1] - 10 < cy < NICHE[3] + 6
            if all(inside(CAIRN, c) for c in corners) and not in_n:
                pts = []
                for k in range(7):
                    a = 6.2832 * k / 7 + rng.uniform(-0.3, 0.3)
                    rr = rng.uniform(0.78, 1.0)
                    # Flat slabs: squarer than an ellipse.
                    import math
                    ca, sa = math.cos(a), math.sin(a)
                    m = max(abs(ca), abs(sa)) ** 0.6
                    pts.append((cx + (w - 2) / 2 * rr * ca / m, cy + (h - 1.4) / 2 * rr * sa / m))
                out.append(pts + [pts[0]])
                tops.append(spline([(cx - w * 0.3, cy - h * 0.36), (cx, cy - h * 0.47), (cx + w * 0.28, cy - h * 0.38)]))
            x += w
        y -= h
        row += 1
    return out, tops


def draw():
    rng = random.Random(9)
    P = Pic()
    # The lights first: the town's, the Lamp's on the hut roof (when lit),
    # the lantern in the niche (when it stands there).
    tl = P.L('town_lights', FLAME, 'flicker')
    for x, y in ((64, 96), (100, 97), (160, 94), (84, 95), (182, 96)):
        tl.lines([[(x - 1.2, y), (x + 1.2, y)], [(x, y - 0.8), (x, y + 0.8)]])
    rl = P.L('roof_light', FLAME, 'flicker if far_lamp_shows')
    rl.line(arc(162, 144, 1.4, n=6))
    rr = P.L('roof_rays', GLOW, 'if far_lamp_shows')
    rr.lines(flare(162, 144, 12, 5))
    rr.lines([[(150, 141), (60, 118)], [(150, 146), (40, 136)]])
    rr.lines(glow(162, 144, 26, 9, 2.4, hole=(150, 137, 174, 151)))
    nl = P.L('lit_niche', FLAME, 'flicker if lantern_in_niche')
    nl.line(spline([(509, 160), (507.4, 156), (509, 150), (510.6, 156), (509, 160)]))
    nl.line([(504, 161), (504, 151), (509, 147.6), (514, 151), (514, 161), (504, 161)])
    ng = P.L('niche_glow', GLOW, 'if lantern_in_niche')
    ng.lines(glow(509, 154, 40, 16, 3, hole=(490, 136, 528, 168)))
    ng.lines([[(490, 150), (430, 144)], [(490, 157), (436, 166)]])

    # The cairn: its stones, each with its lit top; the niche under its slab.
    c = P.L('cairn', STONE, 'bold')
    c.line(CAIRN)
    n = P.L('niche', STONE_HI, 'bold')
    n.line([(NICHE[0], NICHE[3]), (NICHE[0], NICHE[1]), (NICHE[2], NICHE[1]), (NICHE[2], NICHE[3])])
    n.line([(486, NICHE[1]), (486, 132), (532, 131), (532, NICHE[1]), (486, NICHE[1])])          # the lintel slab
    n.line([(484, NICHE[3]), (534, NICHE[3]), (536, 171), (482, 171), (484, NICHE[3])])          # the sill stone
    so = P.L('soot', DIM, 'fine')
    so.lines(strokes([(496, 142), (522, 142), (522, 152), (496, 150)], 0, 2.2))
    s, t = stones(rng)
    P.L('cairn_tops', STONE_HI, 'fine').lines(t)
    P.L('cairn_stones', STONE_D).lines(s)

    # The flat stone like a table, in front.
    tb = P.L('table', STONE, 'bold')
    tb.line(spline([(128, 238), (150, 212), (168, 196), ('c', 172, 194), (250, 192.6), ('c', 320, 194), (336, 212), (352, 236)]))
    tb.line([(128, 238), (130, 247), (348, 248), (352, 236), (128, 238)])
    td = P.L('table_detail', STONE_D, 'fine')
    td.lines([spline([(176, 199), (240, 198.4), (316, 199.6)]), spline([(262, 238.6), (268, 243), (266, 247.6)]),
              spline([(150, 240), (200, 241), (230, 240.4)])])

    # The crest, the hut's roof below, the far shore, the lake, the town.
    cr = P.L('crest', DIM)
    cr.lines(clip([spline([(0, 184), (80, 181), (160, 180), (230, 181), (300, 182), (380, 184), (452, 186)], step=8)],
                  [[(120, 250), (168, 190), (330, 190), (360, 250)], [(318, 140), (382, 140), (382, 242), (318, 242)]]))
    cr.lines([[(30, 214), (90, 210)], [(380, 214), (430, 216)], [(10, 238), (60, 236)]])
    tufts = P.L('tufts', REED_FAR, 'fine')
    for x, y in ((24, 183), (60, 182), (100, 181), (210, 180.5), (400, 185), (430, 185.5), (26, 212), (406, 216), (612, 246), (424, 246)):
        tufts.lines([[(x, y), (x - 2, y - 5)], [(x + 1.5, y), (x + 2.5, y - 6)], [(x + 3, y), (x + 6, y - 4)]])
    rf = P.L('roof', STONE)
    rf.line([(136, 160), (148, 150), (154, 150)])
    rf.line([(170, 150), (176, 150), (188, 160)])
    rf.line([(154, 150), (154, 138), (170, 138), (170, 150), (154, 150)])
    rf.line([(152, 138), (162, 131), (172, 138)])
    rf.lines([[(158, 138), (158, 150)], [(166, 138), (166, 150)]])
    sh = P.L('shore', FAR)
    sh.line(spline([(0, 134), (70, 130), (150, 132)], step=8))
    sh.line(spline([(176, 132), (260, 128), (360, 120), (460, 112), (488, 111)], step=8))
    sh.lines(clip([[(546, 110), (640, 108)]], [CAIRN]))
    lk = P.L('lake', LAKE_FAR, 'fine')
    lk.line([(0, 100), (494, 104)])
    lk.lines(clip([[(530, 105), (640, 106)]], [CAIRN]))
    lk.lines(clip(water_rows(rng, 0, 470, 106, 126, 4, power=1.3, dash0=28, dash1=18, gap0=1.0, gap1=1.8),
                  [[(0, 134), (70, 130), (150, 132), (176, 132), (260, 128), (360, 120), (470, 112), (470, 140), (0, 140)]]))
    rd = P.L('roads', GLOW2, 'fine')
    for x in (64, 100, 160):
        rd.lines([[(x - 1.5, 103 + k * 3), (x + 1.5, 103 + k * 3)] for k in range(4)])
    tw = P.L('town', FAR)
    tw.line([(40, 98), (56, 97), (56, 93), (64, 89), (72, 93), (72, 97), (124, 96)])
    tw.line([(132, 96), (150, 95), (150, 91), (160, 87), (170, 91), (170, 96), (200, 98)])
    tower = P.L('tower', STONE)
    tower.line([(124, 98), (124, 80), (128, 74), (132, 80), (132, 98)])
    tower.line([(128, 82), (128, 87)])
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((110, 18, 1.8), (400, 16, 2), (600, 30, 1.6), (260, 22, 1.4)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(40, 30), (190, 40), (236, 66), (330, 40), (480, 40), (560, 60), (300, 70), (150, 60), (620, 70), (360, 80)])
    return P
