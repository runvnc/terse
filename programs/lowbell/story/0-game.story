# LOW BELL
#
# One night on a lake. The bellringer of Low Bell finds the Far Lamp dark
# at the nine o'clock look, and decides to relight it before the last
# ferry sails at midnight. The design is in the owner's notes (draft 2);
# STORY.md describes this format.
#
# Files: 0-game (this: settings, sounds, verbs, hints, the clock, the
# endings), 1-tower, 2-town, 3-lake, 4-shore.

game
  title Low Bell
  author Tersenet
  start bell_chamber
  carry 8
  clock 21:00
  minutes 1
  beam 44
  step step
  score 10
  status: {room}|| {time}   next bell {bell}   score {score}/{max}
  intro:
    Nine o'clock. You climb the last ladder into the bell chamber of Low
    Bell, as you have every night for eleven years, and put your eye to
    the notch in the east sill.

    The Far Lamp is out.

    Custom is plain about this. If the Lamp is dark at the nine o'clock
    look, the bellringer rings the dark peal and the ferry stays at the
    quay. Tonight the last ferry before the freeze sails at midnight with
    the town's winter in its hold: flour, salt, lamp oil, the doctor's
    crate. Ring the peal and all of it waits for spring.

    You leave the rope where it hangs. If the hours ring as usual, nobody
    down there will think to look east. The Lamp is a mile off across the
    water, and you have three hours.

    (Type HELP for how to play and HINT when you are stuck. Looking and
    examining cost no time; most other things cost a minute or two.)
  help:
    Type what you want to do in a few words: LOOK, EXAMINE NOTCH, TAKE
    CAN, GO DOWN (or D), ASK INES ABOUT WICK, PUT WICK IN LAMP. INVENTORY
    (I) lists what you carry. The status line shows the time and the
    minutes to the next bell.

    Lit, your lantern throws a beam. Move it with the arrow keys or the
    pointer, or aim it with SHINE LANTERN AT something. The beam shows
    marks the picture does not, and what it has shown stays drawn, faint.

    Looking, examining, reading and the inventory take no time. Walking
    takes a minute, rowing about eight. UNDO takes a move back, SAVE and
    RESTORE keep a game, HINT helps a little more each time you ask.

message end_won: *** The end ***
message end_lost: *** The end ***
message dark_room: It is black here. Without a light you have only what you remember.
message wait: Time passes.

colour plank 170 130 80
colour chalk 235 235 220
colour flame 255 190 60
colour bronze 196 146 72
colour lake 60 120 210
colour reed 120 150 90
colour tar 120 110 100
colour stone 150 150 150
colour sail 210 200 180
# Depth and light: the far planes are drawn dimmer than the near ones,
# and light falling from a lamp or window in a dim amber.
colour far 96 96 106
colour lake_far 34 68 122
colour reed_far 72 92 58
colour oak 118 90 56
colour glow 150 104 32
colour star 140 140 168

achievement tally "The ringers' marks" 1
achievement ten "Ten, on the hour" 1
achievement rig "The bell that rings itself" 2
achievement gravel "Gravel where the chart says deep" 1
achievement log "The keeper's log" 1
achievement bearing "Her bearing" 1
achievement lamp_relit "The Far Lamp, burning" 1
achievement two_lights "Two lights" 2

counter rows 0

# --- Sounds ----------------------------------------------------------------

sound toll bell C3 70, G2 90
sound peal bell E3 20, C3 20, A2 20, E3 20, C3 20, A2 60
sound step tick C6 3
sound squeal swish B5 10, rest 4, B5 14
sound oar swish C3 30
sound grind thud C2 10, rest 3, C2 8
sound chime chime E6 6, B6 14
sound horn horn D2 50, rest 6, D2 70
sound thud thud C2 12
sound water swish C3 40

# --- Time: looking, examining and reading take none; the rest a minute;
# rowing between the lake's places eight (the rules in 3-lake).

minutes go 1
minutes ask 1
minutes talk 1
minutes tell 1
minutes wait 10

# --- Verbs this story adds ---------------------------------------------------

verb ring = ring, toll, peal, sound
  minutes 1
  default: There is nothing here to ring.
verb fill = fill, refill, refuel, top
  default: That holds nothing worth filling.
verb buy = buy, purchase
  default: Nobody here is selling anything.
verb tie = tie, fasten, knot, attach, bind
  default: There is nothing here to tie that to.
verb untie = untie, unknot, loosen, unwrap, uncover
  default: It isn't tied.
verb muffle = muffle, wrap, pad, quiet, quieten, silence
  default: It makes no noise to speak of.
verb row = row, scull, paddle, launch
  alone
  default: You need to be in a boat to row.
verb sight = sight
  default: You can't sight along that.
verb fit = fit, mount, fix
  default: That fits nothing here.

# --- Hints, in the order they are tried ------------------------------------

hint lantern
  while not on lantern and in bell_chamber
  - Your lantern is dry. Look around the bell chamber.
  - The oil can on the floor has a dreg left in it. FILL LANTERN.
  - FILL LANTERN, then LIGHT LANTERN.

hint tally
  while in bell_chamber and on lantern and not tally_seen
  - Your lantern's beam shows things the picture does not. Try the sill.
  - SHINE LANTERN AT NOTCH, or move the beam with the arrow keys.

hint wick
  while not carrying wick and not wick_fitted and not launched
  - The Lamp will need a wick if the old one is gone. Who in town sells lamp gear?
  - Ines Marl keeps the chandlery, east off Church Lane. ASK INES ABOUT WICK.
  - Ines wants a favour first. TAKE PARCEL. While you are there, BUY CORD and BUY CANDLES.

hint parcel
  while carrying parcel
  - The parcel is for Tolly, the ferryman.
  - The ferry is moored at the quay, south of Church Lane. GIVE PARCEL TO TOLLY.

hint boat
  while not skiff_found
  - You need a boat. The town skiffs are chained up for the winter.
  - Ask Ines about a boat, or look along the reeds west of the net sheds with your lantern.
  - In the reed bank, SHINE LANTERN AT REEDS.

hint rig_early
  while refused_eleven and not rig_armed
  - Something has to ring eleven while you are on the water. The clock room is built to strike.
  - Shine the lantern at the bell frame.

hint oars
  while skiff_found and not muffled
  - Those oarlocks will squeal, and the harbourmaster's window looks over the reeds.
  - The net sheds have wool. TAKE WOOL, then MUFFLE OARLOCKS.

hint ten
  while not rang_ten and time >= 21:40
  - Ten has to be rung from the bell chamber, on the hour.
  - Be at the top of the tower by ten. RING BELL between ten and ten past.

hint frame
  while rang_ten and not frame_seen and not rig_armed
  - You cannot be across the lake and in the tower at eleven. The old bell frame might help.
  - SHINE LANTERN AT FRAME in the bell chamber.

hint rig
  while frame_seen and not rig_armed
  - The drawing shows the clock room below: a weight, a lever, and a candle.
  - You need the cord and the hour candles from the chandlery. In the clock room: TIE CORD TO LEVER, WIND WEIGHT, PUT CANDLE IN CASE.
  - Then LIGHT CANDLE.

hint launch
  while rig_armed and in reed_bank and not launched
  - The skiff is ready. Row east.
  - EAST.

hint hatch
  while in hut_outside and not hatch_seen
  - The door is locked and you have no key. The beam might find another way in.
  - SHINE LANTERN AT WALL.

hint lamp
  while visited lamp_room and not far_lamp_shows
  - The lamp is whole. It is missing its wick, and something covers the lens.
  - PUT WICK IN LAMP, UNTIE COVER, then LIGHT LAMP.

hint hill
  while visited lamp_room and not bearing_seen
  - Read the log. Then there is the hill behind the hut.
  - Go UP from outside the hut, and use the lantern on the stones.
  - At the cairn, SHINE LANTERN AT STONE.

hint two
  while bearing_seen and tolly_spoke and not lantern_in_niche
  - Remember what Tolly said about Kell.
  - One light shows where a thing is. Two lights, one above the other, show a line to steer down.
  - Light the Far Lamp. Then PUT LANTERN IN NICHE here at the cairn.

hint two_later
  while bearing_seen and not tolly_spoke and not lantern_in_niche
  - The chalk line runs from the cairn, over the Lamp, to the tower. A ferry on that line misses the gravel.
  - A ferryman can hold a line if he has two lights to keep one above the other.
  - Light the Far Lamp. Then PUT LANTERN IN NICHE here at the cairn.

# --- The clock -----------------------------------------------------------------

event ten_warn at 21:50
  if not rang_ten
  say: Down the lane a door bangs and someone calls a child in. Ten minutes to ten, and ten is rung from the bell chamber, on the hour.

event ten_warn2 at 22:05
  if not rang_ten
  say: Five past ten, and the bell has not spoken. Somewhere a window opens.

event ten_missed at 22:10
  if not rang_ten
  lose missed_ten:
    Ten does not ring. In a town that sets its clocks by the bell, that
    brings people out. Lanterns come up Church
    Lane, someone climbs the tower, and from the bell chamber anyone can
    see the far shore is dark. Harbourmaster Oake keeps the ferry at the
    quay and asks you, in front of half the town, where you were.

event eleven at 23:00
  if rig_armed
  say:
    Across the water, faint and certain, the bell of Low Bell begins to
    strike. You count. It stops at eleven. Nobody's hand was on the rope.
  sound toll

event eleven_missed at 23:10
  if not rig_armed and not rang_eleven
  lose missed_ten:
    Eleven does not ring. People come up the lane with lanterns, and the
    first of them to reach the bell chamber looks east and sees that the
    Lamp is dark.

event horn_warn at 23:45
  say: From behind the point, faint, Tolly's horn: once, long. A quarter of an hour.
  sound horn

# --- Midnight: the ferry sails, and the night is decided by lights --------------

event twelve at 0:00
  if midnight_armed
  say: Across the water the bell strikes twelve, from no hand.
  sound toll

event no_twelve at 0:00
  if rig_armed and not midnight_armed
  say: Midnight comes, and for the first time anyone can remember, the bell of Low Bell says nothing.

event end_two at 0:00
  if far_lamp_shows and lantern_in_niche and on lantern
  achieve two_lights
  win two_lights:
    You see none of it from the hill. At the quay, Tolly casts off and the
    ferry slides out from behind the point. He looks for the Lamp and finds two lights, one low
    on the shore and one above it on the hill, apart. He swings north
    until the upper one sits on the lower, and holds it there.

    The ferry runs down the line, past the Teeth in the dark, close enough
    that the deckhand hears water breaking on gravel. Then it is past, and
    turning down the lake for Kell.

    "Somebody set me a range," Tolly says to nobody.

event end_grounded at 0:00
  if far_lamp_shows and not lantern_in_niche
  lose grounded:
    The ferry comes out from behind the point and steers for the Lamp, as
    it always has. Halfway over there is a sound
    like a cart tipping out stones. The ferry stops, leaning, with its
    light held still over the water.

    Nobody is drowned. The hold takes water, the flour and salt are lost,
    and the ice comes in before anything else can be fetched across.

    Nobody ever learned the lamp had gone out.

event end_lantern_only at 0:00
  if not far_lamp_shows and lantern_in_niche and on lantern
  lose one_small_light:
    Tolly brings the ferry out from behind the point and looks for the
    Lamp. There is a small yellow light on the far hill, too high and too
    faint to steer by. He watches it a while, then puts about for the
    quay.

    In the morning Oake comes up the tower. "You knew at nine," he says.
    You tell him about the log and the gravel and the chalk. He listens to
    all of it, which is more than he did for Ines.

event end_dark at 0:00
  if not far_lamp_shows and not lantern_in_niche and visited lamp_room
  lose dark_shore:
    Tolly takes the ferry out from behind the point, finds no Lamp, and
    will not sail blind. The ferry goes back to the quay and stays there.

    In the morning Oake climbs the tower. "You knew at nine," he says. You
    tell him what the log says, and what you saw under the boat, and he
    goes down to the quay to look at the water marks for himself. The
    town's winter waits for spring. The ferry is whole.

event end_dark_town at 0:00
  if not far_lamp_shows and not lantern_in_niche and not visited lamp_room
  lose dark_shore:
    Tolly takes the ferry out from behind the point, finds no Lamp, and
    will not sail blind. The ferry goes back to the quay and stays there.

    In the morning Oake climbs the tower. "You knew at nine," he says. You
    have nothing to tell him but that you saw it dark and rang ten anyway.
    The town's winter waits for spring.

event end_lantern_dark at 0:00
  if lantern_in_niche and not on lantern and not far_lamp_shows
  lose dark_shore:
    The ferry comes out from behind the point, finds no light on the far
    shore, and goes back to the quay. Your lantern sits cold in the
    cairn where you left it.

event end_lantern_dark_lit at 0:00
  if lantern_in_niche and not on lantern and far_lamp_shows
  lose grounded:
    The ferry steers for the Lamp. Your lantern sits cold in the
    cairn, so there is only the one light, and the one light leads onto
    the Teeth. The ferry stops, leaning, with its light held still over
    the water. Nobody is drowned. The winter's goods are lost.

# --- Pictures for the endings ------------------------------------------------------

picture two_lights
    # drawn by art/pic_two_lights.py (art/make.py): change it there
    layer bell colour c49248 bold
      line 66 131 68.5 127.5 80 117.5 84.5 110 87 101 89 91 90 80 92 65 95.5 59.5 103 56.5 114 56 125 56.5 132.5 59.5 136 65 138 80 139 91 141 101 143.5 110 148 117.5 159.5 127.5 162 131
      line 66 131.5 68 133 77.5 135 88 136 94 136 100.5 136.5 127.5 136.5 134 136 140 136 150.5 135 160 133 162 131.5
    layer bell_bands colour c49248
      line 161 131.5 160 130.5 157.5 129.5 147 128 132 127 96 127 88 127.5 81 128 70.5 129.5 68 130.5 67 131.5
      line 92.5 64.5 93 65 95.5 65.5 108.5 67 119.5 67 132.5 65.5 135 65 135.5 64.5
      line 91.5 68.5 94.5 69.5 108 71 120 71 133.5 69.5 136.5 68.5
      line 79 118.5 80 119.5 83.5 120.5 96.5 122 105 122 114 122.5 123 122 131.5 122 144.5 120.5 148 119.5 149 118.5
      line 75 122 76.5 123 86.5 125 114 126.5 141.5 125 151.5 123 153 122
      line 103 56.5 103 52.5 106 50 109 52.5 109 56.5
      line 111 56.5 111 52.5 114 50 117 52.5 117 56.5
      line 119 56.5 119 52.5 122 50 125 52.5 125 56.5
      line 120 134.5 119.5 132.5 117 131.5 114.5 132.5 114 134.5 114.5 137 117 138 119.5 137 120 134.5
    layer bell_shade colour 78582c fine
      line 126.5 62 127.5 66 128.5 74 129 86 131.5 106 132.5 110 135.5 118 139.5 124
      line 129 62 130.5 66 132.5 82 132.5 86 134.5 102 136.5 110 140.5 118 143.5 122 145.5 124
      line 131.5 62 133.5 66 135 78 135 82 137 98 140 110 144.5 118 148.5 122 150 124
      line 135.5 76 137 77.5
      line 136 81 137.5 82.5
      line 136.5 86 138 87.5
      line 137 91 138.5 92.5
      line 138 96 139.5 97.5
      line 138.5 101 140.5 102.5
      line 140 106 142 107.5
      line 142 111 143.5 112.5
    layer bell_light colour ecc478
      line 98.5 64 97 76 97 80 95 100 92 112 87.5 120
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
    layer stonework colour 5c5c64 fine
      line 250 112 262 112
      line 250 164 262 164
      line 618 112 630 112
      line 618 164 630 164
      line 296 214 296 226
      line 392 214 392 226
      line 504 214 504 226
      line 592 214 592 226
      line 342 36 343 46
      line 456 36 455 46
      line 268 48 276 54
      line 604 48 612 54
      line 236 96 250 96
      line 240 176 250 176
      line 232 238 290 238
      line 372 238 420 238
    layer ridge colour 60606a
      line 262 112 274.5 109 281 107 293.5 104.5 300 104 305.5 104 311.5 104.5 328.5 107.5 334.5 108 340 108 351.5 106 369.5 100 380 98 387 98 393.5 99 405 101.5 410 102 417.5 100.5 436 91 444 91 452 95 467 99 473.5 100 480 100 485 99.5 508 93.5 514 92.5 520 92 531.5 93.5 554.5 99.5 560 100 566 100 572 99.5 584.5 98 590 97 600 96 607.5 96.5 618 100
      line 437 91 437.5 87.5 440 86 442.5 87.5 443 91
    layer hills_far colour 464650 fine
      line 262 92 284.5 87.5 296 86 301.5 86 324.5 90 330 90 336 89 354 83 360 82 366.5 82 372.5 82.5 379 84 392 86
      line 500 84 517 81 523 79.5 534.5 78 540 78 551.5 79 557 80.5 574.5 83.5 580 84 586.5 84 593 83.5 605.5 81.5 618 80
    layer slide colour 464650 fine
      line 474 101 479 108 481 116
      line 482 101 489 110 492 118
      line 489 101 497 109 502 117
    layer far_shore colour 787882
      line 262 136 268.5 135 274.5 133.5 287 131.5 293.5 130.5 300 130 305.5 130 317 131.5 328.5 133.5 334.5 134 340 134 351.5 132 363.5 128 380 124 387 123.5 405 126 410 126 417.5 124.5 423.5 122.5 430 121 436.5 120.5 442.5 120.5 450 121 472.5 126 480 126 485.5 125.5 497.5 123.5 510.5 120.5 523.5 118.5 530 118 536.5 118 543 118.5 574.5 123.5 580 124 593.5 124 618 122
      line 435.5 121 435.5 118 440 116.5 444.5 118 444.5 121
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
    layer lake colour 3c78d2 fine drift 6 0 300
      line 273.5 189 301.5 189
      line 326.5 189 348.5 189
      line 377 189 395.5 189
      line 456.5 189 489 189
      line 522 189 556.5 189
      line 288.5 194 303 194
      line 374.5 194 392.5 194
      line 427.5 194 461.5 194
      line 500.5 194 520.5 194
      line 546.5 194 553 194
      line 277.5 200 308.5 200
      line 355 200 381.5 200
      line 461 200 488.5 200
      line 275 205 318.5 205
      line 399 205 420.5 205
      line 461.5 205 499 205
      line 587.5 205 600 205
    layer point colour 787882
      line 618 184 596 186 586.5 187.5 581 188 560.5 192 555 193.5 549.5 194.5 522 202 534 205 574 203 618 200
      line 560 189 559 184
      line 574 188 575 182.5
      line 588 187 586 181
      line 600 186 601 180.5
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
    layer stars_dim colour 8c8ca8
      dots 344 76 392 64 420 84 500 68 604 76 282 70 476 86 540 52 366 54 410 60 588 54 316 76 600 86 272 94 486 60 356 88 546 84 394 80
    layer the_lamp colour ffbe3c flicker
      line 441 116 440.5 115 439.5 115 439 116 439.5 117 440.5 117 441 116
      line 442.5 116 441.5 114.5 440 113.5 438.5 114.5 437.5 116 438.5 117.5 440 118.5 441.5 117.5 442.5 116
    layer lamp_glow colour 966820
      line 426.5 116 453.5 116
      line 440 108.5 440 123.5
      line 435.5 111.5 444.5 120.5
      line 435.5 120.5 444.5 111.5
      line 435 111 445 111
      line 420.5 113 426 113
      line 454 113 459.5 113
      line 411 115 426 115
      line 454 115 469 115
      line 411 117 426 117
      line 454 117 469 117
      line 420.5 119 426 119
      line 454 119 459.5 119
      line 435 121 445 121
    layer lamp_road colour ffbe3c flicker
      line 439.5 127 440.5 127
      line 438 128 441.5 128
      line 438.5 129.5 442 129.5
      line 438 132.5 442.5 132.5
      line 438.5 135 442.5 135
      line 435.5 139 445 139
      line 438 143 440.5 143
      line 441.5 143 444.5 143
      line 434.5 147 443.5 147
      line 432.5 152 446.5 152
      line 434 157.5 437.5 157.5
      line 439.5 157.5 447.5 157.5
      line 432 163.5 438.5 163.5
      line 443.5 163.5 450 163.5
      line 429 169 438 169
      line 443 169 449 169
      line 432 175.5 450.5 175.5
      line 429.5 182.5 449 182.5
      line 428.5 189 450.5 189
      line 432 196 450 196
    layer lantern_light colour ffbe3c flicker
      line 441 88 440.5 87 439.5 87 439 88 439.5 89 440.5 89 441 88
      line 442 88 441.5 86.5 440 86 438.5 86.5 438 88 438.5 89.5 440 90 441.5 89.5 442 88
    layer lantern_glow colour 966820
      line 429 88 451 88
      line 440 82 440 94
      line 436.5 84.5 443.5 91.5
      line 436.5 91.5 443.5 84.5
      line 422.5 87.5 432 87.5
      line 448 87.5 457.5 87.5
      line 426 89.5 432 89.5
      line 448 89.5 454 89.5
    layer the_line colour ebebdc faint
      line 440 206 440 126
    layer teeth colour ebebdc faint
      line 470 168 488 164 506 168 520 165
      line 478 174 498 171 516 175
      line 486 180 506 178 522 181
    layer ferry colour d2c8b4 drift 30 0 900
      line 379 164 381 168 410 168 414 163 379 164
      line 390 164 390 150
      line 402 164 402 159 410 159 410 164
      line 390 150 381 164
    layer ferry_light colour ffc85a drift 30 0 900
      dots 390 148
    layer ferry_wake colour 3c78d2 drift 30 0 900 fine
      line 414 170 426 171
      line 418 172.5 436 174
      line 376 170 366 170.5
    layer tally colour ebebdc faint
      line 330 218 330 224 336 224 336 218 342 218 342 224 348 224 348 218
      line 326 224 352 218
      line 362 218 362 224 368 224 368 218
      line 440 222 470 222
    layer rope colour aa8250
      line 162 44.5 164.5 44.5 167 44 172 44 178 45 180 46 181 47.5 182 52
      line 186 47 186 150
      line 182 52 182 150
      line 182 184 182 246
      line 186 184 186 246
      line 176 250.5 192 250.5
    layer rope_twist colour 765a38 fine
      line 182 56 186 53.5
      line 182 63 186 60.5
      line 182 70 186 67.5
      line 182 77 186 74.5
      line 182 84 186 81.5
      line 182 91 186 88.5
      line 182 98 186 95.5
      line 182 105 186 102.5
      line 182 112 186 109.5
      line 182 119 186 116.5
      line 182 126 186 123.5
      line 182 133 186 130.5
      line 182 140 186 137.5
      line 182 147 186 144.5
      line 182 190 186 187.5
      line 182 197 186 194.5
      line 182 204 186 201.5
      line 182 211 186 208.5
      line 182 218 186 215.5
      line 182 225 186 222.5
      line 182 232 186 229.5
      line 182 239 186 236.5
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
    layer frame colour aa8250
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
    layer joinery colour 765a38
      line 66 40 162 40 162 49 66 49 66 40
      line 80 25 80 40
      line 148 25 148 40
      dots 28.5 20 199.5 20 28.5 66 28.5 76 199.5 66 199.5 76 28.5 236 199.5 236 76 44.5 152 44.5
      line 27 100 30 98
      line 27 104 31 102
      line 198 118 201 115 198 112
      line 197 126 201 126
    layer boards colour 464650
      line 0 250 14 250
      line 214 250 640 250

picture grounded
    # drawn by art/pic_grounded.py (art/make.py): change it there
    layer bell colour c49248 bold
      line 66 131 68.5 127.5 80 117.5 84.5 110 87 101 89 91 90 80 92 65 95.5 59.5 103 56.5 114 56 125 56.5 132.5 59.5 136 65 138 80 139 91 141 101 143.5 110 148 117.5 159.5 127.5 162 131
      line 66 131.5 68 133 77.5 135 88 136 94 136 100.5 136.5 127.5 136.5 134 136 140 136 150.5 135 160 133 162 131.5
    layer bell_bands colour c49248
      line 161 131.5 160 130.5 157.5 129.5 147 128 132 127 96 127 88 127.5 81 128 70.5 129.5 68 130.5 67 131.5
      line 92.5 64.5 93 65 95.5 65.5 108.5 67 119.5 67 132.5 65.5 135 65 135.5 64.5
      line 91.5 68.5 94.5 69.5 108 71 120 71 133.5 69.5 136.5 68.5
      line 79 118.5 80 119.5 83.5 120.5 96.5 122 105 122 114 122.5 123 122 131.5 122 144.5 120.5 148 119.5 149 118.5
      line 75 122 76.5 123 86.5 125 114 126.5 141.5 125 151.5 123 153 122
      line 103 56.5 103 52.5 106 50 109 52.5 109 56.5
      line 111 56.5 111 52.5 114 50 117 52.5 117 56.5
      line 119 56.5 119 52.5 122 50 125 52.5 125 56.5
      line 120 134.5 119.5 132.5 117 131.5 114.5 132.5 114 134.5 114.5 137 117 138 119.5 137 120 134.5
    layer bell_shade colour 78582c fine
      line 126.5 62 127.5 66 128.5 74 129 86 131.5 106 132.5 110 135.5 118 139.5 124
      line 129 62 130.5 66 132.5 82 132.5 86 134.5 102 136.5 110 140.5 118 143.5 122 145.5 124
      line 131.5 62 133.5 66 135 78 135 82 137 98 140 110 144.5 118 148.5 122 150 124
      line 135.5 76 137 77.5
      line 136 81 137.5 82.5
      line 136.5 86 138 87.5
      line 137 91 138.5 92.5
      line 138 96 139.5 97.5
      line 138.5 101 140.5 102.5
      line 140 106 142 107.5
      line 142 111 143.5 112.5
    layer bell_light colour ecc478
      line 98.5 64 97 76 97 80 95 100 92 112 87.5 120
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
    layer stonework colour 5c5c64 fine
      line 250 112 262 112
      line 250 164 262 164
      line 618 112 630 112
      line 618 164 630 164
      line 296 214 296 226
      line 392 214 392 226
      line 504 214 504 226
      line 592 214 592 226
      line 342 36 343 46
      line 456 36 455 46
      line 268 48 276 54
      line 604 48 612 54
      line 236 96 250 96
      line 240 176 250 176
      line 232 238 290 238
      line 372 238 420 238
    layer ridge colour 60606a
      line 262 112 274.5 109 281 107 293.5 104.5 300 104 305.5 104 311.5 104.5 328.5 107.5 334.5 108 340 108 351.5 106 369.5 100 380 98 387 98 393.5 99 405 101.5 410 102 417.5 100.5 436 91 444 91 452 95 467 99 473.5 100 480 100 485 99.5 508 93.5 514 92.5 520 92 531.5 93.5 554.5 99.5 560 100 566 100 572 99.5 584.5 98 590 97 600 96 607.5 96.5 618 100
      line 437 91 437.5 87.5 440 86 442.5 87.5 443 91
    layer hills_far colour 464650 fine
      line 262 92 284.5 87.5 296 86 301.5 86 324.5 90 330 90 336 89 354 83 360 82 366.5 82 372.5 82.5 379 84 392 86
      line 500 84 517 81 523 79.5 534.5 78 540 78 551.5 79 557 80.5 574.5 83.5 580 84 586.5 84 593 83.5 605.5 81.5 618 80
    layer slide colour 464650 fine
      line 474 101 479 108 481 116
      line 482 101 489 110 492 118
      line 489 101 497 109 502 117
    layer far_shore colour 787882
      line 262 136 268.5 135 274.5 133.5 287 131.5 293.5 130.5 300 130 305.5 130 317 131.5 328.5 133.5 334.5 134 340 134 351.5 132 363.5 128 380 124 387 123.5 405 126 410 126 417.5 124.5 423.5 122.5 430 121 436.5 120.5 442.5 120.5 450 121 472.5 126 480 126 485.5 125.5 497.5 123.5 510.5 120.5 523.5 118.5 530 118 536.5 118 543 118.5 574.5 123.5 580 124 593.5 124 618 122
      line 435.5 121 435.5 118 440 116.5 444.5 118 444.5 121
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
    layer lake colour 3c78d2 fine
      line 273.5 189 301.5 189
      line 326.5 189 348.5 189
      line 377 189 395.5 189
      line 456.5 189 489 189
      line 522 189 556.5 189
      line 288.5 194 303 194
      line 374.5 194 392.5 194
      line 427.5 194 461.5 194
      line 500.5 194 520.5 194
      line 546.5 194 553 194
      line 277.5 200 308.5 200
      line 355 200 381.5 200
      line 461 200 488.5 200
      line 275 205 318.5 205
      line 399 205 420.5 205
      line 461.5 205 499 205
      line 587.5 205 600 205
    layer point colour 787882
      line 618 184 596 186 586.5 187.5 581 188 560.5 192 555 193.5 549.5 194.5 522 202 534 205 574 203 618 200
      line 560 189 559 184
      line 574 188 575 182.5
      line 588 187 586 181
      line 600 186 601 180.5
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
    layer stars_dim colour 8c8ca8
      dots 344 76 392 64 420 84 500 68 604 76 282 70 476 86 540 52 366 54 410 60 588 54 316 76 600 86 272 94 486 60 356 88 546 84 394 80
    layer the_lamp colour ffbe3c flicker
      line 441 116 440.5 115 439.5 115 439 116 439.5 117 440.5 117 441 116
    layer lamp_glow colour 966820
      line 431 116 449 116
      line 440 111 440 121
      line 437 113 443 119
      line 437 119 443 113
      line 422 115 430.5 115
      line 449.5 115 458 115
      line 422 117 430.5 117
      line 449.5 117 458 117
    layer lamp_road colour 966820 flicker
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
    layer teeth colour ebebdc faint
      line 470 168 488 164 506 168 520 165
      line 478 174 498 171 516 175
      line 486 180 506 178 522 181
    layer ferry colour d2c8b4
      line 483.5 164 485 168 514 171.5 518.5 167 483.5 164
      line 494.5 165.5 496 151.5
      line 506.5 166.5 507 162 515 162.5 514.5 167.5
      line 496 151.5 485.5 164
    layer ferry_light colour ffc85a
      dots 496.5 149.5
    layer ferry_light_road colour 604014
      line 491 174 492.5 174
      line 491 177.5 493 177.5
      line 490 182 494 182
      line 489.5 187.5 494.5 187.5
      line 489.5 193.5 494 193.5
      line 490 200 494 200
    layer tally colour ebebdc faint
      line 330 218 330 224 336 224 336 218 342 218 342 224 348 224 348 218
      line 326 224 352 218
      line 362 218 362 224 368 224 368 218
      line 440 222 470 222
    layer rope colour aa8250
      line 162 44.5 164.5 44.5 167 44 172 44 178 45 180 46 181 47.5 182 52
      line 186 47 186 150
      line 182 52 182 150
      line 182 184 182 246
      line 186 184 186 246
      line 176 250.5 192 250.5
    layer rope_twist colour 765a38 fine
      line 182 56 186 53.5
      line 182 63 186 60.5
      line 182 70 186 67.5
      line 182 77 186 74.5
      line 182 84 186 81.5
      line 182 91 186 88.5
      line 182 98 186 95.5
      line 182 105 186 102.5
      line 182 112 186 109.5
      line 182 119 186 116.5
      line 182 126 186 123.5
      line 182 133 186 130.5
      line 182 140 186 137.5
      line 182 147 186 144.5
      line 182 190 186 187.5
      line 182 197 186 194.5
      line 182 204 186 201.5
      line 182 211 186 208.5
      line 182 218 186 215.5
      line 182 225 186 222.5
      line 182 232 186 229.5
      line 182 239 186 236.5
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
    layer frame colour aa8250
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
    layer joinery colour 765a38
      line 66 40 162 40 162 49 66 49 66 40
      line 80 25 80 40
      line 148 25 148 40
      dots 28.5 20 199.5 20 28.5 66 28.5 76 199.5 66 199.5 76 28.5 236 199.5 236 76 44.5 152 44.5
      line 27 100 30 98
      line 27 104 31 102
      line 198 118 201 115 198 112
      line 197 126 201 126
    layer boards colour 464650
      line 0 250 14 250
      line 214 250 640 250

picture dark_shore
    # drawn by art/pic_dark_shore.py (art/make.py): change it there
    layer bell colour c49248 bold
      line 66 131 68.5 127.5 80 117.5 84.5 110 87 101 89 91 90 80 92 65 95.5 59.5 103 56.5 114 56 125 56.5 132.5 59.5 136 65 138 80 139 91 141 101 143.5 110 148 117.5 159.5 127.5 162 131
      line 66 131.5 68 133 77.5 135 88 136 94 136 100.5 136.5 127.5 136.5 134 136 140 136 150.5 135 160 133 162 131.5
    layer bell_bands colour c49248
      line 161 131.5 160 130.5 157.5 129.5 147 128 132 127 96 127 88 127.5 81 128 70.5 129.5 68 130.5 67 131.5
      line 92.5 64.5 93 65 95.5 65.5 108.5 67 119.5 67 132.5 65.5 135 65 135.5 64.5
      line 91.5 68.5 94.5 69.5 108 71 120 71 133.5 69.5 136.5 68.5
      line 79 118.5 80 119.5 83.5 120.5 96.5 122 105 122 114 122.5 123 122 131.5 122 144.5 120.5 148 119.5 149 118.5
      line 75 122 76.5 123 86.5 125 114 126.5 141.5 125 151.5 123 153 122
      line 103 56.5 103 52.5 106 50 109 52.5 109 56.5
      line 111 56.5 111 52.5 114 50 117 52.5 117 56.5
      line 119 56.5 119 52.5 122 50 125 52.5 125 56.5
      line 120 134.5 119.5 132.5 117 131.5 114.5 132.5 114 134.5 114.5 137 117 138 119.5 137 120 134.5
    layer bell_shade colour 78582c fine
      line 126.5 62 127.5 66 128.5 74 129 86 131.5 106 132.5 110 135.5 118 139.5 124
      line 129 62 130.5 66 132.5 82 132.5 86 134.5 102 136.5 110 140.5 118 143.5 122 145.5 124
      line 131.5 62 133.5 66 135 78 135 82 137 98 140 110 144.5 118 148.5 122 150 124
      line 135.5 76 137 77.5
      line 136 81 137.5 82.5
      line 136.5 86 138 87.5
      line 137 91 138.5 92.5
      line 138 96 139.5 97.5
      line 138.5 101 140.5 102.5
      line 140 106 142 107.5
      line 142 111 143.5 112.5
    layer bell_light colour ecc478
      line 98.5 64 97 76 97 80 95 100 92 112 87.5 120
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
    layer stonework colour 5c5c64 fine
      line 250 112 262 112
      line 250 164 262 164
      line 618 112 630 112
      line 618 164 630 164
      line 296 214 296 226
      line 392 214 392 226
      line 504 214 504 226
      line 592 214 592 226
      line 342 36 343 46
      line 456 36 455 46
      line 268 48 276 54
      line 604 48 612 54
      line 236 96 250 96
      line 240 176 250 176
      line 232 238 290 238
      line 372 238 420 238
    layer ridge colour 60606a
      line 262 112 274.5 109 281 107 293.5 104.5 300 104 305.5 104 311.5 104.5 328.5 107.5 334.5 108 340 108 351.5 106 369.5 100 380 98 387 98 393.5 99 405 101.5 410 102 417.5 100.5 436 91 444 91 452 95 467 99 473.5 100 480 100 485 99.5 508 93.5 514 92.5 520 92 531.5 93.5 554.5 99.5 560 100 566 100 572 99.5 584.5 98 590 97 600 96 607.5 96.5 618 100
      line 437 91 437.5 87.5 440 86 442.5 87.5 443 91
    layer hills_far colour 464650 fine
      line 262 92 284.5 87.5 296 86 301.5 86 324.5 90 330 90 336 89 354 83 360 82 366.5 82 372.5 82.5 379 84 392 86
      line 500 84 517 81 523 79.5 534.5 78 540 78 551.5 79 557 80.5 574.5 83.5 580 84 586.5 84 593 83.5 605.5 81.5 618 80
    layer slide colour 464650 fine
      line 474 101 479 108 481 116
      line 482 101 489 110 492 118
      line 489 101 497 109 502 117
    layer far_shore colour 787882
      line 262 136 268.5 135 274.5 133.5 287 131.5 293.5 130.5 300 130 305.5 130 317 131.5 328.5 133.5 334.5 134 340 134 351.5 132 363.5 128 380 124 387 123.5 405 126 410 126 417.5 124.5 423.5 122.5 430 121 436.5 120.5 442.5 120.5 450 121 472.5 126 480 126 485.5 125.5 497.5 123.5 510.5 120.5 523.5 118.5 530 118 536.5 118 543 118.5 574.5 123.5 580 124 593.5 124 618 122
      line 435.5 121 435.5 118 440 116.5 444.5 118 444.5 121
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
    layer lake colour 3c78d2 fine
      line 273.5 189 301.5 189
      line 326.5 189 348.5 189
      line 377 189 395.5 189
      line 456.5 189 489 189
      line 522 189 556.5 189
      line 288.5 194 303 194
      line 374.5 194 392.5 194
      line 427.5 194 461.5 194
      line 500.5 194 520.5 194
      line 546.5 194 553 194
      line 277.5 200 308.5 200
      line 355 200 381.5 200
      line 461 200 488.5 200
      line 275 205 318.5 205
      line 399 205 420.5 205
      line 461.5 205 499 205
      line 587.5 205 600 205
    layer point colour 787882
      line 618 184 596 186 586.5 187.5 581 188 560.5 192 555 193.5 549.5 194.5 522 202 534 205 574 203 618 200
      line 560 189 559 184
      line 574 188 575 182.5
      line 588 187 586 181
      line 600 186 601 180.5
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
    layer stars_dim colour 8c8ca8
      dots 344 76 392 64 420 84 500 68 604 76 282 70 476 86 540 52 366 54 410 60 588 54 316 76 600 86 272 94 486 60 356 88 546 84 394 80
    layer teeth colour ebebdc faint
      line 470 168 488 164 506 168 520 165
      line 478 174 498 171 516 175
      line 486 180 506 178 522 181
    layer ferry colour d2c8b4
      line 313 156 315 160 344 160 348 155 313 156
      line 324 156 324 142
      line 336 156 336 151 344 151 344 156
      line 324 142 315 156
    layer ferry_light colour ffc85a
      dots 324 140
    layer tally colour ebebdc faint
      line 330 218 330 224 336 224 336 218 342 218 342 224 348 224 348 218
      line 326 224 352 218
      line 362 218 362 224 368 224 368 218
      line 440 222 470 222
    layer rope colour aa8250
      line 162 44.5 164.5 44.5 167 44 172 44 178 45 180 46 181 47.5 182 52
      line 186 47 186 150
      line 182 52 182 150
      line 182 184 182 246
      line 186 184 186 246
      line 176 250.5 192 250.5
    layer rope_twist colour 765a38 fine
      line 182 56 186 53.5
      line 182 63 186 60.5
      line 182 70 186 67.5
      line 182 77 186 74.5
      line 182 84 186 81.5
      line 182 91 186 88.5
      line 182 98 186 95.5
      line 182 105 186 102.5
      line 182 112 186 109.5
      line 182 119 186 116.5
      line 182 126 186 123.5
      line 182 133 186 130.5
      line 182 140 186 137.5
      line 182 147 186 144.5
      line 182 190 186 187.5
      line 182 197 186 194.5
      line 182 204 186 201.5
      line 182 211 186 208.5
      line 182 218 186 215.5
      line 182 225 186 222.5
      line 182 232 186 229.5
      line 182 239 186 236.5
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
    layer frame colour aa8250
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
    layer joinery colour 765a38
      line 66 40 162 40 162 49 66 49 66 40
      line 80 25 80 40
      line 148 25 148 40
      dots 28.5 20 199.5 20 28.5 66 28.5 76 199.5 66 199.5 76 28.5 236 199.5 236 76 44.5 152 44.5
      line 27 100 30 98
      line 27 104 31 102
      line 198 118 201 115 198 112
      line 197 126 201 126
    layer boards colour 464650
      line 0 250 14 250
      line 214 250 640 250

picture one_small_light
    # drawn by art/pic_one_small_light.py (art/make.py): change it there
    layer bell colour c49248 bold
      line 66 131 68.5 127.5 80 117.5 84.5 110 87 101 89 91 90 80 92 65 95.5 59.5 103 56.5 114 56 125 56.5 132.5 59.5 136 65 138 80 139 91 141 101 143.5 110 148 117.5 159.5 127.5 162 131
      line 66 131.5 68 133 77.5 135 88 136 94 136 100.5 136.5 127.5 136.5 134 136 140 136 150.5 135 160 133 162 131.5
    layer bell_bands colour c49248
      line 161 131.5 160 130.5 157.5 129.5 147 128 132 127 96 127 88 127.5 81 128 70.5 129.5 68 130.5 67 131.5
      line 92.5 64.5 93 65 95.5 65.5 108.5 67 119.5 67 132.5 65.5 135 65 135.5 64.5
      line 91.5 68.5 94.5 69.5 108 71 120 71 133.5 69.5 136.5 68.5
      line 79 118.5 80 119.5 83.5 120.5 96.5 122 105 122 114 122.5 123 122 131.5 122 144.5 120.5 148 119.5 149 118.5
      line 75 122 76.5 123 86.5 125 114 126.5 141.5 125 151.5 123 153 122
      line 103 56.5 103 52.5 106 50 109 52.5 109 56.5
      line 111 56.5 111 52.5 114 50 117 52.5 117 56.5
      line 119 56.5 119 52.5 122 50 125 52.5 125 56.5
      line 120 134.5 119.5 132.5 117 131.5 114.5 132.5 114 134.5 114.5 137 117 138 119.5 137 120 134.5
    layer bell_shade colour 78582c fine
      line 126.5 62 127.5 66 128.5 74 129 86 131.5 106 132.5 110 135.5 118 139.5 124
      line 129 62 130.5 66 132.5 82 132.5 86 134.5 102 136.5 110 140.5 118 143.5 122 145.5 124
      line 131.5 62 133.5 66 135 78 135 82 137 98 140 110 144.5 118 148.5 122 150 124
      line 135.5 76 137 77.5
      line 136 81 137.5 82.5
      line 136.5 86 138 87.5
      line 137 91 138.5 92.5
      line 138 96 139.5 97.5
      line 138.5 101 140.5 102.5
      line 140 106 142 107.5
      line 142 111 143.5 112.5
    layer bell_light colour ecc478
      line 98.5 64 97 76 97 80 95 100 92 112 87.5 120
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
    layer stonework colour 5c5c64 fine
      line 250 112 262 112
      line 250 164 262 164
      line 618 112 630 112
      line 618 164 630 164
      line 296 214 296 226
      line 392 214 392 226
      line 504 214 504 226
      line 592 214 592 226
      line 342 36 343 46
      line 456 36 455 46
      line 268 48 276 54
      line 604 48 612 54
      line 236 96 250 96
      line 240 176 250 176
      line 232 238 290 238
      line 372 238 420 238
    layer ridge colour 60606a
      line 262 112 274.5 109 281 107 293.5 104.5 300 104 305.5 104 311.5 104.5 328.5 107.5 334.5 108 340 108 351.5 106 369.5 100 380 98 387 98 393.5 99 405 101.5 410 102 417.5 100.5 436 91 444 91 452 95 467 99 473.5 100 480 100 485 99.5 508 93.5 514 92.5 520 92 531.5 93.5 554.5 99.5 560 100 566 100 572 99.5 584.5 98 590 97 600 96 607.5 96.5 618 100
      line 437 91 437.5 87.5 440 86 442.5 87.5 443 91
    layer hills_far colour 464650 fine
      line 262 92 284.5 87.5 296 86 301.5 86 324.5 90 330 90 336 89 354 83 360 82 366.5 82 372.5 82.5 379 84 392 86
      line 500 84 517 81 523 79.5 534.5 78 540 78 551.5 79 557 80.5 574.5 83.5 580 84 586.5 84 593 83.5 605.5 81.5 618 80
    layer slide colour 464650 fine
      line 474 101 479 108 481 116
      line 482 101 489 110 492 118
      line 489 101 497 109 502 117
    layer far_shore colour 787882
      line 262 136 268.5 135 274.5 133.5 287 131.5 293.5 130.5 300 130 305.5 130 317 131.5 328.5 133.5 334.5 134 340 134 351.5 132 363.5 128 380 124 387 123.5 405 126 410 126 417.5 124.5 423.5 122.5 430 121 436.5 120.5 442.5 120.5 450 121 472.5 126 480 126 485.5 125.5 497.5 123.5 510.5 120.5 523.5 118.5 530 118 536.5 118 543 118.5 574.5 123.5 580 124 593.5 124 618 122
      line 435.5 121 435.5 118 440 116.5 444.5 118 444.5 121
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
    layer lake colour 3c78d2 fine
      line 273.5 189 301.5 189
      line 326.5 189 348.5 189
      line 377 189 395.5 189
      line 456.5 189 489 189
      line 522 189 556.5 189
      line 288.5 194 303 194
      line 374.5 194 392.5 194
      line 427.5 194 461.5 194
      line 500.5 194 520.5 194
      line 546.5 194 553 194
      line 277.5 200 308.5 200
      line 355 200 381.5 200
      line 461 200 488.5 200
      line 275 205 318.5 205
      line 399 205 420.5 205
      line 461.5 205 499 205
      line 587.5 205 600 205
    layer point colour 787882
      line 618 184 596 186 586.5 187.5 581 188 560.5 192 555 193.5 549.5 194.5 522 202 534 205 574 203 618 200
      line 560 189 559 184
      line 574 188 575 182.5
      line 588 187 586 181
      line 600 186 601 180.5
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
    layer stars_dim colour 8c8ca8
      dots 344 76 392 64 420 84 500 68 604 76 282 70 476 86 540 52 366 54 410 60 588 54 316 76 600 86 272 94 486 60 356 88 546 84 394 80
    layer lantern colour ffc85a blink 40 10
      line 441 88 440.5 87.5 439.5 87.5 439 88 439.5 88.5 440.5 88.5 441 88
    layer lantern_glow colour 604014
      line 436 88 444 88
      line 440 86 440 90
      line 438.5 86.5 441.5 89.5
      line 438.5 89.5 441.5 86.5
    layer ferry colour d2c8b4
      line 313 156 315 160 344 160 348 155 313 156
      line 324 156 324 142
      line 336 156 336 151 344 151 344 156
      line 324 142 315 156
    layer ferry_light colour ffc85a
      dots 324 140
    layer tally colour ebebdc faint
      line 330 218 330 224 336 224 336 218 342 218 342 224 348 224 348 218
      line 326 224 352 218
      line 362 218 362 224 368 224 368 218
      line 440 222 470 222
    layer rope colour aa8250
      line 162 44.5 164.5 44.5 167 44 172 44 178 45 180 46 181 47.5 182 52
      line 186 47 186 150
      line 182 52 182 150
      line 182 184 182 246
      line 186 184 186 246
      line 176 250.5 192 250.5
    layer rope_twist colour 765a38 fine
      line 182 56 186 53.5
      line 182 63 186 60.5
      line 182 70 186 67.5
      line 182 77 186 74.5
      line 182 84 186 81.5
      line 182 91 186 88.5
      line 182 98 186 95.5
      line 182 105 186 102.5
      line 182 112 186 109.5
      line 182 119 186 116.5
      line 182 126 186 123.5
      line 182 133 186 130.5
      line 182 140 186 137.5
      line 182 147 186 144.5
      line 182 190 186 187.5
      line 182 197 186 194.5
      line 182 204 186 201.5
      line 182 211 186 208.5
      line 182 218 186 215.5
      line 182 225 186 222.5
      line 182 232 186 229.5
      line 182 239 186 236.5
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
    layer frame colour aa8250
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
    layer joinery colour 765a38
      line 66 40 162 40 162 49 66 49 66 40
      line 80 25 80 40
      line 148 25 148 40
      dots 28.5 20 199.5 20 28.5 66 28.5 76 199.5 66 199.5 76 28.5 236 199.5 236 76 44.5 152 44.5
      line 27 100 30 98
      line 27 104 31 102
      line 198 118 201 115 198 112
      line 197 126 201 126
    layer boards colour 464650
      line 0 250 14 250
      line 214 250 640 250

picture missed_ten
    # drawn by art/pic_missed_ten.py (art/make.py): change it there
    layer people colour ffbe3c blink 30 10
      line 214 221 213.5 220 212 220 211.5 221 212 222 213.5 222 214 221
      line 402 226 401.5 225 400 225 399.5 226 400 227 401.5 227 402 226
      line 379.5 213.5 379 212.5 377.5 212.5 377 213.5 377.5 214.5 379 214.5 379.5 213.5
    layer doors_lit colour d2963c flicker
      line 76 256 76 196 94 196 94 256
      line 548 256 548 192 566 192 566 256
    layer door_glow colour 966820 fine
      line 70 250 40 256
      line 100 250 140 256
      line 542 250 510 256
      line 572 250 610 256
    layer p206 colour c4c4cc bold
      line 205 209 204.5 209 203 210 202.5 211.5 202 212 202 213.5 201.5 214.5 201.5 227.5 201 228.5 201 234.5 210 234.5 210 223.5 209.5 222.5 210 216.5 209.5 215.5 209.5 212 209 211.5 208.5 210 207.5 209
      line 203.5 234.5 203.5 237.5 202 238 203.5 238.5 204.5 238.5 205.5 238 205.5 234.5
      line 207 234.5 207 237.5 206.5 238 210 238 208.5 237.5 208.5 234.5
      line 208.5 211.5 209.5 214 209.5 218 208 220.5 206.5 221
      line 204 212 204 213 203.5 214 203.5 218 204.5 220.5 205.5 220.5 206 221 206.5 221
    layer p206_face colour e8ceb0 bold
      line 205 208 205.5 205.5 207.5 204.5 209 205 209.5 205.5 209.5 206.5 210.5 206.5 210 208 209 209 207.5 209
    layer p206_detail colour 969296
      line 206.5 209.5 206.5 228
      line 208.5 206.5 209 206
    layer p206_shade colour 605c64 fine
      line 204 214.5 204.5 215.5
      line 204.5 218 202.5 214.5
      line 202 216.5 204.5 221
      line 204.5 223.5 202 219
      line 202 221.5 204.5 226.5
      line 204.5 229 202 224.5
      line 202 227 204.5 231.5
      line 204 233 201.5 229.5
      line 201.5 232 202 233
    layer p246 colour c4c4cc bold
      line 245 204 242 207 242 208.5 241.5 209 241.5 214.5 242 215.5 242 217 241.5 217.5 241.5 220 241 220.5 241 223.5 240 227 240 229.5 240.5 230 250 230 251 229 250.5 227.5 250.5 225.5 250 224.5 250 222 249.5 221.5 249.5 219 249 218.5 249 214.5 249.5 213.5 249.5 210 248 205 247.5 204.5
      line 245 203.5 244.5 203 244.5 202 244 201 245.5 199.5 247 199.5 249 201
      line 248.5 206.5 250 205 250.5 205 251 203.5 252.5 202 253 200.5 254 199.5 254.5 198
      line 249 208.5 252 205 253 203.5 253 203 254 202 254 201 254.5 200.5 254.5 199.5 255 199
      line 254.5 198 255.5 197
    layer p246_face colour e8ceb0 bold
      line 245 203.5 245.5 203 245.5 201.5 247 200.5 248 200.5 250 202.5 249.5 203 249.5 203.5 248 204.5 247.5 204.5
    layer p246_detail colour 969296
      line 246.5 205 246.5 221
      line 248 202 248.5 202
    layer p246_shade colour 605c64 fine
      line 244 209 244.5 210
      line 244.5 212.5 243 209
      line 242.5 211 244.5 215
      line 244.5 217.5 242.5 213
      line 242.5 215.5 244.5 219.5
      line 244.5 222 242.5 218
      line 242.5 220 244.5 224.5
      line 244 225.5 242 222.5
      line 242 225 242.5 225.5
    layer p408 colour c4c4cc bold
      line 409.5 213 412 215 413 217.5 413 220 413.5 221 413.5 223.5 413 224.5 413 229 413.5 230 413.5 232.5 414 233.5 414 235.5 414.5 236.5 414.5 238.5 415 239.5 415 243.5 414.5 244 403 244 402 242.5 402.5 242 402.5 239.5 403 238.5 403 236.5 403.5 235.5 403.5 232.5 404 232 404 230 404.5 229 404.5 226.5 404 225.5 404 223.5 403.5 222.5 403.5 221.5 404 221 404 219 406 213.5
      line 409 212.5 410 210.5 410 208.5 408.5 207.5 406.5 207.5 404.5 209
      line 405 216 405 217 404.5 217.5 404.5 218.5 404 219.5 404 221 405 224.5 406 225.5 407.5 226
      line 410 216.5 411 220 410.5 224 409.5 225.5 407.5 226
    layer p408_face colour e8ceb0 bold
      line 409 212.5 408.5 210 406.5 208.5 405 209 404.5 210 403 211 404 211.5 404 212.5 405.5 213 406 213.5
    layer p408_detail colour 969296
      line 407.5 214 407.5 233
      line 405.5 210.5 405 210.5
    layer p408_shade colour 605c64 fine
      line 410 219 409.5 220
      line 409.5 223 412 219
      line 412.5 221 409.5 226
      line 409.5 228.5 412.5 224
      line 412.5 226.5 409.5 231.5
      line 409.5 234.5 412.5 229.5
      line 412.5 232.5 409.5 237.5
      line 410.5 239 412.5 235
      line 412.5 238 412 239
    layer p384 colour c4c4cc bold
      line 385 203 386 204 386.5 204 387 205.5 387.5 206 387.5 208 388 209 388 225 380.5 225 380.5 216 381 215.5 381 206 381.5 205.5 381.5 204 382.5 203
      line 386.5 225 386.5 226 386 227 387 228 384.5 228 384.5 225
      line 383 225 383 227.5 383.5 228 380.5 228 381 228 382 227 381.5 226 381.5 225
      line 381.5 205.5 381 207 381 211 381.5 212.5 382 213 383 213 383.5 213.5
      line 385.5 206 386 206.5 386.5 210 385.5 212.5 384.5 213.5 383.5 213.5
    layer p384_face colour e8ceb0 bold
      line 385 202.5 384.5 202 384.5 200.5 383 199.5 382 199.5 381 200.5 381 201 380 201.5 380.5 202 380.5 202.5 381.5 203 382.5 203
    layer p384_detail colour 969296
      line 383.5 203.5 383.5 219.5
      line 382 201 381.5 201
    layer p384_shade colour 605c64 fine
      line 386 208 385 208.5
      line 385 211 387 208
      line 387.5 209.5 385 213.5
      line 385 215.5 387.5 212
      line 387.5 214 385 218
      line 385 220.5 387.5 216.5
      line 387.5 218.5 385 222.5
      line 386 224 387.5 221
      line 387.5 223 387 224
    layer p296 colour c4c4cc bold
      line 295 217.5 292.5 219 291.5 220.5 291.5 221.5 291 222.5 291 225.5 290.5 226.5 290.5 228.5 291 229.5 291 234.5 290.5 235.5 290.5 248 301 248 301 240 300.5 239 300.5 224.5 300 223.5 300 220.5 298 218
      line 293 248 293 251 292 252 291 252 292 252 293 252.5 294.5 252.5 295.5 251.5 295.5 249 295 248
      line 297 248 297 252 301 252 300 252 299 251 299 248
      line 299 221 301 219 302 218.5 307 210.5 307 209.5
      line 300 223 303 220 305 217 307.5 212.5 307.5 211.5 308 210.5
      line 307 209.5 308.5 208
    layer p296_face colour e8ceb0 bold
      line 295 217 295 215 295.5 214 296.5 213 298.5 213 299.5 213.5 300.5 215 301.5 215 300.5 216 300.5 217 299 218 298 218
    layer p296_detail colour 969296
      line 296.5 218.5 297 228 297 240
      line 299 215 299.5 214.5
    layer p296_shade colour 605c64 fine
      line 293.5 224 294.5 225.5
      line 294.5 228.5 291.5 224
      line 291.5 226.5 294.5 232
      line 294.5 235 291 229.5
      line 291 233 294.5 238
      line 294.5 241.5 291 236
      line 291 239 294.5 244.5
      line 293.5 246 291 242
      line 291 245 291.5 246
    layer tower colour 969696 bold
      line 260 256 260 70 320 30 380 70 380 256
      line 300 136 300 128.5 299.5 125.5 299.5 120 299 117.5 299 112 298.5 109.5 298.5 100 299.5 93.5 301 89.5 304.5 84.5 311 80 313.5 79 318 78 322 78 326.5 79 329 80 335.5 84.5 337.5 87 339 89.5 340 92 341 95.5 341 97.5 341.5 100 341.5 109.5 341 112 341 117.5 340.5 120 340.5 125.5 340 128.5 340 136
      line 296 136 344 136
      line 304 256 303.5 243 303 240.5 303 226 304 222 305 219.5 308 215 312 211 318 208 322 208 328 211 332 215 333.5 217 335 219.5 336 222 337 226 337 240.5 336.5 243 336 256
    layer bell colour c49248 bold
      line 309 130 311 126.5 312 124 312.5 122 312.5 114 315 106 316 104 318 102.5 320 102 322 102.5 324 104 325 106 327 112 327.5 114 327.5 122 329 126.5 331 130 309 130
      line 320 102 320 92
    layer courses colour 585860 fine
      line 260 160 300 160
      line 340 160 380 160
      line 260 190 300 190
      line 340 190 380 190
      line 280 140 280 160
      line 360 160 360 190
      line 272 190 272 220
      line 268 76 372 76
    layer houses colour 60606a
      line 0 120 60 100 120 118 120 256
      line 120 140 170 126 214 138 214 236
      line 640 112 580 96 520 116 520 256
      line 520 138 470 124 426 136 426 236
      line 140 160 156 160 156 176 140 176 140 160
      line 486 156 502 156 502 172 486 172 486 156
    layer lane colour 464650
      line 120 256 260 226
      line 520 256 380 226
    layer stars colour dcdceb
      line 138.5 52 141.5 52
      line 140 50.5 140 53.5
      line 468 40 472 40
      line 470 38 470 42
    layer stars_dim colour 8c8ca8
      dots 60 30 200 22 540 24 600 60 420 18 230 80 410 70

picture caught
    # drawn by art/pic_caught.py (art/make.py): change it there
    layer lamp colour ffbe3c flicker
      line 291 129 289.5 126 291 123 292.5 126 291 129
    layer lamp_case colour 969696
      line 287 131 287 122 291 119 295 122 295 131 287 131
    layer lamp_glow colour 966820 fine
      line 279 126 303 126
      line 291 119.5 291 132.5
      line 287.5 122.5 294.5 129.5
      line 287.5 129.5 294.5 122.5
      line 289 101.5 293 101.5
      line 282.5 105 299.5 105
      line 275 108.5 307 108.5
      line 267.5 112 314.5 112
      line 260.5 115.5 279 115.5
      line 255.5 118.5 279 118.5
      line 252.5 122 279 122
      line 251 125.5 279 125.5
      line 251.5 129 279 129
      line 254.5 132.5 279 132.5
      line 259 135.5 279 135.5
      line 265 139 279 139
      line 272.5 142.5 279 142.5
    layer light_below colour 5a3e14 fine
      line 171 196 271 196
      line 175 203 267 203
      line 179 210 263 210
      line 183 217 259 217
      line 187 224 255 224
      line 191 231 251 231
      line 195 238 247 238
      line 199 245 243 245
    layer oake colour c4c4cc bold
      line 329 139 324.5 140 319.5 142 315 145 314 147 313 152 313 159.5 313.5 162.5 313.5 165.5 314.5 170.5 314.5 173 315.5 177.5 315.5 179.5 316 182
      line 341 136 343 137 347 140 348.5 142 349.5 144.5 350 148 350 155 349.5 158 348.5 171.5 347.5 176.5 347.5 179.5 347 182
      line 316 182 316 184.5 315.5 187.5 315.5 193 315 195.5 315 200.5 314.5 203 314.5 207.5 314 209.5 314 212
      line 327 182 327 184.5 326.5 187.5 326.5 193 326 195.5 326 200.5 325.5 203 325.5 207.5 325 209.5 325 212
      line 331 182 331 184.5 331.5 187.5 331.5 193 332 195.5 332 200.5 332.5 203 332.5 207.5 333 209.5 333 212
      line 347 182 347 184.5 346.5 187.5 346.5 193 346 195.5 346 200.5 345.5 203 345.5 207.5 345 209.5 345 212
      line 314 212 308 214 308 215 325 215 325 212
      line 333 212 331 215 346 215 345 212
      line 315 145 308 142 300 136 294 130
      line 314 152 306 148 304 146.5 300 143 292 135
      line 294 130 291 129 289 132 290 133.5 292 135
      line 349 166 349 176 347.5 179 346 180 345 179 344 176 344.5 168.5 345 166
    layer oake_face colour e8ceb0 bold
      line 328 126 328 123 329 118 332 114 334 113 337 113 340 114 342.5 115.5 344 118 344.5 121 344.5 124 344 126 343 128
      line 328 126 325.5 127.5 326 128.5 324.5 131 326.5 131.5 326 133.5 326.5 136 328 137.5 330 138.5 335 138.5 337.5 137.5 340 135.5 343 128
    layer oake_detail colour 969296
      line 329 139 332 148 333 156
      line 338 138 335.5 145.5 334.5 151 333.5 153.5 333 156
      line 316 172 347 172
      line 316 182 347 182
      dots 333 160
      dots 333 166
      line 328 124 342 122
      line 328.5 127.5 330.5 127.5
      line 340 125 342 127 341 130
    layer oake_shade colour 605c64 fine
      line 346.5 142.5 347.5 144
      line 347.5 149 343.5 142.5
      line 340.5 142.5 347.5 154
      line 347.5 159 337.5 142.5
      line 336 145 347 164
      line 347 169 336 150
      line 336 155.5 347 174
      line 347 179 336 160.5
      line 336 166 344 179.5
      line 341 179.5 336 171
      line 336 176 338 179.5
    layer office colour 60606a
      line 360 0 360 214 640 214
      line 360 40 640 40
    layer door colour ffb040 flicker
      line 372 214 372 120 410 120 410 214
    layer office_window colour ffb040
      line 440 60 490 60 490 100 440 100 440 60
      line 465 60 465 100
    layer window_glow colour 966820 fine
      line 436 106 494 106
      line 430 112 500 112
      line 376 220 420 220
      line 380 226 440 226
    layer skiff colour 6e645c bold
      line 150 230 154 233 157 236 159 237.5 163.5 240 172 242.5 173.5 242.5 178 243.5 190 244 192.5 244.5 200.5 244.5 203.5 245 238 245 240.5 245.5 249 245.5 252 245 265 245 267.5 244.5 272 244.5 276.5 243.5 278.5 243.5 283.5 242 286.5 240.5 291 237.5 295.5 231.5 296.5 229.5 300 226
      line 150 230 169.5 230 172 229.5 207 229.5 209.5 229 227 229 229.5 228.5 242 228.5 244.5 228 254.5 228 257 227.5 267 227.5 269.5 227 280 227 282.5 226.5 292.5 226.5 295 226 300 226
    layer reeds colour 78965a
      line 22.5 256 23.5 231 25 206.5 29 162
      line 23.5 231 34 222 44 220.5 54.5 226
      line 30 256 29.5 233 26.5 171
      line 29.5 233 22 226.5 14 225.5 6.5 229.5
      line 45 256 42 216 37 180
      line 52.5 256 52 232.5 50.5 210.5 49.5 189 48 169
      line 52 232.5 41 223.5 30 222 19.5 228
      line 67 256 67.5 237 68.5 219 69.5 202 71 185.5
      line 67.5 237 76 230 84.5 228.5 93.5 233
      line 77 256 77 223 76.5 207.5 76.5 193
      line 87 256 89 223 92 193.5
      line 88 239 80.5 232.5 72.5 231.5 65 236
      line 94.5 256 94.5 236.5 95.5 183
      line 106.5 256 105.5 234.5 104 214 102.5 195 100.5 176.5
      line 119.5 256 119 231.5 119 185.5 118.5 164
      line 119 231.5 107 221 95 219.5 83 226
      line 132 256 132 238.5 132.5 221.5 132.5 190.5
      line 500.5 256 498.5 206.5 497 184 495 162
      line 509.5 256 506.5 218 501.5 183.5
      line 525 256 527 206 530 161
      line 536 256 540 160.5
      line 538 206 549 196.5 560 195 571 201
      line 545 256 545.5 238 545.5 205 546 189.5
      line 560 256 555.5 204 553 188
      line 558.5 238 552 232 545 231 538 234.5
      line 571.5 256 571 185 570.5 164
      line 571 207.5 558 196.5 545 194.5 531.5 202
      line 585 256 585.5 236.5 588 183.5
      line 597 256 596.5 238.5 593.5 190.5
      line 595.5 221.5 586.5 214 577.5 212.5 568.5 217.5
      line 605.5 256 604 193.5 603 175
      line 604.5 213.5 597 207 589 205.5 581.5 210
      line 621 256 622 219.5 624 186.5
      line 622 219.5 631.5 211.5 640 210 640 215
      line 635 256 634 221 633 204.5 632.5 189
      line 634 221 640 215.5 640 214.5 640 218
    layer reeds_far colour 485c3a fine
      line 8 256 9 191
      line 17 256 16.5 195
      line 26 256 23.5 199
      line 35 256 35 199
      line 44 256 44 197
      line 53 256 53 193
      line 62 256 64.5 189.5
      line 71 256 73.5 202
      line 80 256 80 200.5
      line 89 256 90 197.5
      line 98 256 96.5 193
      line 107 256 106 193
      line 116 256 119 193.5
      line 125 256 124.5 194.5
      line 134 256 136 195.5
    layer lake colour 22447a fine
      line 0 150 300 150
      line 13.5 160.5 30 160.5
      line 51.5 160.5 63.5 160.5
      line 83 160.5 99.5 160.5
      line 138 160.5 160 160.5
      line 176.5 160.5 198 160.5
      line 215 160.5 239 160.5
      line 265 160.5 296 160.5
      line 317 160.5 340 160.5
      line 26 172.5 53 172.5
      line 70.5 172.5 102 172.5
      line 128 172.5 148 172.5
      line 169.5 172.5 202 172.5
      line 221 172.5 251 172.5
      line 281 172.5 309.5 172.5
      line 336 172.5 340 172.5
      line 18 186.5 34 186.5
      line 94 186.5 130.5 186.5
      line 157 186.5 169 186.5
      line 213.5 186.5 228.5 186.5
      line 278.5 186.5 302.5 186.5
      line 16.5 202 51 202
      line 113.5 202 143 202
      line 194 202 215.5 202
      line 244.5 202 258.5 202
      line 323 202 340 202
