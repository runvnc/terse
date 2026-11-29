"""The Ferry: on the deck, the rail running across with the far shore
beyond it, the cargo lashed under canvas, the stubby mast; aft at the
right the wheelhouse with its chart pinned on the table, the wheel, and
the lamp swinging over them. Tolly (fig_tolly.py) at the lashings of the
casks; the deckhand (fig_deckhand.py) draped over the rail."""

import random

from art.lib import Pic, spline, arc, glow, flare, strokes, clip, water_rows, star_cross, rect_poly

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
OAK_D = (84, 64, 42)
SAIL = (210, 200, 180)
SAIL_D = (140, 132, 118)
BRONZE = (196, 146, 72)
STONE = (150, 150, 150)
FAR = (96, 96, 106)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
AMBER_D = (150, 100, 40)
LAKE = (60, 120, 210)
LAKE_FAR = (34, 68, 122)
STAR = (140, 140, 168)

# Where Tolly and the deckhand stand (their figures): nothing behind them is drawn.
TOLLY = [(400, 108), (430, 108), (452, 140), (452, 150), (432, 150), (432, 198), (398, 198)]
BOY = [(102, 106), (138, 106), (138, 168), (102, 168)]


def draw():
    rng = random.Random(8)
    P = Pic()
    # The lamp in the wheelhouse, its glow; the chart under it.
    lp = P.L('lamp', FLAME, 'flicker')
    lp.line(spline([(520, 79), (518.8, 76.6), (520, 73.6), (521.2, 76.6), (520, 79)]))
    lh = P.L('lamp_hanger', STONE)
    lh.lines([[(520, 60), (520, 68)], [(515, 70), (517, 82), (523, 82), (525, 70), (515, 70)], [(514, 70), (520, 66), (526, 70)]])
    g = P.L('lamp_glow', GLOW, 'fine')
    g.lines(glow(520, 78, 26, 20, 3, hole=(511, 64, 529, 86)))
    g.lines([[(492, 148), (548, 148)], [(496, 145), (544, 145)]])
    ch = P.L('chart', SAIL)
    ch.line([(490, 150), (550, 150), (550, 170), (490, 170), (490, 150)])
    cd = P.L('chart_detail', SAIL_D, 'fine')
    cd.lines([spline([(494, 160), (506, 156), (520, 158), (534, 155), (546, 158)]), [(498, 154), (540, 166)],
              [(520, 162), (526, 166), (532, 162)]])

    # The wheelhouse: its walls, roof, window, door; the wheel.
    wh = P.L('wheelhouse', PLANK, 'bold')
    wh.line([(470, 200), (470, 60), (620, 60), (620, 200)])
    wh.line([(462, 60), (545, 38), (628, 60), (462, 60)])
    wd = P.L('wheelhouse_detail', PLANK)
    wd.line([(490, 80), (530, 80), (530, 110), (490, 110), (490, 80)])
    wd.lines([[(510, 80), (510, 110)], [(496, 200), (496, 172), (554, 172), (554, 200)], [(470, 140), (620, 140)]])
    wp = P.L('wheelhouse_planks', OAK_D, 'fine')
    for y in range(68, 200, 12):
        wp.lines(clip([[(472, y), (618, y)]], [rect_poly(488, 78, 44, 34), rect_poly(488, 148, 64, 24), rect_poly(494, 170, 62, 30),
                                                rect_poly(572, 112, 36, 36)]))
    wl = P.L('wheel', BRONZE, 'bold')
    wl.line(arc(590, 130, 14, n=20))
    wl.line(arc(590, 130, 3, n=8))
    wls = P.L('wheel_spokes', BRONZE)
    import math
    for k in range(8):
        a = math.radians(k * 45 + 10)
        wls.line([(590 + 3 * math.cos(a), 130 + 3 * math.sin(a)), (590 + 18.5 * math.cos(a), 130 + 18.5 * math.sin(a))])

    # Casks lashed by the wheelhouse (Tolly's hand is on the lashing).
    ck = P.L('casks', PLANK)
    for cx, cy in ((452, 186), (452, 166)):
        ck.line(spline([(cx - 9, cy + 9), (cx - 10.4, cy), (cx - 9, cy - 9)]) + [(cx + 9, cy - 9)] + spline([(cx + 9, cy - 9), (cx + 10.4, cy), (cx + 9, cy + 9)]) + [(cx - 9, cy + 9)])
        ck.lines([[(cx - 10, cy - 4), (cx + 10, cy - 4)], [(cx - 10, cy + 4), (cx + 10, cy + 4)]])
    la = P.L('lashings', OAK)
    la.lines([[(441, 146), (446, 200)], [(463, 146), (458, 200)], [(440, 146), (464, 146)]])

    # The cargo under canvas, lashed down.
    cv = P.L('cargo', SAIL_D)
    # Crates and sacks under canvas: a boxy load, its hem hanging in scallops.
    cv.line(spline([(152, 196), (152, 172), ('c', 156, 164), (200, 162), ('c', 206, 158), (206, 150), ('c', 210, 146), (300, 146),
                    ('c', 306, 150), (308, 160), (310, 196)]))
    cv.line(spline([(152, 196), (162, 199), (172, 195), (184, 199.6), (196, 195), (210, 199.6), (226, 195), (244, 199.6), (262, 195),
                    (280, 199.6), (296, 195), (310, 196)]))
    cv.line(spline([(318, 199), (318, 182), ('c', 322, 176), (378, 176), ('c', 382, 182), (382, 199)]))
    cv.line(spline([(318, 199), (330, 196), (344, 200), (358, 196), (370, 200), (382, 199)]))
    cv.lines([[(206, 162), (306, 162)], [(156, 172), (206, 172)]])
    cl = P.L('cargo_lashings', OAK, 'fine')
    cl.lines([[(170, 198), (170, 163), (206, 163)], [(240, 198), (240, 147)], [(276, 198), (276, 147)], [(206, 151), (306, 151)],
              [(334, 199), (334, 177)], [(364, 199), (364, 177)]])
    cl.lines([spline([(186, 176), (190, 186), (189, 196)]), spline([(222, 166), (226, 180), (224, 194)]), spline([(292, 166), (294, 184)])])
    # The rail across, its stanchions; the deck.
    rl = P.L('rail', PLANK, 'bold')
    rl.lines(clip([[(0, 120), (470, 120)]], [BOY]))
    rl2 = P.L('rail_detail', PLANK)
    rl2.lines(clip([[(0, 140), (470, 140)], [(0, 124), (470, 124)]], [BOY]))
    for x in (40, 90, 140, 190, 240, 290, 340, 390, 440):
        rl2.lines(clip([[(x, 124), (x, 140)]], [BOY]))
    dk = P.L('deck', OAK)
    dk.lines([[(0, 200), (470, 200)], [(0, 214), (640, 214)], [(0, 248), (640, 248)]])
    dp = P.L('deck_planks', OAK_D, 'fine')
    dp.lines([[(0, 224), (640, 224)], [(0, 236), (640, 236)], [(120, 214), (114, 256)], [(260, 214), (258, 256)], [(400, 214), (404, 256)], [(540, 214), (548, 256)]])
    # The mast and its stays.
    rg = P.L('rigging', OAK)
    rg.lines(clip([[(360, 200), (360, 10)], [(363, 200), (363, 12)], [(290, 120), (361, 14)], [(361, 14), (430, 120)]], [TOLLY]))
    rg.line([(354, 14), (368, 14)])
    # The far shore beyond the rail, the water, stars.
    fs = P.L('far_shore', FAR)
    fs.lines(clip([spline([(0, 96), (130, 94), (210, 88), (300, 92), (470, 94)], step=8)], [TOLLY, [(461, 0), (640, 0), (640, 100), (461, 100)]]))
    w = P.L('water', LAKE_FAR, 'fine')
    w.lines(clip(water_rows(rng, 0, 468, 100, 118, 4, power=1.4, dash0=26, dash1=34, gap0=1.0, gap1=1.6), [BOY, TOLLY]))
    st = P.L('stars', (220, 220, 235))
    for x, y, r in ((140, 40, 1.6), (300, 50, 1.4), (440, 30, 1.8)):
        st.lines(star_cross(x, y, r))
    P.L('stars_dim', STAR).dots([(60, 20), (200, 26), (250, 70), (80, 64), (400, 60), (20, 80)])
    return P
