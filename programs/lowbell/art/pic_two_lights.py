"""The two-lights ending: the opening picture again (art/chamber.py),
the two lights stacked in the notch (the Lamp on the shore, your lantern
in the cairn on the hill above it), one road on the water under them,
and the ferry running down the line past the Teeth."""

from art.lib import Pic
from art.chamber import draw_chamber


def draw():
    return draw_chamber(Pic(), lamp=True, cairn_light=True, ferry='two', teeth=True, tally=True, big=True)
