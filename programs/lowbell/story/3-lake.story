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
    # drawn by art/pic_west_water.py (art/make.py): change it there
    layer hills colour 60606a
      line 36 116 74 107.5 130.5 98 196 92 290 86 314 86 426 94.5 511.5 103.5 596 114
      line 386 124 466 124 460 129 392 129 386 124
      line 426 124 426 100
    layer town colour 969696
      line 106 124 106 118 116 112 126 118 146 118 146 114 158 106 170 114 196 112 196 108 208 100 220 108 246 106 254 98 262 98 270 106 296 104
      line 330 104 346 106 346 100 360 92 374 100 374 106 400 110 412 102 424 110 456 114 456 110 468 104 480 110 516 118 536 120
      line 166 108 166 103 169 103 169 110
      line 364 95 364 89 367 89 367 97
      line 76 126 576 127
    layer tower colour 969696 bold
      line 296 122 296 62 315 44 332 62 332 122
      line 296 62 332 62
      line 308 78 308 70 309.5 68 314 66 318.5 68 320 70 320 78
    layer town_lights colour ffbe3c flicker
      line 144.5 124 147.5 124
      line 146 123 146 125
      line 194.5 122 197.5 122
      line 196 121 196 123
      line 268.5 114 271.5 114
      line 270 113 270 115
      line 210.5 110 213.5 110
      line 212 109 212 111
      line 390.5 121 393.5 121
      line 392 120 392 122
      line 464.5 121 467.5 121
      line 466 120 466 122
      line 504.5 122 507.5 122
      line 506 121 506 123
    layer windows colour c88c3c
      line 119 121 121 121
      line 155 118 157 118
      line 183 116 185 116
      line 231 112 233 112
      line 259 108 261 108
      line 349 112 351 112
      line 375 114 377 114
      line 411 114 413 114
      line 469 116 471 116
    layer office colour ffb040
      line 252.5 116 259.5 116 259.5 120 252.5 120 252.5 116
    layer light_flares colour 966820 fine
      line 140.5 124 151.5 124
      line 190.5 122 201.5 122
      line 264.5 114 275.5 114
      line 206.5 110 217.5 110
      line 386.5 121 397.5 121
      line 250.5 118 261.5 118
    layer reflections colour 966820 flicker fine
      line 145.5 133 146.5 133
      line 145 135.5 147 135.5
      line 145 139.5 147.5 139.5
      line 144 144 147 144
      line 143 149.5 148 149.5
      line 144 154.5 147 154.5
      line 142.5 161 150.5 161
      line 142 166.5 144 166.5
      line 146.5 166.5 149 166.5
      line 144 173 149.5 173
      line 141.5 180.5 144 180.5
      line 146 180.5 150.5 180.5
      line 195.5 133 196.5 133
      line 195 135.5 197 135.5
      line 194.5 140 197.5 140
      line 195 144.5 197.5 144.5
      line 195 149.5 198 149.5
      line 194 155 199 155
      line 193 160.5 198.5 160.5
      line 193.5 167.5 198 167.5
      line 191 173 195.5 173
      line 198 173 202 173
      line 190.5 180.5 200 180.5
      line 391.5 133 392.5 133
      line 391.5 135.5 393 135.5
      line 391 139.5 392.5 139.5
      line 390.5 144 394.5 144
      line 390 149.5 394.5 149.5
      line 390.5 155 395 155
      line 389.5 161 396 161
      line 389 167 394.5 167
      line 388.5 173.5 393.5 173.5
      line 388.5 180.5 397 180.5
      line 255.5 133 256.5 133
      line 255.5 135.5 256.5 135.5
      line 254.5 139.5 258 139.5
      line 254.5 144.5 257.5 144.5
      line 253.5 149.5 258.5 149.5
      line 252.5 154.5 259 154.5
      line 253.5 161 259 161
      line 254 167 260 167
      line 250.5 173.5 255.5 173.5
      line 258 173.5 260 173.5
      line 251.5 179.5 261 179.5
    layer oars colour aa8250
      line 271 244.5 98.5 228.5
      line 271 242 99 226.5
      line 289 245 292 245
      line 211 235 211 239 217 239 217 235
      line 369 242 541 226.5
      line 369 244.5 541.5 228.5
      line 351 245 348 245
      line 423 235 423 239 429 239 429 235
    layer blades colour aa8250 bold
      line 98.5 227.5 80 221.5 61 224 79.5 229 98.5 227.5
      line 541.5 227.5 549 229.5 560.5 230 579 224 560 223 548.5 225 541.5 227.5
      line 194 256 212 237.5 223.5 228.5 240 217.5 262 206
      line 446 256 428 237.5 416.5 228.5 400 217.5 378 206
      line 262 206 300 204.5 340 204.5 378 206
    layer hands colour e8ceb0 bold
      line 269 252 268 247.5 269 238 277 234 286 235 290 237 292 241 292.5 245 289.5 252
      line 371 252 372 247.5 371 238 363 234 354 235 350 237 348 241 347.5 245 350.5 252
    layer knuckles colour aa8c74 fine
      line 274.5 234.5 274.5 240
      line 280 234 280 239.5
      line 285.5 235 285.5 240
      line 290.5 245.5 285 247 276 246
      line 365.5 234.5 365.5 240
      line 360 234 360 239.5
      line 354.5 235 354.5 240
      line 349.5 245.5 355 247 364 246
    layer cuffs colour 969296 bold
      line 264 253.5 264.5 251.5 266.5 250 273 249 290 251 295 253.5
      line 264 253.5 261 253.5
      line 295 253.5 297.5 253.5
      line 376 253.5 375.5 251.5 373.5 250 367 249 350 251 345 253.5
      line 376 253.5 379 253.5
      line 345 253.5 342.5 253.5
    layer strakes colour 765a38
      line 206 256 222 239.5 231.5 232 250.5 219 267 211
      line 434 256 418 239.5 408.5 232 389.5 219 373 211
      line 267 211 307.5 209.5 373 211
      line 267 211 274 224
      line 373 211 366 224
      line 274 224 366 224
      line 270 216 370 216
      line 271 219 369 219
    layer ribs colour 503c28 fine
      line 250 256 292 224
      line 320 256 320 224
      line 390 256 348 224
      line 224.5 242.5 234.5 256 238.5 256
      line 415.5 242.5 405.5 256 401.5 256
      line 239.5 231 251 249
      line 400.5 231 389 249
      line 255 220 263 235.5
      line 385 220 377 235.5
    layer lake_far colour 22447a fine
      line 23 129 41.5 129
      line 66 129 105 129
      line 144 129 159.5 129
      line 175 129 189 129
      line 203 129 227 129
      line 244 129 280.5 129
      line 312 129 327 129
      line 355.5 129 376.5 129
      line 403.5 129 421 129
      line 439 129 455.5 129
      line 479.5 129 511 129
      line 540 129 552.5 129
      line 586 129 622.5 129
      line 27 134 37.5 134
      line 66.5 134 79 134
      line 117.5 134 132.5 134
      line 169.5 134 187 134
      line 223.5 134 242 134
      line 258 134 278.5 134
      line 303 134 337 134
      line 361 134 384.5 134
      line 416.5 134 452 134
      line 469.5 134 495.5 134
      line 526 134 556 134
      line 601 134 620 134
      line 18.5 141 41.5 141
      line 59 141 88 141
      line 136.5 141 154.5 141
      line 180.5 141 213.5 141
      line 232.5 141 244 141
      line 262 141 291 141
      line 332 141 352 141
      line 388.5 141 398.5 141
      line 436 141 456 141
      line 489 141 508 141
      line 537 141 551.5 141
      line 569 141 588.5 141
      line 612.5 141 634 141
      line 21.5 149.5 39.5 149.5
      line 64 149.5 80.5 149.5
      line 113.5 149.5 135.5 149.5
      line 185 149.5 195.5 149.5
      line 228 149.5 247 149.5
      line 288 149.5 315.5 149.5
      line 359 149.5 380.5 149.5
      line 423.5 149.5 446 149.5
      line 492 149.5 515.5 149.5
      line 555.5 149.5 569 149.5
      line 617 149.5 634 149.5
    layer water colour 3c78d2 fine drift 8 0 300
      line 40 185 82.5 185
      line 166.5 185 179.5 185
      line 224 185 246 185
      line 295 185 312.5 185
      line 371 185 386 185
      line 430 185 472 185
      line 541.5 185 568.5 185
      line 601 185 626 185
      line 21 198.5 46 198.5
      line 122 198.5 159 198.5
      line 208.5 198.5 255 198.5
      line 308.5 198.5 331 198.5
      line 421 198.5 440 198.5
      line 518.5 198.5 539 198.5
      line 612 198.5 626 198.5
      line 49 212 81 212
      line 153.5 212 191 212
      line 417.5 212 468 212
      line 508 212 552.5 212
      line 42 225.5 58.5 225.5
      line 149 225.5 166.5 225.5
      line 487 225.5 507 225.5
      line 579 225.5 613 225.5
      line 30 239 52.5 239
      line 188 239 208 239
      line 436 239 470 239
      line 579.5 239 606.5 239
    layer stars colour dcdceb
      line 128 40 132 40
      line 130 38 130 42
      line 478 30 482 30
      line 480 28 480 32
      line 588.5 60 591.5 60
      line 590 58.5 590 61.5
    layer stars_dim colour 8c8ca8
      dots 60 30 220 24 400 40 540 20 30 70 620 90 250 60

room the_teeth "Over the Teeth"
  description:
    Halfway over. The town is small behind the stern now, and the far shore
    is a black wall over your shoulder. The water here moves oddly, folding
    over itself as if something lay just under it.
  exit west west_water
  exit east east_water
  spot 320 236
  art
    layer gravel colour chalk reveal gravel_seen "You hold the lantern low over the side. Under two feet of water, pale and close enough to touch, the gravel goes by: stones the size of hens' eggs, piled in ridges, where the chart says six fathoms." at 560 216
      line 470 206 500 200 530 208 560 202 600 210
      line 480 222 510 216 540 224 570 218 610 224
      line 490 238 520 232 550 240 590 234
      dots 486 212 516 210 548 214 580 210 506 228 538 230 570 228 600 230 528 246 578 244
    # drawn by art/pic_the_teeth.py (art/make.py): change it there
    layer hills colour 60606a
      line 142.5 121 174 114 199 110 293.5 102.5 317.5 102.5 388.5 108 489.5 120
      line 359.5 126 409 126 405.5 129 363 129 359.5 126
      line 384 126 384 111
    layer town colour 969696
      line 186 126 186 122.5 192 118.5 198 122.5 210.5 122.5 210.5 120 218 115 225.5 120 241.5 118.5 241.5 116 249 111 256.5 116 272.5 115 277.5 110 282.5 110 287.5 115 303.5 113.5
      line 324.5 113.5 334.5 115 334.5 111 343.5 106 352 111 352 115 368 117.5 375.5 112.5 383 117.5 403 120 403 117.5 410 113.5 417.5 117.5 440 122.5 452.5 123.5
      line 223 116 223 113 225 113 225 117.5
      line 346 108 346 104.5 347.5 104.5 347.5 109.5
      line 167 127 477 128
    layer tower colour 969696 bold
      line 303.5 125 303.5 87.5 315.5 76.5 326 87.5 326 125
      line 303.5 87.5 326 87.5
      line 311 97.5 311 92.5 315 90 318.5 92.5 318.5 97.5
    layer town_lights colour ffbe3c flicker
      line 209 126 212 126
      line 210.5 125 210.5 127
      line 240 125 243 125
      line 241.5 124 241.5 126
      line 286 120 289 120
      line 287.5 119 287.5 121
      line 250 117.5 253 117.5
      line 251.5 116.5 251.5 118.5
      line 361.5 124 364.5 124
      line 363 123 363 125
      line 407.5 124 410.5 124
      line 409 123 409 125
      line 432.5 125 435 125
      line 434 124 434 126
    layer windows colour c88c3c
      line 193.5 124 195.5 124
      line 216 122.5 218 122.5
      line 233 121 235 121
      line 263 118.5 265 118.5
      line 280.5 116 282.5 116
      line 336 118.5 338 118.5
      line 352 120 354 120
      line 374.5 120 376.5 120
      line 410.5 121 412.5 121
    layer office colour ffb040
      line 276.5 121 281 121 281 123.5 276.5 123.5 276.5 121
    layer light_flares colour 966820 fine
      line 206.5 126 215 126
      line 237.5 125 246 125
      line 283 120 291.5 120
      line 247.5 117.5 256 117.5
      line 359 124 367.5 124
      line 274.5 122.5 283 122.5
    layer reflections colour 966820 flicker fine
      line 210 132.5 211 132.5
      line 209.5 136 212 136
      line 209 141.5 212 141.5
      line 208 147 213 147
      line 207.5 154 213.5 154
      line 207.5 160.5 213 160.5
      line 207 168 210.5 168
      line 213 168 215 168
      line 241.5 132.5 242 132.5
      line 241 136 242.5 136
      line 240.5 141 243.5 141
      line 240 147 243 147
      line 238.5 153.5 243 153.5
      line 239 160.5 243.5 160.5
      line 236 168 244.5 168
      line 363 132.5 363.5 132.5
      line 362.5 136 363.5 136
      line 362 141 364 141
      line 361.5 147.5 365 147.5
      line 360.5 153.5 366 153.5
      line 359.5 160.5 365 160.5
      line 361.5 168 366.5 168
      line 278.5 132.5 279 132.5
      line 277.5 136 280 136
      line 277 141.5 280 141.5
      line 277 147 279.5 147
      line 277 154 281.5 154
      line 276.5 160.5 281 160.5
      line 277 169 280 169
      line 281.5 169 283.5 169
    layer oars colour aa8250
      line 271 245 98 239.5
      line 271 242.5 98 237.5
      line 289 244.5 292 244.5
      line 211 235 211 239 217 239 217 235
      line 369 242.5 542 237.5
      line 369 245 542 239.5
      line 351 244.5 348 244.5
      line 423 235 423 239 429 239 429 235
    layer blades colour aa8250 bold
      line 98 238.5 90.5 235.5 79 233.5 68 235 60 237.5 79 241 98 238.5
      line 542 238.5 561 242 572.5 240 580 237.5 572 235.5 561 235 542 238.5
      line 194 256 212 237.5 223.5 228.5 240 217.5 262 206
      line 446 256 428 237.5 416.5 228.5 400 217.5 378 206
      line 262 206 300 204.5 340 204.5 378 206
    layer hands colour e8ceb0 bold
      line 269 252 268 247.5 269 238 277 234 286 235 290 237 292 241 292.5 245 289.5 252
      line 371 252 372 247.5 371 238 363 234 354 235 350 237 348 241 347.5 245 350.5 252
    layer knuckles colour aa8c74 fine
      line 274.5 234.5 274.5 240
      line 280 234 280 239.5
      line 285.5 235 285.5 240
      line 290.5 245.5 285 247 276 246
      line 365.5 234.5 365.5 240
      line 360 234 360 239.5
      line 354.5 235 354.5 240
      line 349.5 245.5 355 247 364 246
    layer cuffs colour 969296 bold
      line 264 253.5 264.5 251.5 266.5 250 273 249 290 251 295 253.5
      line 264 253.5 261 253.5
      line 295 253.5 297.5 253.5
      line 376 253.5 375.5 251.5 373.5 250 367 249 350 251 345 253.5
      line 376 253.5 379 253.5
      line 345 253.5 342.5 253.5
    layer strakes colour 765a38
      line 206 256 222 239.5 231.5 232 250.5 219 267 211
      line 434 256 418 239.5 408.5 232 389.5 219 373 211
      line 267 211 307.5 209.5 373 211
      line 267 211 274 224
      line 373 211 366 224
      line 274 224 366 224
      line 270 216 370 216
      line 271 219 369 219
    layer ribs colour 503c28 fine
      line 250 256 292 224
      line 320 256 320 224
      line 390 256 348 224
      line 224.5 242.5 234.5 256 238.5 256
      line 415.5 242.5 405.5 256 401.5 256
      line 239.5 231 251 249
      line 400.5 231 389 249
      line 255 220 263 235.5
      line 385 220 377 235.5
    layer lake_far colour 22447a fine
      line 15.5 131 30 131
      line 48 131 80 131
      line 110.5 131 130.5 131
      line 161 131 194.5 131
      line 235 131 270.5 131
      line 295.5 131 330.5 131
      line 369.5 131 406 131
      line 440.5 131 469 131
      line 496.5 131 532 131
      line 563 131 595 131
      line 614.5 131 629 131
      line 21.5 136 47 136
      line 67.5 136 83 136
      line 127.5 136 140 136
      line 184 136 214.5 136
      line 247.5 136 284 136
      line 320 136 330.5 136
      line 375 136 396.5 136
      line 440 136 471.5 136
      line 490.5 136 502 136
      line 517 136 548 136
      line 587.5 136 604 136
      line 622 136 634 136
      line 23.5 143 53.5 143
      line 102 143 129.5 143
      line 173 143 183 143
      line 199 143 229 143
      line 265 143 282.5 143
      line 302.5 143 319.5 143
      line 346.5 143 368 143
      line 398.5 143 413 143
      line 431 143 445.5 143
      line 465.5 143 477 143
      line 506.5 143 519 143
      line 562 143 584.5 143
      line 615.5 143 634 143
      line 6.5 151.5 16.5 151.5
      line 44.5 151.5 60.5 151.5
      line 85.5 151.5 100.5 151.5
      line 145.5 151.5 154.5 151.5
      line 186 151.5 202.5 151.5
      line 228.5 151.5 252.5 151.5
      line 276 151.5 285.5 151.5
      line 307 151.5 336.5 151.5
      line 364.5 151.5 375.5 151.5
      line 425.5 151.5 447.5 151.5
      line 497 151.5 512.5 151.5
      line 557 151.5 566.5 151.5
      line 590.5 151.5 616 151.5
      line 559.5 166.5 550 164 542.5 164 537 165.5 535.5 167 538 168.5
      line 555 169.5 546.5 168 540.5 169.5
      line 494.5 189.5 504 187.5 516.5 187 523.5 187.5 531 190 527 191.5
      line 501.5 192.5 517 191.5 523.5 193
      line 128 189 139.5 186.5 151.5 186.5 161.5 188.5 163 189.5 159.5 191
      line 135 192 145 190.5 156 192
      line 571.5 174 557.5 171 546 173 544 174.5 546.5 176
      line 566 177 558.5 175.5 549.5 177
      line 203 183 193.5 180.5 186 180 176.5 181.5 173 183.5 176 185
      line 197 186 189 184.5 179 186
      line 577.5 184 566 181.5 552.5 181 537 184 541 186
      line 569.5 187 559.5 185.5 552.5 185.5 545 187
    layer folds colour 3c78d2 drift 4 0 120
      line 475.5 183 464.5 180.5 458.5 180.5 453.5 181 448 183.5 450.5 185
      line 470 186 458 185 453.5 186.5
      line 509 193 521 190 526 190 535.5 191.5 538.5 193 535.5 195
      line 515 196 523 194.5 528 194.5 532.5 196
      line 176.5 183 181.5 181 190 180.5 195 182 196.5 183.5 194.5 185
      line 180.5 186 187.5 184.5 192.5 186.5
      line 148.5 207.5 161 205 176 205 181.5 206 185.5 208 182 209.5
      line 156 210.5 166.5 209 178 210.5
      line 272 184.5 281.5 181.5 288 183.5 289.5 185 287.5 186.5
      line 275.5 187.5 281.5 186 286 187.5
      line 103.5 169 98 166 95 166 90 169 91 171
      line 100.5 172 96 170.5 92.5 172
      line 120 178.5 128 176 136.5 175.5 147 178.5 144 180.5
      line 125.5 181.5 132.5 180 137.5 180 141.5 181.5
      line 87.5 170.5 96.5 167.5 101.5 167.5 110.5 170.5 108 172.5
      line 92 173.5 97.5 172 106 173.5
      line 346 158 335 155 327.5 157 326.5 158.5 328 160
      line 342 161 337 159.5 330 161
    layer stars colour dcdceb
      line 88.5 50 91.5 50
      line 90 48.5 90 51.5
      line 518 36 522 36
      line 520 34 520 38
    layer stars_dim colour 8c8ca8
      dots 200 30 330 20 420 60 600 40 40 90 280 70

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
    # drawn by art/pic_east_water.py (art/make.py): change it there
    layer hills colour 464650
      line 215 125 236 120.5 251.5 118.5 298.5 114.5 320 114.5 352 117 417 124.5
      line 309 127.5 309 105.5 315.5 99 322 105.5 322 127.5
    layer town_lights colour ffbe3c flicker
      line 253.5 128 256 128
      line 255 127 255 129
      line 277 125 280 125
      line 278.5 124 278.5 126
      line 298 126 301 126
      line 299.5 125 299.5 127
      line 342 127.5 345 127.5
      line 343.5 126.5 343.5 128.5
      line 368.5 127.5 371.5 127.5
      line 370 126.5 370 128.5
    layer office colour ffb040
      line 293 125 296 125 296 126.5 293 126.5 293 125
    layer light_flares colour 966820 fine
      line 251.5 128 258.5 128
      line 275 125 282 125
      line 296 126 303 126
      line 340 127.5 347 127.5
      line 366.5 127.5 373.5 127.5
      line 291 126 298 126
    layer reflections colour 966820 flicker fine
      line 254.5 133 255.5 133
      line 254 136.5 255 136.5
      line 253.5 141.5 255 141.5
      line 254 147.5 257.5 147.5
      line 252 154 257 154
      line 250.5 161 256.5 161
      line 299 133 299.5 133
      line 298.5 136.5 300 136.5
      line 298 142 300 142
      line 299 147.5 301.5 147.5
      line 297.5 153.5 300 153.5
      line 298 161 303 161
      line 343 133 344 133
      line 342.5 136.5 344 136.5
      line 342 141.5 344.5 141.5
      line 341.5 147.5 345.5 147.5
      line 340.5 154 345.5 154
      line 340 161.5 344 161.5
      line 369.5 133 370.5 133
      line 369 136.5 371 136.5
      line 369 141.5 370.5 141.5
      line 369 147.5 372.5 147.5
      line 368.5 153.5 371 153.5
      line 367 161 371 161
      line 294 133 295 133
      line 294 136.5 295 136.5
      line 292.5 141.5 295.5 141.5
      line 292 147.5 296 147.5
      line 291 154.5 296.5 154.5
      line 290.5 160.5 295.5 160.5
    layer oars colour aa8250
      line 271 244 99.5 219.5
      line 271.5 241.5 100 217.5
      line 289 245.5 292 245.5
      line 211 235 211 239 217 239 217 235
      line 368.5 241.5 540 217.5
      line 369 244 540.5 219.5
      line 351 245.5 348 245.5
      line 423 235 423 239 429 239 429 235
    layer blades colour aa8250 bold
      line 100 218.5 81.5 211.5 62 213 80.5 219 100 218.5
      line 540 218.5 548 220 559.5 220 578 213 558.5 213 547.5 215.5 540 218.5
      line 194 256 212 237.5 223.5 228.5 240 217.5 262 206
      line 446 256 428 237.5 416.5 228.5 400 217.5 378 206
      line 262 206 300 204.5 340 204.5 378 206
    layer hands colour e8ceb0 bold
      line 269 252 268 247.5 269 238 277 234 286 235 290 237 292 241 292.5 245 289.5 252
      line 371 252 372 247.5 371 238 363 234 354 235 350 237 348 241 347.5 245 350.5 252
    layer knuckles colour aa8c74 fine
      line 274.5 234.5 274.5 240
      line 280 234 280 239.5
      line 285.5 235 285.5 240
      line 290.5 245.5 285 247 276 246
      line 365.5 234.5 365.5 240
      line 360 234 360 239.5
      line 354.5 235 354.5 240
      line 349.5 245.5 355 247 364 246
    layer cuffs colour 969296 bold
      line 264 253.5 264.5 251.5 266.5 250 273 249 290 251 295 253.5
      line 264 253.5 261 253.5
      line 295 253.5 297.5 253.5
      line 376 253.5 375.5 251.5 373.5 250 367 249 350 251 345 253.5
      line 376 253.5 379 253.5
      line 345 253.5 342.5 253.5
    layer strakes colour 765a38
      line 206 256 222 239.5 231.5 232 250.5 219 267 211
      line 434 256 418 239.5 408.5 232 389.5 219 373 211
      line 267 211 307.5 209.5 373 211
      line 267 211 274 224
      line 373 211 366 224
      line 274 224 366 224
      line 270 216 370 216
      line 271 219 369 219
    layer ribs colour 503c28 fine
      line 250 256 292 224
      line 320 256 320 224
      line 390 256 348 224
      line 224.5 242.5 234.5 256 238.5 256
      line 415.5 242.5 405.5 256 401.5 256
      line 239.5 231 251 249
      line 400.5 231 389 249
      line 255 220 263 235.5
      line 385 220 377 235.5
    layer lake_far colour 22447a fine
      line 30.5 134 59 134
      line 88 134 113 134
      line 134.5 134 154.5 134
      line 179.5 134 206 134
      line 247 134 260 134
      line 281 134 319 134
      line 351 134 364.5 134
      line 390.5 134 420.5 134
      line 460 134 474 134
      line 513.5 134 546.5 134
      line 568 134 594.5 134
      line 631.5 134 634 134
      line 20 141 32 141
      line 56 141 76 141
      line 95.5 141 129.5 141
      line 152.5 141 168.5 141
      line 203 141 226 141
      line 252 141 270 141
      line 301.5 141 334 141
      line 351.5 141 384.5 141
      line 430.5 141 457.5 141
      line 499 141 518.5 141
      line 565.5 141 594 141
      line 631.5 141 634 141
      line 21 152 45.5 152
      line 61.5 152 77 152
      line 111.5 152 125 152
      line 145.5 152 158 152
      line 174.5 152 186 152
      line 215.5 152 235 152
      line 273 152 288.5 152
      line 309 152 337.5 152
      line 375.5 152 399 152
      line 439 152 454.5 152
      line 491 152 506.5 152
      line 545.5 152 571.5 152
      line 588 152 614 152
    layer water colour 3c78d2 fine drift 8 0 300
      line 14.5 185 29.5 185
      line 88.5 185 128 185
      line 208 185 225.5 185
      line 277 185 319 185
      line 397 185 435.5 185
      line 476 185 497.5 185
      line 532.5 185 553 185
      line 603 185 626 185
      line 20 198.5 39.5 198.5
      line 102.5 198.5 146.5 198.5
      line 210.5 198.5 251.5 198.5
      line 330.5 198.5 374 198.5
      line 440 198.5 466.5 198.5
      line 529.5 198.5 571 198.5
      line 621.5 198.5 626 198.5
      line 32 212 70.5 212
      line 121.5 212 138 212
      line 193 212 224 212
      line 402 212 433 212
      line 470.5 212 515 212
      line 576.5 212 598 212
      line 40.5 225.5 69.5 225.5
      line 179.5 225.5 225 225.5
      line 415 225.5 424 225.5
      line 494.5 225.5 536.5 225.5
      line 28.5 239 74 239
      line 575.5 239 596 239
    layer stars colour dcdceb
      line 118 40 122 40
      line 120 38 120 42
      line 438 26 442 26
      line 440 24 440 28
      line 578.5 66 581.5 66
      line 580 64.5 580 67.5
      line 249 80 251 80
      line 250 79 250 81
    layer stars_dim colour 8c8ca8
      dots 60 24 200 50 340 30 520 46 30 100 610 100 380 70 160 90 480 92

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
