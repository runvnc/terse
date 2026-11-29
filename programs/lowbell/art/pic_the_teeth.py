"""Over the Teeth: halfway, the town small over the stern, the water
folding over itself as if something lay just under it (the gravel the
lantern shows is the story's `reveal` layer, kept)."""

import random

from art.lib import Pic, spline
from art.crossing import boat, oars_and_hands, town, water, stars, LAKE, LAKE_FAR


def folds(rng, n, box, avoid):
    out = []
    x0, y0, x1, y1 = box
    while len(out) < n * 2:
        x, y = rng.uniform(x0, x1), rng.uniform(y0, y1)
        if any(a <= x <= c and b <= y <= d for a, b, c, d in avoid):
            continue
        w = rng.uniform(16, 30) * (0.6 + (y - y0) / (y1 - y0))
        d = rng.choice((-1, 1))
        # A ridge of water rolling over: a long rise, a short curl back.
        out.append(spline([(x, y), (x + w * 0.4 * d, y - 2.6), (x + w * 0.8 * d, y - 2), (x + w * d, y + 0.4), (x + w * 0.9 * d, y + 2)]))
        out.append(spline([(x + w * 0.2 * d, y + 3), (x + w * 0.55 * d, y + 1.6), (x + w * 0.8 * d, y + 3.2)]))
    return out


def draw():
    rng = random.Random(33)
    P = Pic()
    town(P, rng, 316, 126, 0.62)
    oars_and_hands(P, sweep=0.06)
    boat(P)
    water(P, rng, 126, near=False, rows_far=4)
    avoid = [(186, 196, 454, 256), (460, 196, 616, 252), (0, 210, 120, 236), (520, 210, 640, 236)]
    P.L('folds', LAKE, 'drift 4 0 120').lines(folds(rng, 9, (10, 150, 600, 236), avoid))
    P.L('swirl', LAKE_FAR, 'fine').lines(folds(rng, 6, (20, 140, 620, 190), avoid))
    stars(P, [(90, 50, 1.6), (520, 36, 1.8)], [(200, 30), (330, 20), (420, 60), (600, 40), (40, 90), (280, 70)])
    return P
