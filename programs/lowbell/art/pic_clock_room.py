"""The Clock Room (dark: seen only in the lantern's beam): the striking
train in its oak frame, the great toothed wheel with its lifting pins,
the barrel with the weight's chain, the crank, the release lever over the
wheel, the candle case under the lever; the ladder and the bell rope.
The detail is in the mechanism, where the beam goes; the walls are a few
boards. The layers that change (the chain and weight, the cords, the
candles and flames) are the story's, kept."""

TILE = True  # dark: drawn only in the beam, so split by place (make.py)

import math

from art.lib import Pic, spline, arc, strokes

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
OAK_D = (84, 64, 42)
BRONZE = (196, 146, 72)
BRONZE_D = (130, 96, 48)
STONE = (150, 150, 150)
IRON = (130, 130, 140)

WC = (220, 130)


def gear(cx, cy, r, teeth, depth):
    pts = []
    for i in range(teeth):
        a0 = 2 * math.pi * i / teeth
        for f, rr in ((0.0, r - depth), (0.18, r), (0.5, r), (0.68, r - depth)):
            a = a0 + f * 2 * math.pi / teeth
            pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    return pts + [pts[0]]


def draw():
    P = Pic()
    # The wheel: teeth, rim, spokes, hub; the lifting pins on its face.
    w = P.L('wheel', BRONZE, 'bold')
    # The rim and its teeth, one stroke a tooth (cheaper to clip in the
    # beam than a toothed outline).
    w.line(arc(WC[0], WC[1], 62, n=28))
    for k in range(30):
        a = 2 * math.pi * k / 30
        w.line([(WC[0] + 62 * math.cos(a), WC[1] + 62 * math.sin(a)), (WC[0] + 67 * math.cos(a), WC[1] + 67 * math.sin(a))])
    wd = P.L('wheel_detail', BRONZE)
    wd.line(arc(WC[0], WC[1], 52, n=24))
    wd.line(arc(WC[0], WC[1], 9, n=12))
    wd.line(arc(WC[0], WC[1], 4, n=8))
    for k in range(6):
        a = math.radians(15 + k * 60)
        ca, sa = math.cos(a), math.sin(a)
        for d in (-2.4, 2.4):
            wd.line([(WC[0] + 9 * ca - d * sa, WC[1] + 9 * sa + d * ca), (WC[0] + 50 * ca - d * sa, WC[1] + 50 * sa + d * ca)])
    pins = P.L('pins', STONE)
    for k in range(10):
        a = math.radians(k * 36)
        pins.dots([(WC[0] + 44 * math.cos(a), WC[1] + 44 * math.sin(a))])
    # The frame the train stands in.
    f = P.L('trainframe', OAK)
    f.lines([[(144, 52), (300, 52)], [(144, 58), (300, 58)], [(148, 52), (148, 214)], [(154, 58), (154, 214)],
             [(144, 214), (300, 214)], [(144, 220), (300, 220)], [(296, 58), (296, 100)], [(296, 150), (296, 214)],
             [(207, 30), (207, 52)], [(213, 30), (213, 52)]])
    f.dots([(151, 55), (151, 217), (298, 55), (298, 217)])
    # The barrel, wound with the weight's line; the ratchet; the crank.
    b = P.L('barrel', PLANK)
    b.line([(300, 104), (370, 104), (370, 144), (300, 144), (300, 104)])
    b.lines([[(300, 98), (300, 150)], [(370, 98), (370, 150)]])
    b.line(gear(306, 124, 14, 12, 2.4))
    bw = P.L('barrel_line', OAK, 'fine')
    for x in range(310, 368, 7):
        bw.line([(x, 104), (x + 5, 144)])
    c = P.L('crank', IRON)
    c.line([(370, 124), (392, 124), (392, 150)])
    c.line([(389, 150), (395, 150), (395, 160), (389, 160), (389, 150)])
    c.line(arc(370, 124, 3, n=8))
    # The lever over the wheel, its pivot and the detent on the pins.
    lv = P.L('lever', IRON, 'bold')
    lv.line([(210, 66), (300, 52), (310, 54)])
    lv.line(arc(210, 66, 3, n=8))
    lv.line([(232, 62.5), (234, 72)])
    # The candle case under the lever.
    cs = P.L('case', STONE)
    cs.line([(290, 76), (324, 76), (324, 96), (290, 96), (290, 76)])
    cs.lines([[(290, 80), (324, 80)], [(294, 96), (294, 100), (320, 100), (320, 96)]])
    cs.dots([(298, 88), (306, 88), (314, 88)])
    # The ladder; the bell rope through the room.
    l = P.L('ladder', PLANK)
    l.lines([[(500, 30), (500, 246)], [(540, 30), (540, 246)]])
    for y in (60, 100, 140, 180, 220):
        l.line([(500, y), (540, y)])
    l.line([(490, 30), (496, 20), (544, 20), (550, 30)])
    r = P.L('rope', PLANK)
    r.lines([[(458, 30), (458, 246)], [(462, 30), (462, 246)], [(453, 32), (467, 32)], [(453, 244), (467, 244)]])
    # The room: a box of boards seen from the hatch.
    wl = P.L('walls', OAK)
    wl.lines([[(0, 30), (640, 30)], [(0, 246), (640, 246)], [(40, 30), (40, 246)], [(600, 30), (600, 246)],
              [(0, 6), (40, 30)], [(640, 6), (600, 30)]])
    bd = P.L('boarding', OAK_D, 'fine')
    bd.lines([[(70, 30), (70, 246)], [(104, 30), (104, 246)], [(420, 30), (420, 246)], [(570, 30), (570, 246)],
              [(120, 246), (108, 256)], [(230, 246), (228, 256)], [(360, 246), (364, 256)], [(480, 246), (490, 256)]])
    return P
