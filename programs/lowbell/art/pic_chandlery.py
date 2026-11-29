"""Marl's Chandlery: a narrow shop seen from the door, Ines behind the
counter (her figure is fig_ines.py), the counter lamp at the left the one
light. The board over her head says M. MARL, CHANDLER; the painted-out
words under it are the story's (a `reveal` layer, kept as it is)."""

import random

from art.lib import Pic, spline, arc, glow, strokes, lettering, text_width, clip, rect_poly, flare

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
DIM_OAK = (84, 64, 42)
GLASS = (200, 196, 184)
GLINT = (255, 236, 190)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
GLOW2 = (90, 62, 20)
CORD = (120, 150, 90)
PAINT = (150, 150, 150)

LAMP = (180, 139)


def chimney(x, y, h=24, w=7):
    """A lamp glass standing on a shelf at (x, y): a bulb and a neck."""
    return spline([(x - w * 0.35, y), (x - w * 0.55, y - h * 0.18), (x - w * 0.62, y - h * 0.38), (x - w * 0.3, y - h * 0.62),
                   (x - w * 0.24, y - h)]), spline([(x + w * 0.35, y), (x + w * 0.55, y - h * 0.18), (x + w * 0.62, y - h * 0.38),
                                                   (x + w * 0.3, y - h * 0.62), (x + w * 0.24, y - h)])


def coil(x, y, r, turns=3):
    """A coil of cord hanging from a peg at (x, y - r)."""
    out = [arc(x + i * 0.6, y + i * 1.6, r * 0.8 - i * 0.6, r - i * 0.5, 0, 360, n=12) for i in range(turns)]
    out.append([(x, y - r - 3), (x, y - r + 1)])
    out.append(spline([(x + 2, y + r - 1), (x + 3, y + r + 4), (x + 1, y + r + 8)]))   # a loose end
    return out


def draw():
    rng = random.Random(7)
    P = Pic()

    # The light first: the lamp, its glass and flame, and the glow.
    flame = P.L('lamp_flame', FLAME, 'flicker')
    flame.line(spline([(180, 143), (178.4, 140), (180, 135), (181.6, 140), (180, 143)]))
    lamp = P.L('lamp', GLASS, 'bold')
    lamp.lines([
        spline([(176.5, 131), (176, 134), (174.5, 138), (174, 141.5), (175.5, 144.5), (177, 146)]),     # the chimney
        spline([(183.5, 131), (184, 134), (185.5, 138), (186, 141.5), (184.5, 144.5), (183, 146)]),
        [(175.5, 146), (184.5, 146)],
        spline([(176, 146.5), (172, 149), (171, 153), (174, 156.5), (180, 157.5), (186, 156.5), (189, 153), (188, 149), (184, 146.5)]),  # the font
        [(177, 157.5), (175, 160.5), (185, 160.5), (183, 157.5)],                                       # the foot
    ])
    gl = P.L('lamp_glow', GLOW, 'fine')
    gl.lines(clip(glow(180, 140, 46, 26, 3.2, hole=(168, 126, 192, 162)), [rect_poly(116, 157.5, 430, 10)]))
    gl.lines(flare(180, 139, 12, 5)[2:])
    g2 = P.L('lamp_glow_far', GLOW2, 'fine')
    # Light thrown on the counter top, falling off to the right.
    for i, y in enumerate((160, 162.5, 165)):
        g2.line([(128 + i * 3, y), (236 - i * 14, y)])
    g2.lines([[(150, 108), (210, 108)], [(140, 116), (220, 116)]])

    # The counter: its top, front and panels.
    ctr = P.L('counter', PLANK, 'bold')
    ctr.line([(116, 166), (126, 158), (534, 158), (544, 166), (116, 166)])
    ctr.line([(116, 166), (116, 240)])
    ctr.line([(544, 166), (544, 240)])
    ctr.line([(116, 240), (544, 240)])
    panels = P.L('counter_panels', OAK)
    panels.line([(118, 176), (542, 176)])
    for x in (200, 290, 380, 470):
        panels.line([(x, 176), (x, 240)])

    # The box of hour candles on the counter, each candle banded.
    cb = P.L('candles', (225, 220, 205))
    cb.line([(420, 162), (420, 150), (460, 150), (460, 162), (420, 162)])
    cb.line([(420, 150), (424, 147), (464, 147), (464, 159), (460, 162)])
    for x in (426, 433, 440, 447, 454):
        cb.line([(x, 150), (x, 140), (x + 3, 140), (x + 3, 150)])
    bands = P.L('candle_bands', (200, 80, 60), 'fine')
    for x in (426, 433, 440, 447, 454):
        for y in (142.5, 145, 147.5):
            bands.line([(x, y), (x + 3, y)])

    # The board over the counter, its words.
    board = P.L('board', PLANK, 'bold')
    board.line([(230, 50), (410, 50), (410, 72), (230, 72), (230, 50)])
    words = P.L('board_words', PAINT)
    t = 'M. MARL, CHANDLER'
    h = 7
    words.lines(lettering(t, 320 - text_width(t, h) / 2, 54, h))

    # The room: the back wall's edges, the ceiling and floor running out.
    room = P.L('walls', PLANK)
    room.line([(0, 0), (108, 40.5), (532, 40.5), (640, 0)])
    room.line([(108, 40.5), (108, 210)])
    room.line([(532, 40.5), (532, 210)])
    room.line([(0, 256), (108, 210), (116, 210)])
    room.line([(544, 210), (532, 210), (640, 256)])
    beams = P.L('beams', OAK)
    beams.lines([[(30, 11), (610, 11)], [(36, 15), (604, 15)], [(68, 25), (572, 25)], [(72, 28.5), (568, 28.5)]])
    # The door in the left wall, the lane's lamplight beyond it.
    beams.line([(34, 238), (34, 70), (80, 82), (80, 222)])
    beams.line([(42, 236), (42, 76)])
    lane = P.L('lane_light', GLOW, 'flicker')
    lane.lines(flare(62, 120, 4, 2))
    lane2 = P.L('lane_glow', GLOW2, 'fine')
    lane2.lines([[(52, 128), (72, 128)], [(56, 132), (68, 132)], [(48, 210), (76, 206)]])

    # Shelves on the back wall, with their brackets.
    sh = P.L('shelves', PLANK)
    for x0, x1 in ((120, 300), (360, 520)):
        for y in (80, 130):
            sh.line([(x0, y), (x1, y)])
            sh.line([(x0, y + 2.5), (x1, y + 2.5)])
            for bx in (x0 + 8, x1 - 8):
                sh.line([(bx - 3, y + 2.5), (bx, y + 8), (bx + 3, y + 2.5)])

    # Lamp glasses on the top shelf (left), catching the light.
    gls = P.L('glasses', GLASS)
    for x in (140, 156, 172, 188, 204):
        gls.lines(chimney(x, 80, 22, 8))
    glint = P.L('glints', GLINT)
    for x in (140, 156, 172, 188, 204):
        glint.line([(x - 2.6, 72), (x - 2.6, 76)])
    # Coils of cord on pegs under the top shelf (left) and on the right wall.
    cords = P.L('cords', CORD)
    cords.lines(coil(226, 104, 11, 2))
    cords.lines(coil(254, 104, 11, 2))
    cords.lines(coil(280, 101, 8, 2))
    cords.lines(coil(556, 70, 12, 2))
    cords.lines(coil(586, 96, 9, 2))
    # Tins and jars on the other shelves.
    tins = P.L('tins', (160, 150, 130))
    for x in (130, 146, 162, 178):
        tins.line([(x, 130), (x, 118), (x + 12, 118), (x + 12, 130)])
        tins.line([(x, 121), (x + 12, 121)])
    for x in (200, 222, 244, 266):
        tins.line([(x, 130), (x, 122), (x + 4, 120), (x + 12, 120), (x + 16, 122), (x + 16, 130)])
    for x in (372, 396, 420):
        tins.line([(x, 130), (x, 112), (x + 16, 112), (x + 16, 130)])
        tins.line([(x + 3, 112), (x + 3, 108), (x + 13, 108), (x + 13, 112)])
    for x in (446, 476, 500):
        tins.line([(x, 80), (x, 62), (x + 3, 58), (x + 13, 58), (x + 16, 62), (x + 16, 80)])
    for x in (372, 396, 420):
        tins.line([(x, 80), (x + 2, 66), (x + 12, 66), (x + 14, 80)])
    for x in (454, 482):
        tins.line([(x, 130), (x, 116), (x + 18, 116), (x + 18, 130)])

    # The floor: a few boards running toward the door.
    fl = P.L('floor', DIM_OAK)
    fl.lines([[(40, 256), (116, 220)], [(170, 256), (182, 241)], [(290, 256), (292, 241)], [(410, 256), (402, 241)],
              [(520, 256), (500, 241)], [(620, 256), (544, 220)]])
    return P
