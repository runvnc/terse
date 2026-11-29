"""Grounded: the opening picture (art/chamber.py), the one Lamp lit, and
the ferry stopped on the Teeth, heeled, its own light held still over
the water."""

from art.lib import Pic
from art.chamber import draw_chamber


def draw():
    return draw_chamber(Pic(), lamp=True, ferry='grounded', teeth=True, tally=True, drift=False)
