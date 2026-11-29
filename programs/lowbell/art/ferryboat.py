"""The ferry seen from the quay: broad and low, bow at the left, a raked
stem, a bulwark with its rail and stanchions, the rubbing strake and two
strakes of planking, the winter's cargo under canvas with lashings, a
stubby mast with a derrick, the wheelhouse aft, and its two lamps."""

from art.lib import spline, arc, glow, clip, flare, rect_poly

PLANK = (170, 130, 80)
OAK = (118, 90, 56)
OAK_D = (84, 64, 42)
SAIL = (210, 200, 180)
SAIL_D = (130, 124, 112)
FLAME = (255, 190, 60)
GLOW = (150, 104, 32)
AMBER_D = (150, 100, 40)
STONE = (150, 150, 150)
DIM = (70, 70, 80)


def ferry_side(P, rng, x0=372, deck=146, quay=190, cut=()):
    x1 = 640
    rail = deck - 6
    sheer = spline([(x0 + 1, rail - 6), (x0 + 16, rail - 1.4), (x0 + 40, rail), (x1, rail + 0.5)], step=6)
    stem = spline([(x0 + 1, rail - 6), (x0 + 3, rail + 8), (x0 + 9, rail + 26), (x0 + 18, quay)], step=4)

    # The lamps first (the brightest), then the hull.
    bow_lamp = (x0 + 12, rail - 19)
    stern_lamp = (630, 96)
    lam = P.L('ferry_lights', FLAME, 'flicker')
    for x, y in (bow_lamp, stern_lamp):
        lam.line(spline([(x, y + 2), (x - 1.2, y), (x, y - 2.4), (x + 1.2, y), (x, y + 2)]))
    lg = P.L('ferry_glow', GLOW, 'fine')
    for x, y in (bow_lamp, stern_lamp):
        lg.lines(flare(x, y, 7, 3)[2:])
        lg.lines(glow(x, y, 15, 9, 2.6, hole=(x - 4, y - 5, x + 4, y + 5)))

    h = P.L('ferry', PLANK, 'bold')
    h.line(stem)
    h.line(sheer)
    h.line([(x0 + 1, rail - 6), (x0 - 1, rail - 8)])                       # the stem head
    hd = P.L('hull_planks', OAK)
    for d in (6, 9):
        h2 = [(x, y + d) for x, y in sheer]
        hd.line(clip([h2], [[(x0 - 10, rail - 20)] + stem + [(x0 - 10, quay)]])[0] if clip([h2], [[(x0 - 10, rail - 20)] + stem + [(x0 - 10, quay)]]) else h2)
    hf = P.L('hull_strakes', OAK_D, 'fine')
    for d in (22, 34):
        h2 = [(x, y + d) for x, y in sheer]
        hf.lines(clip([h2], [[(x0 - 10, rail - 20)] + stem + [(x0 - 10, quay + 4)]]))
    hd.line(arc(x0 + 17, rail + 12, 2.2, n=8))                              # the hawse

    # The bulwark's rail and stanchions.
    bw = P.L('bulwark', OAK)
    bw.line([(x0 + 14, rail - 4), (x1, rail - 4)])
    for x in range(x0 + 30, x1, 26):
        bw.line([(x, rail - 4), (x, rail)])
    # Staffs for the lamps.
    bw.lines([[(bow_lamp[0], rail - 3), (bow_lamp[0], bow_lamp[1] + 4)], [(stern_lamp[0], 140), (stern_lamp[0], stern_lamp[1] + 4)]])
    lh = P.L('lamp_cases', STONE)
    for x, y in (bow_lamp, stern_lamp):
        lh.line([(x - 3, y + 4), (x - 3, y - 3), (x, y - 5.4), (x + 3, y - 3), (x + 3, y + 4), (x - 3, y + 4)])

    # The cargo: canvas over crates and sacks, lashed.
    cargo_l = []
    cv = P.L('cargo', SAIL_D)
    canvas1 = spline([(x0 + 28, rail - 4), (x0 + 31, rail - 13), (x0 + 40, rail - 18), (x0 + 50, rail - 17), (x0 + 60, rail - 23),
                      (x0 + 76, rail - 24), (x0 + 88, rail - 20), (x0 + 100, rail - 21), (x0 + 108, rail - 14), (x0 + 112, rail - 4)])
    crates = [[(x0 + 116, rail - 4), (x0 + 116, rail - 24), (x0 + 150, rail - 24), (x0 + 150, rail - 4)],
              [(x0 + 150, rail - 4), (x0 + 150, rail - 16), (x0 + 178, rail - 16), (x0 + 178, rail - 4)],
              [(x0 + 120, rail - 24), (x0 + 120, rail - 34), (x0 + 142, rail - 34), (x0 + 142, rail - 24)]]
    cargo_l += [canvas1] + crates
    cv.lines(clip(cargo_l, cut) if cut else cargo_l)
    la = P.L('lashings', OAK, 'fine')
    lash = [[(x0 + 40, rail - 4), (x0 + 56, rail - 21)], [(x0 + 56, rail - 21), (x0 + 74, rail - 4)],
            [(x0 + 80, rail - 22.4), (x0 + 100, rail - 4)], [(x0 + 116, rail - 14), (x0 + 150, rail - 14)],
            [(x0 + 131, rail - 34), (x0 + 131, rail - 4)]]
    # Folds in the canvas.
    lash += [spline([(x0 + 46, rail - 16), (x0 + 50, rail - 10), (x0 + 50, rail - 6)]), spline([(x0 + 90, rail - 19), (x0 + 94, rail - 10)])]
    la.lines(clip(lash, cut) if cut else lash)

    # The wheelhouse aft.
    wx0, wx1, wtop = 560, 616, rail - 36
    wh = P.L('wheelhouse', PLANK)
    wh.line([(wx0, rail - 4), (wx0, wtop), (wx1, wtop), (wx1, rail - 4)])
    wh.line(spline([(wx0 - 6, wtop + 1), (588, wtop - 3), (wx1 + 6, wtop + 1)]))
    wh.line([(604, wtop - 2), (604, wtop - 14), (608, wtop - 14), (608, wtop - 2.4)])
    ww = P.L('wheelhouse_windows', AMBER_D)
    for x in (566, 582, 598):
        ww.line([(x, wtop + 6), (x + 12, wtop + 6), (x + 12, wtop + 17), (x, wtop + 17), (x, wtop + 6)])
    sm = P.L('ferry_smoke', DIM, 'fine')
    sm.lines([spline([(606, wtop - 16), (603, wtop - 22), (607, wtop - 28), (604, wtop - 36)])])

    # The mast, its derrick and stays.
    mx = x0 + 98
    rg = P.L('rigging', OAK)
    rig = [[(mx, rail - 4), (mx, 40)], [(mx - 1.6, rail - 4), (mx - 1, 44)],
           [(mx, 46), (x0 + 1, rail - 7)], [(mx, 44), (wx0 + 4, wtop - 2)]]
    rg.lines(clip(rig, cut) if cut else rig)
    rg.line([(mx - 4, 41), (mx + 4, 41)])
