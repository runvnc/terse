"""West Water: the first stretch, the town still near over the stern,
its lights and their roads; your hands on the oars (art/crossing.py)."""

import random

from art.lib import Pic
from art.crossing import boat, oars_and_hands, town, water, stars


def draw():
    rng = random.Random(21)
    P = Pic()
    town(P, rng, 316, 124, 1.0)
    oars_and_hands(P)
    boat(P)
    water(P, rng, 124)
    stars(P, [(130, 40, 1.8), (480, 30, 2), (590, 60, 1.4)], [(60, 30), (220, 24), (400, 40), (540, 20), (30, 70), (620, 90), (250, 60)])
    return P
