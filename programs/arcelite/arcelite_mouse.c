/* arcelite_mouse.c: ArcElite flown with the mouse. The same game as
 * arcelite.c, built with ARC_MOUSE: the laser and the missile lock aim at
 * the pointer, and pushing the pointer outside the ring around the sight
 * turns the ship towards it. Every key of arcelite.c still works.
 *
 *   Left button   fire the laser at the pointer
 *   Right button  arm a missile; once the sight locks on a ship, fire it
 *   Middle button E.C.M.
 *   Wheel         speed up (wheel up) and slow down (wheel down)
 *   Left click on the title screen launches.
 *
 * Credits as in arcelite.c: Elite by Ian Bell and David Braben; Archimedes
 * Elite by Warren Burch and Clive Gringras (Hybrid, 1991). Unofficial, free,
 * non-commercial. */

/* terse build: --title arcelite-mouse --ram-pages 16
 * terse build: --device 2:0 --device 3:0 --device 9:1
 * terse build: --optional 4:0 --optional 6:0 */

#define ARC_MOUSE 1
#include "arcelite.c"
