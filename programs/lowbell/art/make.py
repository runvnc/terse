#!/usr/bin/env python3
"""Writes Low Bell's drawn pictures into the story.

Each picture is drawn by a module here: art/pic_<place or ending>.py for
a place's `art` or an ending's `picture`, art/fig_<object>.py for a
thing's or a person's `figure`. Its draw() returns the layers, most
important first. This script puts them into story/*.story in place:

  - the layers that do something are kept as they are, first: one with
    `hidden` or `reveal` always, one with `if` unless the module's DROP
    names it (it redraws it, under the same condition);
  - then a line `# drawn by art/<module>.py ...` and the module's layers.

Run again, it replaces what follows that line. So the story stays the
one source the game is built from, and a picture's drawing is changed in
its module, never by hand in the story.

  python3 art/make.py                    every module
  python3 art/make.py quay ines         some (pic_quay.py, fig_ines.py)
"""

import importlib
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, ROOT)

MARK = '# drawn by art/'


def find_block(lines, kind, name):
    """(first line of the block's layers, end, layer indent)."""
    n = len(lines)
    heads = {'pic': [rf'^room {name}\b', rf'^picture {name}\s*$'], 'fig': [rf'^(object|npc) {name}\b']}[kind]
    for i, l in enumerate(lines):
        if not any(re.match(h, l) for h in heads):
            continue
        if l.startswith('picture '):
            k = i + 1
            while k < n and (not lines[k].strip() or lines[k][0].isspace()):
                k += 1
            while lines[k - 1].strip() == '':
                k -= 1
            return i + 1, k, 4
        want = 'art' if kind == 'pic' else 'figure'
        for j in range(i + 1, n):
            if re.match(r'^\S', lines[j]) and not lines[j].startswith('#'):
                return None
            if lines[j].strip() == want:
                ind = len(lines[j]) - len(lines[j].lstrip())
                k = j + 1
                while k < n and (not lines[k].strip() or len(lines[k]) - len(lines[k].lstrip()) > ind):
                    k += 1
                while lines[k - 1].strip() == '':
                    k -= 1
                return j + 1, k, ind + 2
    return None


def split_layers(block):
    layers = []
    for l in block:
        if l.strip().startswith(MARK):
            break
        if l.strip().startswith('layer '):
            layers.append([l])
        elif layers and not l.strip().startswith('#'):
            layers[-1].append(l)
    return layers


def functional(head):
    return bool(re.search(r'\s(if|hidden|reveal)\s', head + ' '))


def merge(pic):
    """Layers drawn alike (the same colour, weight and animation) made one,
    where the first of them stands: every change of colour or width is a
    command in the list, and a host draws a picture in fewer, longer runs
    the fewer changes it has."""
    out, seen = [], {}
    for L in pic.layers:
        key = (L.colour, L.extra)
        if key in seen:
            seen[key].shapes += L.shapes
        else:
            seen[key] = L
            out.append(L)
    pic.layers = out


def tile(pic, tw=200, th=128):
    """A dark place's layers split by where their shapes lie, into tiles
    of tw x th units: the engine skips a layer whose box the beam misses,
    so a beam sweeping a dark place clips only the shapes near it. A
    module asks for it with TILE = True."""
    from art.lib import Layer
    out = []
    for L in pic.layers:
        if 'drift' in L.extra:
            out.append(L)
            continue
        groups = {}
        pieces = []
        for kind, pts in L.shapes:
            if kind == 'line' and len(pts) > 6:
                pieces += [(kind, pts[k:k + 6]) for k in range(0, len(pts) - 1, 5)]
            else:
                pieces.append((kind, pts))
        for kind, pts in pieces:
            xs = [p[0] for p in pts]
            ys = [p[1] for p in pts]
            key = (int((min(xs) + max(xs)) / 2 // tw), int((min(ys) + max(ys)) / 2 // th))
            groups.setdefault(key, []).append((kind, pts))
        for i, key in enumerate(sorted(groups)):
            n = Layer(L.name if i == 0 else f'{L.name}_{i}', L.colour, L.extra, L.relative)
            n.shapes = groups[key]
            out.append(n)
    pic.layers = out


def modules(only):
    out = []
    for f in sorted(os.listdir(HERE)):
        m = re.match(r'^(pic|fig)_(\w+)\.py$', f)
        if m and (not only or m.group(2) in only):
            out.append((m.group(1), m.group(2)))
    return out


def main(argv):
    only = set(argv)
    sdir = os.path.join(ROOT, 'story')
    files = sorted(f for f in os.listdir(sdir) if f.endswith('.story'))
    texts = {f: open(os.path.join(sdir, f), encoding='utf-8').read().split('\n') for f in files}
    done = []
    for kind, name in modules(only):
        mod = importlib.import_module(f'art.{kind}_{name}')
        pic = mod.draw()
        merge(pic)
        if getattr(mod, 'TILE', False):
            tile(pic)
        for f in files:
            lines = texts[f]
            b = find_block(lines, kind, name)
            if not b:
                continue
            s, e, ind = b
            drop = set(getattr(mod, 'DROP', ()))
            keep = [ly for ly in split_layers(lines[s:e]) if functional(ly[0]) and ly[0].split()[1] not in drop]
            new = [l for ly in keep for l in ly]
            new.append(' ' * ind + f'{MARK}{kind}_{name}.py (art/make.py): change it there')
            new += pic.text(ind).split('\n')
            texts[f] = lines[:s] + new + lines[e:]
            done.append(f'{name} ({pic.segments()} segments)')
            break
        else:
            print(f'make.py: no {"place or picture" if kind == "pic" else "object"} called {name}', file=sys.stderr)
            return 1
    for f in files:
        with open(os.path.join(sdir, f), 'w', encoding='utf-8', newline='\n') as fh:
            fh.write('\n'.join(texts[f]))
    print('drawn: ' + ', '.join(done), file=sys.stderr)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
