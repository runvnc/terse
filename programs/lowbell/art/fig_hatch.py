"""The oil hatch (at 222 234), set low in the hut's wall: a square wooden
hatch in its stone lip, with a ring to pull."""

from art.lib import Pic, arc

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
IRON = (130, 130, 140)
STONE = (150, 150, 150)


def draw():
    P = Pic(relative=True)
    h = P.L('hatch', PLANK, 'bold')
    h.line([(-22, -12), (22, -12), (22, 12), (-22, 12), (-22, -12)])
    s = P.L('hatch_lip', STONE)
    s.line([(-26, -15), (26, -15), (26, 13), (-26, 13), (-26, -15)])
    p = P.L('hatch_planks', OAK, 'fine')
    p.lines([[(-22, -4), (22, -4)], [(-22, 4), (22, 4)]])
    r = P.L('hatch_ring', IRON)
    r.line(arc(0, 1.6, 3, 3.4, n=10))
    r.line([(0, -3), (0, -1.8)])
    return P
