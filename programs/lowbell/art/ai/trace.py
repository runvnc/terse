"""Traces an AI redrawing of a Low Bell picture back into vector detail
(art/traced/<name>.json, which art/detail.py writes into the story).

    trace.py <lowbell dir> <name> <ai.png> <out.json> [options]
    trace.py --all                every picture in settings.json, from
                                  $LOWBELL_AI/<name>-ai.jpg (default
                                  ~/terse-notes/lowbell-fal), into art/traced/

Needs numpy, opencv-python-headless and scikit-image (a venv). The image
is the picture's own composition (redraw.py keeps it with a canny control
made from the picture's lines), 1920 x 768 or 1280 x 512. The steps:

  ink: a ridge filter (Sato, dark ridges at 1 to 2 px) with hysteresis
    (--lo/--hi percentiles): the centres of the drawn lines;
  dropped: ink within --near units of the picture's own lines (already
    drawn), near its hidden layers and its absent `if` layers (never give
    away what the beam reveals), in the --exclude boxes (units: what the
    model invented against the story), and on the things' figures
    (--drop-objects: the hand-drawn people stay as they are);
  skeleton -> paths (8-connected), joined where one runs straight on into
    another, Douglas-Peucker (--tol units); fragments under --minlen units,
    and strokes not --contrast grey levels darker than their surroundings
    (paper texture, a grey sky), dropped;
  each stroke takes the colour of the nearest thing drawn in the picture,
    and its layer's condition; thick ink a normal line at 95%, thin ink
    a fine line at 70% (never dimmer than the display shows a fine line);
  kept greedily, the long and dark first, with diminishing returns where
    much is kept already (cells of 32 units; --weight boxes boost or damp
    a region), until the list (16,384 bytes) or the ink cap less 5% is
    full, beside the picture's own worst (as story.py counts it).
"""
import argparse, json, math, os, sys
import numpy as np
import cv2
from skimage.morphology import skeletonize

ap = argparse.ArgumentParser()
if len(sys.argv) > 1 and sys.argv[1] == '--all':
    import subprocess
    here = os.path.dirname(os.path.abspath(__file__))
    lb = os.path.dirname(os.path.dirname(here))
    src = os.environ.get('LOWBELL_AI', os.path.expanduser('~/terse-notes/lowbell-fal'))
    cfg = json.load(open(os.path.join(here, 'settings.json')))
    for n in [k for k in cfg if not k.startswith('_')]:
        cmd = [sys.executable, os.path.abspath(__file__), lb, n, os.path.join(src, f'{n}-ai.jpg'),
               os.path.join(lb, 'art', 'traced', f'{n}.json')] + cfg['_common'] + cfg[n]
        subprocess.run(cmd, check=True)
    sys.exit(0)
ap.add_argument('lowbell'); ap.add_argument('name'); ap.add_argument('ai'); ap.add_argument('out')
ap.add_argument('--budget', type=int, default=0, help='list bytes (default: all the room the picture leaves)')
ap.add_argument('--exclude', action='append', default=[])
ap.add_argument('--flag', action='append', default=[])
ap.add_argument('--debug')
ap.add_argument('--drop-objects', action='store_true')
ap.add_argument('--weight', action='append', default=[])
ap.add_argument('--density', type=float, default=80)
ap.add_argument('--tol', type=float, default=0.7)
ap.add_argument('--contrast', type=float, default=22, help='grey levels a stroke is darker than its surroundings, at least')
ap.add_argument('--mode', default='ridge')
ap.add_argument('--lo', type=float, default=85)
ap.add_argument('--hi', type=float, default=96)
ap.add_argument('--region', action='append', default=[])
ap.add_argument('--block', type=int, default=17)
ap.add_argument('--c', type=float, default=9)
ap.add_argument('--near', type=float, default=2.2, help='units: ink this close to a drawn line is dropped')
ap.add_argument('--minlen', type=float, default=3.0)
ap.add_argument('--hatch-dim', type=float, default=0.7)
ap.add_argument('--contour-dim', type=float, default=0.95)
a = ap.parse_args()

sys.path.insert(0, a.lowbell)
import story as S
S.load([os.path.join(a.lowbell, 'story')])
flags = set(a.flag)
_im0 = cv2.imread(a.ai, cv2.IMREAD_GRAYSCALE)
PX = 3 if _im0.shape[1] >= 1900 else 2
W, H = 640 * PX, 256 * PX

# --- The picture's own elements -------------------------------------------------
elements = []   # dict(kind, name, colour, cond, obj, polylines in units)
if a.name in S.ST.rooms:
    art = S.ST.rooms[a.name].art
    for o in S.ST.obj_order:
        if o.loc and o.loc[0] == a.name and o.figure and o.at:
            for L in o.figure.layers:
                if L.cond and not S.cond_eval_static(L.cond[0], flags):
                    continue
                elements.append(dict(kind='obj', obj=o.id, at=o.at, colour=L.colour,
                                     pls=[[(x + o.at[0], y + o.at[1]) for x, y in p] for p, w in L.shapes]))
else:
    art = S.ST.pictures[a.name][1]
for L in art.layers:
    shown = not L.cond or S.cond_eval_static(L.cond[0], flags)
    kind = 'hidden' if L.hidden else ('cond' if L.cond else 'plain')
    if kind == 'cond' and not shown:
        kind = 'absent'
    col = tuple(c // 3 for c in L.colour) if L.faint else L.colour
    elements.append(dict(kind=kind, name=L.name, colour=col, cond=L.cond[0] if L.cond else None,
                         pls=[p for p, w in L.shapes], anim=L.anim[0]))

# Label map: nearest element for every pixel.
lab = np.zeros((H, W), np.int32)       # 0 none, i+1 element i
drawn = np.zeros((H, W), np.uint8)     # visible lines already in the picture
block = np.zeros((H, W), np.uint8)     # never trace here
for i, e in enumerate(elements):
    for p in e['pls']:
        pts = np.array([[x * PX, y * PX] for x, y in p], np.int32).reshape(-1, 1, 2)
        if len(p) == 1:
            cv2.circle(lab, tuple(pts[0, 0]), 2, i + 1, -1)
        else:
            cv2.polylines(lab, [pts], False, i + 1, 3)
        if e['kind'] in ('plain', 'cond', 'obj'):
            if len(p) == 1:
                cv2.circle(drawn, tuple(pts[0, 0]), 2, 255, -1)
            else:
                cv2.polylines(drawn, [pts], False, 255, 1)
        if e['kind'] in ('hidden', 'absent'):
            xs = [x for x, y in p]; ys = [y for x, y in p]
            pad = 8
            cv2.rectangle(block, (int((min(xs) - pad) * PX), int((min(ys) - pad) * PX)),
                          (int((max(xs) + pad) * PX), int((max(ys) + pad) * PX)), 255, -1)
for ex in a.exclude:
    x0, y0, x1, y1 = [float(v) for v in ex.split(',')]
    cv2.rectangle(block, (int(x0 * PX), int(y0 * PX)), (int(x1 * PX), int(y1 * PX)), 255, -1)
# Nearest label via distance transform on the label image.
inv = (lab == 0).astype(np.uint8)
dist, idx = cv2.distanceTransformWithLabels(inv, cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL)
ys_, xs_ = np.nonzero(lab)
lut = np.zeros(idx.max() + 1, np.int32)
# idx labels: each zero pixel of inv (a labelled pixel) gets its own label; map it back.
lab_at = np.zeros_like(idx)
lab_at[inv == 0] = idx[inv == 0]
lut[idx[inv == 0]] = lab[inv == 0]
nearest = lut[idx]
# Object figures own a region: their hull, grown 6 units.
objmask = {}
for i, e in enumerate(elements):
    if e['kind'] == 'obj':
        m = objmask.setdefault(e['obj'], np.zeros((H, W), np.uint8))
        pts = np.array([[x * PX, y * PX] for p in e['pls'] for x, y in p], np.int32)
        if len(pts) >= 3:
            cv2.fillPoly(m, [cv2.convexHull(pts)], 255)
for k in objmask:
    objmask[k] = cv2.dilate(objmask[k], np.ones((13, 13), np.uint8))

# --- Ink --------------------------------------------------------------------------
img = cv2.imread(a.ai, cv2.IMREAD_GRAYSCALE)
img = cv2.resize(_im0, (W, H), interpolation=cv2.INTER_AREA)
if a.mode == 'ridge':
    from skimage.filters import sato, apply_hysteresis_threshold
    r = sato(img.astype(np.float32) / 255, sigmas=[0.8, 1.5], black_ridges=True)
    lo, hi = np.percentile(r, a.lo), np.percentile(r, a.hi)
    ink = (apply_hysteresis_threshold(r, lo, hi) * 255).astype(np.uint8)
else:
    blur = cv2.GaussianBlur(img, (3, 3), 0)
    ink = cv2.adaptiveThreshold(blur, 255, cv2.ADAPTIVE_THRESH_MEAN_C, cv2.THRESH_BINARY_INV, a.block, a.c)
    ink = cv2.morphologyEx(ink, cv2.MORPH_OPEN, np.ones((2, 2), np.uint8))
for ex in a.region:
    # x0,y0,x1,y1,lo,hi: a region traced with its own thresholds (e.g. water: fainter strokes)
    x0, y0, x1, y1, lo_, hi_ = [float(v) for v in ex.split(',')]
    from skimage.filters import sato, apply_hysteresis_threshold
    sub = img[int(y0 * PX):int(y1 * PX), int(x0 * PX):int(x1 * PX)].astype(np.float32) / 255
    rr = sato(sub, sigmas=[0.8, 1.5], black_ridges=True)
    m = apply_hysteresis_threshold(rr, np.percentile(rr, lo_), np.percentile(rr, hi_))
    ink[int(y0 * PX):int(y1 * PX), int(x0 * PX):int(x1 * PX)] = (m * 255).astype(np.uint8)
near = cv2.dilate(drawn, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (int(a.near * PX * 2) | 1,) * 2))
ink[near > 0] = 0
ink[block > 0] = 0
ink[:3, :] = 0; ink[-3:, :] = 0; ink[:, :3] = 0; ink[:, -3:] = 0
bg = cv2.GaussianBlur(img.astype(np.float32), (0, 0), 3 * PX)
thick = cv2.distanceTransform(ink, cv2.DIST_L2, 3)
sk = skeletonize(ink > 0).astype(np.uint8)

# --- Skeleton to polylines --------------------------------------------------------
N8 = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
pad = np.pad(sk, 1)
deg = sum(np.roll(np.roll(pad, dy, 0), dx, 1) for dy, dx in N8)[1:-1, 1:-1] * sk
visited = np.zeros_like(sk, bool)
pix = set(zip(*np.nonzero(sk)))


def walk(start):
    path = [start]
    visited[start] = True
    cur = start
    while True:
        y, x = cur
        nxt = None
        for dy, dx in N8:
            q = (y + dy, x + dx)
            if q in pix and not visited[q]:
                nxt = q
                break
        if nxt is None:
            return path
        visited[nxt] = True
        path.append(nxt)
        cur = nxt
        if deg[nxt] > 2:
            return path


paths = []
ends = [p for p in pix if deg[p] == 1] + [p for p in pix if deg[p] > 2]
for p in ends:
    if not visited[p]:
        visited[p] = True
        # walk each branch from p
        y, x = p
        for dy, dx in N8:
            q = (y + dy, x + dx)
            if q in pix and not visited[q]:
                visited[p] = True
                br = walk(q)
                paths.append([p] + br)
for p in pix:
    if not visited[p]:
        paths.append(walk(p))


def dp(pts, tol):
    if len(pts) < 3:
        return pts
    a0, b0 = np.array(pts[0], float), np.array(pts[-1], float)
    d = b0 - a0
    n = math.hypot(*d)
    arr = np.array(pts, float)
    if n == 0:
        dists = np.hypot(*(arr - a0).T)
    else:
        dists = np.abs(d[0] * (arr[:, 1] - a0[1]) - d[1] * (arr[:, 0] - a0[0])) / n
    i = int(np.argmax(dists))
    if dists[i] > tol:
        return dp(pts[:i + 1], tol)[:-1] + dp(pts[i:], tol)
    return [pts[0], pts[-1]]


def join_paths(paths, reach=3, min_turn=150):
    """Paths meeting at a junction (ends within `reach` px) joined where one
    runs on straight into the other (the angle between them at least
    min_turn degrees): fewer, longer strokes, each a Move fewer in the list."""
    paths = [list(q) for q in paths if len(q) >= 2]
    alive = [True] * len(paths)

    def end_dir(q, at_end):
        a_ = q[-1] if at_end else q[0]
        b_ = q[-min(6, len(q))] if at_end else q[min(5, len(q) - 1)]
        d = (a_[0] - b_[0], a_[1] - b_[1])
        n = math.hypot(*d) or 1
        return (d[0] / n, d[1] / n)
    changed = True
    while changed:
        changed = False
        grid = {}
        for i, q in enumerate(paths):
            if not alive[i]:
                continue
            for at_end in (False, True):
                e = q[-1] if at_end else q[0]
                grid.setdefault((e[0] // reach, e[1] // reach), []).append((i, at_end))
        used = set()
        for key, lst in grid.items():
            cands = []
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    cands += grid.get((key[0] + dy, key[1] + dx), [])
            best = None
            for (i, ei) in lst:
                if i in used:
                    continue
                for (j, ej) in cands:
                    if j == i or j in used:
                        continue
                    pi, pj = paths[i][-1] if ei else paths[i][0], paths[j][-1] if ej else paths[j][0]
                    if abs(pi[0] - pj[0]) > reach or abs(pi[1] - pj[1]) > reach:
                        continue
                    di, dj = end_dir(paths[i], ei), end_dir(paths[j], ej)
                    cosang = di[0] * dj[0] + di[1] * dj[1]   # outgoing directions: straight on is -1
                    ang = math.degrees(math.acos(max(-1, min(1, cosang))))
                    if ang >= min_turn and (best is None or ang > best[0]):
                        best = (ang, i, ei, j, ej)
            if best:
                _, i, ei, j, ej = best
                a_ = paths[i] if ei else paths[i][::-1]
                b_ = paths[j][::-1] if ej else paths[j]
                paths[i] = a_ + b_
                alive[j] = False
                used.add(i); used.add(j)
                changed = True
    return [q for i, q in enumerate(paths) if alive[i]]


paths = join_paths(paths)
strokes = []
for p in paths:
    if len(p) < 2:
        continue
    units = [(x / PX + 0.5 / PX, y / PX + 0.5 / PX) for y, x in p]
    length = sum(math.hypot(b[0] - a_[0], b[1] - a_[1]) for a_, b in zip(units, units[1:]))
    if length < a.minlen:
        continue
    simp = dp(units, a.tol)
    ys = np.array([q[0] for q in p]); xs = np.array([q[1] for q in p])
    t = float(np.mean(thick[ys, xs]))
    darkness = 1.0 - float(np.mean(img[ys, xs])) / 255.0
    contrast = float(np.mean(bg[ys, xs] - img[ys, xs]))
    if contrast < a.contrast:
        continue
    owners = nearest[ys, xs]
    owner = int(np.bincount(owners).argmax()) - 1
    obj = None
    for k, m in objmask.items():
        if np.mean(m[ys, xs] > 0) > 0.5:
            obj = k
    if obj and a.drop_objects:
        continue
    strokes.append(dict(pts=simp, len=length, thick=t, dark=darkness, owner=owner, obj=obj))

# --- Classify, rank, budget -------------------------------------------------------
tvals = np.array([s['thick'] for s in strokes]) if strokes else np.array([1.0])
tcut = float(np.percentile(tvals, 60))
for s in strokes:
    s['contour'] = s['thick'] >= tcut and s['len'] > 6
    s['score'] = s['len'] * (1.6 if s['contour'] else 1.0) * (0.5 + s['dark'])


def cost(s):
    return 5 * max(2, len(s['pts']))


def ink_of(s):
    return S.shape_ink(s['pts'], 16 if s['contour'] else 10)


# The room the picture leaves: the list (16,384 bytes) and the ink cap less
# 5%, less the picture's own worst (as story.py counts it), less a margin
# for the layers' heads.
if a.budget <= 0:
    if a.name in S.ST.rooms:
        r = S.ST.rooms[a.name]
        base = S.list_bound(r.art) + 80
        base_ink = sum(S.shape_ink(p, L.width) for L in r.art.layers for p, w in L.shapes)
        base_ink += 2 * S.shape_ink([(320 + 44 * math.cos(k / 12 * 2 * math.pi), 128 + 44 * math.sin(k / 12 * 2 * math.pi)) for k in range(13)])
        base_ink += 2 * S.shape_ink([(320, 254), (0, 0)]) + S.shape_ink([(0, 0), (640, 0), (640, 256), (0, 256), (0, 0)])
        for o in S.ST.obj_order:
            if o.figure and ((o.loc and o.loc[0] == a.name) or o.portable):
                fi = sum(S.shape_ink(p, L.width) for L in o.figure.layers for p, w in L.shapes)
                if o.loc and o.loc[0] == a.name:
                    base += S.list_bound(o.figure)
                if not o.portable or True:
                    base_ink += fi if (not o.portable or True) else 0
    else:
        art_ = S.ST.pictures[a.name][1]
        base = S.list_bound(art_) + 40
        base_ink = sum(S.shape_ink(p, L.width) for L in art_.layers for p, w in L.shapes) + S.shape_ink([(0, 0), (640, 0), (640, 256), (0, 256), (0, 0)])
    a.budget = S.LIST_MAX - 1 - base - 400
    ink_budget = S.INK_DETAIL - base_ink - 4000
    print(f'{a.name}: list budget {a.budget} bytes (picture {base}), ink budget {ink_budget} ({100 * ink_budget / S.INK_CAP:.0f}% of the cap)')
else:
    ink_budget = 10 ** 9
used_ink = 0


# Greedy, with diminishing returns where much is kept already (cells of
# CELL units): detail spread over the picture, not spent on one texture.
# --weight x0,y0,x1,y1,f boosts (or damps) a region.
import heapq
CELL = 32
cell_len = {}
weights = [tuple(float(v) for v in w.split(',')) for w in a.weight]


def cell_of(s):
    xs = [p[0] for p in s['pts']]; ys = [p[1] for p in s['pts']]
    return (int((min(xs) + max(xs)) / 2 // CELL), int((min(ys) + max(ys)) / 2 // CELL))


def region_w(s):
    xs = [p[0] for p in s['pts']]; ys = [p[1] for p in s['pts']]
    cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    f = 1.0
    for x0, y0, x1, y1, w in weights:
        if x0 <= cx <= x1 and y0 <= cy <= y1:
            f *= w
    return f


def eff(s):
    return s['score'] * region_w(s) / (1 + cell_len.get(cell_of(s), 0) / a.density) / cost(s) ** 0.5


heap = [(-eff(s), i) for i, s in enumerate(strokes)]
heapq.heapify(heap)
kept, used = [], 0
while heap:
    negv, i = heapq.heappop(heap)
    s = strokes[i]
    v = eff(s)
    if v < -negv - 1e-9:
        heapq.heappush(heap, (-v, i))
        continue
    if v <= 0:
        break
    c = cost(s)
    ik = ink_of(s)
    if used + c > a.budget or used_ink + ik > ink_budget:
        continue
    kept.append(s)
    used += c
    used_ink += ik
    k = cell_of(s)
    cell_len[k] = cell_len.get(k, 0) + s['len']


def quant(col, f):
    # Dimmed, but never so dim that the phosphor display loses a fine line
    # (its brightest channel at least 120, or 150 for a contour).
    floor = 150 if f >= a.contour_dim else 120
    c = [v * f for v in col]
    m = max(c) or 1
    if m < floor:
        c = [v * floor / m for v in c]
    return tuple(int(min(255, round(v))) for v in c)


layers = {}
for s in kept:
    e = elements[s['owner']] if s['owner'] >= 0 else None
    base = e['colour'] if e else (150, 150, 150)
    if e and e['kind'] == 'obj':
        s['obj'] = e['obj']
    f = a.contour_dim if s['contour'] else a.hatch_dim
    col = quant(base, f)
    cond = None
    if e and e['kind'] == 'cond' and not s['obj']:
        cond = ' '.join(e['cond'])
    key = (col, s['contour'], s['obj'], cond)
    L = layers.setdefault(key, [])
    pts = s['pts']
    if s['obj']:
        at = [el['at'] for el in elements if el['kind'] == 'obj' and el['obj'] == s['obj']][0]
        pts = [(x - at[0], y - at[1]) for x, y in pts]
    L.append([[round(x * 2) / 2, round(y * 2) / 2] for x, y in pts])

out = []
for (col, contour, obj, cond), pls in sorted(layers.items(), key=lambda kv: (kv[0][2] or '', kv[0][3] or '', not kv[0][1])):
    out.append(dict(colour='%02x%02x%02x' % col, fine=not contour, obj=obj, cond=cond, lines=pls))
json.dump(dict(name=a.name, bytes=used, strokes=len(kept), of=len(strokes), layers=out), open(a.out, 'w'))
print(f'{a.name}: {len(kept)} of {len(strokes)} strokes, {used} bytes, {sum(len(s["pts"]) - 1 for s in kept)} segments, {len(out)} layers')

if a.debug:
    dbg = np.full((H, W, 3), 0, np.uint8)
    for (col, contour, obj, cond), pls in layers.items():
        at = (0, 0)
        if obj:
            at = [el['at'] for el in elements if el['kind'] == 'obj' and el['obj'] == obj][0]
        for p in pls:
            pts = np.array([[(x + at[0]) * PX, (y + at[1]) * PX] for x, y in p], np.int32).reshape(-1, 1, 2)
            cv2.polylines(dbg, [pts], False, col[::-1], 1, cv2.LINE_AA)
    dbg[drawn > 0] = (90, 90, 90)
    cv2.imwrite(a.debug, dbg)
