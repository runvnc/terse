/* math3d.S: RV32IMC fixed-point Q14 3D math kernel for Acorn Archimedes Elite port.
 * Uses standard RISC-V ILP32 calling convention (a0..a2 args, a0 return). */

    .section .text
    .align 2

/* void m3_vec_mul(const int32_t m[9], const int32_t v[3], int32_t out[3])
 * a0 = m, a1 = v, a2 = out */
    .globl m3_vec_mul
m3_vec_mul:
    lw   t0, 0(a1)      /* vx */
    lw   t1, 4(a1)      /* vy */
    lw   t2, 8(a1)      /* vz */

    /* out[0] = (m[0]*vx + m[1]*vy + m[2]*vz) >> 14 */
    lw   t3, 0(a0)
    mul  t3, t3, t0
    lw   t4, 4(a0)
    mul  t4, t4, t1
    add  t3, t3, t4
    lw   t4, 8(a0)
    mul  t4, t4, t2
    add  t3, t3, t4
    srai t3, t3, 14

    /* out[1] = (m[3]*vx + m[4]*vy + m[5]*vz) >> 14 */
    lw   t5, 12(a0)
    mul  t5, t5, t0
    lw   t4, 16(a0)
    mul  t4, t4, t1
    add  t5, t5, t4
    lw   t4, 20(a0)
    mul  t4, t4, t2
    add  t5, t5, t4
    srai t5, t5, 14

    /* out[2] = (m[6]*vx + m[7]*vy + m[8]*vz) >> 14 */
    lw   t6, 24(a0)
    mul  t6, t6, t0
    lw   t4, 28(a0)
    mul  t4, t4, t1
    add  t6, t6, t4
    lw   t4, 32(a0)
    mul  t4, t4, t2
    add  t6, t6, t4
    srai t6, t6, 14

    sw   t3, 0(a2)
    sw   t5, 4(a2)
    sw   t6, 8(a2)
    ret

/* void m3_vec_mul_t(const int32_t m[9], const int32_t v[3], int32_t out[3])
 * Computes M^T * v (columns of M dotted with v, Q14).
 * a0 = m, a1 = v, a2 = out */
    .globl m3_vec_mul_t
m3_vec_mul_t:
    lw   t0, 0(a1)      /* vx */
    lw   t1, 4(a1)      /* vy */
    lw   t2, 8(a1)      /* vz */

    /* out[0] = (m[0]*vx + m[3]*vy + m[6]*vz) >> 14 */
    lw   t3, 0(a0)
    mul  t3, t3, t0
    lw   t4, 12(a0)
    mul  t4, t4, t1
    add  t3, t3, t4
    lw   t4, 24(a0)
    mul  t4, t4, t2
    add  t3, t3, t4
    srai t3, t3, 14

    /* out[1] = (m[1]*vx + m[4]*vy + m[7]*vz) >> 14 */
    lw   t5, 4(a0)
    mul  t5, t5, t0
    lw   t4, 16(a0)
    mul  t4, t4, t1
    add  t5, t5, t4
    lw   t4, 28(a0)
    mul  t4, t4, t2
    add  t5, t5, t4
    srai t5, t5, 14

    /* out[2] = (m[2]*vx + m[5]*vy + m[8]*vz) >> 14 */
    lw   t6, 8(a0)
    mul  t6, t6, t0
    lw   t4, 20(a0)
    mul  t4, t4, t1
    add  t6, t6, t4
    lw   t4, 32(a0)
    mul  t4, t4, t2
    add  t6, t6, t4
    srai t6, t6, 14

    sw   t3, 0(a2)
    sw   t5, 4(a2)
    sw   t6, 8(a2)
    ret

/* int32_t m3_dot(const int32_t a[3], const int32_t b[3]) */
    .globl m3_dot
m3_dot:
    lw   t0, 0(a0)
    lw   t1, 0(a1)
    mul  t0, t0, t1
    lw   t2, 4(a0)
    lw   t3, 4(a1)
    mul  t2, t2, t3
    add  t0, t0, t2
    lw   t2, 8(a0)
    lw   t3, 8(a1)
    mul  t2, t2, t3
    add  t0, t0, t2
    srai a0, t0, 14
    ret

/* void m3_cross(const int32_t a[3], const int32_t b[3], int32_t out[3]) */
    .globl m3_cross
m3_cross:
    lw   t0, 0(a0)      /* ax */
    lw   t1, 4(a0)      /* ay */
    lw   t2, 8(a0)      /* az */
    lw   t3, 0(a1)      /* bx */
    lw   t4, 4(a1)      /* by */
    lw   t5, 8(a1)      /* bz */

    /* ox = (ay*bz - az*by) >> 14 */
    mul  t6, t1, t5
    mul  a3, t2, t4
    sub  t6, t6, a3
    srai t6, t6, 14
    sw   t6, 0(a2)

    /* oy = (az*bx - ax*bz) >> 14 */
    mul  t6, t2, t3
    mul  a3, t0, t5
    sub  t6, t6, a3
    srai t6, t6, 14
    sw   t6, 4(a2)

    /* oz = (ax*by - ay*bx) >> 14 */
    mul  t6, t0, t4
    mul  a3, t1, t3
    sub  t6, t6, a3
    srai t6, t6, 14
    sw   t6, 8(a2)
    ret

/* void m3_rot_step(int32_t m[9], int32_t pitch, int32_t roll)
 * Classic Elite incremental basis rotation on rows (right=row0, up=row1, fwd=row2):
 *   Roll (about fwd):  right' = right + roll*up,   up' = up - roll*right'
 *   Pitch (about right): up' = up + pitch*fwd,     fwd' = fwd - pitch*up'
 * a0 = m, a1 = pitch (Q14), a2 = roll (Q14) */
    .globl m3_rot_step
m3_rot_step:
    li   t6, 0          /* component loop i = 0, 4, 8 */
.Lrot_loop:
    add  t5, a0, t6
    lw   t0, 0(t5)      /* r = row0[i] */
    lw   t1, 12(t5)     /* u = row1[i] */
    lw   t2, 24(t5)     /* f = row2[i] */

    /* Roll: r += (roll * u) >> 14; u -= (roll * r) >> 14 */
    mul  t3, a2, t1
    srai t3, t3, 14
    add  t0, t0, t3
    mul  t3, a2, t0
    srai t3, t3, 14
    sub  t1, t1, t3

    /* Pitch: u += (pitch * f) >> 14; f -= (pitch * u) >> 14 */
    mul  t3, a1, t2
    srai t3, t3, 14
    add  t1, t1, t3
    mul  t3, a1, t1
    srai t3, t3, 14
    sub  t2, t2, t3

    sw   t0, 0(t5)
    sw   t1, 12(t5)
    sw   t2, 24(t5)

    addi t6, t6, 4
    li   t4, 12
    blt  t6, t4, .Lrot_loop
    ret

/* void m3_yaw_step(int32_t m[9], int32_t yaw)
 * Yaw (about up): right' = right - yaw*fwd, fwd' = fwd + yaw*right' */
    .globl m3_yaw_step
m3_yaw_step:
    li   t6, 0
.Lyaw_loop:
    add  t5, a0, t6
    lw   t0, 0(t5)      /* r */
    lw   t2, 24(t5)     /* f */

    mul  t3, a1, t2
    srai t3, t3, 14
    sub  t0, t0, t3
    mul  t3, a1, t0
    srai t3, t3, 14
    add  t2, t2, t3

    sw   t0, 0(t5)
    sw   t2, 24(t5)

    addi t6, t6, 4
    li   t4, 12
    blt  t6, t4, .Lyaw_loop
    ret
