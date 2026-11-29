"""The people of Low Bell as figures: each a function giving its lines in
three weights, drawn 100 units tall (feet at y 0, the head's top near
-100), x to the right; place() puts them in a picture, scaled, mirrored,
clipped.

Every figure is a contour with weight (shoulders, the line of the back,
the coat), a head with a profile or a turned cap, hands where they are
doing something, a few interior lines (lapel, apron, cuff, fold) and a
little hatching on the side away from the light."""

from art.lib import spline, arc, strokes, xfs, clip

SKIN = (232, 206, 176)
CLOTH = (196, 196, 204)
DETAIL = (150, 146, 150)
SHADE = (96, 92, 100)


def place(P, name, fig, x, y, s, flip=False, colours=None, cut=None, weight=('bold', '', 'fine')):
    """Puts a figure into picture P: (contour, skin, detail, shade) lines
    scaled by s at (x, y); `cut` polygons hide what is behind something."""
    cols = colours or {}
    parts = [('', cols.get('cloth', CLOTH), weight[0]), ('_face', cols.get('skin', SKIN), weight[0]),
             ('_detail', cols.get('detail', DETAIL), weight[1]), ('_shade', cols.get('shade', SHADE), weight[2])]
    for (suffix, col, w), pls in zip(parts, fig):
        pls = xfs(pls, x, y, s, flip=flip)
        if cut:
            pls = clip(pls, cut)
        if pls:
            P.L(name + suffix, col, w).lines(pls)


def tolly(whistle=True):
    """Tolly the ferryman: broad, a knitted cap, a short double-breasted
    jacket with the collar up, boots; facing left, his near hand on his
    hip, the other reaching out right to a lashing at chest height."""
    cap = [spline([(-8.6, -88.4), (-1, -89.4), (6.6, -89.8)]),
           spline([(-8.6, -88.4), (-8.4, -92), (-6.4, -97), (-1, -100), (4, -98.8), (6.6, -94), (6.6, -89.8)])]
    face = [spline([(-8.4, -88.2), (-9.6, -86), ('c', -9.4, -84.8), (-11.6, -82.2), ('c', -9.8, -81.4), (-10.2, -79.6),
                    (-9.2, -77), (-6, -75.4), (-2, -76), (2.4, -78.6), (4.4, -82)]),
            spline([(6.4, -89.6), (6.8, -85), (5.6, -79)])]
    body = [
        # Collar and shoulders.
        spline([(-6, -74.6), (-2, -72), (4, -72.8), (8, -76)]),
        spline([(-6, -74.6), (-12, -73), (-16.4, -69.4), (-18.4, -63), (-20.6, -55), (-22, -48.4), (-18.4, -44.6), (-13.6, -43.4)]),
        spline([(-14.2, -60), (-15.6, -52.4), (-16.8, -49.4), (-15, -47.2), (-13, -46.4)]),
        spline([(8, -76), (14, -73.6), (18.4, -69.6), (25, -66.4), (32, -63.4)]),
        spline([(13, -62.4), (22, -60.4), (31, -59.4)]),
        # The jacket's sides and hem.
        spline([(-14.2, -60), (-13.6, -50), (-13.2, -43), (-13, -38)]),
        spline([(13, -62.4), (12.6, -50), (12.2, -38)]),
        spline([(-13, -38), (-6, -36.6), (0, -36.4), (12.2, -38)]),
        # Legs, boots.
        spline([(-12.6, -38), (-14, -21), (-15, -5)]),
        spline([(-3.4, -36.6), (-6, -21), (-8.6, -5)]),
        [(-15, -5), (-21.4, -1.6), (-21.4, 0), (-8.6, 0), (-8.6, -5), (-15, -5)],
        spline([(-0.4, -36.6), (2, -21), (3.6, -5)]),
        spline([(12, -38), (12.4, -21), (11, -5)]),
        [(3.6, -5), (1, -1.6), (1, 0), (12.6, 0), (11, -5), (3.6, -5)],
    ]
    hands = [spline([(-13.6, -43.4), (-11.6, -43.2), (-11, -45.6), (-13, -46.4)]),
             spline([(31, -59.4), (33.6, -58.6), (35.4, -60.6), (34.6, -63.4), (32, -63.4)])]
    detail = [
        spline([(-2, -72), (-2.6, -55), (-3, -37)]),                     # the jacket's opening
        spline([(-6, -74.6), (-4.2, -68), (-1.4, -64)]),                 # lapel
        spline([(4, -72.8), (1.6, -67), (-1.4, -64)]),
        [(-8.4, -91.2), (6.6, -92.6)],                                  # the cap's turn-up
        [(-13.4, -41), (12.4, -41)],                                    # belt line under the jacket
        spline([(-20.6, -51), (-18.6, -50)]),                           # the fold at the elbow
        [(-4.4, -62), (-4.4, -62)], [(-4.6, -54), (-4.6, -54)], [(0.6, -62), (0.6, -62)], [(0.4, -54), (0.4, -54)],
        spline([(-7.6, -83.2), (-6, -83.4)]),                           # the eye
        spline([(2.8, -84), (3.8, -82.6), (3.2, -81)]),                 # the ear
    ]
    if whistle:
        detail.append(arc(-10.9, -79.9, 0.7, 0.7, 0, 360, n=6))
    shade = (strokes([(2, -70), (12.6, -70), (12.4, -40), (1, -38.6)], 60, 2.4, shorten=0.5)
             + strokes([(-1, -35), (2, -21), (3.4, -6), (-8.2, -6), (-6, -21), (-3, -35)], 60, 2.6, shorten=0.5)
             + strokes([(-6, -76), (2, -78.6), (4.6, -76), (-2, -73)], 0, 1.6))
    return body + hands + cap, face, detail, shade


def mott():
    """Mott the publican: a big man in a leather apron, bent forward with
    both hands on a cask, rolling it to the right."""
    head = [spline([(16.6, -88.6), (18.6, -95), (23, -98.2), (28.4, -97), (31.4, -93), ('c', 32.6, -89.4), (35.2, -85.6),
                    ('c', 32.8, -84.6), (33.2, -82.6), (31.6, -80), (27.4, -78.4), (24, -77.6)]),
            spline([(16.6, -88.6), (16.4, -84.4), (14.6, -82)])]
    body = [
        # The back, over the shoulders down to the seat.
        spline([(14.6, -82), (6, -79), (-2, -73.4), (-9, -65), (-14, -55), (-16, -46), (-15, -38)]),
        # The rear leg, the boot.
        spline([(-15, -38), (-18, -22), (-21, -6)]),
        spline([(-7, -36), (-11, -20), (-13.4, -5.4)]),
        [(-21, -6), (-23.6, -1.4), (-23.6, 0), (-12.6, 0), (-13.4, -5.4)],
        # The front leg, bent at the knee.
        spline([(-3, -42), (3, -36), (9.6, -31), (9.4, -20), (8.6, -6)]),
        spline([(-5, -36), (1, -29.6), (3.4, -20), (2.8, -6)]),
        [(2.8, -6), (2.2, 0), (15.4, 0), (15.4, -1.6), (8.6, -6)],
        # The chest and the belly under the apron.
        spline([(24, -77.6), (21, -73), (17.4, -66), (13.6, -58)]),
        # The near arm, down to the cask.
        spline([(11, -81), (19.4, -72), (26.4, -61), (31.4, -51), (34, -43)]),
        spline([(7, -71), (13.6, -61), (20.4, -52), (27.6, -43.4)]),
        # The far arm, behind: its shoulder and forearm to the far hand.
        spline([(23, -76), (30, -66), (36.6, -54), (40.4, -41.6)]),
    ]
    hands = [spline([(27.6, -43.4), (28.6, -39.8), (32, -38.6), (35.6, -39.4), (34, -43)]),
             spline([(39, -38.6), (40.4, -41.6), (44, -41.4), (45.6, -38.4)])]
    detail = [
        # The apron: its bib, the waist string, its fall to below the knee.
        spline([(19.6, -74), (15, -64), (12.6, -58)]),
        [(-12.6, -58), (12.6, -57)],
        spline([(12.6, -57), (17, -50), (18.4, -40), (18.4, -28), (18, -22)]),
        spline([(18, -22), (10, -22.6), (1, -25)]),
        # The rolled sleeve at the elbow (red to the elbows).
        spline([(18.6, -60.6), (21.6, -63), (24.6, -61.4)]),
        spline([(22.4, -77.6), (23.8, -80)]),                            # jowl
        spline([(26.8, -90), (28.6, -90.4)]),                            # the eye
        spline([(20, -91), (21.4, -89.2), (20.8, -87)]),                 # the ear
        spline([(18.4, -93.6), (17.4, -90), (17.6, -87)]),               # the fringe of hair
    ]
    shade = (strokes([(13, -58), (-4, -44), (-2, -40), (12.4, -44)], 55, 2.4, shorten=0.5)
             + strokes([(-6.6, -35), (-10.6, -20), (-13, -6), (-20, -6), (-17.6, -22), (-14.6, -38)], 55, 2.6, shorten=0.4)
             + strokes([(13, -57), (16.6, -26), (9, -24), (12, -56)], 55, 2.6, shorten=0.4))
    return body + hands, head, detail, shade


def townsman(pointing=False, shawl=False):
    """A figure come out of a door in the night, looking up at the
    tower: standing, the head tipped back, in a long coat (or a shawl
    and skirt); one arm raised and pointing, or both hands in front.
    Facing right."""
    head = [spline([(-3, -88), (-1, -95), (4, -98), (9, -96.6), ('c', 11, -93), (13.6, -92), ('c', 11.4, -90), (11.6, -88),
                    (9, -86), (5, -85.4)])]
    if shawl:
        body = [spline([(-4, -86), (-12, -78), (-15, -62), (-14, -46), (-17, -24), (-20, -4), (-18, 0)]) + [(14, 0)]
                + spline([(14, 0), (16, -4), (13, -24), (10, -46), (12, -62), (8, -78), (5, -85.4)]),
                spline([(-3, -88), (-6, -96), (-1, -101), (6, -100.6), (10, -97)])]
    else:
        body = [spline([(-3, -86), (-10, -80), (-13, -66), (-13, -46), (-14, -28), (-14, -10)]) + [(12, -10)]
                + spline([(12, -10), (12, -28), (11, -46), (11, -66), (9, -80), (5, -85.4)]),
                spline([(-8, -10), (-8, -2), (-12, 0), (-2, 0), (-2, -10)]), spline([(3, -10), (3, -2), (2, 0), (12, 0), (8, -2), (8, -10)])]
    if pointing:
        arm = [spline([(8, -78), (16, -86), (24, -98), (28, -106)]), spline([(10, -72), (19, -82), (26, -94), (30, -104)]),
               [(28, -106), (31, -110)]]
    else:
        arm = [spline([(8, -78), (11, -66), (8, -54), (2, -50)]), spline([(-6, -76), (-8, -62), (-4, -52), (2, -50)])]
    detail = [[(1, -84), (2, -60), (2, -30)], [(7, -93), (9, -93.4)]]
    shade = strokes([(-12, -70), (-4, -70), (-4, -14), (-13, -14)], 60, 4, shorten=0.5)
    return body + arm, head, detail, shade


def cask(cx, cy, r):
    """A cask on its side, end on: the chime, the head inside it, the hoop."""
    return [arc(cx, cy, r, r, 0, 360, n=16), arc(cx, cy, r * 0.8, r * 0.8, 0, 360, n=14)], \
           [[(cx - r * 0.55, cy - r * 0.3), (cx + r * 0.55, cy - r * 0.3)], [(cx - r * 0.6, cy + r * 0.2), (cx + r * 0.6, cy + r * 0.2)], [(cx + r * 0.2, cy - r * 0.05)]]
