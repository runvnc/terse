"""The ringers' oil can (at 520 238, standing on the floor by the window):
a squat can with a long spout and a handle over the top."""

from art.lib import Pic, spline

STONE = (160, 160, 165)


def draw():
    P = Pic(relative=True)
    c = P.L('can', STONE, 'bold')
    c.line(spline([(-8, 0), (-8.6, -4), (-8.6, -11), (-7, -14), ('c', -3, -15.4), (3, -15.4), ('c', 7, -14), (8.6, -11), (8.6, -4), (8, 0)]))
    c.line([(-8, 0), (8, 0)])
    c.line([(-2.4, -15.4), (-2.4, -17), (2.4, -17), (2.4, -15.4)])               # the filler cap
    c.line(spline([(7.6, -9), (11, -13), (14.4, -19), (16, -24)]))                # the spout
    c.line(spline([(8.4, -6.6), (12, -11.6), (15.4, -18.4), (16.8, -23.6)]))
    d = P.L('can_detail', (110, 110, 118), 'fine')
    d.line(spline([(-6, -14.6), (-4, -20), (0, -21.6), (4, -20), (6, -14.6)]))    # the handle
    d.lines([[(-8.4, -4), (8.4, -4)], [(4.2, -12), (4.4, -2)], [(6.2, -12), (6.4, -2)]])
    return P
