"""Ines Marl at the cairn (at 360 196), sitting on the right-hand edge of
the flat stone, getting her breath after the climb: a shawl over her
head and shoulders, her jacket buttoned to the throat, a long skirt, her
hands together in her lap, her hooded lantern on the stone beside her.
Three-quarter view, facing left, toward the chalk line and you."""

from art.lib import Pic, spline, arc, strokes

SKIN = (236, 214, 184)
SHAWL = (200, 196, 204)
DETAIL = (150, 146, 150)
SHADE = (96, 92, 100)
LANTERN = (170, 160, 150)
FLAME = (255, 190, 60)


def draw():
    P = Pic(relative=True)
    out = P.L('ines', SHAWL, 'bold')
    # The shawl over the head, falling to the shoulders and the back.
    out.line(spline([(-9.6, -38), (-11, -45), (-8, -51), (-2, -53), (3.6, -50.4), (6, -44), (7, -38), (10.6, -32), (13.6, -24),
                     (14.6, -16)]))
    # Her back, seated, slightly stooped, down to the stone.
    out.line(spline([(14.6, -16), (13, -8), (10, 0), (9, 3)]))
    # The front: the shawl's end hanging, the jacket to the lap.
    out.line(spline([(-8, -36), (-12.4, -31), (-15.6, -24), ('c', -17, -19), (-12.6, -20), (-11.6, -14), (-11, -7)]))
    # The skirt over the lap and the knees and down to the boots.
    out.line(spline([(-11, -7), (-22, -6), (-33, -4.6), ('c', -36.4, -2), (-37.4, 10), (-38.4, 24), (-39.6, 36), ('c', -40, 38.6),
                     (-27, 39.4), ('c', -18, 38.6), (-18.4, 24), (-17.6, 10), (-13, 4), (9, 3)]))
    # The boots under the hem.
    out.line([(-38, 39), (-43.6, 41.4), (-43.6, 42.4), (-33.6, 42.4), (-33.4, 39.4)])
    out.line([(-29, 39.4), (-31.6, 41.6), (-31.6, 42.4), (-22.6, 42.4), (-22.8, 39.2)])
    # The hands together in the lap.
    out.line(spline([(-15.6, -10.6), (-19.6, -10.4), (-21.6, -8), (-20, -5.6), (-15.6, -5.6), (-13.6, -7.6)]))
    face = P.L('ines_face', SKIN, 'bold')
    face.line(spline([(-8.8, -47.6), (-9.8, -45.6), ('c', -9.6, -44.6), (-11.8, -42.2), ('c', -10, -41.4), (-10.4, -39.8),
                      (-9.6, -37.6), (-7.4, -36.4), (-5, -36.6)]))
    det = P.L('ines_detail', DETAIL)
    det.lines([
        spline([(-8.8, -47.6), (-5.4, -48.6), (-1, -47.4), (2.6, -45)]),      # the shawl's edge round the face
        spline([(-5, -36.6), (-2.4, -38), (1, -40.4), (2.6, -45)]),
        [(-7.4, -44.6), (-5.8, -44.8)],                                      # the eye
        spline([(-7.4, -41.4), (-6.8, -39.6)]),                              # the fold by the mouth
        # The jacket buttoned to the throat under the shawl, the arm.
        spline([(-7.6, -33), (-8, -24), (-8.6, -14)]),
        [(-7.8, -29), (-7.8, -29)], [(-8.1, -23), (-8.1, -23)], [(-8.4, -17), (-8.4, -17)],
        spline([(4, -34), (5, -24), (2, -14), (-6, -10), (-13.6, -9)]),      # the near arm, its sleeve
        spline([(-33, -4.4), (-26, -1.6), (-18, -2)]),                       # the knee under the skirt
        spline([(-27, 4), (-29, 20), (-30, 36)]),                            # the skirt's fold between the knees
    ])
    sh = P.L('ines_shade', SHADE, 'fine')
    sh.lines(strokes([(4, -40), (9, -32), (12, -18), (10, -4), (3, -6), (5, -22)], 60, 2.4, shorten=0.4))
    sh.lines(strokes([(-16, 6), (-17, 36), (-25, 36), (-24, 8)], 60, 2.6, shorten=0.4))
    # The hooded lantern on the stone beside her.
    lt = P.L('lantern', LANTERN)
    lt.line([(15, 3), (15, -7), (24, -7), (24, 3), (15, 3)])
    lt.line([(14, -7), (16, -11), (23, -11), (25, -7)])
    lt.line(spline([(16.6, -11), (19.5, -16), (22.4, -11)]))
    fl = P.L('lantern_flame', (200, 140, 50), 'flicker')
    fl.line([(19.5, -1), (19.5, -4)])
    return P
