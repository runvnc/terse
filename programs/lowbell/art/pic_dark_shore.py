"""The dark shore: the opening picture (art/chamber.py) with no light on
the far shore at all; only the ferry's own light, turned back, and the
gravel of the Teeth faint under the water."""

from art.lib import Pic
from art.chamber import draw_chamber


def draw():
    return draw_chamber(Pic(), lamp=False, ferry='turning', teeth=True, tally=True, drift=False)
