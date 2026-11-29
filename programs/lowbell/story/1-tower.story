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
    # Far to near: the stars, the far ridge with the cairn on it, the far
    # shore with the hut and the Lamp, the lake, the point; then the
    # window's stone, the wall, the frame, the bell, the rope.
    layer stars colour white
      dots 330 60 452 54 560 58 300 90
    layer stars_dim colour star
      dots 344 76 392 64 420 84 500 68 604 76 282 70 476 92 540 50
    layer ridge colour far
      line 262 112 300 104 340 108 380 98 410 102 428 96 436 92 444 92 452 96 480 100 520 92 560 100 600 96 618 100
      line 437 92 438 87.5 440 86 442 87.5 443 92
      line 470 100 480 116
      line 478 99 492 118
    layer far_shore colour dim
      line 262 136 300 130 340 134 380 124 410 126 430 120 446 120 480 126 530 118 580 124 618 122
      line 435.5 120.5 435.5 118 440 116.5 444.5 118 444.5 120.5
    layer the_lamp colour flame flicker if far_lamp_shows
      dots 440 116
    layer lamp_glow colour glow if far_lamp_shows
      line 431 116 424 116
      line 449 116 456 116
      line 434 111 429 107
      line 446 111 451 107
      line 440 128 440 132
      line 440 142 440 148
      line 440 160 440 168
      line 440 182 440 194
    layer lake_far colour lake_far
      line 290 142 318 142
      line 360 140 392 140
      line 488 136 514 136
      line 556 138 590 138
    layer lake colour lake
      line 280 158 324 158
      line 372 164 426 164
      line 470 154 530 154
      line 560 168 606 168
      line 300 186 368 186
      line 452 200 500 200
      line 280 204 330 204
    layer point colour dim
      line 618 184 596 186 566 191 540 197 522 202 534 205 574 203 618 200
    layer window colour stone
      line 250 214 250 62 290 36 590 36 630 62 630 214
      line 262 214 262 68 298 46 582 46 618 68 618 214
      line 250 62 262 68
      line 290 36 298 46
      line 590 36 582 46
      line 630 62 618 68
      line 232 214 640 214
      line 232 226 640 226
    layer stonework colour far
      line 250 112 262 112
      line 250 164 262 164
      line 618 112 630 112
      line 618 164 630 164
      line 296 214 296 226
      line 392 214 392 226
      line 504 214 504 226
      line 592 214 592 226
      line 208 56 250 56
      line 208 96 250 96
      line 208 136 250 136
      line 226 56 226 96
      line 238 96 238 136
    layer notch colour stone
      line 434 214 440 206 446 214
    layer frame colour plank
      rect 12 16 210 9
      line 24 25 24 250
      line 33 25 33 250
      line 195 25 195 250
      line 204 25 204 250
      line 33 62 70 25
      line 33 74 82 25
      line 195 62 158 25
      line 195 74 146 25
      line 14 242 214 242
    layer joinery colour oak
      dots 28.5 20 199.5 20 28.5 66 28.5 76 199.5 66 199.5 76 28.5 236 199.5 236
      line 28.5 96 28.5 150
      line 199.5 100 199.5 140
      rect 62 38 104 8
    layer straps colour stone
      line 80 25 80 38
      line 148 25 148 38
    layer bell colour bronze
      line 66 132 70 127 78 121 85 110 88 92 90 76 94 66 100 59 114 56 128 59 134 66 138 76 140 92 143 110 150 121 158 127 162 132
      arc 114 132 48 4 from 180 to 360
      line 91 71 137 71
      line 90 78 138 78
      line 79 119 149 119
      rect 106 46 16 10
    layer clapper colour bronze
      line 114 122 114 138
      dots 114 141
    layer rope colour plank
      line 166 42 184 46
      line 182 46 182 150
      line 186 46 186 150
      rect 179 150 10 34
      line 179 158 189 154
      line 179 166 189 162
      line 179 174 189 170
      line 179 182 189 178
      line 182 184 182 246
      line 186 184 186 246
    layer boards colour dim
      line 0 250 640 250
      line 176 250.5 192 250.5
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
    layer body colour amber
      rect -5 -14 10 12
      line -5 -2 5 -2
      arc 0 -14 5 from 0 to 180
    layer flame colour flame flicker if on lantern
      line 0 -6 -2 -9 0 -13 2 -9 0 -6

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
    layer can colour stone
      rect -8 -16 16 16
      line 4 -16 12 -24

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
    # The room as a box seen from its doorway: the back wall boarded, the
    # side walls running out to the corners, the train in its oak frame.
    layer walls colour plank
      line 0 30 640 30
      line 0 246 640 246
      line 40 30 40 246
      line 600 30 600 246
    layer boarding colour oak
      line 0 6 40 30
      line 640 6 600 30
      line 70 30 70 246
      line 104 30 104 92
      line 104 168 104 246
      line 420 30 420 106
      line 420 150 420 246
      line 570 30 570 246
      line 120 246 108 256
      line 230 246 228 256
      line 360 246 364 256
      line 480 246 490 256
    layer trainframe colour oak
      line 148 52 296 52
      line 148 52 148 214
      line 148 214 296 214
      line 296 52 296 100
      line 296 148 296 214
      line 207 30 207 62
      line 213 30 213 62
    layer wheel colour bronze
      line 281 130 286.5 138.5 279 146 282 155.5 273 160.5 273 171 263 173 261 183 250.5 183 245.5 192 236 189 228.5 196.5 220 191 211.5 196.5 204 189 194.5 192 189.5 183 179 183 177 173 167 171 167 160.5 158 155.5 161 146 153.5 138.5 159 130 153.5 121.5 161 114 158 104.5 167 99.5 167 89 177 87 179 77 189.5 77 194.5 68 204 71 211.5 63.5 220 69 228.5 63.5 236 71 245.5 68 250.5 77 261 77 263 87 273 89 273 99.5 282 104.5 279 114 286.5 121.5 281 130
      poly 230 130 225 138.5 215 138.5 210 130 215 121.5 225 121.5
      line 229.5 133 268 145
      line 222 140 231 179
      line 212.5 137 183.5 164
      line 210.5 127 172 115
      line 218 120 209 81
      line 227.5 123 256.5 96
    layer pins colour stone
      dots 254.5 153.5 227.5 171.5 196.5 164.5 178.5 137.5 185.5 106.5 212.5 88.5 243.5 95.5 261.5 122.5 220 130
    layer barrel colour plank
      rect 300 104 70 40
      line 300 98 300 150
      line 370 98 370 150
      line 310 104 318 144
      line 324 104 332 144
      line 338 104 346 144
      line 352 104 360 144
    layer crank colour stone
      line 370 124 392 124 392 150
      rect 389 150 6 8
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
    layer lever colour stone
      line 210 66 300 52 310 54
      circle 210 66 3
      line 232 62.5 234 72
    layer case colour stone
      rect 290 76 34 20
      line 290 80 324 80
      line 294 96 294 100 320 100 320 96
      dots 298 88 306 88 314 88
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
    layer ladder colour plank
      line 500 30 500 246
      line 540 30 540 246
      line 500 60 540 60
      line 500 100 540 100
      line 500 140 540 140
      line 500 180 540 180
      line 500 220 540 220
      line 490 30 496 20 544 20 550 30
    layer rope colour plank
      line 460 30 460 246
      line 453 32 467 32
      line 453 244 467 244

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
    # The lane seen through the door first (far), then the room's stone.
    layer lane colour far
      line 380 152 398 144 418 148 436 138 460 142
      line 458 150 446 150 446 156
      rect 404 172 12 14
      line 386 214 454 214
      line 390 230 452 230
      line 404 214 400 230
      line 428 214 430 230
    layer lane_light colour glow
      dots 446 159
      line 406 179 414 179
      line 410 175 410 183
    layer walls colour stone
      line 60 20 580 20
      line 60 20 60 246
      line 580 20 580 246
      line 60 20 34 0
      line 580 20 606 0
      line 0 246 640 246
    layer courses colour far
      line 190 60 289 60
      line 311 60 580 60
      line 60 60 150 60
      line 60 100 150 100
      line 190 100 372 100
      line 500 100 580 100
      line 60 140 150 140
      line 190 140 372 140
      line 500 140 580 140
      line 60 180 150 180
      line 190 180 372 180
      line 500 180 580 180
      line 60 220 150 220
      line 190 220 372 220
      line 500 220 580 220
      line 100 20 100 60
      line 250 20 250 60
      line 520 20 520 60
      line 120 60 120 100
      line 230 100 230 140
      line 340 100 340 140
      line 90 140 90 180
      line 270 140 270 180
      line 540 140 540 180
      line 110 180 110 220
      line 320 180 320 220
      line 230 220 230 246
    layer slit colour stone
      rect 297 56 6 38
      rect 289 50 22 50
      line 289 50 297 56
      line 311 50 303 56
      line 289 100 297 94
      line 311 100 303 94
    layer door colour stone
      line 380 246 380 100 420 80 460 100 460 246
      line 372 246 372 96 420 70 468 96 468 246
      line 386 92 380 86
      line 408 82 406 74
      line 432 82 434 74
      line 454 92 460 86
    layer leaf colour oak
      line 468 104 500 98 500 252 468 246
      line 479 102 479 248
      line 490 100 490 250
    layer straps colour stone
      line 468 132 500 128
      line 468 220 500 222
    layer doorlight colour amber faint
      line 380 246 296 256
      line 460 246 540 256
    layer ladder colour plank
      line 150 20 150 246
      line 190 20 190 246
      line 150 50 190 50
      line 150 90 190 90
      line 150 130 190 130
      line 150 170 190 170
      line 150 210 190 210
      line 140 20 146 12 194 12 200 20
    layer coil colour plank
      ellipse 270 236 30 8
      ellipse 270 229 20 5
      line 300 237 334 244
    layer flags colour dim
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
