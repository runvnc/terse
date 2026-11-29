"""Outside the Lamp Hut (dark: seen only in the beam): the squat stone
hut, its oak door bound with iron and padlocked, and on the roof the
round glass lantern house with its lattice of glazing bars, the lens dim
inside (lit, the story's layers show it burning). The oil stains and
the hatch's lip the beam finds are the story's `reveal` layer, kept."""

TILE = True  # dark: drawn only in the beam, so split by place (make.py)

import math
import random

from art.lib import Pic, spline, arc, strokes

STONE = (150, 150, 150)
STONE_D = (92, 92, 100)
GLASS = (160, 170, 190)
GLASS_D = (100, 106, 124)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
PLANK = (170, 130, 80)
OAK = (118, 90, 56)
IRON = (130, 130, 140)
REED_FAR = (72, 92, 58)
STAR = (140, 140, 168)


def draw():
    rng = random.Random(17)
    P = Pic()
    # The lantern house: the glass drum, its bars and lattice, the dome.
    cx, x0, x1, top, bot = 320, 240, 400, 40, 104
    g = P.L('lantern_house', STONE, 'bold')
    g.lines([[(x0, bot), (x0, top)], [(x1, top), (x1, bot)]])
    g.line(arc(cx, top, 80, 6, 180, 360, n=20))
    g.line(arc(cx, bot, 80, 6, 180, 360, n=20))
    g.line(spline([(x0 - 2, top), (262, 26), (300, 16), (320, 14), (340, 16), (378, 26), (x1 + 2, top)]))
    g.line(arc(cx, 10, 3, n=8))
    g.line([(cx, 13), (cx, 14)])
    bars = P.L('glazing', GLASS)
    for k in range(1, 8):
        a = math.pi * k / 8
        x = cx - 80 * math.cos(a)
        bars.line([(x, top + 6 * math.sin(a)), (x, bot + 6 * math.sin(a))])
    lat = P.L('lattice', GLASS_D, 'fine')
    xs = [cx - 80 * math.cos(math.pi * k / 8) for k in range(9)]
    for i in range(8):
        a0, a1 = xs[i], xs[i + 1]
        lat.line([(a0, 60), (a1, 84)])
        lat.line([(a0, 84), (a1, 60)])
    lat.line(arc(cx, 72, 80, 6, 180, 360, n=18))
    # The gallery round its foot, the roof of the hut.
    gl = P.L('gallery', STONE)
    gl.lines([[(226, 118), (226, 104), (414, 104), (414, 118)], [(226, 110), (414, 110)]])
    for x in range(232, 412, 12):
        gl.line([(x, 104), (x, 110)])
    # The lens inside, dark.
    ln = P.L('lens', DIM)
    ln.line([(346, 80), (338, 98), (320, 106), (302, 98), (294, 80), (302, 62), (320, 54), (338, 62), (346, 80)])
    ln.line([(334, 80), (330, 90), (320, 94), (310, 90), (306, 80), (310, 70), (320, 66), (330, 70), (334, 80)])
    ln.dots([(320, 80)])
    # The hut: walls, eaves, quoins, a few courses.
    h = P.L('hut', STONE, 'bold')
    h.line([(140, 246), (140, 126), (500, 126), (500, 246)])
    h.line([(120, 126), (520, 126), (512, 118), (128, 118), (120, 126)])
    q = P.L('quoins', STONE)
    for k, y in enumerate(range(126, 246, 15)):
        w = 14 if k % 2 == 0 else 8
        q.line([(140, y + 15), (140 + w, y + 15), (140 + w, y)])
        q.line([(500, y + 15), (500 - w, y + 15), (500 - w, y)])
    c = P.L('courses', STONE_D, 'fine')
    c.lines([[(160, 150), (230, 150)], [(258, 150), (330, 150)], [(350, 150), (410, 150)], [(160, 176), (182, 176)],
             [(252, 176), (334, 176)], [(344, 176), (410, 176)], [(260, 202), (412, 202)], [(300, 126), (300, 150)],
             [(380, 150), (380, 176)], [(300, 176), (300, 202)], [(476, 202), (486, 202)]])
    c.line([(334, 160), (344, 160), (344, 184), (334, 184), (334, 160)])        # a slit window
    # The door: oak planks, iron straps, the padlock.
    d = P.L('door', PLANK, 'bold')
    d.line([(420, 246), (420, 160), (470, 160), (470, 246)])
    d.line([(412, 160), (478, 160)])
    dp = P.L('door_planks', OAK)
    dp.lines([[(437, 160), (437, 246)], [(453, 160), (453, 246)]])
    st = P.L('straps', IRON)
    for y in (176, 228):
        st.line([(420, y), (462, y)])
        st.line(arc(462, y, 2, n=6))
    st.dots([(426, 176), (446, 176), (426, 228), (446, 228)])
    pl = P.L('padlock', IRON, 'bold')
    pl.line([(440, 198), (450, 198), (450, 208), (440, 208), (440, 198)])
    pl.line(arc(445, 198, 3.6, 4.4, 0, 180, n=8))
    pl.line([(445, 202), (445, 204.6)])
    # The hill behind, the ground with its tufts.
    hl = P.L('hill', FAR)
    hl.line(spline([(0, 150), (80, 120), (140, 120)], step=8))
    hl.line(spline([(500, 120), (570, 112), (640, 104)], step=8))
    gr = P.L('ground', DIM)
    gr.line([(0, 246), (640, 246)])
    tf = P.L('tufts', REED_FAR, 'fine')
    for x in (40, 70, 110, 530, 566, 604):
        tf.lines([[(x, 246), (x - 2, 238)], [(x + 2, 246), (x + 3, 237)], [(x + 4, 246), (x + 8, 240)]])
    P.L('stars', STAR).dots([(60, 40), (160, 70), (480, 50), (580, 30), (540, 80), (120, 20)])
    return P
