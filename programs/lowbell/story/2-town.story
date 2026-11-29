# The town: Church Lane, the chandlery, the quay and the ferry, under the
# harbour office window, the net sheds and the reed bank.

room church_lane "Church Lane"
  description:
    Church Lane runs downhill from the tower to the quay between houses
    with their shutters closed for the night. Oil lamps on brackets light
    it in pools. Halfway down on the east side, a lit window and a painted
    board: the chandlery. The tower door is at the top of the lane, north;
    the quay is at the bottom, south.
  exit north tower_foot
  exit in "Which way? The tower is north, the chandlery east."
  exit east chandlery
  exit south quay
  exit down quay
  exit west "Only the churchyard that way, and nobody in it who can help."
  spot 300 240
  spot 360 236
  art
    # drawn by art/pic_church_lane.py (art/make.py): change it there
    layer lamps colour ffbe3c flicker
      line 166 104 164.5 101.5 166 98.5 167.5 101.5 166 104
      line 484 100 482.5 97.5 484 94.5 485.5 97.5 484 100
    layer chandlery_window colour ffb040 flicker bold
      line 436 113 470 111.5 470 133 436 129.5 436 113
    layer window_bars colour 765a38
      line 453 112 453 131
      line 436 121 470 122
    layer lamp_glow colour 966820 fine
      line 164 89.5 168 89.5
      line 152 95 158 95
      line 174 95 180 95
      line 148 98 158 98
      line 174 98 184 98
      line 146 100.5 158 100.5
      line 174 100.5 186 100.5
      line 147 103.5 158 103.5
      line 174 103.5 185 103.5
      line 150.5 106 158 106
      line 174 106 181.5 106
      line 156 109 158 109
      line 174 109 176 109
      line 162.5 112 169.5 112
      line 482 85.5 486 85.5
      line 470 91 476 91
      line 492 91 498 91
      line 466 94 476 94
      line 492 94 502 94
      line 464 96.5 476 96.5
      line 492 96.5 504 96.5
      line 465 99.5 476 99.5
      line 492 99.5 503 99.5
      line 468.5 102 476 102
      line 492 102 499.5 102
      line 474 105 476 105
      line 492 105 494 105
      line 480.5 108 487.5 108
      line 451 105.5 455 105.5
      line 431 115 432 115
      line 474 115 475 115
      line 426.5 118.5 432 118.5
      line 474 118.5 479.5 118.5
      line 425 121.5 432 121.5
      line 474 121.5 481 121.5
      line 426 125 432 125
      line 474 125 480 125
      line 429.5 128 432 128
      line 474 128 476.5 128
      line 449.5 137.5 456.5 137.5
    layer pools colour 5a3e14 fine
      line 174 201.5 187 201.5
      line 190.5 201.5 196.5 201.5
      line 200.5 201.5 214.5 201.5
      line 160.5 205 173 205
      line 188.5 205 203 205
      line 208.5 205 218 205
      line 224.5 205 230.5 205
      line 167.5 208.5 175 208.5
      line 178.5 208.5 187.5 208.5
      line 191 208.5 204 208.5
      line 207.5 208.5 222 208.5
      line 226.5 208.5 238.5 208.5
      line 170.5 212 183 212
      line 187.5 212 200.5 212
      line 203.5 212 212 212
      line 217 212 231 212
      line 234.5 212 242 212
      line 153 215.5 163 215.5
      line 169 215.5 176 215.5
      line 180 215.5 193 215.5
      line 197 215.5 206.5 215.5
      line 209.5 215.5 220 215.5
      dots 240 215.5
      line 174 219 180.5 219
      line 186.5 219 196 219
      line 199 219 205 219
      line 212 219 228 219
      line 175 222.5 183 222.5
      line 188 222.5 200.5 222.5
      line 207 222.5 219.5 222.5
      line 449 192.5 459.5 192.5
      line 466 192.5 466.5 192.5
      line 414.5 195.5 428 195.5
      line 470.5 195.5 479 195.5
      line 424 199 435.5 199
      line 455 199 463 199
      line 467.5 199 480.5 199
      line 484 199 484.5 199
      line 408.5 202 424 202
      line 427 202 438 202
      line 441.5 202 454.5 202
      line 470.5 202 480 202
      line 484 202 486 202
      line 409.5 205 422.5 205
      line 460.5 205 469 205
      line 475 205 484.5 205
      line 417 208.5 428.5 208.5
      line 433 208.5 446.5 208.5
      line 451.5 208.5 461 208.5
      line 464.5 208.5 472.5 208.5
      line 429 211.5 441 211.5
      line 447.5 211.5 462.5 211.5
      line 412 177 425.5 177
      line 406 178.5 412.5 178.5
      line 415.5 178.5 423 178.5
      line 429 178.5 438 178.5
      line 399.5 180.5 412.5 180.5
      line 417 180.5 428.5 180.5
      line 434.5 180.5 445.5 180.5
      line 400.5 182 410.5 182
      line 415.5 182 428.5 182
      line 403 183.5 415.5 183.5
      line 439 183.5 446 183.5
      line 403 185.5 409.5 185.5
      line 413.5 185.5 420.5 185.5
      line 414.5 187 420.5 187
      line 427.5 187 437.5 187
    layer cobbles colour 464650 fine
      line 209 210.5 213 208.5 217.5 210.5
      line 212.5 212.5 214.5 211.5 216.5 211 218.5 211.5 220.5 212.5
      line 201 214.5 203 213.5 205 213 207 213.5 209 214.5
      line 178.5 210.5 183 208.5 187 210.5
      line 180.5 214.5 182.5 213 184.5 212.5 187 213 189 214.5
      line 201 209 203 208 205 207.5 207 208 209 209
      line 209.5 212 211.5 210.5 214 210 216 210.5 218 212
      line 180 212 184 210 188 212
      line 214 213 216 212 218 211.5 220 212 222 213
      line 454 202 455.5 200.5 457.5 200 459 200.5 461 202
      line 447 200.5 450.5 198.5 454.5 200.5
      line 438.5 201.5 442.5 199.5 446 201.5
      line 438 201.5 439.5 200.5 441.5 200 445 201.5
      line 454.5 199.5 456.5 198.5 458.5 198 462 199.5
      line 430.5 200.5 434 198.5 438 200.5
      line 461 203 463 201.5 465 201 466.5 201.5 468.5 203
      line 424.5 205.5 428 204 430 204.5 431.5 205.5
      line 457.5 205.5 461 203.5 464.5 205.5
      line 419.5 183 422 181 424.5 183
      line 417 181.5 419 179.5 421.5 181.5
      line 411 183 413.5 181.5 415.5 183
      line 433.5 185 436 183 438 185
      line 428.5 184.5 431 183 433 184.5
      line 418 181.5 420.5 180 423 181.5
      line 432.5 183 435 181.5 437.5 183
      line 426 180.5 428.5 178.5 430.5 180.5
      line 414.5 182.5 417 180.5 419.5 182.5
    layer board colour aa8250
      line 430 107 480 102 480 108 430 111 430 107
    layer west_lamp_bracket colour 969696
      line 148 92 166 92 166 96
      line 152 92 153.5 94.5 155.5 96.5 156 99 155 101 151 105
      line 162 96 160 106 172 106 170 96 162 96
      line 161 96 166 93 171 96
    layer east_lamp_bracket colour 969696
      line 502 88 484 88 484 92
      line 498 88 496.5 90.5 494.5 92.5 494 95 495 97 499 101
      line 480 92 478 102 490 102 488 92 480 92
      line 479 92 484 89 489 92
    layer tower colour 969696 bold
      line 296 142 296 40 344 40 344 141
      line 290 40 320 10 350 40 290 40
    layer tower_detail colour 969696
      line 312 72 312 69.5 311.5 67 311.5 62 312 60 314.5 55.5 318.5 52.5 320 52 321.5 52.5 325.5 55.5 328 60 328.5 62 328.5 67 328 69.5 328 72
      line 312 72 328 72
      line 312 142 312 139 311.5 136.5 311.5 128 312 126 313 123.5 314.5 121.5 316.5 119.5 320 118 323.5 119.5 327 123.5 328 126 328.5 128 328.5 136.5 328 139 328 142
      line 316 62 324 62
      line 315 66 325 66
    layer tower_courses colour 585860 fine
      line 296 90 344 90
      line 296 110 344 110
      line 320 90 320 110
    layer houses_w colour 969696
      line 0 34 118 65 118 205
      line 118 85 206 99.5 206 167
      line 206 104 262 111 262 143
    layer houses_e colour 969696
      line 640 28 522 61 522 205
      line 522 82.5 414 101.5 414 158.5
      line 414 105 372 111 372 140.5
    layer roofs colour 60606a
      line 0 8 118 48.5 118 65
      line 118 72.5 206 92.5 206 99.5
      line 206 97 262 106 262 111
      line 640 0 522 43.5 522 61
      line 522 70 414 95.5 414 101.5
      line 414 99 372 106 372 111
    layer shutters colour 464650
      line 26 83 54 86.5 54 126.5 26 127 26 83
      line 40 85 40 127
      line 140 110 160 111 160 129 140 130.5 140 110
      line 150 110.5 150 130
      line 580 79 610 74.5 610 120 580 119.5 580 79
      line 595 77 595 120
      line 222 120 238 121 238 134 222 135 222 120
      line 230 120.5 230 134.5
    layer doors colour 464650
      line 70 222 70 160 96 166 96 214
      line 562 214 562 150 594 144 594 226
      line 170 186 170 148 186 151 186 180
    layer lane colour 464650
      line 0 256 262 143
      line 640 256 372 140.5
      line 262 143 372 140.5
      line 320 256 320 232
      line 320 214 320 198
      line 320 184 320 174
      line 320 164 320 158
    layer quay_glow colour 3c78d2 faint
      line 230 252 410 252
    layer stars colour 8c8ca8
      dots 250 24 390 18 220 60 420 40 380 70
room chandlery "Marl's Chandlery"
  description:
    A narrow shop that smells of tar and paraffin wax. Coils of cord hang
    from pegs and lamp glasses stand in rows on the shelves. Over the
    counter a board reads M. MARL, CHANDLER. The door is west.
  note if not candles_bought: A box of hour candles sits on the counter, each candle ringed with painted bands.
  note if board_seen: Under the paint of the board, the old words show faintly: & LAMP KEEPER.
  note if chandlery_shut: The lamp on the counter is turned low. Nobody minds the shop.
  exit west church_lane
  exit out church_lane
  spot 260 240
  spot 400 240
  art
    layer painted_out colour chalk reveal board_seen "Under the paint of the board, in the sidelong light, the old letters show through: M. MARL, CHANDLER & LAMP KEEPER. The last three words were painted over, not quite thickly enough." at 320 64
      line 244 66 270 66
      line 280 66 400 66
    # drawn by art/pic_chandlery.py (art/make.py): change it there
    layer lamp_flame colour ffbe3c flicker
      line 180 143 178.5 140 179 137 180 135 181 137 181.5 140 180 143
    layer lamp colour c8c4b8 bold
      line 176.5 131 176 134 175 136 174.5 138 174 141.5 175.5 144.5 177 146
      line 183.5 131 184 134 185 136 185.5 138 186 141.5 184.5 144.5 183 146
      line 175.5 146 184.5 146
      line 176 146.5 172 149 171 151 171 153 172 155 174 156.5 177 157.5 183 157.5 186 156.5 188 155 189 153 189 151 188 149 184 146.5
      line 177 157.5 175 160.5 185 160.5 183 157.5
    layer lamp_glow colour 966820 fine
      line 178 115.5 182 115.5
      line 171 119 189 119
      line 162.5 122 197.5 122
      line 154.5 125 205.5 125
      line 147 128.5 168 128.5
      line 192 128.5 213 128.5
      line 141 131.5 168 131.5
      line 192 131.5 219 131.5
      line 136.5 135 168 135
      line 192 135 223.5 135
      line 134.5 138 168 138
      line 192 138 225.5 138
      line 134 141 168 141
      line 192 141 226 141
      line 136 144.5 168 144.5
      line 192 144.5 224 144.5
      line 140 147.5 168 147.5
      line 192 147.5 220 147.5
      line 145.5 151 168 151
      line 192 151 214.5 151
      line 152.5 154 168 154
      line 192 154 207.5 154
      line 160.5 157 168 157
      line 192 157 199.5 157
      line 176.5 135.5 183.5 142.5
      line 176.5 142.5 183.5 135.5
    layer lamp_glow_far colour 5a3e14 fine
      line 128 160 236 160
      line 131 162.5 222 162.5
      line 134 165 208 165
      line 150 108 210 108
      line 140 116 220 116
    layer counter colour aa8250 bold
      line 116 166 126 158 534 158 544 166 116 166
      line 116 166 116 240
      line 544 166 544 240
      line 116 240 544 240
    layer counter_panels colour 765a38
      line 118 176 542 176
      line 200 176 200 240
      line 290 176 290 240
      line 380 176 380 240
      line 470 176 470 240
    layer candles colour e1dccd
      line 420 162 420 150 460 150 460 162 420 162
      line 420 150 424 147 464 147 464 159 460 162
      line 426 150 426 140 429 140 429 150
      line 433 150 433 140 436 140 436 150
      line 440 150 440 140 443 140 443 150
      line 447 150 447 140 450 140 450 150
      line 454 150 454 140 457 140 457 150
    layer candle_bands colour c8503c fine
      line 426 142.5 429 142.5
      line 426 145 429 145
      line 426 147.5 429 147.5
      line 433 142.5 436 142.5
      line 433 145 436 145
      line 433 147.5 436 147.5
      line 440 142.5 443 142.5
      line 440 145 443 145
      line 440 147.5 443 147.5
      line 447 142.5 450 142.5
      line 447 145 450 145
      line 447 147.5 450 147.5
      line 454 142.5 457 142.5
      line 454 145 457 145
      line 454 147.5 457 147.5
    layer board colour aa8250 bold
      line 230 50 410 50 410 72 230 72 230 50
    layer board_words colour 969696
      line 269 61 269 54 271.5 57.5 274 54 274 61
      dots 277.5 61
      line 285 61 285 54 287.5 57.5 289.5 54 289.5 61
      line 291.5 61 294 54 296 61
      line 292.5 58.5 295.5 58.5
      line 298 61 298 54 301.5 54 302.5 55 302.5 56.5 301.5 57.5 298 57.5
      line 300.5 57.5 302.5 61
      line 304.5 54 304.5 61 309.5 61
      line 313 60.5 312.5 62
      line 325 54.5 324 54 321.5 54 320.5 55 320.5 60 321.5 61 324 61 325 60.5
      line 327 54 327 61
      line 331.5 54 331.5 61
      line 327 57.5 331.5 57.5
      line 333.5 61 336 54 338 61
      line 334.5 58.5 337.5 58.5
      line 340 61 340 54 344.5 61 344.5 54
      line 346.5 54 346.5 61 349.5 61 351.5 59.5 351.5 55.5 349.5 54 346.5 54
      line 353 54 353 61 358 61
      line 364.5 54 359.5 54 359.5 61 364.5 61
      line 359.5 57.5 363 57.5
      line 366 61 366 54 369.5 54 371 55 371 56.5 369.5 57.5 366 57.5
      line 368.5 57.5 371 61
    layer walls colour aa8250
      line 0 0 108 40.5 532 40.5 640 0
      line 108 40.5 108 210
      line 532 40.5 532 210
      line 0 256 108 210 116 210
      line 544 210 532 210 640 256
    layer beams colour 765a38
      line 30 11 610 11
      line 36 15 604 15
      line 68 25 572 25
      line 72 28.5 568 28.5
      line 34 238 34 70 80 82 80 222
      line 42 236 42 76
    layer lane_light colour 966820 flicker
      line 58 120 66 120
      line 62 118 62 122
      line 60.5 118.5 63.5 121.5
      line 60.5 121.5 63.5 118.5
    layer lane_glow colour 5a3e14 fine
      line 52 128 72 128
      line 56 132 68 132
      line 48 210 76 206
    layer shelves colour aa8250
      line 120 80 300 80
      line 120 82.5 300 82.5
      line 125 82.5 128 88 131 82.5
      line 289 82.5 292 88 295 82.5
      line 120 130 300 130
      line 120 132.5 300 132.5
      line 125 132.5 128 138 131 132.5
      line 289 132.5 292 138 295 132.5
      line 360 80 520 80
      line 360 82.5 520 82.5
      line 365 82.5 368 88 371 82.5
      line 509 82.5 512 88 515 82.5
      line 360 130 520 130
      line 360 132.5 520 132.5
      line 365 132.5 368 138 371 132.5
      line 509 132.5 512 138 515 132.5
    layer glasses colour c8c4b8
      line 137 80 135 74 135 71.5 136.5 69 137.5 66.5 138 64 138 58
      line 143 80 145 74 145 71.5 143.5 69 142.5 66.5 142 64 142 58
      line 153 80 151 74 151 71.5 152.5 69 153.5 66.5 154 64 154 58
      line 159 80 161 74 161 71.5 159.5 69 158.5 66.5 158 64 158 58
      line 169 80 167 74 167 71.5 168.5 69 169.5 66.5 170 64 170 58
      line 175 80 177 74 177 71.5 175.5 69 174.5 66.5 174 64 174 58
      line 185 80 183 74 183 71.5 184.5 69 185.5 66.5 186 64 186 58
      line 191 80 193 74 193 71.5 191.5 69 190.5 66.5 190 64 190 58
      line 201 80 199 74 199 71.5 200.5 69 201.5 66.5 202 64 202 58
      line 207 80 209 74 209 71.5 207.5 69 206.5 66.5 206 64 206 58
    layer glints colour ffecbe
      line 137.5 72 137.5 76
      line 153.5 72 153.5 76
      line 169.5 72 169.5 76
      line 185.5 72 185.5 76
      line 201.5 72 201.5 76
    layer cords colour 78965a
      line 235 104 233.5 98.5 230.5 94.5 226 93 221.5 94.5 218.5 98.5 217 104 218.5 109.5 221.5 113.5 226 115 230.5 113.5 233.5 109.5 235 104
      line 235 105.5 233.5 100.5 230.5 96.5 226.5 95 222.5 96.5 219.5 100.5 218.5 105.5 219.5 111 222.5 114.5 226.5 116 230.5 114.5 233.5 111 235 105.5
      line 226 90 226 94
      line 228 114 229 119 227 123
      line 263 104 261.5 98.5 258.5 94.5 254 93 249.5 94.5 246.5 98.5 245 104 246.5 109.5 249.5 113.5 254 115 258.5 113.5 261.5 109.5 263 104
      line 263 105.5 261.5 100.5 258.5 96.5 254.5 95 250.5 96.5 247.5 100.5 246.5 105.5 247.5 111 250.5 114.5 254.5 116 258.5 114.5 261.5 111 263 105.5
      line 254 90 254 94
      line 256 114 257 119 255 123
      line 286.5 101 285.5 97 283 94 280 93 277 94 274.5 97 273.5 101 274.5 105 277 108 280 109 283 108 285.5 105 286.5 101
      line 286.5 102.5 285.5 99 283.5 96 280.5 95 277.5 96 275.5 99 275 102.5 275.5 106.5 277.5 109 280.5 110 283.5 109 285.5 106.5 286.5 102.5
      line 280 90 280 94
      line 282 108 283 113 281 117
      line 565.5 70 564.5 64 561 59.5 556 58 551 59.5 547.5 64 546.5 70 547.5 76 551 80.5 556 82 561 80.5 564.5 76 565.5 70
      line 565.5 71.5 564.5 66 561 61.5 556.5 60 552 61.5 549 66 547.5 71.5 549 77.5 552 81.5 556.5 83 561 81.5 564.5 77.5 565.5 71.5
      line 556 55 556 59
      line 558 81 559 86 557 90
      line 593 96 592 91.5 589.5 88 586 87 582.5 88 580 91.5 579 96 580 100.5 582.5 104 586 105 589.5 104 592 100.5 593 96
      line 593 97.5 592.5 93.5 590 90 586.5 89 583.5 90 581 93.5 580 97.5 581 102 583.5 105 586.5 106 590 105 592.5 102 593 97.5
      line 586 84 586 88
      line 588 104 589 109 587 113
    layer tins colour a09682
      line 130 130 130 118 142 118 142 130
      line 130 121 142 121
      line 146 130 146 118 158 118 158 130
      line 146 121 158 121
      line 162 130 162 118 174 118 174 130
      line 162 121 174 121
      line 178 130 178 118 190 118 190 130
      line 178 121 190 121
      line 200 130 200 122 204 120 212 120 216 122 216 130
      line 222 130 222 122 226 120 234 120 238 122 238 130
      line 244 130 244 122 248 120 256 120 260 122 260 130
      line 266 130 266 122 270 120 278 120 282 122 282 130
      line 372 130 372 112 388 112 388 130
      line 375 112 375 108 385 108 385 112
      line 396 130 396 112 412 112 412 130
      line 399 112 399 108 409 108 409 112
      line 420 130 420 112 436 112 436 130
      line 423 112 423 108 433 108 433 112
      line 446 80 446 62 449 58 459 58 462 62 462 80
      line 476 80 476 62 479 58 489 58 492 62 492 80
      line 500 80 500 62 503 58 513 58 516 62 516 80
      line 372 80 374 66 384 66 386 80
      line 396 80 398 66 408 66 410 80
      line 420 80 422 66 432 66 434 80
      line 454 130 454 116 472 116 472 130
      line 482 130 482 116 500 116 500 130
    layer floor colour 54402a
      line 40 256 116 220
      line 170 256 182 241
      line 290 256 292 241
      line 410 256 402 241
      line 520 256 500 241
      line 620 256 544 220
object shop_board "board"
  nouns board sign letters paint
  adjectives painted
  in chandlery
  scenery
  at 320 62
  description: M. MARL, CHANDLER, in black on cream. The paint after CHANDLER is fresher than the rest.

object shelf_cord "coils of cord"
  nouns cord coils coil string line
  adjectives hemp tarred
  plural
  in chandlery
  scenery
  at 246 106
  description: Hemp cord, tarred and untarred, a fathom to a hank, on pegs behind the counter.

object shelf_candles "box of hour candles"
  nouns candles candle box
  adjectives hour
  in chandlery
  scenery
  at 440 156
  description: Fat yellow candles, each painted with twelve bands. One band burns in an hour, more or less.

object cord "length of cord"
  nouns cord string line length
  adjectives tarred new
  in nowhere
  description: A fathom of new tarred cord. It will take a knot and keep it, and it will burn through in a flame.

object candles "hour candles"
  nouns candles candle
  adjectives hour two
  plural
  in nowhere
  description: Two hour candles, ringed with twelve painted bands from the top down. One band burns in an hour.

object wick "lamp wick"
  nouns wick
  adjectives lamp big wide new
  in nowhere
  description: A wide flat wick, as long as your forearm and stiff with newness. It is made for a big lamp, bigger than any in town.

object parcel "parcel"
  nouns parcel package bundle knot
  adjectives small brown
  in nowhere
  description:
    Something heavy in brown paper, tied with a knot you don't know: two
    loops, crossed and tucked under. It has TOLLY written on it.

npc ines "Ines Marl"
  nouns ines marl chandler woman
  adjectives old
  proper
  in chandlery
  at 330 168
  here: Ines Marl is behind the counter, winding cord onto a card.
  description:
    A small woman with big hands, past sixty, in a man's jacket with the
    sleeves turned back. She kept the Far Lamp for thirty years before the
    harbour board gave the job to a boy from Kell. She does not look up
    when you come in, and she seems to have expected you.
  talk: "Ringer," she says. "You're out late for the rope."
  topic lamp, light, far, shore, out:
    "Is it." She goes on winding.
  topic wick, wicks:
    "One that fits," she says. "That's all I'll say about wicks here."
  topic why, how, cause, reason, happened:
    "Ask me that at the lamp."
  topic boat, skiff, skiffs, row, rowing, crossing, across:
    "Chained till spring. Oake has a key." She goes back to her cord.
    "There's a boat in the reeds. Mine."
  topic candle, candles, hour:
    "Hour candles. Twelve bands, a band an hour."
  topic cord, string:
    "Tarred hemp. It burns clean and it doesn't stretch."
  topic oake, harbourmaster, harbour, board:
    "Oake has a contract with Kell and ninety tons to move before the ice." She ties off the card. "He's not a bad man. He can count, is all."
  topic tolly, ferry, ferryman:
    "Tolly steers by what he sees. Best ferryman on the lake."
  topic teeth, gravel, bar, slide:
    "The Teeth have been there since before the town." She looks at you a moment. "Things move, though."
  topic keeper, kell, job, lampkeeper:
    "Thirty years. Then the board wanted somebody younger." She shrugs. "The boy lights it at dusk and walks back over the hill to his supper. He doesn't sit up with it."
  topic parcel, favour, price, pay:
    "For Tolly. On your way down. That's the price."
  topic bell, ten, eleven, tower:
    "You'll have to be in two places at once, then." She says it as if it were a thing people do.
  topic ines, herself, marl:
    "I sell rope."
  unknown: Ines goes on winding.
  figure
    # drawn by art/fig_ines.py (art/make.py): change it there
    layer ines colour c4c4cc bold
      line -7 -64 -4.5 -62 -2 -61 1 -61 4 -62 9.5 -67
      line -7 -64 -13.5 -63 -16.5 -62 -19 -60.5 -22 -56 -23 -52.5 -24 -45 -24 -38.5 -23.5 -35.5 -22 -33 -18 -28
      line -16 -49.5 -16 -45 -17 -37 -13 -31
      line 9.5 -67 14.5 -64 17.5 -61 19 -59 20 -56 21.5 -46.5 21.5 -40 21 -37 19.5 -33.5 17.5 -30.5 15 -28.5 9 -25
      line 14 -49.5 14.5 -45 14.5 -40.5 13.5 -37 12 -33.5 9.5 -31 6.5 -29
      line -18 -27.5 -16 -22.5 -11.5 -20 -8.5 -21.5 -8 -24 -10 -25 -9.5 -29 -11.5 -31 -13 -31
      line 6.5 -29 3.5 -31 0.5 -29.5 0 -26.5 1 -23.5 4 -22 6.5 -23 9 -24.5
      line -6.5 -65 -6 -63.5
      line 5 -71.5 8.5 -66.5
      line -17.5 -27.5 -17 -24.5 -17 -17.5 -17.5 -14 -17.5 -10
      line 15.5 -29 16.5 -10
      line -8.5 -29 0.5 -28 0.5 -22.5 -8 -23.5
    layer ines_face colour ecd6b8 bold
      line -17 -77.5 -15 -83.5 -12.5 -86 -9 -87 -5.5 -87.5 -2.5 -86.5 0.5 -84 2.5 -81.5 3.5 -76.5 2 -71.5
      line -17 -77.5 -18 -74 -17.5 -72.5 -16.5 -71 -18.5 -66.5 -16.5 -66 -16.5 -64.5 -15.5 -64 -15.5 -63 -14 -61.5 -11 -61 -7.5 -62.5
      line -7.5 -62.5 -4 -65 -2 -69
      line 7 -86 5.5 -88 3.5 -89 1.5 -88.5 0 -86.5 0 -84 1.5 -82 3.5 -81 5.5 -82 7 -83.5 7 -86
    layer ines_hair colour d2d2dc
      line -16.5 -73.5 -15 -75 -13 -75
      line -15 -71 -12.5 -72.5
      line -14.5 -68.5 -13 -66.5 -13 -65
      line -4 -75 -2 -74 -1.5 -71 -2.5 -70
      line -16.5 -78 -10 -83 -2.5 -84.5 1.5 -84.5
      line -15.5 -76.5 -10 -75 -5.5 -76 -3.5 -75
    layer ines_jacket colour 969296
      line -7 -64 -6 -59.5 -4.5 -55.5 -3 -52.5 -1 -50 0.5 -47
      line 4 -62 3.5 -58 0.5 -47
      line 0.5 -47 -0.5 -31.5
      line -2.5 -63 -0.5 -58 2 -62.5
      line -23.5 -35 -20 -36.5 -16.5 -35.5
      line -22 -32 -18.5 -33.5 -14.5 -32.5
      line 20.5 -35.5 17 -36 13 -33
      line 19 -32 15.5 -32.5 11 -30.5
      line -23 -43 -21 -41
      line 20.5 -43 19 -41
      line -14.5 -23 -13 -21.5 -11 -21.5
      dots 0.5 -54
      dots 0.5 -40.5
    layer ines_cord colour 78965a
      line -8 -27.5 -0.5 -26.5
      line -8 -25.5 -0.5 -25
      line -7.5 -24 -0.5 -23.5
      line 4 -22 13.5 -12 21 -10
    layer ines_shade colour 605c64 fine
      line 12 -54.5 13 -52
      line 13.5 -43.5 8 -53.5
      line 4.5 -52.5 12 -38.5
      line 10 -34.5 3 -48
      line 3 -40 6.5 -33.5
      line 17.5 -56 20 -51
      line 20.5 -42.5 16 -51
      line 16 -43 18 -39
      line 13.5 -27.5 15.5 -24
      line 16 -15 9 -28
      line 4 -28.5 13.5 -11
      line 9 -11 3 -23
      line 3 -14 4.5 -11

event ines_gone when launched
  move ines to nowhere
  set chandlery_shut

object counter "counter"
  nouns counter wood
  in chandlery
  scenery
  supporter
  at 330 170
  top 0 -8
  description: A long counter, scarred by forty years of knives cutting cord.

event wick_ready enter chandlery
  if not gave_wick
  say:
    Ines doesn't look up. "Lamp's out, is it," she says, which is not quite
    a question. She reaches under the counter and puts a wide flat wick on
    the wood, then a parcel in brown paper beside it. "That's a wick that
    fits. And you'll take that to Tolly on your way down. He's at the ferry."
  move wick to counter
  move parcel to counter
  set gave_wick

on take wick if parcel in counter
  say: You take the wick. "And the parcel," Ines says, still not looking up. You take that too.
  move wick to player
  move parcel to player

on buy wick
  try take wick

on buy shelf_cord if not here ines
  say: There's nobody to pay.

on buy shelf_cord
  say: Ines measures off a fathom against her arm, cuts it, and coils it into your hand. "On the tower's slate," she says, and writes it down.
  move cord to player
  move shelf_cord to nowhere

on buy shelf_candles if not here ines
  say: There's nobody to pay.

on buy shelf_candles
  say: You ask for one. Ines puts two in your hand. "A long night for one pair of hands," she says, and writes it on the tower's slate.
  move candles to player
  move shelf_candles to nowhere
  set candles_bought

on take shelf_cord
  try buy shelf_cord

on take shelf_candles
  try buy shelf_candles

on give parcel to ines
  say: "Tolly," she says, tapping the name on it. "At the ferry."

on show parcel to ines
  try give parcel ines

# --- The quay --------------------------------------------------------------------

room quay "The Quay"
  description:
    The stone quay at the foot of Church Lane. The ferry is moored along it,
    broad and low, lit fore and aft, and men are loading the last of the
    winter goods. On the landward side the harbour office has one window
    lit, over the water. The town skiffs lie hauled up and chained in a
    row. To the east, a long point of land shuts off the view across the
    lake: from down here you could not see the Far Lamp even on a good
    night.
  note if not marks_seen: The quay wall drops into the black water.
  exit north church_lane
  exit up church_lane
  exit east ferry
  exit in ferry
  exit west under_window
  exit south net_sheds
  ambient water every 480
  spot 250 240
  spot 330 244
  art
    layer water_marks colour chalk reveal marks_seen "Held low, the beam picks out the old water marks scratched into it, years of them, each with a date. Tonight's water is far below the lowest." at 330 196
      line 310 192 350 192
      line 316 196 344 196
      line 320 200 340 200
    # drawn by art/pic_quay.py (art/make.py): change it there
    layer office_window colour ffb040 flicker
      line 70 100 100 100 100 126 70 126 70 100
    layer office_bars colour 765a38
      line 85 100 85 126
      line 70 113 100 113
      line 66 128 104 128
    layer window_glow colour 966820 fine
      line 83.5 92.5 86.5 92.5
      line 78.5 95.5 91.5 95.5
      line 61.5 104.5 66 104.5
      line 104 104.5 108.5 104.5
      line 58 107.5 66 107.5
      line 104 107.5 112 107.5
      line 55.5 110.5 66 110.5
      line 104 110.5 114.5 110.5
      line 55 113.5 66 113.5
      line 104 113.5 115 113.5
      line 56 116.5 66 116.5
      line 104 116.5 114 116.5
      line 59 119.5 66 119.5
      line 104 119.5 111 119.5
      line 63 122.5 66 122.5
      line 104 122.5 107 122.5
      line 80 131.5 90 131.5
    layer window_road colour 966820 flicker fine
      line 82.5 216 87.5 216
      line 81.5 218.5 85.5 218.5
      line 87 218.5 89 218.5
      line 83 222 88.5 222
      line 79.5 225.5 89 225.5
      line 79.5 229.5 88.5 229.5
      line 76 234 80 234
      line 84 234 91 234
      line 81.5 237.5 86 237.5
      line 90 237.5 92.5 237.5
      line 80 242.5 96 242.5
      line 78.5 247 98 247
      line 75 252.5 79.5 252.5
      line 82.5 252.5 92 252.5
    layer ferry_lights colour ffbe3c flicker
      line 384 123 383 121 384 118.5 385 121 384 123
      line 630 98 629 96 630 93.5 631 96 630 98
    layer ferry_glow colour 966820 fine
      line 382 119 386 123
      line 382 123 386 119
      line 382 113.5 386 113.5
      line 375.5 116 392.5 116
      line 370.5 118.5 380 118.5
      line 388 118.5 397.5 118.5
      line 369 121 380 121
      line 388 121 399 121
      line 371 123.5 380 123.5
      line 388 123.5 397 123.5
      line 376 126.5 392 126.5
      line 382.5 129 385.5 129
      line 628 94 632 98
      line 628 98 632 94
      line 628 88.5 632 88.5
      line 621.5 91 638.5 91
      line 616.5 93.5 626 93.5
      line 634 93.5 640 93.5
      line 615 96 626 96
      line 634 96 640 96
      line 617 98.5 626 98.5
      line 634 98.5 640 98.5
      line 622 101.5 638 101.5
      line 628.5 104 631.5 104
    layer ferry colour aa8250 bold
      line 373 134 374 141 374 144 378 158 390 190
      line 373 134 382.5 137.5 388 138.5 388.5 139 386.5 139.5 391.5 140 475 140 481 140.5 640 140.5
      line 373 134 371 132
    layer hull_planks colour 765a38
      line 373.5 140 382.5 143.5 388 144.5 388.5 145 386.5 145.5 391.5 146 475 146 481 146.5 640 146.5
      line 374 143.5 377.5 144.5 382.5 146.5 388 147.5 388.5 148 386.5 148.5 391.5 149 475 149 481 149.5 640 149.5
      line 391 152 390.5 150.5 389 150 387.5 150.5 387 152 387.5 153.5 389 154 390.5 153.5 391 152
    layer hull_strakes colour 54402a fine
      line 378 158 382.5 159.5 388 160.5 388.5 161 386.5 161.5 391.5 162 475 162 481 162.5 640 162.5
      line 383 171.5 388 172.5 388.5 173 386.5 173.5 391.5 174 475 174 481 174.5 640 174.5
    layer bulwark colour 765a38
      line 386 136 640 136
      line 402 136 402 140
      line 428 136 428 140
      line 454 136 454 140
      line 480 136 480 140
      line 506 136 506 140
      line 532 136 532 140
      line 558 136 558 140
      line 584 136 584 140
      line 610 136 610 140
      line 636 136 636 140
      line 384 137 384 125
      line 630 140 630 100
    layer lamp_cases colour 969696
      line 381 125 381 118 384 115.5 387 118 387 125 381 125
      line 627 100 627 93 630 90.5 633 93 633 100 627 100
    layer cargo colour 827c70
      line 400 136 401 131 403 127 409.5 122.5 412 122 414.5 122 419.5 123 422 123 427 120
      line 448 116 450.5 116.5 457.5 119.5 460 120 462.5 120 467.5 119 472 119 474.5 120 478.5 124 481.5 128.5 482 131 484 136
      line 488 136 488 116 522 116 522 136
      line 522 136 522 124 550 124 550 136
      line 492 116 492 106 514 106 514 116
    layer lashings colour 765a38 fine
      line 412 136 427 120.5
      line 452 117.5 472 136
      line 488 126 522 126
      line 503 106 503 136
      line 418 124 421 128 422 130 422 134
      line 462 121 466 130
    layer wheelhouse colour aa8250
      line 560 136 560 104 616 104 616 136
      line 554 105 556.5 104.5 559 104.5 566 103 568.5 103 573.5 102 576 102 583 101 593 101 600 102 602.5 102 607.5 103 610 103 617 104.5 619.5 104.5 622 105
      line 604 102 604 90 608 90 608 101.5
    layer wheelhouse_windows colour 966428
      line 566 110 578 110 578 121 566 121 566 110
      line 582 110 594 110 594 121 582 121 582 110
      line 598 110 610 110 610 121 598 121 598 110
    layer ferry_smoke colour 464650 fine
      line 606 88 604.5 86 603.5 84 603 82 604 80 606 78 607 76 605.5 70.5 604 68
    layer rigging colour 765a38
      line 470 136 470 40
      line 468.5 136 469 44
      line 470 46 373 133
      line 470 44 564 102
      line 466 41 474 41
    layer tolly colour c4c4cc bold
      line 436.5 101 439 103 440.5 103 442.5 102.5 445 100.5
      line 436.5 101 433 102 430 104.5 429.5 105.5 429.5 107 427 114.5 427 117 427.5 118.5 432 120
      line 431.5 110 430 116.5 432 118
      line 445 100.5 448.5 102 452.5 105 459 108
      line 448 108.5 449 109 450.5 109 453 110 457 110 458.5 110.5
      line 431.5 110 431.5 113 432 114.5 432 123
      line 448 108.5 448 110 447.5 111.5 447.5 123
      line 432 123 435 124 442.5 124 447.5 123
      line 432.5 123 432.5 124.5 432 126 432 130.5 431.5 132 431.5 138 431 140
      line 438 124 437.5 125.5 437 130.5 435.5 138 435.5 140
      line 440 124 440 125.5 441 130.5 441 133.5 441.5 135 441.5 138 442 140
      line 447 123 447 124.5 447.5 126 447.5 135 447 136.5 447 140
      line 432 120 433 120 433.5 118.5 432 118
      line 458.5 110.5 460 111 461 109.5 461 108 459 108
      line 435 93 436.5 92.5 441 92.5 442.5 92 444 92
      line 435 93 435 91 436 88 437.5 86.5 439.5 86 441 86 442.5 86.5 443.5 88 444 89.5 444 92
    layer tolly_face colour e8ceb0 bold
      line 435 93 434 94.5 434.5 95 433 96.5 434 97 434.5 100 436.5 101 437.5 100.5 439 100.5 440 99.5 441.5 99 442.5 97
      line 444 92 444 96.5 443.5 98.5
    layer tolly_detail colour 969296
      line 439 103 438.5 104.5 438.5 120.5 438 124
      line 436.5 101 436.5 102.5 437 104 439 107.5
      line 442.5 102.5 441 106 439 107.5
      line 435 91.5 444 90.5
      line 432 121.5 447.5 121.5
      line 427.5 115.5 429 116
      line 435.5 96 436.5 96
      line 441.5 95.5 442.5 96.5 442 97.5
    layer tolly_shade colour 605c64 fine
      line 447 104.5 447.5 105
      line 447.5 108 445 104.5
      line 443.5 104.5 447.5 111
      line 447.5 113.5 442 104.5
      line 441.5 106 447.5 116.5
      line 447.5 119.5 441 109
      line 441 111.5 447 122
      line 445.5 122 441 114.5
      line 441 117 444 122
      line 442.5 122.5 441 119.5
      line 438.5 125.5 440 127
      line 441 132 438 127
      line 437.5 129.5 441.5 136
      line 441.5 140 437 131.5
      line 436.5 134 440 140
      line 438 140 436 136.5
      line 436 139 436.5 140
      line 439.5 99.5 441.5 99.5
      line 442.5 100.5 437 100.5
      line 437.5 101 441 101
    layer quay colour 969696 bold
      line 0 190 640 190
      line 0 212 640 212
    layer quay_courses colour 5a5a62 fine
      line 0 202 640 202
      line 40 190 40 202
      line 120 190 120 202
      line 200 190 200 202
      line 280 190 280 202
      line 360 190 360 202
      line 440 190 440 202
      line 520 190 520 202
      line 600 190 600 202
      line 80 202 80 212
      line 160 202 160 212
      line 240 202 240 212
      line 400 202 400 212
      line 480 202 480 212
      line 560 202 560 212
    layer bollard colour 969696
      line 344 190 345 184 343.5 181 346 180 349 179.5 352 180 354.5 181 353 184 354 190
      line 343.5 181 354.5 181
    layer bow_line colour aa8250 fine
      line 349 182 354.5 178 364 170 378 156
    layer office colour 969696 bold
      line 20 190 20 92 180 92 180 190
      line 8 94 32 54 168 54 192 94 8 94
      line 140 54 140 40 152 40 152 54
      line 34 190 34 150 58 150 58 190
    layer office_detail colour 5a5a62
      line 20 72 180 72
      line 14 83 186 83
      line 138 40 154 40
      line 46 150 46 190
      line 30 189.5 62 189.5
      line 20 140 180 140
      line 60 128 60 126
    layer smoke colour 464650 fine
      line 146 38 144.5 36 143.5 34 143 32 144 30 146 28 147 26 145.5 20.5 144 18
      line 149 37 150 34.5 151.5 32.5 152 30 151 26 150 24
    layer casks colour aa8250
      line 286 180 285 175.5 282 172 278 170.5 274 170.5 270 172 267 175.5 266 180 267 184.5 270 188 274 189.5 278 189.5 282 188 285 184.5 286 180
      line 284 180 283 176 280 173 276 172 272 173 269 176 268 180 269 184 272 187 276 188 280 187 283 184 284 180
      line 308 180 307 175.5 304 172 300 170.5 296 170.5 292 172 289 175.5 288 180 289 184.5 292 188 296 189.5 300 189.5 304 188 307 184.5 308 180
      line 306 180 305 176 302 173 298 172 294 173 291 176 290 180 291 184 294 187 298 188 302 187 305 184 306 180
      line 297 161 296 156.5 293 153 289 151.5 285 151.5 281 153 278 156.5 277 161 278 165.5 281 169 285 170.5 289 170.5 293 169 296 165.5 297 161
      line 295 161 294 157 291 154 287 153 283 154 280 157 279 161 280 165 283 168 287 169 291 168 294 165 295 161
    layer skiffs colour 8c8884
      line 96 178 97.5 180 100 184.5 105.5 188 112 189 116.5 189 119 189.5 130.5 189.5 133.5 189 140 189 143.5 188.5 146 187 146 180 144 179.5
      line 96 178 105.5 180 108 180 113 181 125.5 181 133.5 180 139 180 141.5 179.5 144 179.5
      line 99 182 101.5 182 105.5 183 108 183 110.5 183.5 135 183.5 137.5 183 145 183
      line 150 178 151.5 180 154 184.5 159.5 188 166 189 170.5 189 173 189.5 184.5 189.5 187.5 189 194 189 197.5 188.5 200 187 200 180 198 179.5
      line 150 178 159.5 180 162 180 167 181 179.5 181 187.5 180 193 180 195.5 179.5 198 179.5
      line 153 182 155.5 182 159.5 183 162 183 164.5 183.5 189 183.5 191.5 183 199 183
    layer chain colour 969696
      line 104 184 126.5 187 133.5 187 152.5 184 159.5 184 178.5 187 186 187 206 184
    layer point colour 60606a
      line 192 124 280 124 300 123 318 121 360 112 375 110 382.5 108.5 406.5 105.5 427 104
      line 461.5 105.5 492.5 109.5 515 111.5 536.5 114.5 550 115.5
    layer lake_far colour 22447a fine
      line 201.5 126.5 221 126.5
      line 229.5 126.5 250 126.5
      line 265 126.5 278.5 126.5
      line 302 126.5 319 126.5
      line 333.5 126.5 350 126.5
      line 197 130 220.5 130
      line 230 130 249.5 130
      line 276.5 130 283.5 130
      line 309 130 322 130
      line 343.5 130 350.5 130
      line 360.5 130 370 130
      line 199 136 216.5 136
      line 246 136 266 136
      line 283 136 294.5 136
      line 315.5 136 333 136
      line 345.5 136 362.5 136
    layer water colour 3c78d2 fine drift 6 0 300
      line 31 219 43 219
      line 122 219 135.5 219
      line 180 219 207.5 219
      line 285 219 305 219
      line 382.5 219 408 219
      line 451.5 219 471 219
      line 506.5 219 519.5 219
      line 553.5 219 583 219
      line 12.5 227 25.5 227
      line 122 227 149.5 227
      line 207 227 225.5 227
      line 295.5 227 331 227
      line 392 227 416 227
      line 450 227 488.5 227
      line 521 227 547 227
      line 12 236.5 47 236.5
      line 157.5 236.5 189 236.5
      line 286.5 236.5 302.5 236.5
      line 372 236.5 389 236.5
      line 491 236.5 512.5 236.5
      line 584 236.5 627 236.5
      line 40 246.5 66 246.5
      line 154 246.5 191 246.5
      line 276 246.5 298.5 246.5
      line 376.5 246.5 394.5 246.5
      line 470 246.5 516 246.5
      line 28 221 39.5 221
      line 51.5 221 57.5 221
      line 104 221 113.5 221
      line 132 221 147 221
      line 164.5 221 178 221
      line 25 229 41 229
      line 55 229 66 229
      line 104 229 106.5 229
      line 121 229 140.5 229
      line 161.5 229 175.5 229
      line 28.5 237 39 237
      line 109.5 237 126 237
      line 156 237 167.5 237
      line 32.5 245.5 54 245.5
      line 137 245.5 155.5 245.5
    layer stars colour dcdceb
      line 298.5 60 301.5 60
      line 300 58.5 300 61.5
      line 518 28 522 28
      line 520 26 520 30
      line 598.5 52 601.5 52
      line 600 50.5 600 53.5
    layer stars_dim colour 8c8ca8
      dots 420 76 240 40 360 30 220 76 400 50 580 80 270 92 330 84
object quay_wall "quay wall"
  nouns wall marks quay stones stone
  adjectives quay water
  in quay
  scenery
  at 330 196
  description: Squared stone, green below the waterline. The water is a long way down tonight.

object town_skiffs "town skiffs"
  nouns skiffs skiff boats boat chain chains padlock
  adjectives town
  plural
  in quay
  scenery
  at 150 182
  description: Six skiffs, hauled up and upturned, chained through their bow rings to a ring in the quay. The padlock is the harbour board's.

object casks "casks"
  nouns casks cask barrels barrel
  in quay
  scenery
  at 275 170
  description: Beer for Kell, going on the ferry. Every one Mott rolls sets the planks booming.

object point "point"
  nouns point headland land east
  adjectives long
  in quay
  scenery
  at 460 110
  description: A long low point of land, black against the sky. It hides the far shore from the quay and from the office window both. Only the tower sees over it.

on take town_skiffs
  say: They are chained, and the padlock is the harbour board's.

on attack town_skiffs
  say: You'd wake the town and still not break the chain.

npc publican "publican"
  nouns publican landlord man mott
  in quay
  at 226 188
  here: Mott the publican is rolling casks down to the ferry, one at a time.
  description: A big man in a leather apron, red to the elbows.
  talk: "Evening, Ringer. Last of the beer for Kell, and then they can drink water till spring."
  topic casks, beer, barrels:
    "Twelve. Don't stand where they're going."
  topic lamp, light:
    "Can't see it from down here. Never could, for the point. That's your job, isn't it?"
  topic ferry, tolly, midnight:
    "Midnight, Tolly says. He's never been late in his life."
  topic oake, harbourmaster:
    "He's been at his desk since six with a pen in his hand. Contracts."
  unknown: "Couldn't tell you."
  idle every 4:
    A cask goes rumbling down the planks onto the ferry.
    Mott leans on a cask and gets his breath.
  figure
    # drawn by art/fig_publican.py (art/make.py): change it there
    layer mott colour c8c4c8 bold
      line 8 -44 5.5 -43 4.5 -43 3.5 -42 1 -41 -3 -37 -5 -34.5 -6 -33 -8.5 -27.5 -8.5 -26 -9 -25 -9 -22 -8.5 -21 -8.5 -19.5
      line -8.5 -19.5 -8.5 -18 -11 -6.5 -11 -5 -12 -1.5
      line -4 -18 -4 -17 -5.5 -13 -5.5 -11.5 -6.5 -8 -7.5 -1
      line -12 -1.5 -13 1 -13 2 -7 2 -7.5 -1
      line -1.5 -21.5 1.5 -18 3 -17.5 5.5 -15.5 5.5 -9 5 -8 5 -1.5
      line -3 -18 -2 -17.5 0 -15.5 1.5 -12 2 -9 2 -5.5 1.5 -4 1.5 -1.5
      line 1.5 -1.5 1 2 8.5 2 8.5 1 5 -1.5
      line 13.5 -41.5 12.5 -40.5 12 -39 9.5 -35 7.5 -30.5
      line 6 -43.5 11 -38.5 11.5 -37 13.5 -34.5 15 -32 15.5 -30.5 16.5 -29.5 19 -22
      line 4 -38 4.5 -36.5 5.5 -35.5 7.5 -32 10.5 -28 15.5 -22.5
      line 13 -40.5 16 -36 17 -35 17.5 -33.5 18.5 -32.5 21 -27 22.5 -21.5
      line 15.5 -22.5 16 -20.5 18 -19.5 20 -20 19 -22
      line 22 -19.5 22.5 -21.5 24.5 -21 25.5 -19.5
    layer mott_face colour e8ceb0 bold
      line 9.5 -47.5 9.5 -49 11.5 -52.5 13 -53 14.5 -53 16 -52.5 17 -51.5 19.5 -46 18.5 -45.5 18.5 -44.5 17.5 -43 15.5 -42 13.5 -41.5
      line 9.5 -47.5 9.5 -46.5 8 -44
    layer mott_detail colour b08054
      line 11 -39.5 7 -30.5
      line -7 -30.5 7 -30
      line 7 -30 9 -27.5 10 -24.5 10 -22 10.5 -20.5 10.5 -13.5 10 -12 10 -10.5
      line 10 -10.5 5.5 -10.5 3 -11.5 0.5 -12
      line 10.5 -32 11.5 -32.5 12 -33.5 14 -32.5
      line 12.5 -41.5 13.5 -43
      line 15 -48.5 16 -48.5
      line 11 -49 12 -48 11.5 -46.5
      line 10.5 -50.5 9.5 -48.5 10 -46.5
    layer mott_shade colour 645a5c fine
      line 7 -30 7 -29.5
      line 7 -27.5 6 -29
      line 5 -28 7 -25
      line 7 -23 4 -27.5
      line 3 -26.5 5.5 -22.5
      line 4 -22 1.5 -25.5
      line 0.5 -24.5 2.5 -21.5
      line 1.5 -21.5 -0.5 -24
      line -1.5 -23 0 -21
      line -5 -18 -4 -17
      line -4.5 -15 -7 -19
      line -8.5 -18 -5 -13
      line -5.5 -11.5 -8.5 -16
      line -9 -14 -6 -9.5
      line -6.5 -7.5 -9.5 -12
      line -10 -10 -6.5 -5.5
      line -7 -3.5 -10 -7.5
      line -10.5 -5.5 -7.5 -1.5
      line -9.5 -1.5 -10.5 -3.5
      line 7 -29 7.5 -28.5
      line 7.5 -25.5 6.5 -27
      line 6.5 -25 8 -22.5
      line 8.5 -19.5 6 -22.5
      line 6 -20.5 8.5 -16.5
      line 9 -13.5 6 -18
      line 5.5 -16 8 -12.5
      line 6.5 -12 5.5 -13.5
    layer cask colour aa8250 bold
      line 32.5 -8 31.5 -12 29.5 -15 26.5 -17.5 22.5 -18 18.5 -17.5 15.5 -15 13 -12 12.5 -8 13 -4 15.5 -1 18.5 1 22.5 2 26.5 1 29.5 -1 31.5 -4 32.5 -8
      line 30.5 -8 29.5 -11.5 27.5 -14.5 24 -16 20.5 -16 17.5 -14.5 15 -11.5 14.5 -8 15 -4.5 17.5 -2 20.5 0 24 0 27.5 -2 29.5 -4.5 30.5 -8
    layer cask_hoops colour 765a38 fine
      line 17 -11 28 -11
      line 16.5 -6 28.5 -6
      dots 24.5 -8.5

# --- The ferry ---------------------------------------------------------------

room ferry "The Ferry"
  description:
    The ferry's deck is stacked to the rails with sacks, crates and casks,
    lashed down under canvas. Aft, the wheelhouse has a chart pinned flat
    on its table and a lamp swinging over it. A deckhand hangs over the
    rail, pale. The quay is west.
  exit west quay
  exit out quay
  spot 240 236
  spot 300 240
  art
    # drawn by art/pic_ferry.py (art/make.py): change it there
    layer lamp colour ffbe3c flicker
      line 520 79 519 76.5 520 73.5 521 76.5 520 79
    layer lamp_hanger colour 969696
      line 520 60 520 68
      line 515 70 517 82 523 82 525 70 515 70
      line 514 70 520 66 526 70
    layer lamp_glow colour 966820 fine
      line 518.5 59.5 521.5 59.5
      line 513.5 62.5 526.5 62.5
      line 507.5 65.5 511 65.5
      line 529 65.5 532.5 65.5
      line 502.5 68.5 511 68.5
      line 529 68.5 537.5 68.5
      line 498 71.5 511 71.5
      line 529 71.5 542 71.5
      line 495 74.5 511 74.5
      line 529 74.5 545 74.5
      line 494 77.5 511 77.5
      line 529 77.5 546 77.5
      line 494.5 80.5 511 80.5
      line 529 80.5 545.5 80.5
      line 497 83.5 511 83.5
      line 529 83.5 543 83.5
      line 500.5 86.5 539.5 86.5
      line 506 89.5 534 89.5
      line 511.5 92.5 528.5 92.5
      line 517 95.5 523 95.5
      line 492 148 548 148
      line 496 145 544 145
    layer chart colour d2c8b4
      line 490 150 550 150 550 170 490 170 490 150
    layer chart_detail colour 8c8476 fine
      line 494 160 501 157 506 156 508 156 517.5 158 520 158 527 156.5 529.5 155.5 532 155 536.5 155 539 156 541.5 156.5 543.5 157.5 546 158
      line 498 154 540 166
      line 520 162 526 166 532 162
    layer wheelhouse colour aa8250 bold
      line 470 200 470 60 620 60 620 200
      line 462 60 545 38 628 60 462 60
    layer wheelhouse_detail colour aa8250
      line 490 80 530 80 530 110 490 110 490 80
      line 510 80 510 110
      line 496 200 496 172 554 172 554 200
      line 470 140 620 140
    layer wheelhouse_planks colour 54402a fine
      line 472 68 618 68
      line 472 80 488 80
      line 532 80 618 80
      line 472 92 488 92
      line 532 92 618 92
      line 472 104 488 104
      line 532 104 618 104
      line 472 116 572 116
      line 608 116 618 116
      line 472 128 572 128
      line 608 128 618 128
      line 472 140 572 140
      line 608 140 618 140
      line 472 152 488 152
      line 552 152 618 152
      line 472 164 488 164
      line 552 164 618 164
      line 472 176 494 176
      line 556 176 618 176
      line 472 188 494 188
      line 556 188 618 188
    layer wheel colour c49248 bold
      line 604 130 603.5 125.5 601.5 122 598 118.5 594.5 116.5 590 116 585.5 116.5 582 118.5 578.5 122 576.5 125.5 576 130 576.5 134.5 578.5 138 582 141.5 585.5 143.5 590 144 594.5 143.5 598 141.5 601.5 138 603.5 134.5 604 130
      line 593 130 592 128 590 127 588 128 587 130 588 132 590 133 592 132 593 130
    layer wheel_spokes colour c49248
      line 593 130.5 608 133
      line 591.5 132.5 600.5 145
      line 589.5 133 587 148
      line 587.5 131.5 575 140.5
      line 587 129.5 572 127
      line 588.5 127.5 579.5 115
      line 590.5 127 593 112
      line 592.5 128.5 605 119.5
    layer casks colour aa8250
      line 443 195 442 190.5 442 188 441.5 186 442 184 442 181.5 443 177 461 177 462 181.5 462 184 462.5 186 462 188 462 190.5 461 195 443 195
      line 442 182 462 182
      line 442 190 462 190
      line 443 175 442 170.5 442 168 441.5 166 442 164 442 161.5 443 157 461 157 462 161.5 462 164 462.5 166 462 168 462 170.5 461 175 443 175
      line 442 162 462 162
      line 442 170 462 170
    layer lashings colour 765a38
      line 441 146 446 200
      line 463 146 458 200
      line 440 146 464 146
    layer cargo colour 8c8476
      line 152 196 152 183 151.5 180.5 151.5 176 152.5 169 156 164 161 164 164 163.5 175 163.5 177.5 163 188 163 190.5 162.5 197 162.5 205 161 206 158 206 155 205.5 152.5 206 150 210 146 260 146 263 145.5 288 145.5 290 146 300 146 308 147 306 150 307.5 155.5 308 162 308.5 164 308.5 171 309 173.5 309 179 309.5 182 309.5 190.5 310 193.5 310 196
      line 152 196 157 198 162 199 164.5 198.5 169.5 195.5 172 195 174.5 195.5 179 198 181.5 199 184 199.5 186.5 199 191 196.5 193.5 195.5 196 195 200.5 196 203 197.5 207.5 199.5 212 199.5 216.5 198 221 196 226 195 231 196 236 198 239 198.5 241.5 199.5 246.5 199.5 257 196 262 195 267 196 277.5 199.5 282.5 199.5 285 199 291.5 196 296 195 303 195 307.5 196 310 196
      line 318 199 318 191 317.5 188.5 318 182 319 179 322 176 341.5 176 344.5 175.5 373 175.5 375 176 378 176 383 177.5 382 182 382 199
      line 318 199 320.5 198.5 325 196.5 327.5 196 330 196 334.5 197 339.5 199 344 200 348.5 199 353.5 197 358 196 360.5 196.5 367.5 199.5 370 200 375 200 382 199
      line 206 162 306 162
      line 156 172 206 172
    layer cargo_lashings colour 765a38 fine
      line 170 198 170 163 206 163
      line 240 198 240 147
      line 276 198 276 147
      line 206 151 306 151
      line 334 199 334 177
      line 364 199 364 177
      line 186 176 187 178.5 188.5 181 189.5 183.5 190 186 190 191 189 196
      line 222 166 222.5 168.5 224.5 173 226 180 226 184.5 224 194
      line 292 166 294 184
    layer rail colour aa8250 bold
      line 0 120 102 120
      line 138 120 470 120
    layer rail_detail colour aa8250
      line 0 140 102 140
      line 138 140 470 140
      line 0 124 102 124
      line 138 124 470 124
      line 40 124 40 140
      line 90 124 90 140
      line 140 124 140 140
      line 190 124 190 140
      line 240 124 240 140
      line 290 124 290 140
      line 340 124 340 140
      line 390 124 390 140
      line 440 124 440 140
    layer deck colour 765a38
      line 0 200 470 200
      line 0 214 640 214
      line 0 248 640 248
    layer deck_planks colour 54402a fine
      line 0 224 640 224
      line 0 236 640 236
      line 120 214 114 256
      line 260 214 258 256
      line 400 214 404 256
      line 540 214 548 256
    layer rigging colour 765a38
      line 360 200 360 10
      line 363 200 363 12
      line 290 120 361 14
      line 361 14 422 108
      line 354 14 368 14
    layer far_shore colour 60606a
      line 0 96 16.5 96 25 95.5 59.5 95.5 68 95 101 95 108.5 94.5 130 94 149 93 187 89 202 88 224.5 88 278.5 91.5 306.5 92 313 92.5 342.5 92.5 350.5 93 393 93 401.5 93.5 445 93.5 453.5 94 461 94
    layer water colour 22447a fine
      line 6 101 43 101
      line 61.5 101 91.5 101
      line 108.5 101 126 101
      line 172.5 101 189 101
      line 224 101 247 101
      line 276 101 300 101
      line 321 101 354 101
      line 371.5 101 388.5 101
      line 403.5 101 421.5 101
      line 449.5 101 468 101
      line 3.5 104.5 22.5 104.5
      line 79 104.5 92.5 104.5
      line 134.5 104.5 157 104.5
      line 200.5 104.5 222 104.5
      line 266.5 104.5 292.5 104.5
      line 336 104.5 373.5 104.5
      line 414 104.5 430 104.5
      line 450 104.5 468 104.5
      line 6 109.5 47.5 109.5
      line 96 109.5 102 109.5
      line 194 109.5 215 109.5
      line 253 109.5 292.5 109.5
      line 320.5 109.5 356.5 109.5
      line 382.5 109.5 400 109.5
      line 31.5 115 72.5 115
      line 138 115 145 115
      line 178.5 115 209.5 115
      line 262.5 115 278 115
      line 353.5 115 383.5 115
      line 447.5 115 468 115
    layer stars colour dcdceb
      line 138.5 40 141.5 40
      line 140 38.5 140 41.5
      line 298.5 50 301.5 50
      line 300 48.5 300 51.5
      line 438 30 442 30
      line 440 28 440 32
    layer stars_dim colour 8c8ca8
      dots 60 20 200 26 250 70 80 64 400 60 20 80
object chart "chart"
  nouns chart map table soundings figures
  adjectives harbour
  in ferry
  scenery
  readable:
    The harbour board's chart of the lake, dated thirty years back. The
    crossing is ruled from the quay to the Far Lamp. A gravel bar, THE
    TEETH, is drawn south of the line, well clear of it. Along the line
    itself the soundings run deep: four fathoms, five, six in the middle.
  at 520 160
  description: A chart of the lake, pinned flat. You could read it.

object wheel "wheel"
  nouns wheel helm
  in ferry
  scenery
  at 590 130
  description: The ferry's wheel, its spokes worn pale where Tolly holds them.

npc tolly "Tolly"
  nouns tolly ferryman man skipper
  proper
  in ferry
  at 420 196
  here: Tolly the ferryman is checking the lashings, whistling.
  description: A broad cheerful man in a knitted cap. He has run the ferry for twenty years and never once lost a cargo.
  talk: "Ringer! Come to see us off? Midnight, sharp."
  topic lights, light, kell, two, range, channel:
    "Told you. Two lights, stack 'em, and you're in. Kell's spoiled."
  topic steer, steering, steers, course:
    "I steer by what I see. Always have."
  topic water, low, level, depth, deep:
    "Water's low. She'll float. There's six fathom on the line."
  topic chart, map:
    "Chart's older than my time on her. Never been wrong yet."
  topic lamp, far:
    "I'll pick it up as soon as I'm round the point. Always do."
  topic teeth, gravel, bar:
    "South of the line, well clear. You'd have to try."
  topic ines, marl:
    "Ines kept that lamp thirty years. Never a night out."
  topic oake, harbourmaster:
    "Oake wants us gone at midnight and not a minute after."
  topic parcel:
    "For me? Hand it over, then."
  topic ferry, boat, cargo, winter:
    "Ninety tons for Kell. Flour, salt, oil, beer. The doctor's crate. All of it, or Kell goes short."
  unknown: Tolly scratches his head under his cap. "Couldn't say."
  figure
    # drawn by art/fig_tolly.py (art/make.py): change it there
    layer tolly colour c4c4cc bold
      line -5 -64 -1.5 -62 1 -62 3.5 -62.5 7 -65.5
      line -5 -64 -10.5 -63 -12.5 -61.5 -14 -59.5 -15 -58 -17.5 -47.5 -19 -43.5 -19 -41.5 -17.5 -39.5 -14 -37.5 -11.5 -37.5
      line -12 -51.5 -13.5 -45 -14.5 -42.5 -13 -40.5 -11 -40
      line 7 -65.5 8.5 -64.5 12 -63.5 14 -61.5 17.5 -59 23.5 -56 25.5 -55.5 27.5 -54.5
      line 11 -53.5 13 -53 15 -53 21 -51.5 24.5 -51.5 26.5 -51
      line -12 -51.5 -12 -45 -11.5 -43 -11.5 -34.5 -11 -32.5
      line 11 -53.5 11 -41 10.5 -39 10.5 -32.5
      line -11 -32.5 -9 -32 -7 -32 -3 -31 0 -31.5 4 -31.5 8.5 -32.5 10.5 -32.5
      line -11 -32.5 -11 -28.5 -11.5 -26.5 -11.5 -22 -12 -20 -12 -15.5 -12.5 -13.5 -12.5 -9 -13 -6.5 -13 -4.5
      line -3 -31.5 -3.5 -29 -3.5 -27 -5 -20.5 -5 -18 -7.5 -4.5
      line -13 -4.5 -18.5 -1.5 -18.5 0 -7.5 0 -7.5 -4.5 -13 -4.5
      line -0.5 -31.5 1.5 -20.5 1.5 -18 2 -16 3 -4.5
      line 10.5 -32.5 10.5 -13.5 10 -11 9.5 -4.5
      line 3 -4.5 1 -1.5 1 0 11 0 9.5 -4.5 3 -4.5
      line -11.5 -37.5 -10 -37 -9.5 -39 -11 -40
      line 26.5 -51 29 -50.5 30.5 -52 30 -54.5 27.5 -54.5
      line -7.5 -76 -1 -77 5.5 -77
      line -7.5 -76 -6.5 -81.5 -5.5 -83.5 -3.5 -85 -1 -86 1.5 -86 3.5 -85 5 -83 6 -79 5.5 -77
    layer tolly_face colour e8ceb0 bold
      line -7 -76 -8.5 -74 -8 -73 -10 -70.5 -8.5 -70 -9 -68.5 -8 -66 -5 -65 -1.5 -65.5 2 -67.5 4 -70.5
      line 5.5 -77 6 -75 6 -73 5 -68
    layer tolly_detail colour 969296
      line -1.5 -62 -2 -60 -2 -47.5 -2.5 -45 -2.5 -32
      line -5 -64 -3.5 -58.5 -2.5 -56.5 -1 -55
      line 3.5 -62.5 1.5 -57.5 -1 -55
      line -7 -78.5 5.5 -79.5
      line -11.5 -35.5 10.5 -35.5
      line -17.5 -44 -16 -43
      dots -4 -53.5
      dots -4 -46.5
      dots 0.5 -53.5
      dots 0.5 -46.5
      line -6.5 -71.5 -5 -71.5
      line 2.5 -72 3.5 -71 3 -69.5
      line -9 -68.5 -9 -69 -9.5 -69 -10 -68.5 -9.5 -68 -9 -68 -9 -68.5
    layer tolly_shade colour 605c64 fine
      line 10 -60 10.5 -58.5
      line 10.5 -54.5 7.5 -60
      line 5 -60 10.5 -50.5
      line 10.5 -46.5 2.5 -60
      line 2 -57 10.5 -42
      line 10.5 -38 1.5 -53.5
      line 1.5 -49.5 10 -34.5
      line 8 -34.5 1.5 -45.5
      line 1.5 -41.5 5.5 -34
      line 3.5 -34 1 -37.5
      dots 1 -33.5
      line -2 -29.5 -0.5 -27
      line 1 -20 -3 -27
      line -3.5 -23.5 2 -14
      line 2.5 -9 -4.5 -20.5
      line -5 -17 1.5 -5.5
      line -1 -5.5 -5.5 -13.5
      line -6 -10 -3.5 -5.5
      line -6 -5.5 -6.5 -6.5
      line -0.5 -67 2.5 -67
      line 4 -65.5 -4.5 -65.5
      line -3.5 -64 1.5 -64

npc deckhand "deckhand"
  nouns deckhand boy lad hand sailor
  adjectives pale seasick young
  in ferry
  at 120 118
  here: The deckhand is draped over the rail, watching the water in case it starts moving.
  description: A boy of sixteen or so, from Kell by his voice, green about the mouth though the ferry is still tied up.
  talk: "Is it moving? It feels like it's moving."
  topic kell, lights, light, two, home, range:
    "Kell's easy coming in. Two lights, one on top of the other, like
    plates stacked on a shelf. If they slide apart you've gone wrong."
  topic sick, seasick, water, stomach:
    "We're not even off the quay." He swallows. "I'll be fine."
  topic tolly:
    "He whistles the whole way. The whole way."
  unknown: The deckhand only groans.
  figure
    # drawn by art/fig_deckhand.py (art/make.py): change it there
    layer boy colour bebec6 bold
      line -10 12 -10 16.5 -9.5 19 -9.5 28.5 -10.5 36 -11 44
      line -1.5 15 -2 17.5 -2 25 -2.5 28 -2.5 33 -3 36 -3 41.5 -3.5 44
      line 1.5 15 2 17.5 2 25 2.5 28 2.5 33 3 36 3 41.5 3.5 44
      line 10 12 10 16.5 9.5 19 9.5 28.5 10.5 36 11 44
      line -11 44 -13 47 -2.5 47 -3.5 44
      line 11 44 13 47 2.5 47 3.5 44
      line -10 12 -11.5 3 -12 -5 -13 -8 -15.5 -7 -18 -6.5 -20 -5.5 -22 -4 -23 -2 -22.5 0 -21.5 1.5 -16 1.5 -14 1 -12 -1
      line 10 12 11.5 3 12 -5 13 -8 15.5 -7 18 -6.5 20 -5.5 22 -4 23 -2 22.5 0 21.5 1.5 16 1.5 14 1 12 -1
      line -10.5 9 -8 10 -2.5 11 2.5 11 8 10 10.5 9
      line -13 -8 -9 -10.5 -5.5 -10
      line 13 -8 9 -10.5 5.5 -10
    layer boy_face colour c8d2aa bold
      line -5.5 -10 -6 -13.5 -3 -16.5 0 -17 3 -16.5 6 -13.5 5.5 -10
    layer boy_detail colour 8c888c
      line -6 -12.5 6 -12.5
      line -11 -3 -6 -6 -1 -7
      line 11 -3 6 -6 1 -7
      line 0 -6 0 11
      line -21 -3 -17.5 -2.5 -15 -3.5
      line 21 -3 17.5 -2.5 15 -3.5
    layer boy_shade colour 5c5860 fine
      line 8.5 12.5 9.5 14.5
      line 9.5 19.5 5.5 12.5
      line 2.5 12.5 9.5 24.5
      line 9.5 30 2.5 17.5
      line 2.5 23.5 9.5 35
      line 9 39.5 3 29
      line 3 34.5 6 39.5

event tolly_kell enter ferry
  if not tolly_spoke
  say:
    Tolly sees you and straightens up. "Ringer! Look at that, they've sent
    the bell to see us off." He jerks his head at the deckhand. "This one's
    from Kell. Kell's spoiled, mind. Two lights there, one on the jetty and
    one on the church. Keep the one sat on top of the other and you're in
    the channel. Here we've only the one." He shrugs. "I point her at it."
  set tolly_spoke

on give parcel to tolly
  say:
    Tolly weighs it in his hand and looks at the knot. "That's her knot.
    Nobody else ties it like that." He grins. "Lamp oil for my own lantern.
    She does it every year." He stows it by the wheel.
  move parcel to nowhere

on show parcel to tolly
  try give parcel tolly

# --- Under the office window ---------------------------------------------------

room under_window "Under the Office Window"
  description:
    The back of the harbour office, where the quay runs out into mud and
    reeds. The lit window is above your head. A shadow crosses the blind,
    turns, crosses back. Through the glass comes a voice reading figures
    aloud to nobody. The quay is east; the reed bank is south.
  exit east quay
  exit south reed_bank
  spot 380 240
  art
    # drawn by art/pic_under_window.py (art/make.py): change it there
    layer window colour ffb040 flicker bold
      line 160 70 240 70 240 130 160 130 160 70
    layer blind colour aa7028 fine
      line 162 74 238 74
      line 162 80 238 80
      line 162 86 238 86
      line 162 92 238 92
      line 162 98 238 98
      line 162 104 238 104
      line 162 110 238 110
      line 162 116 238 116
      line 162 122 238 122
      line 162 128 238 128
      line 190 74 195 76 200 77 205 76 210 74
    layer sash colour 765a38
      line 200 70 200 130
      line 160 100 240 100
      line 154 134 246 134
      line 154 138 246 138
      line 156 66 244 66
    layer shadow colour 784214 bold drift 40 0 360
      line 201 130 201 126 201.5 123.5 201.5 109.5 201 108.5 200.5 105 194.5 102.5 192.5 102 191.5 99.5 192.5 93.5 192.5 91.5 192 90 189 87 187 86.5 184.5 87 182.5 88 181.5 89 180.5 92 180.5 93 178.5 95 180 95.5 180 99 183.5 101.5 183 103 176 104.5 174 105.5 171.5 108 167 114 165.5 115.5 164.5 118.5 166.5 119 169 116.5 171.5 112.5 172.5 112.5 172.5 130
      line 165 117 164 115 163 111.5 163 109.5 163.5 108 165 108 166.5 110.5 166.5 115
      line 164 108 161 100.5
    layer shadow_fill colour 784214 fine drift 40 0 360
      line 187.5 87 192.5 92.5
      line 192.5 96 184 87.5
      line 182.5 89.5 192.5 99.5
      line 201 112 181 91.5
      line 179.5 93.5 201 115.5
      line 201 119.5 179.5 97.5
      line 181.5 103 201 123
      line 201 126.5 178.5 104
      line 176 105 201 130
      line 197 130 174 106.5
      line 173 109.5 193.5 130
      line 190 130 172.5 112.5
      line 172.5 116.5 186 130
      line 182.5 130 172.5 120
      line 172.5 123.5 179 130
      line 175 130 172.5 127.5
      line 183 103 192.5 102
      line 184 93 185 92.5
    layer window_glow colour 966820 fine
      line 198.5 56 201.5 56
      line 192.5 60 207.5 60
      line 147.5 84 152 84
      line 248 84 252.5 84
      line 142.5 88 152 88
      line 248 88 257.5 88
      line 139 92 152 92
      line 248 92 261 92
      line 136.5 96 152 96
      line 248 96 263.5 96
      line 136 100 152 100
      line 248 100 264 100
      line 136.5 104 152 104
      line 248 104 263.5 104
      line 139 108 152 108
      line 248 108 261 108
      line 142.5 112 152 112
      line 248 112 257.5 112
      line 147.5 116 152 116
      line 248 116 252.5 116
      line 198.5 144 201.5 144
    layer light_below colour 5a3e14 fine
      line 156 146 177 146
      line 243 146 246 146
      line 184 153 210.5 153
      line 176 160 194 160
      line 203 160 225 160
      line 231.5 160 252.5 160
      line 200.5 167 214 167
      line 220.5 167 235 167
      line 242.5 167 255.5 167
      line 148.5 174 172.5 174
      line 177.5 174 200 174
      line 209.5 174 226.5 174
      line 232 174 253.5 174
      line 139 181 159.5 181
      line 189 181 201.5 181
      line 210.5 181 219 181
      line 137.5 188 146 188
      line 186.5 188 198.5 188
      line 227.5 188 244 188
      line 251.5 188 265 188
      line 199.5 195 206.5 195
      line 214.5 195 222 195
      line 203 209 218.5 209
      line 223.5 209 232.5 209
      line 260.5 209 269.5 209
      line 161 216 176.5 216
      line 186.5 216 196.5 216
      line 206.5 216 214 216
      line 275.5 216 277.5 216
      line 110 230 300 229
      line 130 236 270 235
      line 160 242 240 242
    layer wall colour 969696 bold
      line 0 30 384 30 384 222
      line 0 222 384 222
    layer wall_detail colour 969696
      line 0 18 390 18
      line 0 8 392 8
      line 384 30 390 18
      line 390 18 392 8
      line 326 18 330 24 340 26 340 222
      line 344 26 344 214
      line 337 60 347 60
      line 337 120 347 120
      line 337 180 347 180
    layer butt colour aa8250
      line 278 222 277.5 214 276 201 276 191 277 184 278 172 322 172 322 174.5 324 191 324 201 323.5 203.5 323.5 206.5 322.5 214 322 222
      line 278 172 300 169 322 172
      line 276.5 182 323.5 182
      line 276.5 210 323.5 210
    layer courses colour 585860 fine
      line 130 46 270 46
      line 190 30 190 46
      line 40 110 96 110
      line 68 110 68 150
      line 40 150 96 150
      line 300 110 330 110
      line 20 190 80 190
      line 50 190 50 222
    layer mud colour 464650
      line 384 230 429.5 233 437 233 452 234 491 234 514.5 233 554.5 233 561.5 233.5 616.5 235 632.5 236 640 236
      line 0 240 384 236
      line 400 244 440 246
      line 470 250 520 250
      line 30 250 90 249
    layer far colour 22447a fine
      line 384 150 640 150
      line 410.5 158.5 442.5 158.5
      line 481.5 158.5 505.5 158.5
      line 519 158.5 547 158.5
      line 565 158.5 582.5 158.5
      line 614.5 158.5 637 158.5
      line 412 166.5 438.5 166.5
      line 465 166.5 482 166.5
      line 526 166.5 548.5 166.5
      line 590 166.5 609.5 166.5
      line 631 166.5 640 166.5
      line 392.5 178 425 178
      line 478 178 510.5 178
      line 560 178 571 178
      line 612.5 178 640 178
      line 395.5 191 414.5 191
      line 458 191 481 191
      line 522 191 555 191
      line 575 191 588 191
      line 613.5 191 628.5 191
      line 416.5 206 453.5 206
      line 480.5 206 507 206
      line 545.5 206 566.5 206
      line 606.5 206 637.5 206
    layer reeds colour 78965a
      line 405.5 235 404.5 224 401.5 204 399.5 194.5
      line 420 234 418 205.5 415 179.5
      line 433 236.5 435 179
      line 447 236 446.5 225 446.5 214.5 445.5 195
      line 458 235.5 459 212.5 461 191
      line 458.5 223.5 452 218 445.5 217 439 221
      line 476 236.5 475.5 225.5 472.5 195.5
      line 488.5 236 489.5 227.5 492.5 212 494.5 205
      line 501 235.5 500 221.5 498.5 208 494.5 183
      line 509 236.5 508 229.5 502 210
      line 506 222.5 502.5 219.5 499 219 495.5 221
      line 528 234 525.5 213.5 521.5 194.5
      line 536.5 235 532 193.5 529.5 181
      line 551 234.5 552 197.5 552 186
      line 551.5 221.5 544.5 216 538 215 531 218.5
      line 561.5 234.5 562 225 562 216 562.5 207.5 563.5 199
      line 576 235 574.5 203 573.5 193.5
      line 590 237 590 229 588.5 207.5
      line 604.5 236.5 605.5 219 607.5 204
      line 617 236.5 615 213 613.5 202 611.5 191.5
      line 629 235.5 630 218.5 630.5 202.5 632.5 172.5
      line 630 218.5 640 209.5 640 214.5
    layer reeds_far colour 485c3a fine
      line 392 209 392 189
      line 402 207.5 403.5 186.5
      line 412 206.5 414 190.5
      line 422 204.5 421 189.5
      line 432 203.5 432.5 181.5
      line 442 206 443.5 184
      line 452 207.5 453 181
      line 462 206.5 463.5 187
      line 472 202 474 179
      line 482 209.5 483 190.5
      line 492 202.5 493.5 190.5
      line 502 207 503 179
      line 512 203.5 511 190.5
      line 522 208 520.5 186.5
      line 532 207.5 530 191
      line 542 203.5 540 180.5
      line 552 202.5 553 179.5
      line 562 204 563.5 178.5
      line 572 205.5 573 182.5
      line 582 202 581.5 183.5
      line 592 202.5 592.5 188.5
      line 602 206 600.5 182.5
      line 612 209 610.5 184
      line 622 205.5 622 181.5
      line 632 206 633 187.5
    layer stars colour dcdceb
      line 468.5 40 471.5 40
      line 470 38.5 470 41.5
      line 588.5 70 591.5 70
      line 590 68.5 590 71.5
    layer stars_dim colour 8c8ca8
      dots 420 60 520 30 560 100 610 30 440 110 500 84
object office_window "office window"
  nouns window blind shadow office light
  adjectives lit office harbour
  in under_window
  scenery
  at 200 100
  description: A square of yellow blind with Oake's shadow moving on it.

npc oake "Harbourmaster Oake"
  nouns oake harbourmaster man voice
  adjectives harbour
  proper
  in under_window
  at 200 100
  here: Above you, Oake's voice goes on: "Ninety tons at four shillings, against the penalty clause..."
  description: You can only see his shadow on the blind, square-shouldered, with a pen in its hand.
  talk: You'd have to knock, and then you'd have to explain why you're out here and not up the tower.
  topic lamp, light, teeth, ferry:
    You'd have to knock, and then you'd have to explain.
  unknown: You'd have to knock, and then you'd have to explain.

on listen if in under_window
  say: "Ninety tons at four shillings. Penalty for late delivery after the first of the month. Ice by the tenth." The pen scratches. "Two hundred years that lamp's stood."

# --- The net sheds ---------------------------------------------------------------

room net_sheds "The Net Sheds"
  description:
    Three tarred sheds below the quay, their doors propped open, nets
    hanging inside like grey curtains. Bales of oily fleece are stacked
    under the eaves for packing the winter's crockery. The quay is north;
    the reeds are down the bank to the southwest.
  exit north quay
  exit up quay
  exit southwest reed_bank
  exit west reed_bank
  exit down reed_bank
  spot 300 240
  art
    # drawn by art/pic_net_sheds.py (art/make.py): change it there
    layer fleece colour d2c8b4 bold
      line 552 220 551 215 550.5 207.5 552 200 554 199 614 199 616 200 617 205 617 207.5 617.5 210 617 212.5 617 215 616 220 552 220
      line 560 200 559 195 558.5 187.5 560 180 562 179 606 179 608 180 609 185 609 187.5 609.5 190 609 192.5 609 195 608 200 560 200
    layer fleece_wool colour 968e7e fine
      line 554 205 556.5 205 566 203.5 573.5 203.5 580.5 205 583 205 588 206 600.5 206 603.5 205.5 608.5 205.5 611.5 205 614 205
      line 554 210 556.5 210 566 208.5 573.5 208.5 580.5 210 583 210 588 211 600.5 211 603.5 210.5 608.5 210.5 611.5 210 614 210
      line 554 215 556.5 215 566 213.5 573.5 213.5 580.5 215 583 215 588 216 600.5 216 603.5 215.5 608.5 215.5 611.5 215 614 215
      line 584 200 584 220
      line 562 185 564.5 184.5 567 184.5 572 183.5 579 184 581.5 185 586 186 596 186 598.5 185.5 606 185
      line 562 190 564.5 189.5 567 189.5 572 188.5 579 189 581.5 190 586 191 596 191 598.5 190.5 606 190
      line 562 195 564.5 194.5 567 194.5 572 193.5 579 194 581.5 195 586 196 596 196 598.5 195.5 606 195
      line 584 180 584 200
    layer sheds colour 786e64 bold
      line 20 220 20 90 90 60 160 90 160 220
      line 200 220 200 80 280 50 360 80 360 220
      line 400 220 400 90 470 60 540 90 540 220
    layer eaves colour 786e64
      line 12 94 90 56 168 94
      line 192 84 280 46 368 84
      line 392 94 470 56 548 94
    layer boards colour 504a44 fine
      line 40 220 40 87.5
      line 140 220 140 87.5
      line 220 220 220 78.5
      line 340 220 340 78.5
      line 420 220 420 87.5
      line 520 220 520 87.5
    layer nets colour 969696
      line 64 134 64 141.5 63.5 144 63.5 159 63 161.5 63 176.5 62.5 179 62.5 193.5 62 196 62 211 61.5 213.5 61.5 216
      line 74.5 134 74.5 156.5 75 159 75 188.5 75.5 191 75.5 216
      line 85 134 85 171.5 85.5 174 85.5 216
      line 95 134 95.5 136.5 95.5 149 96 151.5 96 164 96.5 166.5 96.5 179 97 181.5 97 196 97.5 198.5 97.5 211 98 213.5 98 216
      line 105.5 134 105.5 154 105 156.5 105 183.5 104.5 186 104.5 213.5 104 216
      line 116 134 116 146.5 115.5 149 115.5 174 115 176.5 115 203.5 114.5 206 114.5 216
      line 64 134 67.5 137.5 69 138 71 137.5 72.5 135.5 74.5 134
      line 74.5 134 78 137.5 79.5 138 81.5 137.5 83 135.5 85 134
      line 85 134 88.5 137.5 90 138 91.5 137.5 95 134
      line 95 134 97 135.5 98.5 137.5 100.5 138 102 137.5 105.5 134
      line 105.5 134 107.5 135.5 109 137.5 111 138 112.5 137.5 116 134
      line 250 124 250 141.5 249.5 144 249.5 181 249 183.5 249 216
      line 260 124 260 144 260.5 146.5 260.5 183.5 261 186 261 216
      line 270 124 270 159 269.5 161.5 269.5 216
      line 280 124 280 136.5 280.5 139 280.5 164 281 166.5 281 191 281.5 193.5 281.5 216
      line 290 124 290 131.5 289.5 134 289.5 151.5 289 154 289 171.5 288.5 174 288.5 193.5 288 196 288 213.5 287.5 216
      line 300 124 300 136.5 299.5 139 299.5 164 299 166.5 299 191 298.5 193.5 298.5 216
      line 310 124 310 131.5 310.5 134 310.5 151.5 311 154 311 169 311.5 171.5 311.5 188.5 312 191 312 208.5 312.5 211 312.5 216
      line 250 124 253.5 127.5 255 128 256.5 127.5 260 124
      line 260 124 263.5 127.5 265 128 266.5 127.5 270 124
      line 270 124 273.5 127.5 275 128 276.5 127.5 280 124
      line 280 124 283.5 127.5 285 128 286.5 127.5 290 124
      line 290 124 293.5 127.5 295 128 296.5 127.5 300 124
      line 300 124 303.5 127.5 305 128 306.5 127.5 310 124
      line 444 134 444 144 444.5 146.5 444.5 166.5 445 169 445 188.5 445.5 191 445.5 211 446 213.5 446 216
      line 454.5 134 454.5 169 455 171.5 455 216
      line 465 134 464.5 136.5 464.5 154 464 156.5 464 171.5 463.5 174 463.5 193.5 463 196 463 213.5 462.5 216
      line 475 134 475 146.5 475.5 149 475.5 216
      line 485.5 134 485.5 144 486 146.5 486 186 486.5 188.5 486.5 216
      line 496 134 496 141.5 495.5 144 495.5 161.5 495 164 495 183.5 494.5 186 494.5 203.5 494 206 494 216
      line 444 134 447.5 137.5 449 138 451 137.5 452.5 135.5 454.5 134
      line 454.5 134 458 137.5 459.5 138 461.5 137.5 463 135.5 465 134
      line 465 134 468.5 137.5 470 138 471.5 137.5 475 134
      line 475 134 477 135.5 478.5 137.5 480.5 138 482 137.5 485.5 134
      line 485.5 134 487.5 135.5 489 137.5 491 138 492.5 137.5 496 134
    layer net_mesh colour 606064 fine
      line 66 158 68 159 74.5 164 77 165.5 79 167.5 81.5 168.5 85.5 171 90 172 92 172 94.5 171.5 103 167 109.5 162.5 114 160
      line 66 191.5 70.5 194 74.5 197.5 83.5 203.5 85.5 204.5 90 205.5 96.5 204 101 201.5 107.5 197 114 193.5
      line 252 145 258.5 148.5 269 155.5 273.5 157.5 280 159 282.5 159 289.5 157 291.5 155.5 294 154.5 303.5 149 308 147
      line 252 178 263 184.5 267 187.5 275.5 191.5 278 192 282.5 192 287 191 296.5 186.5 301 183.5 303.5 182.5 305.5 181 308 180
      line 446 157 452.5 161.5 454.5 163.5 463.5 169.5 465.5 170.5 468 171 472 171 476.5 170 481 167.5 489.5 161.5 492 160.5 494 159
      line 446 187 450.5 190 459 196.5 461.5 198 465.5 200 470 201 472 201 474.5 200.5 481 197.5 489.5 191.5 494 189
    layer floats colour d2c8b4
      line 70.5 136 70 135 68.5 135 68 136 68.5 137 70 137 70.5 136
      line 81 136 80.5 135 79 135 78 136 79 137 80.5 137 81 136
      line 91.5 136 90.5 135 89.5 135 88.5 136 89.5 137 90.5 137 91.5 136
      line 102 136 101 135 99.5 135 99 136 99.5 137 101 137 102 136
      line 112 136 111.5 135 110 135 109.5 136 110 137 111.5 137 112 136
      line 256.5 126 255.5 125 254.5 125 253.5 126 254.5 127 255.5 127 256.5 126
      line 266.5 126 265.5 125 264.5 125 263.5 126 264.5 127 265.5 127 266.5 126
      line 276.5 126 275.5 125 274.5 125 273.5 126 274.5 127 275.5 127 276.5 126
      line 286.5 126 285.5 125 284.5 125 283.5 126 284.5 127 285.5 127 286.5 126
      line 296.5 126 295.5 125 294.5 125 293.5 126 294.5 127 295.5 127 296.5 126
      line 306.5 126 305.5 125 304.5 125 303.5 126 304.5 127 305.5 127 306.5 126
      line 450.5 136 450 135 448.5 135 448 136 448.5 137 450 137 450.5 136
      line 461 136 460.5 135 459 135 458 136 459 137 460.5 137 461 136
      line 471.5 136 470.5 135 469.5 135 468.5 136 469.5 137 470.5 137 471.5 136
      line 482 136 481 135 479.5 135 479 136 479.5 137 481 137 482 136
      line 492 136 491.5 135 490 135 489.5 136 490 137 491.5 137 492 136
    layer doors colour 464650
      line 62 220 62 130 118 130 118 220
      line 118 130 136 138 136 224 118 220
      line 134 224 144 222
      line 248 220 248 120 312 120 312 220
      line 312 120 330 128 330 224 312 220
      line 328 224 338 222
      line 442 220 442 130 498 130 498 220
      line 498 130 516 138 516 224 498 220
      line 514 224 524 222
    layer ground colour 464650
      line 0 222 640 222
      line 280 256 300 222
      line 340 256 330 222
      line 60 238 100 236
      line 420 240 470 241
      line 170 248 210 246
    layer lake_far colour 22447a fine
      line 9 151.5 18 151.5
      line 174 151.5 198 151.5
      line 362 151.5 368 151.5
      line 385.5 151.5 398 151.5
      line 552.5 151.5 577 151.5
      line 594.5 151.5 627.5 151.5
      line 8 157.5 18 157.5
      line 171.5 157.5 198 157.5
      line 368 157.5 382.5 157.5
      line 548 157.5 564 157.5
      line 609 157.5 637.5 157.5
      line 176 164 198 164
      line 378 164 398 164
      line 579 164 600.5 164
      line 12 172 18 172
      line 379 172 398 172
      line 550.5 172 583.5 172
    layer far colour 60606a
      line 0 146 10 145.5
      line 170 141 190 142
      line 370 138.5 390 138
      line 550 140 556.5 140.5 567 140.5 577.5 141 599 141 609.5 141.5 640 142
    layer stars colour dcdceb
      line 178.5 30 181.5 30
      line 180 28.5 180 31.5
      line 378 20 382 20
      line 380 18 380 22
      line 598.5 40 601.5 40
      line 600 38.5 600 41.5
    layer stars_dim colour 8c8ca8
      dots 100 24 300 28 470 22 560 70 180 70 380 100 620 110
object fleece "fleece"
  nouns fleece wool bales bale
  adjectives oily
  in net_sheds
  scenery
  at 584 200
  description: Bales of raw fleece, oily with lanolin. Handfuls pull out easily.

object wool "handful of wool"
  nouns wool handful fleece
  adjectives oily raw
  in nowhere
  description: A greasy handful of raw wool. It would pad anything that rattles or squeaks.

object nets "nets"
  nouns nets net
  plural
  in net_sheds
  scenery
  at 280 170
  description: Herring nets, hung up to dry and mend. They smell of the summer.

on take fleece if carrying wool
  say: One handful is plenty.

on take fleece
  say: You pull a handful of wool from the nearest bale.
  move wool to player

on take nets
  say: They are hung up for mending, and a net is no use to you tonight.

# --- The reed bank -----------------------------------------------------------------

room reed_bank "The Reed Bank"
  description:
    Reeds higher than your head, standing in black water at the edge of the
    lake. The mud sucks at your boots. Back up the bank the harbour office
    window throws a square of yellow on the reeds. The net sheds are up
    the bank to the east, the office wall north. Open water is east.
  note if skiff_found and not launched: Ines Marl's skiff lies hidden in the reeds, its bow on the mud.
  exit north under_window
  exit east west_water
  exit northeast net_sheds
  exit up net_sheds
  exit west "The reeds go on, and the mud gets deeper."
  spot 300 238
  art
    layer drag colour chalk reveal skiff_found "The beam lies low across the mud and finds a groove, fresh and wet, where a boat was dragged into the reeds, and beside it the prints of somebody's boots, small and deep. At the end of the groove, pushed in among the stems, a skiff." at 300 232
      line 240 250 262 236 292 228 340 222 380 216
      line 250 244 256 240
      line 270 238 276 234
      line 300 232 306 228
      line 330 226 336 222
    # drawn by art/pic_reed_bank.py (art/make.py): change it there
    layer office_window colour ffb040 flicker
      line 96 90 110 90 110 102 96 102 96 90
      line 103 90 103 102
      line 96 96 110 96
    layer reeds_lit colour b0aa60
      line 30 249.5 28 172 27 149
      line 39.5 250 39.5 148.5 39 118
      line 47 251 46.5 155 46 126.5
      line 59.5 250 58.5 214.5 57 181 55.5 148.5 53.5 118
      line 71 248.5 71 201 71.5 179 71.5 157.5
      line 79 251.5 82 179.5 83.5 158
      line 88.5 249 87 218.5 85 189 80 134
      line 97.5 251 99.5 181 101 148.5 103 117.5
      line 103.5 248 103.5 215 103 183 102 153 101.5 124
      line 109.5 249 108 219 106 190 103.5 162.5 100.5 136.5
      line 121 250 121 135
      line 132 250.5 135 164.5 136.5 138.5
    layer office_light colour 5a3e14 fine
      line 33 128 49.5 128
      line 115 128 128 128
      line 65.5 135 76 135
      line 105.5 135 119 135
      line 34 142 51.5 142
      line 59 142 66 142
      line 71 142 85.5 142
      line 107 142 116 142
      line 121.5 142 128 142
      line 38 149 55.5 149
      line 33.5 156 44.5 156
      line 51 156 64.5 156
      line 31 163 44.5 163
      line 69.5 163 78 163
      line 86 163 93 163
      line 125 163 128 163
      line 36 170 51.5 170
      line 59 170 73 170
      line 122.5 170 128 170
      line 71.5 177 87.5 177
      line 61 184 74.5 184
      line 83 184 100.5 184
      line 106 184 114.5 184
      line 121.5 184 128 184
      line 76.5 191 87 191
      line 67 198 83 198
      line 102 198 109.5 198
      line 118.5 198 127 198
      line 51.5 205 66 205
      line 116 205 126 205
      line 73.5 212 79.5 212
      line 85 212 94.5 212
      line 103 212 116 212
      line 120.5 212 128 212
    layer reeds colour 78965a
      line 6 251 4.5 214 0 144.5 0 112.5
      line 17.5 252 20.5 187 22.5 156.5 25 128
      line 19 218.5 32.5 207 46 205 59.5 212.5
      line 468 248 468 211 466.5 110.5
      line 476.5 249.5 475 216.5 473 185 470.5 155 467 126.5
      line 488.5 251.5 490 142.5 491 110
      line 489 213.5 503.5 201 518.5 198.5 533.5 207
      line 498 249.5 496.5 217 494 186 491.5 156.5 488 129
      line 508 252 509.5 219.5 511.5 188.5 514 158.5 517 130.5
      line 520 249.5 519 212 518.5 176.5 516.5 110.5
      line 529.5 250.5 532.5 196.5 535 172 538 148
      line 538 250 537 222 535.5 195.5 534 170 532 146
      line 546.5 250.5 547.5 174.5 549.5 105.5
      line 556 251.5 556.5 214.5 559.5 114
      line 568.5 251 567.5 225 567 200 565 153.5
      line 567.5 225 559 217.5 550 216 541.5 221
      line 575 251 576 216 577.5 182.5 579 151 581 121
      line 582 248 585 193.5 587 168.5 589.5 144.5
      line 585 193.5 599 182 613 180 626.5 187.5
      line 589 250 592 173.5 594.5 138 597.5 104
      line 590.5 210.5 612 192.5 633.5 189 640 201
      line 601 251.5 600 200.5 599 177 597.5 154.5
      line 611 250 609.5 218 604.5 158.5 601.5 131
      line 622 251 623 190 625 135
      line 631 250 631 211 632.5 105.5
      line 631.5 174 640 158.5 640 155.5 640 166
    layer heads colour 786e64 fine
      line 0 111.5 0 104.5 0 111.5
      line 0 104.5 0 102.5
      line 24 126 24 120 25 119 26 120 26 126 24 126
      line 25 119 25 117
      line 45 125.5 45 119.5 46 118.5 47 119.5 47 125.5 45 125.5
      line 46 118.5 46 116.5
      line 82.5 156.5 82.5 150.5 83.5 149.5 84.5 150.5 84.5 156.5 82.5 156.5
      line 83.5 149.5 83.5 147.5
      line 102 116.5 102 110.5 103 109.5 104 110.5 104 116.5 102 116.5
      line 103 109.5 103 107.5
      line 100.5 126 100.5 120 101.5 119 102.5 120 102.5 126 100.5 126
      line 101.5 119 101.5 117
      line 120.5 135 120.5 129 121 128 122 129 122 135 120.5 135
      line 121 128 121 126
      line 135.5 137.5 135.5 131.5 136.5 130.5 137.5 131.5 137.5 137.5 135.5 137.5
      line 136.5 130.5 136.5 128.5
      line 466 112 466 106 466.5 105 467.5 106 467.5 112 466 112
      line 466.5 105 466.5 103
      line 490 108.5 490 102.5 491 101.5 491.5 102.5 491.5 108.5 490 108.5
      line 491 101.5 491 99.5
      line 531 146 531 140 532 139 533 140 533 146 531 146
      line 532 139 532 137
      line 588.5 146 588.5 140 589.5 139 590.5 140 590.5 146 588.5 146
      line 589.5 139 589.5 137
      line 596.5 104 596.5 98 597.5 97 598 98 598 104 596.5 104
      line 597.5 97 597.5 95
    layer back_reeds colour 485c3a fine
      line 146 168 145.5 151
      line 153 168 152 150.5
      line 160 168 159 144.5
      line 167 168 167.5 153
      line 174 168 173.5 146.5
      line 181 168 180 149
      line 188 168 190 158
      line 195 168 196 157
      line 202 168 201 157.5
      line 209 168 210.5 151
      line 216 168 215 146.5
      line 223 168 224 158
      line 230 168 231.5 147.5
      line 237 168 237.5 156
      line 244 168 245.5 149.5
      line 251 168 252 146
      line 258 168 256.5 146
      line 265 168 265.5 144
      line 272 168 270.5 145.5
      line 279 168 280.5 151
      line 286 168 286.5 144.5
      line 293 168 291 145.5
      line 300 168 299 156.5
      line 307 168 308 146
      line 314 168 315.5 152
      line 321 168 319.5 151
      line 328 168 329 145
      line 335 168 336 144
      line 342 168 343.5 151
      line 349 168 347 156
      line 356 168 358 154.5
      line 363 168 364 157
      line 370 168 368.5 150.5
      line 377 168 378 155
      line 384 168 385.5 152.5
      line 391 168 391.5 157.5
      line 398 168 397 146
      line 405 168 405.5 154
      line 412 168 412.5 155.5
      line 419 168 418.5 145
      line 426 168 427.5 155.5
      line 433 168 434.5 157
      line 440 168 441 152
      line 447 168 449 152.5
      line 454 168 454.5 149
      line 461 168 461.5 157
    layer far colour 60606a
      line 130 140 140 139 150 138.5 179.5 135.5 210 134 219.5 134 239.5 135 250 136 260 136.5 290.5 138 300 138 310.5 137.5 330.5 135.5 350.5 132.5 370 130.5 380 130 390 130 410 131 460 136
      line 10 80 80 54 150 80 10 80
      line 16 80 16 110
      line 144 80 144 110
    layer water colour 3c78d2 fine drift 5 0 300
      line 157.5 180.5 192 180.5
      line 226 180.5 245.5 180.5
      line 271.5 180.5 292 180.5
      line 317.5 180.5 339 180.5
      line 382 180.5 421.5 180.5
      line 162 191 207 191
      line 249.5 191 277.5 191
      line 330.5 191 364 191
      line 414 191 450 191
      line 157.5 202 184.5 202
      line 240.5 202 264 202
      line 328.5 202 345.5 202
      line 400.5 202 432 202
      line 155.5 214 196.5 214
      line 264 214 315 214
      line 359 214 390 214
    layer lake_far colour 22447a fine
      line 171.5 146 199.5 146
      line 235.5 146 255 146
      line 273.5 146 288.5 146
      line 318 146 342.5 146
      line 366 146 379.5 146
      line 415.5 146 432 146
      line 451 146 460 146
      line 167 151 196.5 151
      line 232 151 257.5 151
      line 285.5 151 300 151
      line 345.5 151 358.5 151
      line 399 151 416.5 151
      line 456.5 151 460 151
      line 150.5 157 185 157
      line 212 157 230 157
      line 287 157 320.5 157
      line 345 157 379 157
      line 407 157 435 157
    layer stem_rings colour 22447a fine
      line 144 214 144.5 214.5 147.5 215.5 152.5 215.5 155.5 214.5 156 214
      line 176 214 176.5 214.5 179.5 215.5 184.5 215.5 187.5 214.5 188 214
      line 430 214 430.5 214.5 433.5 215.5 438.5 215.5 441.5 214.5 442 214
      line 450 214 450.5 214.5 453.5 215.5 458.5 215.5 461.5 214.5 462 214
    layer mud colour 464650
      line 0 252 640 252
      line 150 238 190 236
      line 400 240 440 242
    layer stars colour dcdceb
      line 258 20 262 20
      line 260 18 260 22
      line 418.5 30 421.5 30
      line 420 28.5 420 31.5
    layer stars_dim colour 8c8ca8
      dots 170 40 350 56 220 70 310 90 390 74 450 50
object reeds "reeds"
  nouns reeds reed stems mud
  in reed_bank
  scenery
  plural
  at 300 232
  description: Reeds, and the mud they grow in. A boat could be pushed in among them and lost.

object skiff "Ines's skiff"
  nouns skiff boat
  adjectives ines ines's marl's small
  proper
  in nowhere
  scenery
  at 400 220
  description: A small clinker skiff, tarred, with her oars shipped inside and the thole oarlocks bare. The bottom boards are still wet.
  figure
    # drawn by art/fig_skiff.py (art/make.py): change it there
    layer hull colour 6e645c bold
      line -52 -9 -43.5 -6.5 -41.5 -5.5 -39 -5 -26.5 -3.5 -21 -3.5 -18.5 -3 10 -3 12.5 -3.5 20 -3.5 23 -4 28.5 -4 50 -6.5 52 -7.5 54 -8
      line -52 -9 -50 -4.5 -48 -2 -43.5 2 -36 4.5 -34.5 4.5 -30 5.5 -27.5 5.5 -25 6 -19.5 6 -17 6.5 23 6.5 26 6 31.5 6 34 5.5 38.5 5.5 40 5 48 4.5 50 4 54 -8
    layer strakes colour 765a38 fine
      line -49 -4 -46.5 -3.5 -44.5 -2.5 -42 -2 -39.5 -1 -32 0.5 -27.5 0.5 -25.5 1 -20.5 1 -18 1.5 22.5 1.5 25 1 30.5 1 38 0 43 0 45.5 -0.5 48 -0.5
      line -44 1 -32.5 3.5 -30 3.5 -28 4 -23.5 4 -21 4.5 23 4.5 25.5 4 30.5 4 33 3.5 36 3.5 38.5 3 43.5 3 46 2.5
    layer oars colour aa8250
      line -34 -8.5 34 -15
      line -30 -6.5 38 -12.5
      line 34 -15 44 -16.5 46 -14.5 38 -12.5
      line -14 -3 -14 -6.5
      line 18 -3.5 18 -7

object oarlocks "oarlocks"
  nouns oarlocks oarlock rowlocks rowlock tholes thole oars oar
  adjectives iron dry
  plural
  in nowhere
  scenery
  at 400 216
  description: Iron oarlocks, dry and rusty. They will squeal at every stroke.

event skiff_appears when skiff_found
  move skiff to reed_bank
  move oarlocks to reed_bank

on muffle oarlocks if muffled
  say: They are packed tight with wool.

on muffle oarlocks if not carrying wool
  say: You'd need something soft to pack them with.

on muffle oarlocks
  say: You pack the greasy wool into each oarlock and work the oars in it. They turn without a sound.
  set muffled
  move wool to nowhere

on put_in wool oarlocks
  try muffle oarlocks

on put_on wool oarlocks
  try muffle oarlocks

on tie wool to oarlocks
  try muffle oarlocks

on muffle skiff
  try muffle oarlocks

on take skiff
  say: You'll row it, not carry it.

on push skiff
  say: Go EAST to push off.

on row if in reed_bank
  say: Go EAST to push off.

on go east if in reed_bank and not skiff_found
  say: The water past the reeds is black and cold, and you have no boat.

on go east if in reed_bank and not rang_ten
  say: You look back up at the tower. Ten hasn't been rung. If you go now, nobody rings it.

on go east if in reed_bank and not rig_armed
  say: You look back up at the tower. If you go now, nobody rings eleven, and the whole town comes up the lane to see why.
  set refused_eleven

on go east if in reed_bank and not muffled and squealed
  lose caught:
    You push off and pull. The oarlocks shriek. The office door bangs open
    and Oake comes down through the reeds with a lamp, and sees you, and
    sees the skiff. "Ringer," he says. "Out of that boat." You tell him the
    Lamp is out. He goes up the tower to look, and keeps the ferry at the
    quay, and does not ask you anything else.

on go east if in reed_bank and not muffled
  say:
    You push the skiff out and pull once. The oarlocks shriek like a gate.
    Up the bank the office door opens and light falls across the reeds.
    "Who's that?" You hold still in the stems. The door stays open a while,
    then shuts. He'll be listening now. You let the skiff drift back onto
    the mud.
  set squealed
  sound squeal

on go east if in reed_bank
  say:
    You push the skiff off the mud and step in. The muffled oars dip
    without a sound. You row the way every rower does, facing backwards,
    keeping the quay lights over the stern, and the reeds close behind
    you.
  set launched
  sound oar
  minutes 8
  continue

on examine oarlocks if muffled
  say: Packed tight with greasy wool. They turn without a sound.
