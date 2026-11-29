"""The bell chamber: the bell in its oak frame at the left, the east
window at the right with the sighting notch in its sill and, through it,
the lake and the far shore. The opening picture, and (as the design
asks: the closing picture is the opening one) the four endings seen from
the tower, each with its own lights on the far shore and the water.

Composition: the notch is the focal point; the eye goes from the bell
(the brightest mass, left) down its rope, along the sill to the notch
and up the line of the notch to the far shore: the Lamp at (440, 116),
the cairn on the ridge above it at (440, 88), the tower's line."""

import math
import random

from art.lib import (Pic, spline, arc, strokes, clip, flare, road, water_rows, star_cross, glow, rect_poly)

STONE = (150, 150, 150)
STONE_D = (92, 92, 100)
FAR = (96, 96, 106)
DIM = (70, 70, 80)
SHORE = (120, 120, 130)
PLANK = (170, 130, 80)
OAK = (118, 90, 56)
BRONZE = (196, 146, 72)
BRONZE_HI = (236, 196, 120)
BRONZE_D = (120, 88, 44)
LAKE = (60, 120, 210)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)
FLAME = (255, 190, 60)
FLAME_HI = (255, 230, 160)
GLOW = (150, 104, 32)
GLOW2 = (96, 64, 20)
CHALK = (235, 235, 220)
SALLY = ((200, 60, 50), (60, 90, 190), (225, 225, 215))

BX = 114           # the bell's axis
NX = 440           # the notch
LAMP_Y = 116
CAIRN_Y = 88
# The window's opening (inside edge) and the sill.
OPEN = [(262, 214), (262, 68), (298, 46), (582, 46), (618, 68), (618, 214)]
SILL = 214


def bell_profile():
    """The right half of the bell, (r, y), crown to lip."""
    return [(0, 56), (11, 56.6), (18.5, 59.6), (21.8, 65), (23, 72), (23.8, 80), (25, 91), (26.8, 101), (29.6, 110),
            (34, 117.4), (40, 123), (45.4, 127.6), (48, 131)]


def r_at(y):
    pr = bell_profile()
    for (r0, y0), (r1, y1) in zip(pr, pr[1:]):
        if y0 <= y <= y1:
            return r0 + (r1 - r0) * (y - y0) / max(1e-6, y1 - y0)
    return 0


def bell(P):
    pr = bell_profile()
    right = [(BX + r, y) for r, y in pr]
    left = [(BX - r, y) for r, y in pr]
    b = P.L('bell', BRONZE, 'bold')
    b.line(list(reversed(left)) + right[1:])
    b.line(arc(BX, 131.4, 48, 5.2, 180, 360, n=22))                        # the lip, its near edge
    bm = P.L('bell_bands', BRONZE)
    bm.line(arc(BX, 131.4, 47, 4.6, 0, 180, n=16))                         # and the far side of the mouth
    for y in (66.5, 120):
        r = r_at(y)
        bm.line(arc(BX, y, r, r * 0.11, 180, 360, n=12))
    # The canons on the crown, and the headstock it hangs from.
    for cx in (106, 114, 122):
        bm.line(spline([(cx - 3, 56.4), (cx - 3, 52.5), (cx, 50), (cx + 3, 52.5), (cx + 3, 56.4)]))
    # The clapper's ball, just showing under the lip.
    bm.line(arc(BX + 3, 134.6, 3.2, 3.2, 0, 360, n=8))
    # Form: the shadow side (right, away from the window's light) in fine
    # strokes following the waist; one bright line on the lit side.
    sh = P.L('bell_shade', BRONZE_D, 'fine')
    for f in (0.62, 0.76, 0.88):
        sh.line([(BX + r_at(y) * f, y) for y in range(62, 124, 4)] + [(BX + r_at(124) * f, 124)])
    for y in range(76, 116, 5):
        sh.line([(BX + r_at(y) * 0.92, y), (BX + r_at(y) * 0.98, y + 1.6)])
    hi = P.L('bell_light', BRONZE_HI)
    hi.line([(BX - r_at(y) * 0.72, y) for y in range(64, 122, 4)])


def frame(P):
    f = P.L('frame', PLANK)
    f.line([(12, 16), (222, 16), (222, 25), (12, 25), (12, 16)])
    for x0 in (24, 195):
        f.line([(x0, 25), (x0, 250)])
        f.line([(x0 + 9, 25), (x0 + 9, 250)])
    # The braces.
    f.lines([[(33, 62), (70, 25)], [(33, 74), (82, 25)], [(195, 62), (158, 25)], [(195, 74), (146, 25)]])
    f.line([(14, 242), (214, 242)])
    f.line([(14, 250), (214, 250)])
    # The headstock the bell hangs from, its bearings on the beam.
    j = P.L('joinery', OAK)
    j.line([(66, 40), (162, 40), (162, 49), (66, 49), (66, 40)])
    j.lines([[(80, 25), (80, 40)], [(148, 25), (148, 40)]])
    j.dots([(28.5, 20), (199.5, 20), (28.5, 66), (28.5, 76), (199.5, 66), (199.5, 76), (28.5, 236), (199.5, 236), (76, 44.5), (152, 44.5)])
    # Rope burns and initials on the posts: a few cuts (the story's).
    j.lines([[(27, 100), (30, 98)], [(27, 104), (31, 102)], [(198, 118), (201, 115), (198, 112)], [(197, 126), (201, 126)]])


def rope(P):
    r = P.L('rope', PLANK)
    r.line(spline([(162, 44.5), (172, 44), (180, 46), (182, 52)]))
    r.line([(186, 47), (186, 150)])
    r.line([(182, 52), (182, 150)])
    r.lines([[(182, 184), (182, 246)], [(186, 184), (186, 246)]])
    tw = P.L('rope_twist', OAK, 'fine')
    for y in range(58, 148, 14):
        tw.line([(182, y), (186, y - 2.5)])
    for y in range(192, 244, 14):
        tw.line([(182, y), (186, y - 2.5)])
    # The sally: the striped woollen grip.
    s = P.L('sally', (210, 200, 180))
    s.line(spline([(182, 150), (180, 152), (179, 160), (179, 176), (180, 182), (182, 184)]))
    s.line(spline([(186, 150), (188, 152), (189, 160), (189, 176), (188, 182), (186, 184)]))
    for k, col in enumerate(SALLY):
        st = P.L(f'sally_{k}', col, 'fine')
        for y in range(154 + k * 3, 182, 9):
            st.line([(179.4, y + 3), (188.6, y)])
    # The hole in the boards.
    r.line([(176, 250.5), (192, 250.5)])


def window(P):
    w = P.L('window', STONE, 'bold')
    w.line(OPEN)
    s = P.L('window_stone', STONE)
    s.line([(250, 214), (250, 62), (290, 36), (590, 36), (630, 62), (630, 214)])
    s.lines([[(250, 62), (262, 68)], [(290, 36), (298, 46)], [(590, 36), (582, 46)], [(630, 62), (618, 68)]])
    s.line([(232, SILL), (640, SILL)])
    s.line([(232, 226), (640, 226)])
    s.line([(434, SILL), (440, 206.5), (446, SILL)])                      # the notch
    s.line([(440, 206.5), (440, 211)])
    # A few joints near the opening only.
    c = P.L('stonework', STONE_D, 'fine')
    c.lines([[(250, 112), (262, 112)], [(250, 164), (262, 164)], [(618, 112), (630, 112)], [(618, 164), (630, 164)],
             [(296, SILL), (296, 226)], [(392, SILL), (392, 226)], [(504, SILL), (504, 226)], [(592, SILL), (592, 226)],
             [(342, 36), (343, 46)], [(456, 36), (455, 46)], [(268, 48), (276, 54)], [(604, 48), (612, 54)]])
    c.lines([[(236, 96), (250, 96)], [(240, 176), (250, 176)], [(232, 238), (290, 238)], [(372, 238), (420, 238)]])


def floor(P):
    f = P.L('boards', DIM)
    f.line([(0, 250), (14, 250)])
    f.line([(214, 250), (640, 250)])


def view(P, cond='', lamp='if', cairn_light=False, ferry=None, teeth=False, small_light=False, tally=False, drift=True, big=False):
    """The lake through the window. lamp: 'if' (as the far_lamp_shows
    flag), True or False. ferry: None, 'two' (on the line), 'grounded',
    'turning'."""
    rng = random.Random(11)
    inside = OPEN + [(618, SILL), (262, SILL)]
    # The far shore and ridge (the lamp's hill with the cairn on its crest).
    ridge = [(262, 112), (300, 104), (340, 108), (380, 98), (410, 102), (428, 95), (436, 91), (444, 91), (452, 95), (480, 100),
             (520, 92), (560, 100), (600, 96), (618, 100)]
    shore = [(262, 136), (300, 130), (340, 134), (380, 124), (410, 126), (430, 121), (450, 121), (480, 126), (530, 118),
             (580, 124), (618, 122)]
    g = P.L('ridge', FAR)
    g.line(ridge)
    # The cairn on the crest, tiny at this distance.
    g.line([(437, 91), (437.6, 87.6), (440, 86), (442.4, 87.6), (443, 91)])
    # The slide: the scar of the spring's fall, south of the Lamp.
    # The hills behind, dimmer; a few strokes of form on the Lamp's hill.
    bk = P.L('hills_far', DIM, 'fine')
    bk.line(spline([(262, 92), (296, 86), (330, 90), (360, 82), (392, 86)], step=6))
    bk.line(spline([(500, 84), (540, 78), (580, 84), (618, 80)], step=6))
    g2 = P.L('slide', DIM, 'fine')
    g2.lines([[(474, 101), (479, 108), (481, 116)], [(482, 101), (489, 110), (492, 118)], [(489, 101), (497, 109), (502, 117)]])
    sh = P.L('far_shore', SHORE)
    sh.line(shore)
    sh.line([(435.5, 121), (435.5, 118), (440, 116.6), (444.5, 118), (444.5, 121)])   # the hut and its lantern house
    # Water: rows by the far shore, by the point and under the sill; the middle left dark.
    wf = P.L('lake_far', LAKE_FAR, 'fine')

    def not_lamp(x, y, xe):
        return not (x < NX + 6 and xe > NX - 6)
    far_rows = water_rows(rng, 262, 618, 131, 152, 4, power=1.4, dash0=22, dash1=12, gap0=1.0, gap1=2.2)
    # Under the shore line only (it dips and rises).
    wf.lines([pl for pl in far_rows if pl[0][1] > 4 + max(y for x, y in shore if abs(x - pl[0][0]) < 40)])
    wl = P.L('lake', LAKE, 'fine' + (' drift 6 0 300' if drift else ''))
    near = water_rows(rng, 270, 600, 186, 208, 4, power=1.0, dash0=26, dash1=34, gap0=1.4, gap1=1.8)
    wl.lines(clip(near, [[(618, 184), (596, 186), (566, 191), (540, 197), (522, 202), (534, 205), (574, 203), (618, 200)]]))
    # The point at the right, low and near.
    pt = P.L('point', SHORE)
    pt.line(spline([(618, 184), (596, 186), (566, 191), (540, 197), (522, 202)], step=5) + [(534, 205), (574, 203), (618, 200)])
    pt.lines([[(560, 189), (559, 184)], [(574, 188), (575, 182.5)], [(588, 187), (586, 181)], [(600, 186), (601, 180.5)]])
    # Stars: a few bright, as crosses, and a scatter of dots.
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((330, 60, 1.8), (452, 56, 2.2), (560, 60, 1.6), (300, 86, 1.3), (520, 74, 1.2)):
        st.lines(star_cross(x, y, r))
    sd = P.L('stars_dim', STAR)
    sd.dots([(344, 76), (392, 64), (420, 84), (500, 68), (604, 76), (282, 70), (476, 86), (540, 52), (366, 54), (410, 60),
             (588, 54), (316, 76), (600, 86), (272, 94), (486, 60), (356, 88), (546, 84), (394, 80)])

    c = '' if lamp is True else f'if {cond}' if lamp == 'if' else None
    if c is not None:
        core = P.L('the_lamp', FLAME, ('flicker ' + c).strip())
        core.line(arc(NX, LAMP_Y, 1.2, n=6))
        fl = P.L('lamp_glow', GLOW, c)
        k = 1.5 if big else 1.0
        if big:
            core.line(arc(NX, LAMP_Y, 2.4, n=8))
        fl.lines(flare(NX, LAMP_Y, 9 * k, 4.5 * k))
        fl.lines(glow(NX, LAMP_Y, 20 * k, 4 * k, 2.0, hole=(NX - 9.5 * k, LAMP_Y - 3, NX + 9.5 * k, LAMP_Y + 3)))
        rd = P.L('lamp_road', FLAME if big else GLOW, ('flicker ' + c).strip())
        rd.lines(road(rng, NX, 127, 196, 2, 18 * k, 12 + 4 * big, wob=3.5, power=1.6))
    if cairn_light:
        core = P.L('lantern_light', FLAME, 'flicker')
        core.line(arc(NX, CAIRN_Y, 1.1, n=6))
        core.line(arc(NX, CAIRN_Y, 2.2, n=8))
        fl = P.L('lantern_glow', GLOW)
        fl.lines(flare(NX, CAIRN_Y, 11, 5))
        fl.lines(glow(NX, CAIRN_Y, 18, 3.6, 2.0, hole=(NX - 8, CAIRN_Y - 3, NX + 8, CAIRN_Y + 3)))
        # The line they make, down through the notch.
        P.L('the_line', CHALK, 'faint').line([(NX, 206), (NX, 126)])
    if small_light:
        core = P.L('lantern', (255, 200, 90), 'blink 40 10')
        core.line(arc(NX, CAIRN_Y, 0.8, n=6))
        P.L('lantern_glow', GLOW2).lines(flare(NX, CAIRN_Y, 4, 2))
    if teeth:
        t = P.L('teeth', CHALK, 'faint')
        t.lines([[(470, 168), (488, 164), (506, 168), (520, 165)], [(478, 174), (498, 171), (516, 175)],
                 [(486, 180), (506, 178), (522, 181)]])
    if ferry:
        ferry_far(P, rng, ferry)
    if tally:
        t = P.L('tally', CHALK, 'faint')
        t.lines([[(330, 218), (330, 224), (336, 224), (336, 218), (342, 218), (342, 224), (348, 224), (348, 218)],
                 [(326, 224), (352, 218)], [(362, 218), (362, 224), (368, 224), (368, 218)], [(440, 222), (470, 222)]])


def ferry_far(P, rng, kind):
    """The ferry far out on the lake, a mile off: a low hull, its mast and
    wheelhouse, its own light at the masthead."""
    if kind == 'two':
        x, y, heel, extra = 396, 168, 0, 'drift 30 0 900'
    elif kind == 'grounded':
        x, y, heel, extra = 500, 170, 0.12, ''
    else:
        x, y, heel, extra = 330, 160, 0, ''
    s = 1.0

    def p(px, py):
        # Heeled over: turned about the keel.
        return (x + (px * math.cos(heel) - py * math.sin(heel)) * s, y + (px * math.sin(heel) + py * math.cos(heel)) * s)
    h = P.L('ferry', (210, 200, 180), extra)
    h.line([p(-17, -4), p(-15, 0), p(14, 0), p(18, -5), p(-17, -4)])
    h.line([p(-6, -4), p(-6, -18)])
    h.line([p(6, -4), p(6, -9), p(14, -9), p(14, -4)])
    h.line([p(-6, -18), p(-15, -4)])
    li = P.L('ferry_light', (255, 200, 90), extra)
    li.line([p(-6, -20), p(-6, -20)])
    if kind == 'two':
        # Its wake on the line, under the lights.
        w = P.L('ferry_wake', LAKE, extra + ' fine')
        w.lines([[p(18, 2), p(30, 3)], [p(22, 4.5), p(40, 6)], [p(-20, 2), p(-30, 2.6)]])
    if kind == 'grounded':
        rd = P.L('ferry_light_road', GLOW2)
        rd.lines(road(rng, x - 6 * s - heel * 18, y + 4, y + 30, 2, 8, 6))


# What the opening picture leaves out: the room where the game starts, and
# where the player types the most, is redrawn every frame by the host
# (the phosphor's glow); the host's own budget there (the window test,
# PERFORMANCE.md R15) holds it to about 250 lines. The endings keep them.
LEAN = ('hills_far', 'slide', 'stonework', 'rope_twist', 'stars_dim', 'bell_light', 'joinery', 'lake', 'bell_shade')


def draw_chamber(P, lean=False, **view_args):
    bell(P)
    window(P)
    view(P, **view_args)
    rope(P)
    frame(P)
    floor(P)
    if lean:
        P.layers = [L for L in P.layers if L.name not in LEAN]
        # One line of shade on the bell's dark side, all the same.
        sh = P.L('bell_shade', BRONZE_D, 'fine')
        sh.line([(BX + r_at(y) * 0.8, y) for y in range(64, 124, 6)])
    return P
