"""Tolly on his deck (at 420 196), checking the lashings and whistling:
broad, a knitted cap, a short jacket, his near hand on his hip, the other
on the lashing of the casks beside him (art/people.py)."""

from art.lib import Pic
from art.people import place, tolly


def draw():
    P = Pic(relative=True)
    place(P, 'tolly', tolly(), 0, 0, 0.86)
    return P
