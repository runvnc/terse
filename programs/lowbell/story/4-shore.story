# The far shore: the landing, the lamp hut and its lamp room, the hill
# behind it, and the old survey cairn. Every place but the cairn's open
# crest is dark: the lantern shows it where the beam falls.

room landing "The Landing"
  dark
  description:
    A shingle beach under a low black bank. Ines Marl's skiff lies drawn up
    where you left it. A path climbs from the beach toward a squat shape on
    the slope above: the lamp hut. The lake is west.
  exit west east_water
  exit north hut_outside
  exit up hut_outside
  spot 300 236
  art
    # drawn by art/pic_landing.py (art/make.py): change it there
    layer skiff colour 6e645c bold
      line 112 204 118 207 119.5 208.5 121.5 209.5 124 210.5 132 212.5
      line 132 212.5 134 212.5 136 213 143 213.5 145.5 214 159 214.5
      line 159 214.5 161.5 215 205.5 215 208 214.5 215.5 214.5 218 214
      line 112 204 115 210 118 214 122.5 218.5 124.5 220 133.5 222.5
      line 133.5 222.5 135.5 222.5 137.5 223 139.5 223 142 223.5 146.5 223.5
      line 146.5 223.5 149 224 154.5 224 157 224.5 165.5 224.5 168.5 225
      line 168.5 225 198 225 200.5 224.5 214.5 224.5 217 224 225 224
    layer skiff_1 colour 6e645c bold
      line 218 214 225.5 213.5 231.5 212.5 234 212.5 252.5 208.5 254.5 208.5
      line 254.5 208.5 260.5 207 266 204
      line 225 224 227.5 223.5 234 223.5 236.5 223 247.5 222.5 252.5 221.5
      line 252.5 221.5 254.5 221.5 258 220.5 260 220.5 262 220 266 204
    layer skiff_boards colour 765a38 fine
      line 117 210 125 214 132.5 216.5 138 217.5 141.5 217.5 148 218.5
      line 148 218.5 153 218.5 155.5 219 163 219 166 219.5 211.5 219.5
      line 150 214.5 150 210
    layer skiff_boards_1 colour 765a38 fine
      line 211.5 219.5 214 219 224.5 219 227 218.5 236 218.5 253 216
      line 253 216 256.5 215 258.5 214 263 213
      line 214 214.5 214 210
    layer skiff_oars colour aa8250
      line 138 210 238 204
      line 142 213 244 207.5
    layer skiff_oars_1 colour aa8250
      line 238 204 254 202 256 205 244 207.5
    layer bank colour 969696
      line 0 120 8 119 48 112.5 56 111.5 80 110 88 110
      line 88 110 112 113 128 116 144 118 160 118 168 117
      line 168 117 176 115.5 191.5 111.5 207.5 106.5 223.5 102.5 231.5 101
    layer bank_1 colour 969696
      line 0 176 16 175 23.5 174 39.5 173 47 172 111.5 168
      line 111.5 168 150.5 168 158.5 168.5 166.5 168.5 191 170 199.5 170
    layer bank_2 colour 969696
      line 231.5 101 240 100 256 100 280 103 288.5 104.5 313.5 107.5
      line 313.5 107.5 322 108 330 108 346.5 107 371 104 387.5 101
    layer bank_3 colour 969696
      line 199.5 170 215.5 171 239 171.5 246 172 277.5 172 286 171.5
      line 286 171.5 293.5 171.5 309 170.5 316 170.5 345 168.5 352.5 168.5
      line 352.5 168.5 360 168
    layer bank_4 colour 969696
      line 387.5 101 395.5 100 412 97 420 96
      line 500 96 506 107 520 110 545 110 587 107.5 596.5 106.5
    layer bank_5 colour 969696
      line 400 166 408 166.5 416 166.5 432 167.5 440 167.5 456 168.5
      line 456 168.5 464 168.5 480 169.5 496 169.5 504 170 536 170
      line 536 170 544 169.5 560 169.5 576 168.5 584 168.5 600 167.5
    layer bank_6 colour 969696
      line 596.5 106.5 640 104
    layer bank_7 colour 969696
      line 600 167.5 608 167.5 624 166.5 632 166.5 640 166
    layer ridge colour 60606a
      line 0 84 10 83 20 81.5 61 77.5 71.5 76 143 68.5
    layer ridge_1 colour 60606a
      line 143 68.5 153 67 182.5 64 192.5 62.5 211.5 60.5 272.5 52
      line 272.5 52 283 51 420 30
    layer ridge_2 colour 60606a
      line 524 36 640 46
    layer hut colour 969696 bold
      line 420 96 420 60 460 40 500 60 500 96
      line 452 96 452 74 468 74 468 96
      line 446 40 446 26 474 26 474 40
      line 443 26 460 15 477 26 443 26
    layer hut_detail colour 5c5c64 fine
      line 424 82 446 82
      line 474 82 496 82
      line 424 70 440 70
      line 480 70 496 70
      line 455 26 455 40
      line 465 26 465 40
    layer path colour 464650
      line 300 256 321 213.5 325.5 206.5 334.5 194 345 183 374.5 155.5
      line 360 256 363 248 370.5 223.5 376.5 207.5 383.5 192.5 391.5 178
    layer path_1 colour 464650
      line 374.5 155.5 430 100
    layer path_2 colour 464650
      line 391.5 178 405 157 410 150 424.5 131 450 100
    layer path_stones colour 5c5c64
      line 342 236 339 238.5 331.5 239 327.5 236.5 330 233.5 338 233
      line 338 233 342 236
      line 358 208.5 354.5 211 349.5 211 345.5 207.5 347.5 206 355.5 205.5
      line 355.5 205.5 358 208.5
      line 377 181.5 375.5 184 369.5 184 366 182 369 180 376 180
      line 376 180 377 181.5
      line 397 160.5 395 161.5 390 162 387 160.5 390 158 395 158.5
      line 395 158.5 397 160.5
    layer path_stones_1 colour 5c5c64
      line 432 118 430.5 119.5 425 119.5 423.5 118 425.5 116.5 429 116.5
      line 429 116.5 432 118
    layer path_stones_2 colour 5c5c64
      line 414.5 138.5 411.5 140 407.5 139.5 406 138.5 407.5 136.5 412 136
      line 412 136 414.5 138.5
    layer shingle colour 464650 fine
      line 13 220.5 15.5 218.5 18 220.5
      line 119.5 181.5 120.5 180 121.5 181.5
      line 73 190 74.5 188.5 76 190
      line 27.5 193.5 29 192 30.5 193.5
      line 76 188 77 186.5 78.5 188
      line 154 237 155.5 235.5 157.5 234.5 160.5 237
      line 148 192.5 149.5 191 151 192.5
      line 85.5 185.5 86.5 184 88 185.5
      line 56.5 221 59.5 219 62 221
      line 40.5 202 42.5 200.5 44.5 202
    layer shingle_1 colour 464650 fine
      line 249.5 183 251 182 252 183
      line 294.5 183 295.5 182 297 183
      line 320.5 187 322 186 323 187
      line 276 234.5 279 232 282 234.5
      line 273.5 182 274.5 181 275.5 182
    layer shingle_2 colour 464650 fine
      line 578.5 188 579.5 186.5 581 188
      line 432.5 241 434 239 436 238 437.5 239 439 241
      line 483 190.5 484.5 189 486 190.5
      line 404 197 406 195.5 407.5 197
      line 420.5 240 422 238 423.5 237 425.5 238 427 240
      line 551 208.5 553 206.5 555.5 208.5
      line 420.5 233.5 424 231 427 233.5
      line 542 194 543.5 192.5 545 194
      line 422 227 424.5 224.5 427.5 227
      line 507 227 510 225 512.5 227
    layer shingle_3 colour 464650 fine
      line 624 200 626 198.5 627.5 200
    layer tufts colour 485c3a fine
      line 200 104 198 98
    layer tufts_1 colour 485c3a fine
      line 40 172 38 166
      line 41.5 172 42 165
      line 43 172 46 167
      line 90 169 88 163
      line 91.5 169 92 162
      line 93 169 96 164
    layer tufts_2 colour 485c3a fine
      line 300 106 298 100
      line 301.5 106 302 99
      line 303 106 306 101
      line 201.5 104 202 97
      line 203 104 206 99
    layer tufts_3 colour 485c3a fine
      line 210 171 208 165
      line 211.5 171 212 164
      line 213 171 216 166
    layer tufts_4 colour 485c3a fine
      line 530 170 528 164
      line 531.5 170 532 163
      line 533 170 536 165
      line 590 167 588 161
      line 591.5 167 592 160
      line 593 167 596 162
    layer water colour 3c78d2 fine
      line 0 250 2.5 250 5 249.5 12.5 249.5 15 249 20 249
      line 20 249 22.5 248.5 30 248.5 32.5 248 52.5 248 55 248.5
      line 55 248.5 62.5 248.5 65 249 85 249 87.5 248.5 100 248
      line 100 248 102.5 247.5 120 246
      line 4.5 250 32.5 250
      line 73.5 250 93.5 250
      line 126 250 148 250
      line 24.5 253 54.5 253
      line 119.5 253 152.5 253
    layer water_1 colour 3c78d2 fine
      line 204 250 230 250
      line 262.5 250 282.5 250
      line 334 250 345.5 250
      line 234 253 260 253
      line 323.5 253 358 253
    layer water_2 colour 3c78d2 fine
      line 520 252 522.5 252 525 251.5 532.5 251.5 535 251 542.5 251
      line 542.5 251 545 250.5 550 250.5 552.5 250 560 250 562.5 249.5
      line 562.5 249.5 572.5 249.5 575 249 587.5 249 590 248.5 620 248.5
      line 410.5 250 421 250
      line 472.5 250 486.5 250
      line 554 250 581.5 250
      line 415.5 253 433 253
      line 494.5 253 516 253
    layer water_3 colour 3c78d2 fine
      line 620 248.5 622.5 248 640 248
      line 614 250 637 250
      line 585.5 253 618.5 253
    layer wash colour 22447a fine
      line 130 252 135 252 137.5 252.5 144.5 252.5 147 253 154.5 253
      line 154.5 253 157 253.5 167 253.5 169.5 254 204.5 254 207 253.5
    layer wash_1 colour 22447a fine
      line 207 253.5 227.5 253.5 230 253 240 253

on go west if in landing
  say: You push the skiff off the shingle and row out into the dark.
  minutes 8
  sound oar
  continue

room hut_outside "Outside the Lamp Hut"
  dark
  description:
    A squat stone hut with the lamp room on its roof, a round glass lantern
    house as big as a cart. The door is oak bound with iron, and locked.
    The path goes down to the landing; behind the hut a sheep track climbs
    the hill.
  note if hatch_open: The oil hatch low in the wall stands open.
  note if far_lamp_shows: Light stands in the glass on the roof.
  exit down landing
  exit south landing
  exit up hillside
  exit east hillside
  exit in lamp_room if hatch_open otherwise "The door is locked. The boy from Kell has the key, and he is over the hill."
  spot 300 240
  art
    layer lens_lit colour flame flicker if far_lamp_shows
      poly 326 80 324 85 320 87 316 85 314 80 316 75 320 73 324 75
      line 346 80 400 80
      line 240 80 294 80
    layer rays colour glow if far_lamp_shows
      line 400 72 640 36
      line 400 88 640 90
      line 240 72 0 36
      line 240 88 0 100
    layer stains colour chalk reveal hatch_seen "The beam runs low along the wall and finds dark stains on the stone, years of spilt oil, running down to a square lip set into the masonry: an oil hatch, the size of a barrel's end, where the keeper's oil was passed in." at 220 216
      line 190 180 196 210 192 232
      line 214 176 218 204 214 226
      rect 200 222 44 24
      line 200 222 244 222
    # drawn by art/pic_hut_outside.py (art/make.py): change it there
    layer lantern_house colour 969696 bold
      line 240 104 240 40
      line 240 40 241 41 244 42 255.5 43.5 273 45 307.5 46
      line 307.5 46 332.5 46 367 45 384.5 43.5 396 42 399 41
      line 399 41 400 40
      line 240 104 241 105 244 106 255.5 107.5 273 109 307.5 110
      line 307.5 110 332.5 110 367 109 384.5 107.5 396 106 399 105
      line 399 105 400 104
      line 238 40 246 34.5 254.5 29.5 257 28.5 259.5 27 266 24.5
      line 266 24.5 268.5 24 281 20 311 14 329 14 359 20
      line 359 20 361.5 21 374 24.5 380.5 27 390 32 402 40
      line 323 10 322 8 320 7 318 8 317 10 318 12
      line 318 12 320 13 322 12 323 10
      line 320 13 320 14
    layer lantern_house_1 colour 969696 bold
      line 400 40 400 104
    layer glazing colour a0aabe
      line 246 42.5 246 106.5
      line 263.5 44 263.5 108
      line 289.5 45.5 289.5 109.5
      line 320 46 320 110
      line 350.5 45.5 350.5 109.5
      line 376.5 44 376.5 108
      line 394 42.5 394 106.5
    layer lattice colour 646a7c fine
      line 240 60 246 84
      line 240 84 246 60
      line 246 60 263.5 84
      line 246 84 263.5 60
      line 263.5 60 289.5 84
      line 263.5 84 289.5 60
      line 289.5 60 320 84
      line 289.5 84 320 60
      line 320 60 350.5 84
      line 320 84 350.5 60
      line 350.5 60 376.5 84
      line 350.5 84 376.5 60
      line 376.5 60 394 84
      line 376.5 84 394 60
      line 394 60 400 84
      line 394 84 400 60
      line 240 72 241 73 245 74 258.5 76 306 78 334 78
      line 334 78 381.5 76 395 74 399 73 400 72
    layer gallery colour 969696
      line 226 118 226 104 414 104 414 118
      line 226 110 414 110
      line 232 104 232 110
      line 244 104 244 110
      line 256 104 256 110
      line 268 104 268 110
      line 280 104 280 110
      line 292 104 292 110
      line 304 104 304 110
      line 316 104 316 110
      line 328 104 328 110
      line 340 104 340 110
      line 352 104 352 110
      line 364 104 364 110
      line 376 104 376 110
      line 388 104 388 110
    layer gallery_1 colour 969696
      line 400 104 400 110
    layer lens colour 464650
      line 346 80 338 98 320 106 302 98 294 80 302 62
      line 302 62 320 54 338 62 346 80
      line 334 80 330 90 320 94 310 90 306 80 310 70
      line 310 70 320 66 330 70 334 80
      dots 320 80
    layer hut colour 969696 bold
      line 120 126 520 126 512 118 128 118 120 126
    layer hut_1 colour 969696 bold
      line 140 246 140 126 500 126 500 246
    layer quoins colour 969696
      line 140 141 154 141 154 126
      line 140 156 148 156 148 141
      line 140 171 154 171 154 156
      line 140 186 148 186 148 171
      line 140 201 154 201 154 186
      line 140 216 148 216 148 201
      line 140 231 154 231 154 216
      line 140 246 148 246 148 231
    layer quoins_1 colour 969696
      line 500 141 486 141 486 126
      line 500 156 492 156 492 141
      line 500 171 486 171 486 156
      line 500 186 492 186 492 171
      line 500 201 486 201 486 186
      line 500 216 492 216 492 201
      line 500 231 486 231 486 216
      line 500 246 492 246 492 231
    layer courses colour 5c5c64 fine
      line 160 150 230 150
      line 160 176 182 176
    layer courses_1 colour 5c5c64 fine
      line 258 150 330 150
      line 350 150 410 150
      line 252 176 334 176
      line 344 176 410 176
      line 260 202 412 202
      line 300 126 300 150
      line 380 150 380 176
      line 300 176 300 202
      line 334 160 344 160 344 184 334 184 334 160
    layer courses_2 colour 5c5c64 fine
      line 476 202 486 202
    layer door colour aa8250 bold
      line 420 246 420 160 470 160 470 246
      line 412 160 478 160
    layer door_planks colour 765a38
      line 437 160 437 246
      line 453 160 453 246
    layer straps colour 82828c
      line 420 176 462 176
      line 464 176 463 174.5 461 174.5 460 176 461 177.5 463 177.5
      line 463 177.5 464 176
      line 420 228 462 228
      line 464 228 463 226.5 461 226.5 460 228 461 229.5 463 229.5
      line 463 229.5 464 228
      dots 426 176 446 176 426 228 446 228
    layer padlock colour 82828c bold
      line 440 198 450 198 450 208 440 208 440 198
      line 448.5 198 448.5 196.5 447.5 195 446.5 194 445 193.5 443.5 194
      line 443.5 194 442.5 195 441.5 196.5 441.5 198
      line 445 202 445 204.5
    layer hill colour 60606a
      line 80 120 88.5 118.5 96.5 118 111 118 132.5 120 140 120
    layer hill_1 colour 60606a
      line 0 150 30 138 37.5 134.5 52.5 128.5 66.5 123.5 80 120
    layer hill_2 colour 60606a
      line 500 120 515.5 118 523.5 117.5 546.5 114.5 554.5 114 585.5 110
    layer hill_3 colour 60606a
      line 585.5 110 593.5 109.5 616.5 106.5 624.5 106 640 104
    layer ground colour 464650
      line 0 246 640 246
    layer tufts colour 485c3a fine
      line 40 246 38 238
      line 42 246 43 237
      line 44 246 48 240
      line 70 246 68 238
      line 72 246 73 237
      line 74 246 78 240
      line 110 246 108 238
      line 112 246 113 237
      line 114 246 118 240
    layer tufts_1 colour 485c3a fine
      line 530 246 528 238
      line 532 246 533 237
      line 534 246 538 240
      line 566 246 564 238
      line 568 246 569 237
      line 570 246 574 240
    layer tufts_2 colour 485c3a fine
      line 604 246 602 238
      line 606 246 607 237
      line 608 246 612 240
    layer stars colour 8c8ca8
      dots 60 40 160 70 480 50 580 30 540 80 120 20

object hut_door "door"
  nouns door padlock lock
  adjectives oak iron hut
  in hut_outside
  scenery
  at 444 200
  description: Oak, bound with iron, with a padlock as big as your fist. The keeper's key fits it, and the keeper is over the hill.

object hut "lamp hut"
  nouns hut house glass wall walls stone masonry stains
  adjectives lamp squat stone round
  in hut_outside
  scenery
  at 220 216
  description: Dry stone, mortared, older than the town's quay. The lantern house on its roof is dark glass.

object hatch "oil hatch"
  nouns hatch lip
  adjectives oil square
  in nowhere
  scenery
  at 222 234
  description: A square wooden hatch set low in the wall, for passing in oil. It has a ring to pull and no lock.
  figure
    # drawn by art/fig_hatch.py (art/make.py): change it there
    layer hatch colour aa8250 bold
      line -22 -12 22 -12 22 12 -22 12 -22 -12
    layer hatch_lip colour 969696
      line -26 -15 26 -15 26 13 -26 13 -26 -15
    layer hatch_planks colour 765a38 fine
      line -22 -4 22 -4
      line -22 4 22 4
    layer hatch_ring colour 82828c
      line 3 1.5 2.5 -0.5 1 -1.5 -1 -1.5 -2.5 -0.5 -3 1.5 -2.5 3.5 -1 5 1 5 2.5 3.5 3 1.5
      line 0 -3 0 -2

event hatch_found when hatch_seen
  move hatch to hut_outside

on unlock hut_door
  say: You have no key. The boy from Kell has it.

on open hut_door
  say: It is locked.

on attack hut_door
  say: Oak and iron. You'd break your shoulder first.

on open hatch if hatch_open
  say: It is open.

on open hatch
  say: You pull the ring. The hatch swings out on a leather hinge, and the smell of lamp oil comes with it. It is a tight fit, but you could crawl in.
  set hatch_open

on pull hatch
  try open hatch

on climb hatch if hatch_open
  go lamp_room

on climb hatch
  try open hatch

# --- The lamp room ---------------------------------------------------------------

room lamp_room "The Lamp Room"
  dark
  description:
    You come up through the floor into the lamp room, a ring of glass with
    the lamp in the middle of it. The lamp is whole: brass, polished, its
    reservoir full. On a shelf by the stair lies the keeper's log.
  note if not wick_fitted: The wick holder is empty.
  note if not cover_off: Someone has tied a canvas cover over the great lens with a careful knot.
  note if on far_lamp and not cover_off: The flame burns behind the canvas. From the water nothing shows.
  note if far_lamp_shows: The lamp burns, and the lens throws its light out across the lake.
  note if rings_seen: Oil-can rings cover the boards by the lamp, one inside another.
  exit out hut_outside
  exit down hut_outside
  spot 160 238
  spot 480 238
  art
    layer cover colour sail if not cover_off
      line 284 70 356 70 362 130 278 130 284 70
      line 284 100 356 100
    layer knot colour plank if not cover_off
      circle 320 100 4
      line 316 104 310 112
      line 324 104 330 112
    layer flame colour flame flicker if on far_lamp
      line 320 132 316 124 320 112 324 124 320 132
    layer beam colour amber if far_lamp_shows
      line 356 100 600 80
      line 356 100 600 120
      line 284 100 40 80
      line 284 100 40 120
    layer beam_glow colour glow if far_lamp_shows
      line 356 92 600 50
      line 284 92 40 50
    layer rings colour chalk reveal rings_seen "On the boards beside the lamp, rings worn into the wood one inside another, each the size of an oil can's foot." at 230 220
      circle 230 220 10
      circle 230 220 14
      circle 232 221 18
      circle 228 219 22
    # drawn by art/pic_lamp_room.py (art/make.py): change it there
    layer lamp colour c49248 bold
      line 282 152 281.5 154 280.5 155.5 280 160 280 166 279.5 169
      line 279.5 169 279.5 186 280 188 280 192 280.5 195.5 284 200
      line 284 200 356 200 359.5 195.5 360 192 360 188 360.5 186
      line 360.5 186 360.5 169 360 166 360 160 359.5 155.5 358.5 154
      line 358.5 154 358 152 282 152
      line 358 152 356 151 350.5 149.5 331.5 148 308.5 148 289.5 149.5
      line 289.5 149.5 284 151 282 152 284 153 289.5 154.5 308.5 156
      line 308.5 156 331.5 156 350.5 154.5 356 153 358 152
      line 290 200 278 232
      line 350 200 362 232
      line 320 202 320 228
      line 272 232 284 232
      line 356 232 368 232
      line 314 228 326 228
    layer lamp_detail colour c49248
      line 280 168 281 169 291.5 171 312 172 328 172 348.5 171
      line 348.5 171 359 169 360 168
      line 280 192 281 193 291.5 195 312 196 328 196 348.5 195
      line 348.5 195 359 193 360 192
      line 304 150 304 140 336 140 336 150
      line 308 140 308 136 332 136 332 140
      line 340 150 340 144 348 144 348 150
    layer lamp_light colour ecc478 fine
      line 288 158 288 196
      line 293 158 293 196
    layer lamp_shade colour 826030 fine
      line 356.5 156.5 358 160
      line 358 168.5 353.5 156.5
      line 350 156.5 358 177.5
      line 358 186 347 156.5
      line 344 156.5 358 195
      line 355.5 197.5 340.5 156.5
      line 340 164 352.5 197.5
      line 349 197.5 340 173
      line 340 181.5 346 197.5
      line 343 197.5 340 190.5
    layer lens colour 969696
      line 356 100 355 90.5 351 82 345.5 74.5 338 69 329.5 65
      line 329.5 65 320 64 310.5 65 302 69 294.5 74.5 289 82
      line 289 82 285 90.5 284 100 285 109.5 289 118 294.5 125.5
      line 338 131 345.5 125.5 351 118 355 109.5 356 100
      line 347 100 346 93 343.5 86.5 339 81 333.5 76.5 327 74
      line 327 74 320 73 313 74 306.5 76.5 301 81 296.5 86.5
      line 296.5 86.5 294 93 293 100 294 107 296.5 113.5 301 119
      line 301 119 306.5 123.5 313 126 320 127 327 126 333.5 123.5
      line 333.5 123.5 339 119 343.5 113.5 346 107 347 100
      line 338 100 337.5 95.5 335.5 91.5 332.5 88 329 85.5 324.5 83.5
      line 324.5 83.5 320 83 315.5 83.5 311 85.5 307.5 88 304.5 91.5
      line 304.5 91.5 302.5 95.5 302 100 302.5 104.5 304.5 108.5 307.5 112
      line 307.5 112 311 114.5 315.5 116.5 320 117 324.5 116.5 329 114.5
      line 329 114.5 332.5 112 335.5 108.5 337.5 104.5 338 100
      line 284 100 356 100
    layer lens_1 colour 969696
      line 294.5 125.5 302 131 310.5 135 320 136 329.5 135 338 131
    layer glass colour 969cb0
      line 40 24 60 26 70 26.5 130 32.5 140 33 170 35.5
      line 40 24 40 196
      line 110 31 110 188
      line 180 36 180 182
    layer glass_1 colour 969cb0
      line 40 196 70 193 80 191.5 170 182.5 240 179 250 179
    layer glass_2 colour 969cb0
      line 170 35.5 230 38.5 240 38.5 260 39.5 280 39.5 290 40
      line 290 40 350 40 360 39.5 380 39.5 400 38.5 410 38.5
      line 250 39 250 179
      line 390 39 390 179
    layer glass_3 colour 969cb0
      line 250 179 260 178.5 280 178.5 290 178 350 178 360 178.5
    layer glass_4 colour 969cb0
      line 410 38.5 470 35.5 480 34.5 510 32.5 570 26.5 580 26
      line 580 26 600 24
      line 460 36 460 182
      line 530 31 530 188
    layer glass_5 colour 969cb0
      line 360 178.5 380 178.5 390 179 400 179 470 182.5 560 191.5
      line 560 191.5 570 193 600 196
    layer glass_6 colour 969cb0
      line 600 24 600 196
    layer lattice colour 5a6074 fine
      line 40 70 110 130
      line 40 130 110 70
      line 110 70 180 130
      line 110 130 180 70
    layer lattice_1 colour 5a6074 fine
      line 180 70 250 130
      line 180 130 250 70
    layer lattice_2 colour 5a6074 fine
      line 390 70 460 130
      line 390 130 460 70
      line 460 70 530 130
      line 460 130 530 70
      line 530 70 600 130
      line 530 130 600 70
    layer floor colour 765a38
      line 100 256 193 190
    layer floor_1 colour 765a38
      line 500 256 516 232 586 232 610 256
      line 506 232 447 190
    layer boards colour 54402a fine
      line 30 256 150 190
    layer boards_1 colour 54402a fine
      line 170 256 240 190
      line 400 256 380 190
    layer shelf colour aa8250
      line 500 150 580 150
      line 500 153 580 153
      line 510 153 516 162
      line 570 153 564 162
    layer log colour d2c8b4
      line 520 150 520 138 554 137 556 149
      line 524 138 524 150
      line 528 142 550 141.5
      line 528 145 548 144.5
    layer stars colour 8c8ca8
      dots 70 60 120 120 220 56 410 52 520 70 566 118 96 160 548 100 150 90 480 140

object far_lamp "Far Lamp"
  nouns lamp holder reservoir brass light
  adjectives far great brass wick
  proper
  article the
  in lamp_room
  scenery
  light
  switchable
  at 320 150
  description:
    The lamp that every ferryman on the lake steers by: a brass oil lamp
    with a reservoir that holds a night's oil, standing in a ring of glass
    behind a lens as wide as a cartwheel. It has been cleaned and filled.
    Only the wick is gone.

object cover "canvas cover"
  nouns cover canvas knot sack
  adjectives canvas careful
  in lamp_room
  scenery
  at 320 100
  description:
    Sailcloth, tied over the lens with a knot you have seen tonight: two
    loops, crossed and tucked under. The same knot was on Tolly's parcel.

object log "keeper's log"
  nouns log book logbook entries soundings
  adjectives keeper keeper's lamp
  in lamp_room
  scenery
  at 537 144
  description: A long ledger bound in black cloth. The last few pages are in a small square hand you know from the chandlery's slate.
  readable:
    The last entries, in Ines Marl's hand:
    |
    |Apr 3. Slide on the south shore after the rains.
    |Jun 10. Teeth further out than they were. Sounded the line: 4 fm.
    |Aug 22. Line at 3 fm. Water still high.
    |Sep 14. Line at 2 fm. Told Oake.
    |Oct 9. Line at 1 fm 1 ft. Told Oake again. He says the lamp has
    |       stood two hundred years.
    |Nov 20. Line at 5 ft. Ferry draws 6.
    |Nov 26. Covered the glass. Oake has wicks.

on read log
  continue

after read log
  achieve log

on take log
  say: It belongs here, on its shelf, with the lamp.

on put_in wick far_lamp if wick_fitted
  say: There is a wick in it already.

on put_in wick far_lamp
  say: You feed the new wick into the holder and turn the screw until it stands clear by a thumb's width. It fits as if it were cut for this lamp, which it was.
  set wick_fitted
  move wick to nowhere
  minutes 2

on fit wick
  try put_in wick far_lamp

on put_on wick far_lamp
  try put_in wick far_lamp

on turn_on far_lamp if on far_lamp
  say: It is burning.

on turn_on far_lamp if not wick_fitted
  say: There is no wick in the holder. The lamp would only burn its oil off the brass.

on turn_on far_lamp if cover_off
  say: You strike a match and cup it to the new wick. It catches, blue, then yellow, then the whole lens fills with light and throws it out over the lake.
  make far_lamp on
  set far_lamp_shows
  achieve lamp_relit
  sound chime

on turn_on far_lamp
  say: You strike a match and cup it to the new wick. It catches and burns up bright behind the canvas. From the water, nothing would show.
  make far_lamp on

on untie cover if cover_off
  say: It is off.

on untie cover if on far_lamp
  say: You pick at the knot until it gives, and pull the canvas off the lens. Light pours out of the glass across the water.
  set cover_off
  set far_lamp_shows
  move cover to nowhere
  achieve lamp_relit

on untie cover
  say: You pick at the knot until it gives, and pull the canvas off the lens.
  set cover_off
  move cover to nowhere

on take cover
  try untie cover

on remove cover
  try untie cover

on open cover
  try untie cover

on pull cover
  try untie cover

on attack cover
  try untie cover

on turn_off far_lamp if on far_lamp
  say: You turn the wick down until the flame goes out.
  make far_lamp off
  clear far_lamp_shows

on take far_lamp
  say: It is bolted to its stand, and it weighs as much as you do.

# --- The hillside ------------------------------------------------------------------

room hillside "The Hillside"
  dark
  description:
    A steep sheep track between boulders, climbing behind the lamp hut. The
    roof of the lantern house is below you now. The track goes on up to the
    crest.
  exit down hut_outside
  exit up cairn
  exit north cairn
  spot 300 240
  art
    layer roof_glow colour glow if far_lamp_shows
      line 162 250 104 244
      line 162 254 110 256
    layer arrows colour chalk reveal arrows_seen "Fresh chalk on the boulders, an arrow on each, pointing up the track." at 260 170
      line 104 210 132 210
      line 124 202 132 210 124 218
      line 248 168 272 162
      line 262 156 272 162 266 172
      line 410 108 432 100
      line 422 94 432 100 428 110
    # drawn by art/pic_hillside.py (art/make.py): change it there
    layer boulders colour 969696 bold
      line 94 230 94 226 95 218 97 211 100 204 102 200.5
      line 102 200.5 104.5 197 108 194 111.5 191.5 120 187 124 186
      line 124 186 128.5 186 132.5 187 136 189 142 194.5 146 201.5
      line 146 201.5 147.5 205.5 148 210 148 218 145 229.5 143.5 232.5
      line 143.5 232.5 138 234 128.5 234 94 230
    layer boulders_1 colour 969696 bold
      line 394 128 394 121 395 114 398 106.5 402 100 405 96.5
    layer boulders_2 colour 969696 bold
      line 238 184 238 176 239 172 243 163.5 246 160 249 157.5
      line 249 157.5 252.5 155.5 260 152.5 264 152 268 152 271.5 153
      line 271.5 153 275 155 278 158 281 164.5 282.5 176.5 282.5 181
      line 282.5 181 278 184 272.5 185 260 185 246.5 184 238 184
    layer boulders_3 colour 969696 bold
      line 405 96.5 408.5 94 416 90 420 88.5 424 88 428 88.5
      line 428 88.5 432.5 90 436 92 438.5 94.5 442.5 101 445.5 108
      line 445.5 108 447 125 442 128 439.5 128.5 436.5 128.5 433 129
      line 542 74 543 66 544 62 546 58.5 552 53 556 51
      line 556 51 560 50 564 50 567.5 51 574 56 576 59
      line 576 59 577.5 62.5 579.5 73.5 576 76 573.5 76.5 563 76
      line 563 76 550 74.5 546 74.5 542 74
    layer boulders_4 colour 969696 bold
      line 433 129 421 129 416 128.5 394 128
    layer boulder_tops colour c4c4c8 fine
      line 102 200 104 198.5 107.5 195 112 192 114 191 119 190
      line 119 190 121 189 126 188
    layer boulder_tops_1 colour c4c4c8 fine
      line 244 164 252 157 254 156 256.5 155 263.5 154.5 266 154
    layer boulder_tops_2 colour c4c4c8 fine
      line 400 106 406.5 98 410 95 417 92 421.5 91 424 90
      line 548 60 552 56 556 53 558.5 52 566 51
    layer facets colour 5c5c64
      line 140 194 142 214 136 232
    layer facets_1 colour 5c5c64
      line 250 172 246 184
    layer facets_2 colour 5c5c64
      line 404 112 400 126
      line 436 112 438 126
      line 558 50 556 66
    layer boulder_shade colour 5c5c64 fine
      line 144.5 205.5 146 210.5
      line 146 221 141.5 204.5
      line 138.5 203.5 144.5 226
      line 142.5 227.5 135.5 202.5
      line 132.5 201 140 228.5
      line 137.5 229.5 130 202.5
      line 131 215.5 135 230.5
      line 132.5 231.5 132 228.5
    layer boulder_shade_1 colour 5c5c64 fine
      line 278.5 167 279.5 171
      line 278.5 178 275 165
      line 272 163 277.5 183.5
      line 275 183.5 268.5 160.5
      line 267.5 166.5 272 183.5
      line 269.5 183.5 267 174.5
      line 266.5 182 266.5 183.5
    layer boulder_shade_2 colour 5c5c64 fine
      line 442.5 105.5 443.5 109.5
      line 443 116.5 439.5 103.5
      line 436 101.5 442 124
      line 440 125.5 433 100
      line 430 99 437 125.5
      line 434.5 125.5 429.5 107
      line 429 115 432 125.5
      line 429 125.5 428.5 123
    layer slope colour 969696
      line 0 246 96 219
      line 146 205 148.5 204.5 151 203.5 156 202.5 158.5 201.5 163.5 200.5
      line 163.5 200.5 166 199.5 171.5 198.5 174 197.5 186.5 194.5 188.5 193.5
    layer slope_1 colour 969696
      line 358.5 120.5 379.5 112 396 106
    layer slope_2 colour 969696
      line 188.5 193.5 191 193 200 190 214.5 184 240 172
      line 281 155 290.5 151 295 148.5 307.5 143.5 309.5 142 319.5 138
      line 319.5 138 322 136.5 334 131.5 347 125.5 349 125 358.5 120.5
    layer slope_3 colour 969696
      line 445 88 460 82.5 490.5 70.5 493 70 511 63 515 62
      line 515 62 516.5 61 531 56.5 535.5 55.5 541 55 545 54
    layer slope_4 colour 969696
      line 577 47 640 30
    layer track colour 464650
      line 300 256 293.5 250 278 238.5 271 232.5 265 226.5 262 220.5
      line 262 220.5 262 214 264.5 209.5 268.5 204.5 273.5 199.5 280 194.5
      line 280 194.5 302.5 179 318 170 338 156.5 344 152 355.5 145.5
      line 340 256 333.5 250 317.5 238.5 310 232.5 304 226.5 300.5 220.5
      line 300.5 220.5 300 214 302 209.5 312 199 326 188.5 362 166
      line 362 166 376.5 155.5 382.5 152 389 149 398 146 404.5 144.5
    layer track_1 colour 464650
      line 446.5 131.5 453.5 130 460 128 469 123.5 475 118 484.5 106
      line 484.5 106 491 100.5 500 96 506.5 94 531.5 91 550.5 90
      line 550.5 90 559.5 89 568.5 88.5 576.5 87.5 584 86 590 84
      line 470 136 477 132.5 483 128 492.5 117.5 497.5 112.5 504 107.5
      line 504 107.5 512 104 526 101 534.5 100 552.5 98.5 570.5 97.5
      line 570.5 97.5 587 95.5 594 94 600 92 608 87 613.5 81.5
    layer track_2 colour 464650
      line 355.5 145.5 362.5 142.5 378.5 138.5 402.5 135.5 429.5 133.5 446.5 131.5
      line 404.5 144.5 420.5 142.5 438 141.5 455.5 139.5 463 138 470 136
    layer track_3 colour 464650
      line 590 84 598.5 79.5 604.5 74.5 609 68.5 612 62 615.5 56
      line 615.5 56 620 50
      line 613.5 81.5 617 74.5 619.5 67.5 622.5 60.5 626 54
    layer pebbles colour 464650 fine
      line 287 236.5 290 234.5 293 236.5
      line 315 222.5 318 220.5 321 222.5
      line 297.5 200.5 300 198.5 302.5 200.5
      line 343.5 160.5 346 158.5 348.5 160.5
      line 381.5 142.5 384 140.5 386.5 142.5
    layer pebbles_1 colour 464650 fine
      line 484 116.5 486 114.5 488 116.5
      line 538 92.5 540 91 542 92.5
    layer pebbles_2 colour 464650 fine
      line 417.5 136.5 420 134.5 422.5 136.5
    layer pebbles_3 colour 464650 fine
      line 602 74.5 604 73 606 74.5
    layer tufts colour 485c3a fine
      line 36 250 34 243
      line 38 250 39 242
      line 40 250 44 245
      line 200 200 198 193
      line 180 250 178 243
      line 182 250 183 242
      line 184 250 188 245
      line 80 240 78 233
      line 82 240 83 232
      line 84 240 88 235
    layer tufts_1 colour 485c3a fine
      line 202 200 203 192
      line 204 200 208 195
    layer tufts_2 colour 485c3a fine
      line 600 120 598 113
    layer tufts_3 colour 485c3a fine
      line 420 206 418 199
      line 422 206 423 198
      line 424 206 428 201
      line 556 158 554 151
      line 558 158 559 150
      line 560 158 564 153
      line 470 180 468 173
      line 472 180 473 172
      line 474 180 478 175
    layer tufts_4 colour 485c3a fine
      line 602 120 603 112
      line 604 120 608 115
    layer roof colour 969696
      line 150 256 170 243 177.5 239 184 236 188 236 194.5 239
      line 186 236 186 228
      line 164 248 208 248
      line 188 226 187 224.5 185 224.5 184 226 185 227.5 187 227.5
      line 187 227.5 188 226
    layer roof_1 colour 969696
      line 194.5 239 202 243 222 256
    layer stars colour 8c8ca8
      dots 40 40 110 90 160 30 30 150 220 80 280 40 380 30 330 100 460 30

object boulders "boulders"
  nouns boulders boulder rocks rock chalk arrows arrow
  plural
  in hillside
  scenery
  at 260 170
  description: Grey boulders, furred with lichen.

# --- The cairn ---------------------------------------------------------------------

room cairn "The Cairn"
  description:
    The crest of the hill, and on it a cairn of piled stones taller than
    you, built by surveyors long ago. On its west face is a niche, a hollow
    the size of a bread oven. In front of the cairn a flat stone lies like
    a table. Below, the lamp hut's roof; beyond it, a mile of black water,
    and the lights of Low Bell.
  exit down hillside
  exit south hillside
  spot 240 240
  spot 420 240
  art
    layer bearing colour chalk reveal bearing_seen "Chalk on the flat stone, sharp and recent: a single straight line, ruled with care, and at the end of it a small drawn tower. You sight along it. It runs over the lamp hut's roof, over the Lamp, across the black water, and finishes on the tower of Low Bell." at 220 214
      line 217.5 236 196 200
      line 192 200 192 190 196 186 200 190 200 200 192 200
    # drawn by art/pic_cairn.py (art/make.py): change it there
    layer town_lights colour ffbe3c flicker
      line 63 96 65 96
      line 64 95 64 97
      line 99 97 101 97
      line 100 96 100 98
      line 159 94 161 94
      line 160 93 160 95
      line 83 95 85 95
      line 84 94 84 96
      line 181 96 183 96
      line 182 95 182 97
    layer roof_light colour ffbe3c flicker if far_lamp_shows
      line 163.5 144 162.5 143 161.5 143 160.5 144 161.5 145 162.5 145 163.5 144
    layer roof_rays colour 966820 if far_lamp_shows
      line 150 144 174 144
      line 162 137.5 162 150.5
      line 158.5 140.5 165.5 147.5
      line 158.5 147.5 165.5 140.5
      line 150 141 60 118
      line 150 146 40 136
      line 159 136 165 136
      line 148.5 138.5 150 138.5
      line 174 138.5 175.5 138.5
      line 140 141 150 141
      line 174 141 184 141
      line 136 143.5 150 143.5
      line 174 143.5 188 143.5
      line 137.5 146 150 146
      line 174 146 186.5 146
      line 144 148 150 148
      line 174 148 180 148
    layer lit_niche colour ffbe3c flicker if lantern_in_niche
      line 509 160 508 158 507.5 156 508 152.5 509 150 510 152.5 510.5 156 510 158 509 160
      line 504 161 504 151 509 147.5 514 151 514 161 504 161
    layer niche_glow colour 966820 if lantern_in_niche
      line 484.5 145.5 490 145.5
      line 528 145.5 533.5 145.5
      line 476 148.5 490 148.5
      line 528 148.5 542 148.5
      line 470.5 151.5 490 151.5
      line 528 151.5 547.5 151.5
      line 469 154.5 490 154.5
      line 528 154.5 549 154.5
      line 472 157.5 490 157.5
      line 528 157.5 546 157.5
      line 478.5 160.5 490 160.5
      line 528 160.5 539.5 160.5
      line 488 163.5 490 163.5
      line 528 163.5 530 163.5
      line 490 150 430 144
      line 490 157 436 166
    layer cairn colour 969696 bold
      line 438 246 446 214 450 200 458 176 462 160 474 124 484 112 494 106 506 100 518 101 528 98 540 104 548 112 556 122 562 136 570 150 576 170 584 192 590 214 602 246
    layer niche colour c4c4c8 bold
      line 494 164 494 140 524 140 524 164
      line 486 140 486 132 532 131 532 140 486 140
      line 484 164 534 164 536 171 482 171 484 164
    layer soot colour 464650 fine
      line 496 143 522 143
      line 522 145.5 496 145.5
      line 496 147.5 522 147.5
      line 522 149.5 496 149.5
      line 520.5 152 522 152
    layer cairn_tops colour c4c4c8 fine
      line 457 235.5 466.5 234 473 235 475.5 235
      line 487.5 235.5 495 234 502 235
      line 513.5 235.5 518 234.5 520.5 234.5 522.5 234 531.5 235
      line 542 235.5 545 234.5 548 234 553.5 235
      line 564.5 235.5 569.5 234.5 572 234.5 574.5 234 576.5 234.5 583.5 235
      line 465.5 225 472.5 223.5 474.5 223.5 478.5 224.5
      line 489 225 497 223.5 499.5 223.5 505 224.5
      line 517 225 524 223.5 529 223.5 535.5 224.5
      line 547 225 554 223.5 556 223.5 560 224.5
      line 471.5 213.5 476.5 212.5 481.5 212.5 486 213.5
      line 496.5 213.5 501.5 212.5 506 212.5 510.5 213.5
      line 522 213.5 524 213.5 528.5 212.5 533.5 212.5 538.5 213.5
      line 551.5 213.5 554 213.5 558.5 212.5 565.5 212.5 570 213.5
      line 477.5 202 483 201 488 201 493 202
      line 504.5 202 507 202 511.5 201 516.5 201 521.5 202
      line 532.5 202 536.5 201 541.5 201 544 202
      line 552 202 557.5 201 560 201 562.5 202
      line 487 193 492.5 192 498 192 503 193
      line 515.5 193 523 192 527.5 192 534 193
      line 547 193 554 192 559.5 192 565 193
      line 470 182 472.5 182 477 181 482 181 488.5 182
      line 498.5 182 503.5 181 508 182
      line 518.5 182 521 182 526 181 530.5 181 537.5 182
      line 550.5 182 553 182 557.5 181 562.5 181 568 182
      line 467.5 173.5 469.5 173.5 472 173 479 173 481.5 173.5
      line 493.5 173.5 496 173.5 498.5 173 508 173 510.5 173.5 512.5 173.5
      line 524 173.5 527 173 532.5 173 535 173.5
      line 545 173.5 548 173.5 550.5 173 558.5 173 561 173.5
      line 470.5 162 478 160.5 483 161.5 485.5 161.5
      line 544.5 162 554 160.5 556.5 160.5 561 161.5 563 161.5
      line 476 152 481 151 490.5 151 493 151.5 495 151.5
      line 533.5 152 539 151 544.5 151 547 151.5 549.5 151.5
      line 476 142 481.5 141 486 142
      line 524.5 142 531.5 141 536.5 141 542 142
      line 496.5 120 503.5 119 510.5 119 515 120
      line 528 120 535 119 540 119 546 120
      line 505.5 111 511 110 516 110 521 111
    layer cairn_stones colour 5c5c64
      line 479.5 238 472 242.5 463 243 455 242 454.5 236.5 465.5 235.5 473 235.5 479.5 238
      line 505.5 240 500 242.5 491.5 242.5 485 241.5 485.5 236.5 490 235.5 500 235.5 505.5 240
      line 536.5 238 528 242.5 521 243 511.5 242 512.5 236.5 521 235.5 533.5 235 536.5 238
      line 555 238 552.5 242 548 243 540 239.5 540 237.5 544 235 552 235 555 238
      line 588 238 582.5 242 573 243.5 561.5 239.5 560 236.5 568.5 235 580 235.5 588 238
      line 481.5 229.5 479 232 467.5 232.5 464 232 463.5 227 468.5 224.5 477 225 481.5 229.5
      line 509 227.5 508 231.5 492.5 232.5 487 230 487 226 492 224 504 225 509 227.5
      line 540 228.5 539.5 232 525.5 232 514.5 229 513.5 225 531.5 225 540 228.5
      line 564 229 561 232 551.5 232.5 545 231.5 546 226.5 551.5 224.5 562 225.5 564 229
      line 488 216.5 485.5 221.5 476 221.5 469.5 219 469.5 217 476.5 213.5 485 214 488 216.5
      line 513.5 219 507.5 221.5 497.5 222 494 219.5 493 215.5 498.5 213.5 511 214 513.5 219
      line 541.5 218 537.5 221.5 528 222 519.5 221 518 216 525.5 213 541.5 214 541.5 218
      line 574.5 216.5 570 222 559 221.5 548.5 220.5 549.5 216.5 557 213.5 569.5 214 574.5 216.5
      line 497.5 207.5 490.5 210 484 210.5 475.5 207.5 476 205 480 201.5 495.5 203.5 497.5 207.5
      line 525.5 206 524 210.5 513 210.5 502.5 208 500.5 204 507.5 202.5 523 203 525.5 206
      line 547 207.5 545 209.5 537.5 210.5 529.5 207.5 530 203 539 201.5 547 203 547 207.5
      line 564 206 562 210.5 556.5 211 551.5 208.5 551 205 556.5 201.5 562 202.5 564 206
      line 507 195.5 505 199 492 199.5 483.5 197 484 195 492 193.5 504 193 507 195.5
      line 539.5 196 533.5 199 520.5 199 514 197.5 510.5 195.5 519 193.5 531 193.5 539.5 196
      line 569.5 197 567.5 199.5 553.5 199 544 197 544.5 195 553 193 567.5 193 569.5 197
      line 494 186.5 486.5 190 479.5 190.5 467.5 187.5 466 184.5 475 182 490.5 182 494 186.5
      line 510.5 185.5 507 190 503.5 190 496.5 188.5 497.5 185 503 182 510 182.5 510.5 185.5
      line 542 187 542 189.5 526 190.5 513.5 188 514 184 529 182.5 537.5 182 542 187
      line 571 187.5 569 190.5 556.5 190.5 548 187 546 185.5 557.5 182 570 183 571 187.5
      line 483 177.5 482.5 178.5 472 179.5 465 177.5 464.5 175 474 173.5 479 174 483 177.5
      line 516.5 176.5 512.5 179 497 179.5 489.5 179 491 175 501 173.5 511 174 516.5 176.5
      line 537.5 176 537 179.5 529.5 179 523 178 522.5 175.5 526.5 173.5 536.5 174.5 537.5 176
      line 565.5 176 560 179 549.5 179.5 544.5 178.5 542.5 174.5 549.5 173.5 562 174.5 565.5 176
      line 488 167.5 485 171.5 477 171 469 167.5 469.5 162.5 476 162 487.5 162.5 488 167.5
      line 568 167.5 565 170 551.5 170.5 541 167 543 163 552 161 565 162 568 167.5
      line 498.5 156.5 498 157.5 486.5 159 473.5 157 473 153.5 480 151.5 493.5 151.5 498.5 156.5
      line 554 154.5 546.5 158.5 539.5 159 530 157.5 531.5 153.5 540.5 151.5 550 152 554 154.5
      line 488.5 145.5 485.5 148.5 479 149.5 474 147.5 475.5 144 479 142 484.5 141.5 488.5 145.5
      line 544.5 145 539 149 531 149.5 521.5 146.5 523 143.5 534.5 141.5 541 142 544.5 145
      line 518 123.5 513.5 127.5 504.5 127.5 495 125.5 494.5 121.5 499 119.5 512 119.5 518 123.5
      line 549.5 123 549 127 530 127.5 525 125.5 524 122 533 120 547.5 120.5 549.5 123
      line 524.5 114.5 522 117.5 513.5 117.5 503 115 505 112 508.5 111 521 111 524.5 114.5
    layer table colour 969696 bold
      line 128 238 131 234 134.5 230.5 139 224.5 141 222.5 147 215 158 204 164 199.5 168 196 171 194 182 194 184.5 193.5 205 193.5 207.5 193 230.5 193 233 192.5 265.5 192.5 268 193 288 193 290.5 193.5 307.5 193.5 310 194 320 194 321.5 196 325 199 329.5 204.5 333 208 341.5 219.5 342.5 221.5 345.5 225.5 346.5 228 352 236
      line 128 238 130 247 348 248 352 236 128 238
    layer table_detail colour 5c5c64 fine
      line 176 199 195.5 199 197.5 198.5 267 198.5 269.5 199 295.5 199 298 199.5 316 199.5
      line 262 238.5 264.5 240 268 243 267.5 245.5 266 247.5
      line 150 240 160.5 240 163 240.5 181.5 240.5 184 241 216 241 218.5 240.5 230 240.5
    layer crest colour 464650
      line 0 184 8 183.5 16 183.5 32 182.5 56 182 72 181 112.5 180.5 120.5 180 184 180 192 180.5 214.5 180.5 222.5 181 245.5 181 253 181.5 284 181.5 292 182 307.5 182 318 182.5
      line 382 184 420.5 185 444 186 452 186
      line 30 214 90 210
      line 380 214 430 216
      line 10 238 60 236
    layer tufts colour 485c3a fine
      line 24 183 22 178
      line 25.5 183 26.5 177
      line 27 183 30 179
      line 60 182 58 177
      line 61.5 182 62.5 176
      line 63 182 66 178
      line 100 181 98 176
      line 101.5 181 102.5 175
      line 103 181 106 177
      line 210 180.5 208 175.5
      line 211.5 180.5 212.5 174.5
      line 213 180.5 216 176.5
      line 400 185 398 180
      line 401.5 185 402.5 179
      line 403 185 406 181
      line 430 185.5 428 180.5
      line 431.5 185.5 432.5 179.5
      line 433 185.5 436 181.5
      line 26 212 24 207
      line 27.5 212 28.5 206
      line 29 212 32 208
      line 406 216 404 211
      line 407.5 216 408.5 210
      line 409 216 412 212
      line 612 246 610 241
      line 613.5 246 614.5 240
      line 615 246 618 242
      line 424 246 422 241
      line 425.5 246 426.5 240
      line 427 246 430 242
    layer roof colour 969696
      line 136 160 148 150 154 150
      line 170 150 176 150 188 160
      line 154 150 154 138 170 138 170 150 154 150
      line 152 138 162 131 172 138
      line 158 138 158 150
      line 166 138 166 150
    layer shore colour 60606a
      line 0 134 62 130 93.5 130 101.5 130.5 125.5 131 142 132 150 132
      line 176 132 183.5 131.5 191 131.5 206 130.5 213.5 130.5 228.5 129.5 236 129.5 260 128 289.5 126 297.5 125 321 123.5 328.5 122.5 344.5 121.5 352.5 120.5 368 119.5 376 118.5 393 117.5 418.5 115 460 112 478.5 111 488 111
      line 546 110 640 108
    layer lake colour 22447a fine
      line 0 100 494 104
      line 541 105 640 106
      line 6.5 107.5 21 107.5
      line 64.5 107.5 93.5 107.5
      line 114 107.5 127 107.5
      line 171 107.5 185 107.5
      line 223 107.5 252 107.5
      line 286 107.5 309.5 107.5
      line 337.5 107.5 355.5 107.5
      line 391.5 107.5 406 107.5
      line 436 107.5 454 107.5
      line 21.5 111.5 45 111.5
      line 83 111.5 108.5 111.5
      line 124.5 111.5 153 111.5
      line 199 111.5 227 111.5
      line 261 111.5 291 111.5
      line 339.5 111.5 356 111.5
      line 377.5 111.5 395.5 111.5
      line 411.5 111.5 427 111.5
      line 446 111.5 455.5 111.5
      line 0 117 19.5 117
      line 66 117 90.5 117
      line 108.5 117 133 117
      line 156 117 182.5 117
      line 222 117 242.5 117
      line 274.5 117 304.5 117
      line 328 117 356.5 117
      line 380 117 391 117
      line 3.5 123 22.5 123
      line 48.5 123 63 123
      line 108 123 126 123
      line 152 123 174 123
      line 195.5 123 204 123
      line 245.5 123 269.5 123
      line 313.5 123 322.5 123
    layer roads colour 5a3e14 fine
      line 62.5 103 65.5 103
      line 62.5 106 65.5 106
      line 62.5 109 65.5 109
      line 62.5 112 65.5 112
      line 98.5 103 101.5 103
      line 98.5 106 101.5 106
      line 98.5 109 101.5 109
      line 98.5 112 101.5 112
      line 158.5 103 161.5 103
      line 158.5 106 161.5 106
      line 158.5 109 161.5 109
      line 158.5 112 161.5 112
    layer town colour 60606a
      line 40 98 56 97 56 93 64 89 72 93 72 97 124 96
      line 132 96 150 95 150 91 160 87 170 91 170 96 200 98
    layer tower colour 969696
      line 124 98 124 80 128 74 132 80 132 98
      line 128 82 128 87
    layer stars colour dcdceb
      line 108 18 112 18
      line 110 16 110 20
      line 398 16 402 16
      line 400 14 400 18
      line 598.5 30 601.5 30
      line 600 28.5 600 31.5
      line 258.5 22 261.5 22
      line 260 20.5 260 23.5
    layer stars_dim colour 8c8ca8
      dots 40 30 190 40 236 66 330 40 480 40 560 60 300 70 150 60 620 70 360 80

object niche "niche"
  nouns niche hollow oven hole soot
  adjectives sooty soot black
  in cairn
  scenery
  container
  open
  at 509 152
  description:
    A hollow in the cairn's west face, roofed with a slab, the inside black
    with old soot. Something burned in here once, many nights over.

object flat_stone "flat stone"
  nouns stone table slab chalk line
  adjectives flat
  in cairn
  scenery
  at 220 214
  description: A flat slab of grey rock, waist high.

object cairn_stones "cairn"
  nouns cairn stones pile
  adjectives survey
  in cairn
  scenery
  at 520 180
  description: Piled stones, fitted without mortar. Surveyors built it as a mark.

on sight flat_stone if bearing_seen
  say: Your eye runs along the chalk: over the hut roof, over the Lamp, a mile across the water, to the tower of Low Bell. From here the three are in one line.

on sight flat_stone
  say: There is nothing on it to sight along, that you can see.

on climb cairn_stones
  say: It would come down under you. Surveyors were not builders.

on put_in lantern niche if not on lantern
  say: You set the cold lantern in the niche.
  set lantern_in_niche
  move lantern to niche

on put_in lantern niche if far_lamp_shows and here ines_cairn
  say:
    You set your lantern in the niche. The beam lies out over the water.
    You step down to the flat stone and look back along the chalk line:
    the lantern above, the Lamp below it, and a mile off, the tower.
    |
    Ines Marl looks from one light to the other. "Two," she says.
  set lantern_in_niche
  set said_two
  move lantern to niche

on put_in lantern niche if far_lamp_shows
  say:
    You set your lantern in the niche. Its light goes out over the water.
    You step down to the flat stone and look back along the chalk line:
    the lantern above, the Lamp below it, and a mile off, the tower.
  set lantern_in_niche
  move lantern to niche

on put_in lantern niche
  say: You set your lantern in the niche. From the water it would be one small light on a dark hill.
  set lantern_in_niche
  move lantern to niche

after take lantern if lantern_in_niche
  clear lantern_in_niche

on drop lantern if in cairn
  say: (in the niche, where it can be seen)
  try put_in lantern niche

npc ines_cairn "Ines Marl"
  nouns ines marl woman chandler
  proper
  in nowhere
  at 360 196
  here: Ines Marl is sitting on the edge of the flat stone, getting her breath.
  arrives:
    Stones shift on the track below. Ines Marl comes up over the crest with
    a hooded lantern, breathing hard, and sits down on the edge of the flat
    stone. She came the long way round, by the deep water. She looks at the
    chalk line, and then at you. "It's your bell they believe," she says.
  description: She has a hooded lantern and her jacket buttoned to the throat. She looks older out here.
  talk: "You found the line, then," she says.
  topic lamp, why, how, out, cover, wick, reason:
    She looks at the lamp hut below. "I told Oake in September, and again
    in October. He has a contract and a chart. A dark lamp was the last
    thing I had to say it with."
  topic you, me, ringer, bell, tower:
    "They'll believe what it says at eleven," she says. "They always have."
  topic oake, harbourmaster:
    "I said he could count. I didn't say he could hear."
  topic teeth, gravel, bar:
    "Six fathoms on the chart. Two foot under your oar."
  topic tolly, ferry, midnight:
    "He'll come round the point at midnight and steer for whatever he sees."
  topic two, lights, range, kell, niche:
    She looks along the chalk line, down at the hut, then at your lantern. She doesn't say anything.
  topic chalk, line, survey, bearing:
    "That's the bearing off the church tower. The survey line. It clears the Teeth with room to spare." She shrugs. "No good to a ferryman in the dark."
  topic relight, choice, decide, what:
    "That's yours to say," she says. "I've said mine."
  unknown: She shakes her head.
  figure
    # drawn by art/fig_ines_cairn.py (art/make.py): change it there
    layer ines colour c8c4cc bold
      line -9.5 -38 -10 -40.5 -11 -42.5 -11 -45 -9.5 -49.5 -8 -51 -4 -53 -2 -53 1 -52 3.5 -50.5 5.5 -46 7 -38 9.5 -34 13 -26.5 14.5 -18.5 14.5 -16
      line 14.5 -16 13 -8 9 3
      line -8 -36 -11 -33 -12.5 -31 -16.5 -21.5 -17 -19 -14.5 -20 -12.5 -20 -11.5 -14 -11 -7
      line -11 -7 -14 -7 -31 -5 -33 -4.5 -35 -3.5 -36.5 -2 -36.5 0.5 -37 2.5 -37 7.5 -37.5 10 -37.5 14.5 -38 17 -38 22 -38.5 24 -39 32 -40 38.5 -37.5 39 -32 39 -29.5 39.5 -24.5 39.5 -18 38.5 -18 33.5 -18.5 31.5 -18.5 16.5 -17 7 -16 5.5 -11.5 3.5 -7 3.5 -4.5 3 9 3
      line -38 39 -43.5 41.5 -43.5 42.5 -33.5 42.5 -33.5 39.5
      line -29 39.5 -31.5 41.5 -31.5 42.5 -22.5 42.5 -23 39
      line -15.5 -10.5 -19.5 -10.5 -21.5 -8 -20 -5.5 -15.5 -5.5 -13.5 -7.5
    layer ines_face colour ecd6b8 bold
      line -9 -47.5 -10 -45.5 -9.5 -44.5 -12 -42 -10 -41.5 -10.5 -40 -9.5 -37.5 -7.5 -36.5 -5 -36.5
    layer ines_detail colour 969296
      line -9 -47.5 -5.5 -48.5 -3 -48 -1 -47.5 1 -46.5 2.5 -45
      line -5 -36.5 -0.5 -39 1 -40.5 2 -42.5 2.5 -45
      line -7.5 -44.5 -6 -45
      line -7.5 -41.5 -7 -39.5
      line -7.5 -33 -7.5 -31 -8 -28.5 -8 -21.5 -8.5 -19 -8.5 -14
      dots -8 -29
      dots -8 -23
      dots -8.5 -17
      line 4 -34 5 -29 5 -24 4 -18.5 2 -14 0.5 -12.5 -4 -10.5 -11 -9 -13.5 -9
      line -33 -4.5 -26 -1.5 -20.5 -1.5 -18 -2
      line -27 4 -27.5 6.5 -27.5 9.5 -28.5 14.5 -28.5 17.5 -29.5 25.5 -29.5 30.5 -30 33.5 -30 36
    layer ines_shade colour 605c64 fine
      line 4.5 -37.5 9.5 -28.5
      line 11.5 -21 4.5 -32.5
      line 5 -27 11.5 -16
      line 11 -12 5 -22
      line 4.5 -18 10.5 -8
      line 9.5 -4.5 4 -14
      line 3.5 -10 6.5 -5.5
      line -17 6.5 -16.5 8
      line -16.5 13 -19.5 7.5
      line -22.5 8 -16.5 18
      line -17 23 -24 10.5
      line -24 15.5 -17 28
      line -17 32.5 -24 20.5
      line -24.5 25 -18.5 35.5
      line -21.5 35.5 -24.5 30
      line -25 35 -24.5 35.5
    layer lantern colour aaa096
      line 15 3 15 -7 24 -7 24 3 15 3
      line 14 -7 16 -11 23 -11 25 -7
      line 16.5 -11 18 -14 19.5 -16 21 -14 22.5 -11
    layer lantern_flame colour c88c32 flicker
      line 19.5 -1 19.5 -4

event ines_comes when in cairn and bearing_seen and time >= 23:00 and not ines_here
  move ines_cairn to cairn
  set ines_here

event ines_comes_late when in cairn and time >= 23:20 and not ines_here
  move ines_cairn to cairn
  set ines_here

on examine far_lamp if wick_fitted
  say: The lamp every ferryman on the lake steers by, cleaned and filled. A new wick stands in the holder.

on examine boulders if arrows_seen
  say: Grey boulders furred with lichen, each with a chalk arrow pointing up the track.

on examine flat_stone if bearing_seen
  say: A flat slab of grey rock, waist high. A chalk line runs across it from the cairn to a little drawn tower.


event bearing_found when bearing_seen
  achieve bearing

event two_late when ines_here and lantern_in_niche and far_lamp_shows and on lantern and not said_two
  say: Ines Marl looks from the Lamp below to the lantern in the cairn, and back. "Two," she says.
  set said_two
