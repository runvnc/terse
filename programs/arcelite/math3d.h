/* math3d.h: Q14 fixed-point 3D math kernel implemented in RV32IMC assembly (math3d.S). */
#ifndef ARCELITE_MATH3D_H
#define ARCELITE_MATH3D_H

#include <stdint.h>

#define Q14_ONE 16384

/* 3x3 row-major matrix:
 *   row 0 = right   (m[0], m[1], m[2])
 *   row 1 = up      (m[3], m[4], m[5])
 *   row 2 = forward (m[6], m[7], m[8]) */

/* out = M * v  (Q14) */
void m3_vec_mul(const int32_t m[9], const int32_t v[3], int32_t out[3]);

/* out = M^T * v  (world -> local/camera space, Q14) */
void m3_vec_mul_t(const int32_t m[9], const int32_t v[3], int32_t out[3]);

/* Q14 dot product: (a.x*b.x + a.y*b.y + a.z*b.z) >> 14 */
int32_t m3_dot(const int32_t a[3], const int32_t b[3]);

/* Q14 cross product: out = (a x b) >> 14 */
void m3_cross(const int32_t a[3], const int32_t b[3], int32_t out[3]);

/* Incremental small-angle pitch & roll on basis M (angles in Q14 radians, ~[-1024..1024]) */
void m3_rot_step(int32_t m[9], int32_t pitch, int32_t roll);

/* Incremental small-angle yaw on basis M (angle in Q14 radians) */
void m3_yaw_step(int32_t m[9], int32_t yaw);

#endif
