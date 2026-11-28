# The lake: three stretches of water between the reeds and the far shore.
# You row facing astern, so each picture looks back at the town.

room west_water "West Water"
  description:
    Open water, black and still. You pull, and the town slides away over
    the stern: the quay lights, the yellow window of the office, the tower
    standing up dark above the roofs. The reeds are west. Ahead of you,
    behind your back, is the far shore.
  exit west reed_bank
  exit east the_teeth
  spot 320 236
  art
    layer hills colour far
      line 60 112 160 96 300 88
      line 332 88 460 98 580 112
    layer town colour stone
      line 112 120 112 112 124 106 136 112 136 118 206 116 206 108 222 100 238 108 238 114 300 112
      line 332 112 376 110 376 104 390 97 404 104 404 110 520 118
      line 300 112 300 60 316 46 332 60 332 112
      line 316 64 316 76
      line 100 124 540 126
    layer ferry_hull colour far
      line 384 120 472 120 466 125 390 125 384 120
    layer town_lights colour flame flicker
      dots 150 114 196 112 350 108 388 117 468 117
    layer office colour amber
      rect 256 109 6 4
    layer reflections colour glow
      line 259 130 259 146
      line 388 130 388 140
      line 468 130 468 138
    layer water colour lake drift 8 0 300
      line 40 146 96 146
      line 180 158 250 158
      line 352 148 412 148
      line 470 168 560 168
      line 410 196 510 196
    layer stern colour plank
      line 200 256 250 214 390 214 440 256
      line 250 214 286 205 354 205 390 214
      line 262 230 378 230
    layer strakes colour oak
      line 222 256 258 224
      line 418 256 382 224
    layer oars colour plank
      line 112 230 250 226
      line 390 226 528 230
      line 84 226 114 227 114 233 84 236
      line 556 226 526 227 526 233 556 236

room the_teeth "Over the Teeth"
  description:
    Halfway over. The town is small behind the stern now, and the far shore
    is a black wall over your shoulder. The water here moves oddly, folding
    over itself as if something lay just under it.
  exit west west_water
  exit east east_water
  spot 320 236
  art
    layer hills colour far
      line 150 120 316 106
      line 332 106 490 120
    layer town colour stone
      line 200 122 224 120 224 116 234 112 244 116 244 120 316 115
      line 332 115 352 115 352 111 364 107 376 111 376 117 440 120
      line 316 115 316 90 324 82 332 90 332 115
      line 196 124 444 124
    layer town_lights colour flame flicker
      dots 230 118 300 117 380 116
    layer reflections colour glow
      line 230 127 230 133
      line 380 127 380 133
    layer water colour lake drift 8 0 240
      line 40 150 100 150
      line 160 160 240 158
      line 330 152 410 154
      line 470 164 560 162
    layer folds colour lake drift 4 0 120
      line 100 184 130 178 160 184
      line 420 188 450 182 480 188
    layer swirl colour lake_far
      line 456 200 486 196 506 202
    layer stern colour plank
      line 200 256 250 214 390 214 440 256
      line 250 214 286 205 354 205 390 214
      line 262 230 378 230
    layer strakes colour oak
      line 222 256 258 224
      line 418 256 382 224
    layer oars colour plank
      line 112 230 250 226
      line 390 226 528 230
      line 84 226 114 227 114 233 84 236
      line 556 226 526 227 526 233 556 236
    layer gravel colour chalk reveal gravel_seen "You hold the lantern low over the side. Under two feet of water, pale and close enough to touch, the gravel goes by: stones the size of hens' eggs, piled in ridges, where the chart says six fathoms." at 560 216
      line 470 206 500 200 530 208 560 202 600 210
      line 480 222 510 216 540 224 570 218 610 224
      line 490 238 520 232 550 240 590 234
      dots 486 212 516 210 548 214 580 210 506 228 538 230 570 228 600 230 528 246 578 244

event oar_strikes enter the_teeth
  if not oar_struck
  say: Your oar comes down on something that grates. Stone. You lift the blade and the skiff slides on, scraping once under the keel, and floats free.
  set oar_struck
  sound grind

object teeth_water "water"
  nouns water side gravel stones teeth bar lake
  in the_teeth
  scenery
  at 560 216
  description: Black, moving oddly, folding over itself.

event gravel_found when gravel_seen
  achieve gravel

room east_water "East Water"
  description:
    Deep again. The town is a scatter of sparks behind the stern, the tower
    a dark peg among them. The far shore is close now behind you: you hear
    small waves on shingle.
  exit west the_teeth
  exit east landing
  spot 320 236
  art
    layer hills colour far
      line 220 124 270 119 318 116
      line 326 116 370 118 420 124
    layer town colour stone
      line 240 124 258 123 258 120 266 117 274 120 274 122 318 121
      line 326 121 352 121 352 119 360 116 368 119 368 123 400 124
      line 318 121 318 106 322 101 326 106 326 121
    layer town_lights colour flame flicker
      dots 262 122 300 121 344 122 390 123
    layer reflections colour glow
      line 300 126 300 131
    layer water colour lake drift 8 0 300
      line 40 154 120 154
      line 200 164 280 164
      line 360 152 440 152
      line 500 168 600 168
      line 80 196 160 196
    layer stern colour plank
      line 200 256 250 214 390 214 440 256
      line 250 214 286 205 354 205 390 214
      line 262 230 378 230
    layer strakes colour oak
      line 222 256 258 224
      line 418 256 382 224
    layer oars colour plank
      line 112 230 250 226
      line 390 226 528 230
      line 84 226 114 227 114 233 84 236
      line 556 226 526 227 526 233 556 236

on go east if in west_water
  say: You pull on into the dark.
  minutes 8
  sound oar
  continue

on go west if in west_water
  say: You turn the skiff and row back into the reeds.
  minutes 8
  sound oar
  continue

on go east if in the_teeth
  say: You pull clear of the folding water.
  minutes 8
  sound oar
  continue

on go west if in the_teeth
  minutes 8
  sound oar
  continue

on go east if in east_water
  say: The skiff's bow runs up on shingle with a long hiss. You step out into ankle-deep water and drag it up the beach.
  minutes 8
  sound oar
  continue

on go west if in east_water
  minutes 8
  sound oar
  continue

on row if in west_water
  say: East, to the far shore, or west, back to the reeds.

on row if in the_teeth
  say: East, to the far shore, or west, back to the town.

on row if in east_water
  say: East, to the shore, or west, back over the Teeth.

on jump if in west_water
  say: You have the oars and the night is short. Stay in the boat.

on jump if in the_teeth
  say: You have the oars and the night is short. Stay in the boat.

on jump if in east_water
  say: You have the oars and the night is short. Stay in the boat.
