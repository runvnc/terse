"""Ines Marl behind her counter (at 330 168; the counter's top edge is 10
units above that; drawn at 1.5 times the sizes written here). Past sixty, small, big hands, a man's jacket with the
sleeves turned back, hair pulled back to a knot. Three-quarter view,
facing left (toward the door) and down at the card of cord she is
winding. The counter lamp is at her left: her left side is lit, the
far side gets a few fine strokes."""

import math

from art.lib import Pic, spline, arc, strokes, rot, xfs


def bow(pls, a=-0.32, c=(0, -45), d=(-1.6, 1.8)):
    """The head bowed over the work: turned about the neck and brought forward."""
    return [[(q[0] + d[0], q[1] + d[1]) for q in (rot(p, a, c) for p in pl)] for pl in pls]

SKIN = (236, 214, 184)
COAT = (196, 196, 204)
HAIR = (210, 210, 220)
DETAIL = (150, 146, 150)
SHADE = (96, 92, 100)
CORD = (120, 150, 90)


def head():
    back = spline([(-6.5, -56), (-4, -59.5), (0.5, -60.6), (4.6, -58.6), (6.6, -54.6), (6.2, -51), (4.2, -48.4)])
    face = spline([(-6.5, -56), (-7.8, -54), (-8.1, -53), ('c', -7.7, -52), (-8.6, -50.8), ('c', -10, -49.4),
                   ('c', -8.7, -48.9), (-8.9, -47.9), (-8.4, -47.3), (-8.7, -46.6), (-8.1, -45.2), (-6.2, -44.3), (-3.6, -44.6)])
    jaw = spline([(-3.6, -44.6), (-1, -45.6), (1, -47.6)])
    bun = arc(8, -56.6, 2.3, 2.7, 0, 360, n=10)
    return [back, face, jaw, bun]


def head_detail():
    return [
        spline([(-7.2, -53.6), (-5.8, -54), (-4.4, -53.7)]),          # brow
        [(-6.6, -51.6), (-4.9, -51.9)],                               # lowered lid
        spline([(-6.9, -49.8), (-6.4, -48.4), (-6.6, -47.2)]),        # cheek fold
        spline([(1.2, -51.6), (2.3, -50.6), (2, -48.8), (1.1, -48.2)]),  # ear
        spline([(-6, -56.4), (-1, -58), (4, -57.6), (6.6, -56.6)]),   # hair drawn back
        spline([(-5.8, -55), (-2.6, -53.2), (0.4, -52.6), (1.6, -51.8)]),  # hairline over the temple
    ]


def body():
    collar = spline([(-4.8, -42.6), (-1.2, -40.6), (2.8, -41.4), (6.2, -44.6)])
    neck = [spline([(-4.2, -43.4), (-4, -42.4)]), spline([(3.4, -47.6), (4.6, -46), (5.6, -44.2)])]
    # Her left (near) shoulder and arm, bent, the forearm coming to the card.
    larm = spline([(-4.8, -42.6), (-9, -42), (-12.6, -40.4), (-14.6, -37.4), (-15.8, -32), (-16, -25.6),
                   (-14.8, -22), (-12, -18.6)])
    larm_in = spline([(-10.6, -33), (-11, -27.5), (-11.4, -24.6), (-9.6, -22), (-8.6, -20.8)])
    # Her right (far) shoulder and arm.
    rarm = spline([(6.2, -44.6), (9.6, -42.6), (11.8, -40.8), (13.4, -37.4), (14.3, -31), (13.9, -24.6), (11.6, -20.4), (6, -16.6)])
    rarm_in = spline([(9.4, -33), (9.6, -27), (8, -22.4), (4.4, -19.4)])
    # The jacket below the arms, down to the counter.
    sides = [spline([(-11.6, -18.4), (-11.4, -14), (-11.8, -6.7)]), spline([(10.4, -19.2), (10.6, -14), (11, -6.7)])]
    # Big hands round the card.
    lhand = spline([(-12, -18.2), (-10.6, -15), (-7.6, -13.4), (-5.6, -14.2), (-5.4, -16), ('c', -6.6, -16.6),
                    (-6.2, -19.4), (-7.8, -20.6), (-8.6, -20.6)])
    rhand = spline([(4.4, -19.4), (2.2, -20.6), (0.4, -19.6), ('c', 0, -17.8), (0.6, -15.6), (2.6, -14.6), (6, -16.4)])
    card = [(-5.6, -19.4), (0.2, -18.6), (0.2, -15), (-5.4, -15.6)]
    return [collar, larm, larm_in, rarm, rarm_in, lhand, rhand] + neck + sides + [card]


def detail():
    return [
        spline([(-4.8, -42.6), (-3, -37), (0.4, -31.4)]),             # lapels
        spline([(2.8, -41.4), (1.8, -36), (0.4, -31.4)]),
        spline([(0.4, -31.4), (0, -25), (-0.4, -21)]),               # the jacket's front edge
        [(-1.6, -42), (-0.4, -38.6), (1.2, -41.6)],                  # shirt at the neck
        # The sleeves turned back: a cuff on each forearm.
        spline([(-15.6, -23.4), (-13.4, -24.4), (-11, -23.6)]),
        spline([(-14.6, -21.2), (-12.4, -22.2), (-9.8, -21.6)]),
        spline([(13.6, -23.6), (11.4, -24), (8.6, -22)]),
        spline([(12.6, -21.4), (10.4, -21.8), (7.4, -20.2)]),
        spline([(-15.4, -28.5), (-14, -27.2)]),                      # folds at the elbows
        spline([(13.8, -28.5), (12.6, -27.4)]),
        # Knuckles of the near hand.
        spline([(-9.6, -15.2), (-8.6, -14.4), (-7.4, -14.4)]),
        [(0.4, -36), (0.4, -36)], [(0.2, -27), (0.2, -27)],          # buttons
    ]


def cord():
    # Cord wound on the card, and its tail running down to the counter.
    return [[(-5.2, -18.2), (-0.2, -17.6)], [(-5.2, -17), (-0.2, -16.6)], [(-5.0, -16), (-0.2, -15.6)],
            spline([(2.6, -14.8), (5, -12.4), (9, -8), (14, -6.8)])]


def shade():
    # The far side of the jacket and the far arm, away from the lamp.
    torso = [(1.6, -35), (8.8, -37), (9.2, -28), (7.6, -22.6), (2, -21.4)]
    s = strokes(torso, 62, 2.4, shorten=0.5)
    sleeve = strokes([(10.2, -38), (13, -37), (14, -30), (13.4, -25.4), (10.6, -26)], 62, 2.4, shorten=0.4)
    below = strokes([(1.6, -19.6), (10.4, -18.6), (10.8, -7), (2, -7)], 62, 2.6, shorten=0.4)
    return s + sleeve + below


SCALE = 1.5


def big(pls):
    """Drawn at 1.5 times the sizes above, standing on the same point."""
    return xfs(pls, 0, 0, SCALE, sy=SCALE)


def draw():
    P = Pic(relative=True)
    P.L('ines', COAT, 'bold').lines(big(body()))
    P.L('ines_face', SKIN, 'bold').lines(big(bow(head())))
    P.L('ines_hair', HAIR).lines(big(bow(head_detail())))
    P.L('ines_jacket', DETAIL).lines(big(detail()))
    P.L('ines_cord', CORD).lines(big(cord()))
    P.L('ines_shade', SHADE, 'fine').lines(big(shade()))
    return P
