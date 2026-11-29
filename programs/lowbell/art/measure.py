#!/usr/bin/env python3
"""What each picture asks of the vector display, walked in the engine's
order (lowbell.c scene_build: the picture's detail if it has one, the
frame and the status rule, the beam, the figures of the things in the
place, the place's layers), with the engine's and the device's limits
applied:

  - the list: vlist in lowbell.c, 16,383 bytes and an End; a command that
    does not fit is not written, nor anything after it;
  - the ink cap: 230,400 square units (SPEC §vector.ink-cap).

  python3 art/measure.py [--flag F ...] [NAME ...]

Per picture: segments (all, and the picture's own art), list bytes, ink
(and its share of the cap; art%: the picture's own art), its art in the ROM, and the first layer cut if any. The beam is
counted at its longest (a ray across the whole picture); the figures are
those that start in the place. --flag sets a condition (as story.py
--draw); without it, layers with `if` count as shown (the most a place
can draw).
"""

import argparse
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import story as S  # noqa: E402

LIST_MAX = 16383
INK_CAP = 230400
BEAM_R = 44


def beam_items():
    out = []
    out.append(([(320 + BEAM_R * math.cos(a / 12 * 2 * math.pi), 128 + BEAM_R * math.sin(a / 12 * 2 * math.pi)) for a in range(13)], (90, 75, 40), 16, 'beam'))
    for i in range(2):
        out.append(([(320, 254), (0 + i, 0)], (45, 38, 20), 16, 'beam'))
    return out


def walk(items):
    bytes_ = 5 + 5 * 5 + 5          # colour, the frame (a move and 4 lines), the rule
    ink = S.shape_ink([(2, 1), (638, 1), (638, 255), (2, 255), (2, 1)]) + S.shape_ink([(2, 273), (638, 273)])
    col, width, pen = None, 16, None
    segs = 0
    cut = None
    drawn_bytes = drawn_ink = None
    for pts, c, w, layer in items:
        if c != col:
            bytes_ += 5
            col = c
        if w != width:
            bytes_ += 2
            width = w
        if len(pts) == 1:
            pts = pts * 2
        for a, b in zip(pts, pts[1:]):
            if a != pen:
                bytes_ += 5
            bytes_ += 5
            pen = b
            si = S.shape_ink([a, b], w)
            ink += si
            segs += 1
            if cut is None and (bytes_ > LIST_MAX or ink > INK_CAP):
                cut = (layer, 'bytes' if bytes_ > LIST_MAX else 'ink')
                drawn_bytes, drawn_ink = min(bytes_, LIST_MAX), ink - si
    return dict(segs=segs, bytes=bytes_ + 1, ink=ink, cut=cut)


def art_items(art, ox, oy, flags):
    out = []
    rom = 1
    for L in art.layers:
        # Listed layers: a 5-byte command a point; hidden: 3 bytes a point.
        rom += 32 + sum(3 * len(p) + 1 if L.hidden else 5 * max(2, len(p)) for p, w in L.shapes)
        if L.cond and flags is not None and not S.cond_eval_static(L.cond[0], flags):
            continue
        col = tuple(c // 3 for c in L.colour) if L.faint else L.colour
        for pts, w in L.shapes:
            out.append(([(x + ox, y + oy) for x, y in pts], col, L.width, L.name))
    return out, rom


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('names', nargs='*')
    ap.add_argument('--flag', action='append')
    ap.add_argument('--no-detail', action='store_true', help='leave out the details (as without their blobs)')
    a = ap.parse_args()
    S.load([os.path.join(os.path.dirname(HERE), 'story')])
    flags = set(a.flag) if a.flag else None
    names = a.names or [r.id for r in S.ST.room_order] + list(S.ST.pictures)
    print(f'{"picture":16} {"segs":>5} {"art":>5} {"bytes":>6} {"ink":>7} {"ink%":>5} {"art%":>5} {"ROM":>6}  cut')
    tot_rom = 0
    for n in names:
        items = []
        det = S.ST.details.get(n)
        if det and not a.no_detail and not (n in S.ST.rooms and S.ST.rooms[n].dark):
            items += art_items(det[0], 0, 0, flags)[0]
        if n in S.ST.rooms:
            r = S.ST.rooms[n]
            items += beam_items()
            for o in S.ST.obj_order:
                if o.loc and o.loc[0] == n and o.figure and o.at:
                    items += art_items(o.figure, o.at[0], o.at[1], flags)[0]
            art, rom = art_items(r.art, 0, 0, flags) if r.art else ([], 0)
        else:
            art, rom = art_items(S.ST.pictures[n][1], 0, 0, flags)
        own = sum(max(1, len(p) - 1) for p, c, w, l in art)
        own_ink = sum(S.shape_ink(p, w) for p, c, w, l in art)
        st = walk(items + art)
        tot_rom += rom
        cut = f'{st["cut"][1]} at layer {st["cut"][0]}' if st['cut'] else '-'
        print(f'{n:16} {st["segs"]:5} {own:5} {st["bytes"]:6} {st["ink"]:7} {100 * st["ink"] / INK_CAP:4.0f}% {100 * own_ink / INK_CAP:4.0f}% {rom:6}  {cut}')
    print(f'art of these pictures in the ROM: {tot_rom} bytes')


if __name__ == '__main__':
    main()
