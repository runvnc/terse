"""Ines's skiff (at 400 220), pushed in among the reeds: a small clinker
skiff seen from the side, bow to the left, a raked transom, its strakes
(clinker laps), the oars shipped inside, the thole oarlocks."""

from art.lib import Pic, spline

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
TAR = (110, 100, 92)


def draw():
    P = Pic(relative=True)
    h = P.L('hull', TAR, 'bold')
    sheer = spline([(-52, -9), (-36, -4.6), (-10, -3), (20, -3.6), (46, -6), (54, -8)])
    keel = spline([(-52, -9), (-48, -2), (-38, 4), (-14, 6.4), (20, 6.4), (42, 5), ('c', 50, 4)])
    h.line(sheer)
    h.line(keel + [(54, -8)])
    s = P.L('strakes', OAK, 'fine')
    s.line(spline([(-49, -4), (-34, 0), (-10, 1.6), (20, 1.4), (48, -0.6)]))
    s.line(spline([(-44, 1), (-30, 3.6), (-10, 4.6), (20, 4.4), (46, 2.6)]))
    o = P.L('oars', PLANK)
    o.line([(-34, -8.6), (34, -15)])
    o.line([(-30, -6.6), (38, -12.6)])
    o.line([(34, -15), (44, -16.6), (46, -14.4), (38, -12.6)])
    o.lines([[(-14, -3.2), (-14, -6.6)], [(18, -3.6), (18, -7)]])
    return P
