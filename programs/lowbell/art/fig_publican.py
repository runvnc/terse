"""Mott the publican on the quay (at 226 188, the quay's top at 190),
bent over a cask he is rolling down to the ferry (art/people.py)."""

from art.lib import Pic
from art.people import place, mott, cask

S = 0.56
APRON = {'cloth': (200, 196, 200), 'detail': (176, 128, 84), 'shade': (100, 90, 92)}


def draw():
    P = Pic(relative=True)
    place(P, 'mott', mott(), 0, 2, S, colours=APRON)
    c, d = cask(40 * S, 2 - 18 * S, 18 * S)
    P.L('cask', (170, 130, 80), 'bold').lines(c)
    P.L('cask_hoops', (118, 90, 56), 'fine').lines(d)
    return P
