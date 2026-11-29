"""The bell chamber, where the story starts (art/chamber.py draws it):
the Lamp, when it shows, under the flag far_lamp_shows."""

from art.lib import Pic
from art.chamber import draw_chamber

DROP = ('the_lamp', 'lamp_glow')


def draw():
    return draw_chamber(Pic(), cond='far_lamp_shows', lamp='if', drift=False, lean=True)
