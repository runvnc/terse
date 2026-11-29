# The tower: the bell chamber (where the story starts), the clock room
# with its old striking train, and the tower foot.

room bell_chamber "The Bell Chamber"
  description:
    The top of the tower, open to the cold on all four sides. The bell
    hangs in its oak frame, older than anything else in Low Bell, and its
    rope drops through a hole in the boards to the clock room below.

    The east window looks over the lake. Cut into its sill is the sighting
    notch the ringers use for the nine o'clock look. Through it, on the far
    shore, there should be a light.
  note if far_lamp_shows: Through the notch, on the far shore, the Far Lamp burns.
  note if not far_lamp_shows: Through the notch the far shore is one long black line.
  exit down clock_room
  exit east "It is a long way down to the churchyard."
  spot 250 238
  spot 520 238
  art
    layer tally colour chalk reveal tally_seen "Scratches come up out of the sill: tally marks in fives, hundreds of them, and a line cut from the notch to the far shore. Sight along both and they find the Lamp." at 440 220
      line 330 218 330 224 336 224 336 218 342 218 342 224 348 224 348 218
      line 326 224 352 218
      line 362 218 362 224 368 224 368 218
      line 440 222 470 222
    layer diagram colour chalk reveal frame_seen "Low on the frame post, in the slant of the beam, an old drawing stands out of the grain: a toothed wheel, a weight on a line, a lever over the wheel, and under the lever a little upright candle. Beside it, eleven short strokes." at 110 196
      circle 70 196 16
      line 100 168 100 220
      rect 94 220 12 14
      line 60 172 130 160
      line 120 162 120 176
      rect 116 176 8 18
      dots 140 182 146 182 152 182 158 182 164 182 170 182 140 198 146 198 152 198 158 198 164 198
    # drawn by art/pic_bell_chamber.py (art/make.py): change it there
    layer bell colour c49248 bold
      line 66 131 68.5 127.5 80 117.5 84.5 110 89 91 92 65 95.5 59.5 103 56.5 114 56 125 56.5 132.5 59.5 136 65 139 91 143.5 110 148 117.5 159.5 127.5 162 131
      line 66 131.5 68 133 77.5 135 100.5 136.5 140 136 150.5 135 160 133 162 131.5
    layer bell_bands colour c49248
      line 161 131.5 157.5 129.5 132 127 88 127.5 70.5 129.5 67 131.5
      line 92 66.5 108.5 69 119.5 69 136 66.5
      line 77 120 88 123 104.5 124 140 123 151 120
      line 103 56.5 103 52.5 106 50 109 52.5 109 56.5
      line 111 56.5 111 52.5 114 50 117 52.5 117 56.5
      line 119 56.5 119 52.5 122 50 125 52.5 125 56.5
      line 120 134.5 119.5 132.5 117 131.5 114.5 132.5 114.5 137 117 138 119.5 137 120 134.5
    layer window colour 969696 bold
      line 262 214 262 68 298 46 582 46 618 68 618 214
    layer window_stone colour 969696
      line 250 214 250 62 290 36 590 36 630 62 630 214
      line 250 62 262 68
      line 290 36 298 46
      line 590 36 582 46
      line 630 62 618 68
      line 232 214 640 214
      line 232 226 640 226
      line 434 214 440 206.5 446 214
      line 440 206.5 440 211
    layer ridge colour 60606a
      line 262 112 300 104 340 108 380 98 410 102 436 91 444 91 452 95 480 100 520 92 560 100 600 96 618 100
      line 437 91 437.5 87.5 440 86 442.5 87.5 443 91
    layer far_shore colour 787882
      line 262 136 300 130 340 134 380 124 410 126 430 121 450 121 480 126 530 118 580 124 618 122
      line 435.5 121 435.5 118 440 116.5 444.5 118 444.5 121
      line 618 184 581 188 549.5 194.5 522 202 534 205 618 200
      line 560 189 559 184
      line 574 188 575 182.5
      line 588 187 586 181
      line 600 186 601 180.5
    layer lake_far colour 22447a fine
      line 408 132 427 132
      line 455.5 132 480 132
      line 494.5 132 509 132
      line 523.5 132 548.5 132
      line 578.5 132 588 132
      line 385.5 136.5 396.5 136.5
      line 417 136.5 424.5 136.5
      line 451.5 136.5 466.5 136.5
      line 504.5 136.5 521 136.5
      line 553 136.5 569.5 136.5
      line 602 136.5 617.5 136.5
      line 277.5 142 299.5 142
      line 339 142 356.5 142
      line 379.5 142 389.5 142
      line 412 142 419.5 142
      line 456.5 142 469 142
      line 508.5 142 521 142
      line 564 142 583.5 142
      line 597.5 142 607 142
      line 268 148.5 286.5 148.5
      line 312 148.5 318 148.5
      line 350.5 148.5 366 148.5
      line 388 148.5 394.5 148.5
      line 418 148.5 436 148.5
      line 472 148.5 479 148.5
      line 500 148.5 506.5 148.5
      line 522 148.5 538 148.5
      line 556.5 148.5 569.5 148.5
      line 596.5 148.5 604 148.5
    layer stars colour dcdceb
      line 328 60 332 60
      line 330 58 330 62
      line 450 56 454 56
      line 452 54 452 58
      line 558.5 60 561.5 60
      line 560 58.5 560 61.5
      line 298.5 86 301.5 86
      line 300 84.5 300 87.5
      line 519 74 521 74
      line 520 73 520 75
    layer the_lamp colour ffbe3c flicker if far_lamp_shows
      line 441 116 440.5 115 439 116 439.5 117 441 116
    layer lamp_glow colour 966820 if far_lamp_shows
      line 431 116 449 116
      line 440 111 440 121
      line 437 113 443 119
      line 437 119 443 113
      line 422 115 430.5 115
      line 449.5 115 458 115
      line 422 117 430.5 117
      line 449.5 117 458 117
    layer lamp_road colour 966820 flicker if far_lamp_shows
      line 439.5 127 440.5 127
      line 438 128.5 441.5 128.5
      line 439 131.5 441.5 131.5
      line 438 135.5 442 135.5
      line 438.5 140.5 442.5 140.5
      line 436 146.5 444.5 146.5
      line 438.5 153 441 153
      line 442 153 444.5 153
      line 434.5 160 442.5 160
      line 433 168 445.5 168
      line 435.5 177 438.5 177
      line 440 177 447 177
      line 433 186.5 439 186.5
      line 443.5 186.5 449.5 186.5
      line 429.5 196.5 437.5 196.5
      line 442.5 196.5 447.5 196.5
    layer rope colour aa8250
      line 162 44.5 172 44 178 45 181 47.5 182 52
      line 186 47 186 150
      line 182 52 182 150
      line 182 184 182 246
      line 186 184 186 246
      line 176 250.5 192 250.5
      line 12 16 222 16 222 25 12 25 12 16
      line 24 25 24 250
      line 33 25 33 250
      line 195 25 195 250
      line 204 25 204 250
      line 33 62 70 25
      line 33 74 82 25
      line 195 62 158 25
      line 195 74 146 25
      line 14 242 214 242
      line 14 250 214 250
    layer sally colour d2c8b4
      line 182 150 180 152 179 156.5 179 176 180 182 182 184
      line 186 150 188 152 189 156.5 189 176 188 182 186 184
    layer sally_0 colour c83c32 fine
      line 179.5 157 188.5 154
      line 179.5 166 188.5 163
      line 179.5 175 188.5 172
      line 179.5 184 188.5 181
    layer sally_1 colour 3c5abe fine
      line 179.5 160 188.5 157
      line 179.5 169 188.5 166
      line 179.5 178 188.5 175
    layer sally_2 colour e1e1d7 fine
      line 179.5 163 188.5 160
      line 179.5 172 188.5 169
      line 179.5 181 188.5 178
    layer boards colour 464650
      line 0 250 14 250
      line 214 250 640 250
    layer bell_shade colour 78582c fine
      line 131 64 136.5 106 141.5 118

object lantern "storm lantern"
  nouns lantern
  adjectives storm hand my
  in player
  light
  switchable
  beam
  description:
    Your own storm lantern, the one that came with the tower, with a
    polished reflector behind the flame. Lit, it throws a low, narrow beam
    that rakes across a surface and shows every scratch in it.
  at 320 230
  figure
    # drawn by art/fig_lantern.py (art/make.py): change it there
    layer body colour d2a050 bold
      line -6 0 6 0 6 -3 -6 -3 -6 0
      line -4.5 -3 -5.5 -9 -3.5 -13
      line 4.5 -3 5.5 -9 3.5 -13
      line -5 -13 5 -13 3 -16 -3 -16 -5 -13
    layer guards colour 968c78 fine
      line -2 -3 -2.5 -13
      line 2 -3 2.5 -13
      line -5.5 -8 5.5 -8
      line -6 -2 -7.5 -9.5 -7 -12 -5 -16.5 0 -21 5 -16.5 7 -12 7.5 -9.5 6 -2
    layer flame colour ffbe3c flicker if on lantern
      line 0 -5 -1 -7.5 0 -10.5 1 -7.5 0 -5

object matches "box of matches"
  nouns matches box match
  adjectives safety
  in player
  description: A box of matches, about half full.

object bell "bell"
  nouns bell
  adjectives great bronze town
  in bell_chamber
  scenery
  at 114 98
  description:
    Bronze, green at the lip, cast before anyone now living was born. Its
    voice carries to every house in Low Bell and, on a still night, right
    across the lake.

object rope "bell rope"
  nouns rope
  adjectives bell
  in bell_chamber
  scenery
  at 184 150
  description: A thick rope, polished by eleven years of your hands and a great many before that.

object frame "bell frame"
  nouns frame post posts beam beams oak
  adjectives bell oak old
  in bell_chamber
  scenery
  at 110 196
  description:
    Oak beams pegged together with oak, black with age. The posts are
    scored all over: rope burns, initials, dates.

object notch "sighting notch"
  nouns notch sill window
  adjectives sighting east
  in bell_chamber
  scenery
  at 440 214
  description:
    A V cut into the sill. Put your eye to it and it points straight at
    the Far Lamp. Tonight it points at nothing.

object distant_shore "far shore"
  nouns shore lamp light lake water
  adjectives far east distant
  in bell_chamber
  scenery
  at 440 130
  description:
    A mile of black water, then the far shore, a low line against the
    stars. Where the Lamp should be there is nothing at all.

object peal "dark peal"
  nouns peal
  adjectives dark
  in bell_chamber
  scenery
  at 184 150
  description: Three falling notes, over and over. You have never had to ring it.

object oil_can "oil can"
  nouns can oil dreg
  adjectives oil ringers ringer's
  in bell_chamber
  at 520 238
  initial: The ringers' oil can stands by the window.
  description: A battered can of lamp oil. Shaken, it has a dreg left in it, enough for one filling.
  figure
    # drawn by art/fig_oil_can.py (art/make.py): change it there
    layer can colour a0a0a5 bold
      line -8 0 -8.5 -11 -7 -14 -3 -15.5 3 -15.5 7 -14 8.5 -11 8 0
      line -8 0 8 0
      line -2.5 -15.5 -2.5 -17 2.5 -17 2.5 -15.5
      line 7.5 -9 13.5 -17 16 -24
      line 8.5 -6.5 14.5 -16 17 -23.5
    layer can_detail colour 6e6e76 fine
      line -6 -14.5 -4 -20 0 -21.5 4 -20 6 -14.5
      line -8.5 -4 8.5 -4
      line 4 -12 4.5 -2
      line 6 -12 6.5 -2

on fill lantern if lantern_filled
  say: It is full.

on fill lantern if not here oil_can and not carrying oil_can
  say: You have no oil to fill it with.

on fill lantern
  say: You tip the can into the lantern's well until the last of the dreg is gone. It will burn the night.
  set lantern_filled

on put_in oil_can lantern
  try fill lantern

on fill oil_can
  say: There is no more oil in the tower.

on turn_on lantern if not lantern_filled
  say: You strike a match and hold it to the wick. The wick is a black stub; there's no oil to draw.

on turn_on lantern if on lantern
  say: It is already lit.

on turn_on lantern
  say: You strike a match and light the lantern. The flame steadies behind its glass, and the beam lays a bright oval on whatever it is pointed at.
  make lantern on

on take oil_can if lantern_filled
  say: It is empty now. You leave it where the ringers keep it.

on ring peal
  sound peal
  lose dark_shore:
    You take the rope and ring the dark peal: three falling notes, over and
    over, until doors open along the lane. Harbourmaster Oake comes up the
    tower in his shirt. He looks east, says nothing for a while, and sends a
    boy down to tell Tolly the ferry stays.

    The town's winter waits for spring. Nobody learns why the Lamp went
    out, and nobody goes onto the Teeth.

on ring bell if not in bell_chamber
  say: The bell is at the top of the tower.

on ring bell if time >= 22:00 and time < 22:10 and not rang_ten
  say:
    You take the rope and lean into it. The bell swings up, comes down, and
    speaks over the roofs and across the water.
    |
    |Ten.
    |
    Down in the lane, doors close.
  set rang_ten
  achieve ten
  sound toll
  loud

on ring bell if time >= 23:00 and time < 23:10 and not rang_eleven and not rig_armed
  say: You ring eleven. The town settles. The far shore stays dark.
  set rang_eleven
  sound toll
  loud

on ring bell if rig_armed and rang_ten
  say: Leave it. The candle has the next hour in hand.

on ring bell
  say: You put your hands on the rope and stop. Between hours the bell stays still. One stray stroke and every window on the lane would open.

on pull rope
  try ring bell

on climb rope
  say: It goes down to the clock room, and so does the ladder, which is quicker.

on sight notch
  say: You put your eye to the notch. The line runs over the black water to the far shore and finds nothing there.

on take bell
  say: It weighs more than the tower does, you sometimes think.

# --- The clock room ----------------------------------------------------------

room clock_room "The Clock Room"
  dark
  description:
    A cramped wooden room halfway up the tower, full of a clock nobody has
    wound in fifty years. Its striking train fills one wall: a great
    toothed wheel, a barrel, and a crank, with an iron weight hanging from
    the barrel on a chain. Over the wheel a release lever juts out, and
    under the lever is a small tin case with two sockets, the kind a candle
    stands in. The bell rope passes through, and the ladder goes up and
    down.
  note if not cord_tied: A length of old grey string hangs from the lever's end.
  note if cord_tied: New cord runs from the lever down past the candle case.
  note if wound: The weight hangs high, held by the pawl.
  note if candle_set and not candles_lit: An hour candle stands in the tin case, unlit.
  note if candles_lit and not candle2_lit: An hour candle burns in the tin case, its flame a finger below the cord.
  note if candle2_lit: Two hour candles burn in the tin case, one a band lower than the other.
  exit up bell_chamber
  exit down tower_foot
  spot 300 238
  spot 420 238
  art
    layer chain colour stone if not wound
      line 336 144 333 148 339 152 333 156 339 160 333 164 339 168 333 172 339 176 333 180 339 184 333 188 336 192 336 196
    layer weight colour stone if not wound
      rect 320 196 32 44
      line 320 204 352 204
      line 320 232 352 232
    layer chain_up colour stone if wound
      line 336 144 333 147 336 152
    layer weight_high colour stone if wound
      rect 320 152 32 44
      line 320 160 352 160
      line 320 188 352 188
    layer old_cord colour dim if not cord_tied
      line 304 54 300 70 310 90 304 110
    layer new_cord colour plank if cord_tied
      line 306 54 306 96
    layer candle colour white if candle_set
      rect 298 64 6 14
      line 298 68 304 68
      line 298 72 304 72
    layer candle2 colour white if candle2_set
      rect 312 70 6 10
      line 312 74 318 74
    layer flame colour flame flicker if candles_lit
      line 301 64 299 60 301 56 303 60 301 64
    layer flame2 colour flame flicker if candle2_lit
      line 315 70 313 66 315 62 317 66 315 70
    # drawn by art/pic_clock_room.py (art/make.py): change it there
    layer wheel colour c49248 bold
      line 181.5 81.5 171.5 91.5 164 103 159.5 116 158 130 159.5 144
      line 159.5 117 154.5 116
      line 163.5 105 159 102.5
      line 170 93.5 166 90.5
      line 178.5 84 175 80
      line 189 76.5 186.5 72
    layer wheel_1 colour c49248 bold
      line 159.5 144 164 157 171.5 168.5 181.5 178.5 193 186 206 190.5
      line 189 183.5 186.5 188
      line 178.5 176 175 180
      line 170 166.5 166 169.5
      line 163.5 155 159 157.5
      line 159.5 143 154.5 144
      line 158 130 153 130
    layer wheel_2 colour c49248 bold
      line 282 130 280.5 116 276 103 268.5 91.5 258.5 81.5 247 74
      line 247 74 234 69.5 220 68 206 69.5 193 74 181.5 81.5
      line 201 71 199.5 66.5
      line 213.5 68.5 213 63.5
      line 226.5 68.5 227 63.5
      line 239 71 240.5 66.5
      line 251 76.5 253.5 72
      line 261.5 84 265 80
      line 270 93.5 274 90.5
      line 276.5 105 281 102.5
      line 280.5 117 285.5 116
    layer wheel_3 colour c49248 bold
      line 206 190.5 220 192 234 190.5 247 186 258.5 178.5 268.5 168.5
      line 268.5 168.5 276 157 280.5 144 282 130
      line 282 130 287 130
      line 280.5 143 285.5 144
      line 276.5 155 281 157.5
      line 270 166.5 274 169.5
      line 261.5 176 265 180
      line 251 183.5 253.5 188
      line 239 189 240.5 193.5
      line 226.5 191.5 227 196.5
      line 213.5 191.5 213 196.5
      line 201 189 199.5 193.5
    layer wheel_detail colour c49248
      line 210.5 130 171 119.5
      line 212 125.5 172.5 114.5
    layer wheel_detail_1 colour c49248
      line 175 104 170 116.5 168 130 170 143.5 175 156 183 167
      line 212 134.5 183 163.5
    layer wheel_detail_2 colour c49248
      line 272 130 270 116.5 265 104 257 93 246 85 233.5 80
      line 233.5 80 220 78 206.5 80 194 85 183 93 175 104
      line 229 130 228 125.5 224.5 122 220 121 215.5 122 212 125.5
      line 215.5 122 204.5 82.5
      line 220 120.5 209.5 81
      line 224.5 122 253.5 93
      line 228 125.5 257 96.5
    layer wheel_detail_3 colour c49248
      line 183 167 194 175 206.5 180 220 182 233.5 180 246 175
      line 246 175 257 167 265 156 270 143.5 272 130
      line 212 125.5 211 130 212 134.5 215.5 138 220 139 224.5 138
      line 224.5 138 228 134.5 229 130
      line 224 130 223 127 220 126 217 127 216 130 217 133
      line 217 133 220 134 223 133 224 130
      line 229.5 130 269 140.5
      line 228 134.5 267.5 145.5
      line 224.5 138 235.5 177.5
      line 220 139.5 230.5 179
      line 215.5 138 186.5 167
    layer pins colour 969696
      dots 184.5 104
    layer pins_1 colour 969696
      dots 184.5 156
      dots 176 130
    layer pins_2 colour 969696
      dots 206.5 88
      dots 233.5 88
      dots 255.5 104
      line 290 76 324 76 324 96 290 96 290 76
      line 290 80 324 80
      line 294 96 294 100 320 100 320 96
      dots 298 88 306 88 314 88
    layer pins_3 colour 969696
      dots 264 130
      dots 255.5 156
      dots 233.5 172
      dots 206.5 172
    layer trainframe colour 765a38
      line 0 6 40 30
    layer trainframe_1 colour 765a38
      line 148 52 148 214
      line 154 58 154 214
      line 40 30 40 246
    layer trainframe_2 colour 765a38
      line 144 52 300 52
      line 144 58 300 58
      line 296 58 296 100
      line 207 30 207 52
      line 213 30 213 52
      line 0 30 640 30
    layer trainframe_3 colour 765a38
      line 144 214 300 214
      line 144 220 300 220
      line 296 150 296 214
      dots 151 55 151 217 298 55 298 217
      line 0 246 640 246
    layer trainframe_4 colour 765a38
      line 640 6 600 30
    layer trainframe_5 colour 765a38
      line 600 30 600 246
    layer barrel colour aa8250
      line 300 104 370 104 370 144 300 144 300 104
      line 300 98 300 150
      line 370 98 370 150
      line 296 130 293.5 130 292.5 127.5 294.5 126 294.5 124 292 122.5
      line 292 122.5 292.5 120.5 295 120 296 118 294.5 116 296 114
      line 296 114 298.5 115 300 114 300 111.5 302.5 110.5 304 112.5
      line 304 112.5 306 112.5 307.5 110 309.5 110.5 310 113 312 114
      line 312 114 314 112.5 316 114 315 116.5 316 118 318.5 118
      line 318.5 118 319.5 120.5 317.5 122 317.5 124
    layer barrel_1 colour aa8250
      line 317.5 124 320 125.5 319.5 127.5 317 128 316 130 317.5 132
      line 317.5 132 316 134 313.5 133 312 134 312 136.5 309.5 137.5
      line 309.5 137.5 308 135.5 306 135.5 304.5 138 302.5 137.5 302 135
      line 302 135 300 134 298 135.5 296 134 297 131.5 296 130
    layer barrel_2 colour aa8250
      line 500 60 540 60
      line 500 100 540 100
      line 490 30 496 20 544 20 550 30
      line 453 32 467 32
    layer barrel_3 colour aa8250
      line 500 30 500 246
      line 540 30 540 246
      line 500 140 540 140
      line 500 180 540 180
      line 500 220 540 220
      line 458 30 458 246
      line 462 30 462 246
      line 453 244 467 244
    layer barrel_line colour 765a38 fine
      line 310 104 315 144
      line 317 104 322 144
      line 324 104 329 144
      line 331 104 336 144
      line 338 104 343 144
      line 345 104 350 144
      line 352 104 357 144
      line 359 104 364 144
      line 366 104 371 144
    layer crank colour 82828c
      line 373 124 372 122 370 121 368 122 367 124 368 126
      line 368 126 370 127 372 126 373 124
    layer crank_1 colour 82828c
      line 370 124 392 124 392 150
      line 389 150 395 150 395 160 389 160 389 150
    layer lever colour 82828c bold
      line 210 66 300 52 310 54
      line 213 66 212 64 210 63 208 64 207 66 208 68
      line 208 68 210 69 212 68 213 66
      line 232 62.5 234 72
    layer boarding colour 54402a fine
      line 70 30 70 246
      line 104 30 104 246
      line 120 246 108 256
    layer boarding_1 colour 54402a fine
      line 230 246 228 256
      line 360 246 364 256
    layer boarding_2 colour 54402a fine
      line 420 30 420 246
      line 570 30 570 246
      line 480 246 490 256

object train "striking train"
  nouns train clock wheel wheels barrel mechanism teeth
  adjectives striking great toothed old
  in clock_room
  scenery
  at 220 130
  description:
    The clock's striking side, without the clock: the hands and dial went
    long ago. When the lever lifts, the weight falls, the wheel turns, and
    the hammer arm is lifted and dropped on the bell once for each tooth
    until the count is done. It was built to strike the hours by itself.

object weight "weight"
  nouns weight chain
  adjectives iron
  in clock_room
  scenery
  at 336 190
  description: A block of iron the size of a loaf, on a chain round the barrel.

object crank "crank"
  nouns crank handle pawl
  in clock_room
  scenery
  at 392 150
  description: An iron crank on the barrel's end, and a pawl that clicks into the teeth to hold the weight up.

object lever "release lever"
  nouns lever arm
  adjectives release
  in clock_room
  scenery
  at 260 60
  description:
    An iron arm over the wheel. Pull it down and the train runs.

object old_cord "old string"
  nouns string threads
  adjectives old rotten grey
  in clock_room
  scenery
  at 304 80
  description: The string that hangs from the lever has been there fifty years. It is grey and comes apart at a touch.

object case "candle case"
  nouns case tin sockets socket
  adjectives candle tin small
  in clock_room
  scenery
  container
  open
  at 306 86
  description:
    A small tin case fixed under the lever, with two sockets for candles
    and a slot cut in its lid.

on take old_cord
  say: It comes apart in your fingers.

on tie cord to lever if cord_tied
  say: It is tied, and the knot is good.

on tie cord to lever
  say:
    You pick the old string off the lever. It falls apart in grey threads.
    You tie the new cord to the lever's end, lift the arm, and run the cord
    down through the slot in the candle case to a staple on the wall, where
    you make it fast. A second turn goes round the catch lower down, through
    the slot again, so the lever will be held a second time after it has
    dropped once. The lever stays up, held by the cord.
  set cord_tied
  move cord to nowhere
  minutes 2

on tie cord if in clock_room
  try tie cord lever

on tie cord to case
  try tie cord lever

on put_in cord case
  try tie cord lever

on put_on cord lever
  try tie cord lever

on turn crank if wound
  say: The weight is as high as it goes.

on turn crank
  say: You lean on the crank. The barrel turns, the chain winds, and the weight climbs, click by click, until the pawl holds it high under the barrel.
  set wound
  minutes 2

on turn weight
  try turn crank

on pull weight
  try turn crank

on push weight
  try turn crank

on turn train
  try turn crank

on pull lever
  say: If you pull it now the bell strikes. That is what the cord is for.

on put_in candles case if candle_set and candle2_set
  say: Both sockets are full.

on put_in candles case if candle_set
  say: You stand the second hour candle in the other socket. Its top stands a band lower, under the second turn of cord: it will reach it an hour later.
  set candle2_set

on put_in candles case
  say: You stand an hour candle in a socket of the tin case, set so the cord crosses it where the flame will be at eleven.
  set candle_set

on turn_on candles if not candle_set
  say: Set it in the case first. A candle burning in your hand strikes nothing.

on turn_on candles if candles_lit and candle2_set and not candle2_lit
  say: You strike a match and light the second candle.
  set candle2_lit

on turn_on candles if candles_lit
  say: It is burning.

on turn_on candles if candle2_set
  say: You strike a match and light both candles. Two small flames stand under the cord, one a band lower than the other.
  set candles_lit
  set candle2_lit

on turn_on candles
  say: You strike a match and light the candle. The flame stands up straight in the still air, a finger below the cord.
  set candles_lit

on turn_off candles if candles_lit
  say: You pinch it out. The cord hangs unburnt.
  clear candles_lit
  clear candle2_lit
  clear rig_armed

event armed when cord_tied and wound and candle_set and candles_lit
  say:
    You check it all once more: weight up, lever held by the cord, the cord
    across the candle where the flame will be at eleven. When it burns
    through, the lever drops and the train strikes. It is set.
  set rig_armed
  achieve rig
  sound chime

event armed12 when rig_armed and candle2_set and candle2_lit
  say: The second candle stands a band lower, under the second turn of cord. When it burns through, the train will strike twelve.
  set midnight_armed

# --- The tower foot ----------------------------------------------------------

room tower_foot "The Tower Foot"
  description:
    The ground floor of the tower: flagstones, a coil of spare rope, a
    ladder going up into the dark. The door stands open on Church Lane, and
    the lane's lamps throw a yellow wedge across the floor.
  exit up clock_room
  exit out church_lane
  exit south church_lane
  spot 260 236
  spot 360 240
  art
    # drawn by art/pic_tower_foot.py (art/make.py): change it there
    layer lane_light colour ffbe3c flicker
      line 447.5 160 446.5 159 444.5 160 445.5 161 447.5 160
    layer lane_glow colour 966820 fine
      line 437 160 455 160
      line 446 155 446 165
      line 443 157 449 163
      line 443 163 449 157
      line 443.5 147.5 448.5 147.5
      line 435.5 150.5 456.5 150.5
      line 428 153.5 464 153.5
      line 422.5 156.5 440 156.5
      line 452 156.5 469.5 156.5
      line 420 159.5 440 159.5
      line 452 159.5 472 159.5
      line 421 162.5 440 162.5
      line 452 162.5 471 162.5
      line 426 165.5 440 165.5
      line 452 165.5 466 165.5
      line 433 168.5 459 168.5
      line 441 171.5 451 171.5
    layer lane colour 60606a
      line 380 152 398 144 418 148 436 138 460 142
      line 458 150 446 150 446 156
      line 442 156 441 163 451 163 450 156 442 156
      line 404 172 416 172 416 186 404 186 404 172
      line 386 214 454 214
      line 390 230 452 230
      line 404 214 400 230
      line 428 214 430 230
    layer doorlight colour d2963c fine
      line 374 248 466 248
      line 360 250.5 480 250.5
      line 346 253 494 253
      line 332 255.5 508 255.5
      line 380 246 300 256
      line 460 246 548 256
    layer door colour 969696 bold
      line 380 246 380 100 385.5 91.5 392 86 405 81 417.5 79 435 81 446 85 450.5 87.5 454.5 91.5 460 100 460 246
    layer door_stones colour 969696
      line 372 246 372 96 382 81 388 76 399 71.5 415 69 425 69 438.5 71 452 76 458 81 468 96 468 246
      line 386 92 379 86
      line 406 82 404 72
      line 434 82 436 72
      line 454 92 461 86
      line 468 132 500 128
      line 468 220 500 222
      line 496.5 176 494 173.5 491.5 176 494 178.5 496.5 176
      line 60 20 580 20
      line 60 20 60 246
      line 580 20 580 246
      line 60 20 34 0
      line 580 20 606 0
      line 0 246 640 246
      line 297 56 297 94
      line 303 56 303 94
      line 289 50 311 50
      line 289 100 311 100
      line 289 50 297 56
      line 311 50 303 56
      line 289 100 297 94
      line 311 100 303 94
    layer leaf colour 765a38 bold
      line 468 104 500 98 500 252 468 246
    layer leaf_planks colour 765a38
      line 479 102 479 248
      line 490 100 490 250
    layer courses colour 585860 fine
      line 190 60 289 60
      line 311 60 372 60
      line 60 100 150 100
      line 190 100 372 100
      line 60 140 150 140
      line 500 140 580 140
      line 60 180 150 180
      line 190 180 300 180
      line 250 20 250 60
      line 230 100 230 140
      line 90 140 90 180
      line 540 140 540 180
      line 110 180 110 220
      line 500 60 580 60
      line 520 20 520 60
      line 500 220 580 220
    layer ladder colour aa8250
      line 150 20 150 246
      line 190 20 190 246
      line 140 20 146 12 194 12 200 20
      line 150 50 190 50
      line 150 90 190 90
      line 150 130 190 130
      line 150 170 190 170
      line 150 210 190 210
      line 300 236 298.5 233.5 287.5 229.5 270 228 252.5 229.5 241.5 233.5 240 236 241.5 238.5 252.5 242.5 270 244 287.5 242.5 298.5 238.5 300 236
      line 296 232 291 228 278 225.5 254.5 226.5 249 228 244 232 249 236 262 238.5 285.5 237.5 291 236 296 232
      line 292 228.5 291 226.5 288 225 270 223 252 225 249 226.5 248 228.5 249 230 257 233 270 234 283 233 288 231.5 292 228.5
      line 287 225.5 284 223 270 221 256 223 253 225.5 256 228 264.5 229.5 280 229 284 228 287 225.5
      line 300 237 334 244
    layer flags colour 464650 fine
      line 60 246 0 256
      line 200 246 180 256
      line 330 246 336 256
      line 580 246 640 256

on examine frame if frame_seen
  say: Oak beams pegged together with oak, black with age. Low on one post is the scratched drawing of a wheel, a weight and a candle, with eleven strokes beside it.

on examine weight if wound
  say: A block of iron the size of a loaf. It hangs high under the barrel now, held by the pawl.

event tally_found when tally_seen
  achieve tally
