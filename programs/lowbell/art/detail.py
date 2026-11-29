#!/usr/bin/env python3
"""Writes the pictures' details (art/traced/<name>.json, made by
art/ai/trace.py from an AI redrawing of the picture) into
story/9-detail.story, one `detail <name>` block each (STORY.md "Detail").

    python3 art/detail.py

A traced file holds layers: a colour, fine or not, optionally the object
the layer is drawn on (its points relative to the object) or the condition
of the picture's layer it details, and polylines in the picture's units.
The story is still the one source the game is built from; the traced
files are this script's input, as the art modules are make.py's.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)


def fmt(v):
    return '%g' % v


def block(t):
    out = [f'detail {t["name"]}']
    for i, L in enumerate(t['layers']):
        head = f'  layer d{i + 1} colour {L["colour"]}'
        if L.get('fine'):
            head += ' fine'
        if L.get('obj'):
            head += f' on {L["obj"]}'
        if L.get('cond'):
            head += f' if {L["cond"]}'
        out.append(head)
        for pl in L['lines']:
            if len(pl) == 1:
                out.append('    dots ' + ' '.join(f'{fmt(x)} {fmt(y)}' for x, y in pl))
                continue
            k = 0
            while k < len(pl) - 1:
                chunk = pl[k:k + 255]
                out.append('    line ' + ' '.join(f'{fmt(x)} {fmt(y)}' for x, y in chunk))
                k += 254
    return '\n'.join(out)


def main():
    tdir = os.path.join(HERE, 'traced')
    names = sorted(f for f in os.listdir(tdir) if f.endswith('.json'))
    parts = ['# The pictures\' details, written by art/detail.py from art/traced/*.json:',
             '# change them there (or redraw with art/ai/), not here. Each is a blob of',
             '# its own, fetched with the game and drawn over the picture when it has',
             '# come (STORY.md "Detail").', '']
    for f in names:
        t = json.load(open(os.path.join(tdir, f)))
        parts.append(block(t))
        parts.append('')
    with open(os.path.join(ROOT, 'story', '9-detail.story'), 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('\n'.join(parts))
    print(f'detail.py: {len(names)} details written to story/9-detail.story', file=sys.stderr)


if __name__ == '__main__':
    main()
