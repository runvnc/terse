"""Your storm lantern (drawn where it is set down; its point is the foot):
the base, the glass with its guards, the hood and the bail handle, the
flame inside when lit."""

from art.lib import Pic, spline, arc

DROP = ("flame",)

AMBER = (210, 160, 80)
IRON = (150, 140, 120)


def draw():
    P = Pic(relative=True)
    b = P.L('body', AMBER, 'bold')
    b.line([(-6, 0), (6, 0), (6, -3), (-6, -3), (-6, 0)])
    b.line(spline([(-4.6, -3), (-5.6, -7), (-5, -11), (-3.6, -13)]))
    b.line(spline([(4.6, -3), (5.6, -7), (5, -11), (3.6, -13)]))
    b.line([(-5, -13), (5, -13), (3, -16), (-3, -16), (-5, -13)])
    g = P.L('guards', IRON, 'fine')
    g.lines([[(-2, -3), (-2.4, -13)], [(2, -3), (2.4, -13)], [(-5.4, -8), (5.4, -8)]])
    g.line(spline([(-6, -2), (-7, -12), (0, -21), (7, -12), (6, -2)]))
    f = P.L('flame', (255, 190, 60), 'flicker if on lantern')
    f.line(spline([(0, -5), (-1.2, -7.4), (0, -10.6), (1.2, -7.4), (0, -5)]))
    return P
