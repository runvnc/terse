"""The deckhand (at 120 118, the rail's top at 120), seasick and draped
over the rail: seen from behind, his legs braced, his back bent over the
rail, his head and arms hanging down over the water side."""

from art.lib import Pic, spline, arc, strokes

CLOTH = (190, 190, 198)
SKIN = (200, 210, 170)          # green about the mouth
DETAIL = (140, 136, 140)
SHADE = (92, 88, 96)


def draw():
    P = Pic(relative=True)
    c = P.L('boy', CLOTH, 'bold')
    # Legs, braced apart, and boots.
    c.line(spline([(-10, 12), (-9.6, 26), (-11, 44)]))
    c.line(spline([(-1.6, 15), (-2.4, 28), (-3.4, 44)]))
    c.line(spline([(1.6, 15), (2.4, 28), (3.4, 44)]))
    c.line(spline([(10, 12), (9.6, 26), (11, 44)]))
    c.line([(-11, 44), (-13, 47), (-2.6, 47), (-3.4, 44)])
    c.line([(11, 44), (13, 47), (2.6, 47), (3.4, 44)])
    # The seat and the jacket, the back bent forward, the shoulders
    # hunched up round his ears, his elbows out on the rail.
    c.line(spline([(-10, 12), (-11, 6), (-11.6, 0), (-12, -5), ('c', -13, -8), (-20, -5.4), (-23, -2), ('c', -21.6, 1.6),
                   (-14, 1.2), (-12, -1)]))
    c.line(spline([(10, 12), (11, 6), (11.6, 0), (12, -5), ('c', 13, -8), (20, -5.4), (23, -2), ('c', 21.6, 1.6),
                   (14, 1.2), (12, -1)]))
    c.line(spline([(-10.6, 9), (-5, 10.6), (0, 11), (5, 10.6), (10.6, 9)]))
    c.line(spline([(-13, -8), (-9, -10.6), (-5.6, -10)]))
    c.line(spline([(13, -8), (9, -10.6), (5.6, -10)]))
    h = P.L('boy_face', SKIN, 'bold')
    # His head hanging forward between the shoulders: the cap's crown, an ear.
    h.line(spline([(-5.6, -10), (-6, -13.6), (-3, -16.4), (0, -17), (3, -16.4), (6, -13.6), (5.6, -10)]))
    d = P.L('boy_detail', DETAIL)
    d.lines([[(-6, -12.6), (6, -12.6)],                                                         # the cap's band
             spline([(-11, -3), (-6, -6), (-1, -7)]), spline([(11, -3), (6, -6), (1, -7)]),       # the shoulder blades
             [(0, -6), (0, 11)],                                                                # the back seam
             spline([(-21, -3), (-17.6, -2.4), (-15, -3.6)]), spline([(21, -3), (17.6, -2.4), (15, -3.6)])])   # the hands over the rail
    s = P.L('boy_shade', SHADE, 'fine')
    s.lines(strokes([(2, 12), (9.6, 12), (9.6, 40), (3, 40)], 60, 2.6, shorten=0.4))
    return P
