"""One small light: the opening picture (art/chamber.py), the Lamp dark
and your lantern a small yellow light high on the hill, too faint to
steer by; the ferry turning back."""

from art.lib import Pic
from art.chamber import draw_chamber


def draw():
    return draw_chamber(Pic(), lamp=False, small_light=True, ferry='turning', tally=True, drift=False)
