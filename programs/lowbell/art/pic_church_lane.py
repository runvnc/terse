"""Church Lane: looking up the lane to the tower between the houses, their
shutters closed; two oil lamps on brackets lighting it in pools; halfway
up on the east side the chandlery's lit window and its painted board.

The lamps and the chandlery window are the lights; the pools of light on
the cobbles are the only places the cobbles are drawn."""

import random

from art.lib import Pic, spline, arc, glow, flare, strokes, clip

STONE = (150, 150, 150)
STONE_D = (88, 88, 96)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
PLANK = (170, 130, 80)
OAK = (118, 90, 56)
AMBER = (255, 176, 64)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
LAKE = (60, 120, 210)
STAR = (140, 140, 168)


def lamp(P, name, x, y, side):
    """An oil lamp on a wall bracket (side -1: the bracket comes from the
    left wall), its pool of light on the cobbles below."""
    b = P.L(name + '_bracket', STONE)
    b.line([(x - 18 * side, y - 9), (x, y - 9), (x, y - 5)])
    b.line(spline([(x - 14 * side, y - 9), (x - 10 * side, y - 2), (x - 15 * side, y + 4)]))
    b.line([(x - 4, y - 5), (x - 6, y + 5), (x + 6, y + 5), (x + 4, y - 5), (x - 4, y - 5)])
    b.line([(x - 5, y - 5), (x, y - 8), (x + 5, y - 5)])


def pool(cx, cy, rx, ry, rng):
    """The light on the cobbles: broken strokes in an ellipse, and a few
    cobbles where it is brightest."""
    lines, cobbles = [], []
    for k in range(7):
        t = (k + 0.5) / 7
        y = cy - ry + 2 * ry * t
        half = rx * (1 - (2 * t - 1) ** 2) ** 0.5
        x = cx - half + rng.uniform(0, 4)
        while x < cx + half:
            l = rng.uniform(6, 16)
            if rng.random() < 0.7:
                lines.append([(x, y), (min(cx + half, x + l), y)])
            x += l + rng.uniform(3, 7)
    for k in range(9):
        x = cx + rng.uniform(-rx * 0.5, rx * 0.5)
        y = cy + rng.uniform(-ry * 0.4, ry * 0.4)
        w = rx * 0.09
        cobbles.append(spline([(x - w, y + 0.6), (x, y - 1.2), (x + w, y + 0.6)]))
    return lines, cobbles


def draw():
    rng = random.Random(12)
    P = Pic()
    # The lights: the lamps' flames, the chandlery window.
    fl = P.L('lamps', FLAME, 'flicker')
    for x, y in ((166, 101), (484, 97)):
        fl.line(spline([(x, y + 3), (x - 1.4, y + 0.6), (x, y - 2.6), (x + 1.4, y + 0.6), (x, y + 3)]))
    w = P.L('chandlery_window', AMBER, 'flicker bold')
    w.line([(436, 113), (470, 111.5), (470, 133), (436, 129.5), (436, 113)])
    wb = P.L('window_bars', OAK)
    wb.lines([[(453, 112), (453, 131)], [(436, 121), (470, 122)]])
    g = P.L('lamp_glow', GLOW, 'fine')
    for x, y in ((166, 101), (484, 97)):
        g.lines(glow(x, y, 20, 13, 2.8, hole=(x - 8, y - 11, x + 8, y + 8)))
    g.lines(glow(453, 122, 28, 18, 3.2, hole=(432, 108, 474, 137)))
    pl = P.L('pools', GLOW2, 'fine')
    cb = P.L('cobbles', DIM, 'fine')
    for cx, cy, rx, ry in ((196, 212, 46, 12), (446, 202, 40, 11), (424, 182, 26, 6)):
        a, c = pool(cx, cy, rx, ry, rng)
        pl.lines(a)
        cb.lines(c)
    # The board over the chandlery window.
    bd = P.L('board', PLANK)
    bd.line([(430, 107), (480, 102), (480, 108), (430, 111), (430, 107)])
    lamp(P, 'west_lamp', 166, 101, 1)
    lamp(P, 'east_lamp', 484, 97, -1)

    # The tower at the top of the lane.
    t = P.L('tower', STONE, 'bold')
    t.line([(296, 142), (296, 40), (344, 40), (344, 141)])
    t.line([(290, 40), (320, 10), (350, 40), (290, 40)])
    td = P.L('tower_detail', STONE)
    td.line(spline([(312, 72), (312, 60), (320, 52), (328, 60), (328, 72)]))
    td.line([(312, 72), (328, 72)])
    td.line(spline([(312, 142), (312, 126), (320, 118), (328, 126), (328, 142)]))
    td.lines([[(316, 62), (324, 62)], [(315, 66), (325, 66)]])      # the louvres
    tc = P.L('tower_courses', STONE_D, 'fine')
    tc.lines([[(296, 90), (344, 90)], [(296, 110), (344, 110)], [(320, 90), (320, 110)]])

    # The houses down both sides, in perspective, shutters closed.
    hw = P.L('houses_w', STONE)
    hw.lines([[(0, 34), (118, 65), (118, 205)], [(118, 85), (206, 99.5), (206, 167)], [(206, 104), (262, 111), (262, 143)]])
    he = P.L('houses_e', STONE)
    he.lines([[(640, 28), (522, 61), (522, 205)], [(522, 82.5), (414, 101.5), (414, 158.5)], [(414, 105), (372, 111), (372, 140.5)]])
    rf = P.L('roofs', FAR)
    rf.lines([[(0, 8), (118, 48.5), (118, 65)], [(118, 72.5), (206, 92.5), (206, 99.5)], [(206, 97), (262, 106), (262, 111)],
              [(640, 0), (522, 43.5), (522, 61)], [(522, 70), (414, 95.5), (414, 101.5)], [(414, 99), (372, 106), (372, 111)]])
    sh = P.L('shutters', DIM)
    for q in ([(26, 83), (54, 86.5), (54, 126.5), (26, 127)], [(140, 110), (160, 111), (160, 129), (140, 130.5)],
              [(580, 79), (610, 74.5), (610, 120), (580, 119.5)], [(222, 120), (238, 121), (238, 134), (222, 135)]):
        sh.line(q + [q[0]])
        mx = (q[0][0] + q[1][0]) / 2
        sh.line([(mx, (q[0][1] + q[1][1]) / 2), (mx, (q[2][1] + q[3][1]) / 2)])
    dr = P.L('doors', DIM)
    dr.line([(70, 222), (70, 160), (96, 166), (96, 214)])
    dr.line([(562, 214), (562, 150), (594, 144), (594, 226)])
    dr.line([(170, 186), (170, 148), (186, 151), (186, 180)])
    # The lane: its edges running up to the tower, the gutter.
    ln = P.L('lane', DIM)
    ln.lines([[(0, 256), (262, 143)], [(640, 256), (372, 140.5)], [(262, 143), (372, 140.5)]])
    ln.line([(320, 256), (320, 232)])
    ln.lines([[(320, 214), (320, 198)], [(320, 184), (320, 174)], [(320, 164), (320, 158)]])
    q = P.L('quay_glow', LAKE, 'faint')
    q.line([(230, 252), (410, 252)])
    P.L('stars', STAR).dots([(250, 24), (390, 18), (220, 60), (420, 40), (380, 70)])
    return P
