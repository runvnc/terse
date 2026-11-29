"""East Water: deep again, the town a scatter of sparks over the stern,
the tower a dark peg among them (art/crossing.py)."""

import random

from art.lib import Pic
from art.crossing import boat, oars_and_hands, town, water, stars


def draw():
    rng = random.Random(44)
    P = Pic()
    town(P, rng, 316, 128, 0.36, lights_only=True)
    oars_and_hands(P, sweep=-0.05)
    boat(P)
    water(P, rng, 128, rows_far=3)
    stars(P, [(120, 40, 1.8), (440, 26, 2), (580, 66, 1.6), (250, 80, 1.2)],
          [(60, 24), (200, 50), (340, 30), (520, 46), (30, 100), (610, 100), (380, 70), (160, 90), (480, 92)])
    return P
