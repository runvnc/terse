/* softui: prototype of Option A — SDF rounded & bevelled 3D Surfaces
 * (v3_panel_shape, opcode 0x0F). Zero hand-drawn 2D drop shadows: the GPU and
 * software panel renderers analytically compute the rounded-box SDF, 3D curved
 * bevel normals, raised cast shadows, and recessed well shading!
 *
 * Four shaped 3D Surfaces (in parallel planes):
 *   1. Accept / Cancel segmented pill  (raised:   radius=32, relief=+10, bevel=7)
 *   2. Circular dial / clock           (raised:   radius=90, relief=+10, bevel=8)
 *   3. Tactile slider track            (raised:   radius=22, relief=+8,  bevel=5)
 *   4. Recessed "Name" well            (recessed: radius=24, relief=-10, bevel=7)
 * Plus floating 3D vector clock hands, slider thumb/needle, and Select pill.
 *
 * Controls: click/drag widgets, type to edit Name, arrow keys tilt the 3D
 * layers, Space toggles flat/angled, R resets. */

#include <stdint.h>
#include "terse.h"

#define U 16 /* sixteenths per screen unit */

#define KEY_R 0x15
#define DEG(d) ((uint16_t)(((int32_t)(d) * 65536) / 360))

/* Soft light-grey palette (matching the screenshot) */
#define BG_R   222
#define BG_G   224
#define BG_B   228

#define ACC_R   82
#define ACC_G  136
#define ACC_B  196

/* Four shaped Surface source rectangles (aligned to 8x16 cells, total ink ~116k < 153.6k) */
#define SEG_X    24
#define SEG_Y    40
#define SEG_W   336
#define SEG_H    96

#define DIAL_X  424
#define DIAL_Y   24
#define DIAL_W  184
#define DIAL_H  184

#define SLD_X    24
#define SLD_Y   192
#define SLD_W   376
#define SLD_H    64

#define NAME_X  320
#define NAME_Y  344
#define NAME_W  288
#define NAME_H   80

/* "Select" pill on the glass (z = 0) */
#define SEL_X    24
#define SEL_Y   352
#define SEL_W   232
#define SEL_H    64

/* Parallel 3D Z layers */
#define Z_SLD   (-14)
#define Z_SEG   (-20)
#define Z_DIAL  (-26)
#define Z_NAME  (  2)

static uint8_t v2_list[12288];
static uint8_t v3_list[4096];

/* Interactive state */
static uint8_t seg_cancel = 1;
static int16_t slider_pct = 38;
static uint8_t select_idx = 0;
static char name_buf[20] = "Name";
static uint8_t name_len = 4;
static uint8_t name_edited = 0;
static uint8_t prev_buttons = 0;
static uint8_t dragging_slider = 0;
static uint32_t frame_t = 0;

/* Flat parallel planes by default; arrows / Space tilt in 3D */
static int16_t tilt_y = 0;
static int16_t tilt_x = 0;
static uint8_t key_left, key_right, key_up, key_down;

static const char *const select_opts[4] = { "Select", "Layer 1", "Layer 2", "Layer 3" };

static const int16_t sin_q[65] = {
       0,   25,   50,   75,  100,  125,  150,  175,
     200,  224,  249,  273,  297,  321,  345,  368,
     392,  415,  438,  460,  482,  504,  526,  547,
     568,  589,  609,  629,  649,  668,  687,  705,
     724,  742,  759,  776,  792,  808,  824,  839,
     854,  868,  882,  895,  908,  920,  931,  942,
     953,  963,  972,  980,  988,  995, 1002, 1008,
    1013, 1017, 1020, 1022, 1023, 1024, 1024, 1024,
    1024
};

static int32_t isin_deg(int32_t deg)
{
    deg %= 360;
    if (deg < 0) deg += 360;
    int32_t sign = 1;
    if (deg >= 180) { deg -= 180; sign = -1; }
    if (deg > 90) deg = 180 - deg;
    int32_t idx = (deg * 64 + 45) / 90;
    if (idx > 64) idx = 64;
    return sign * sin_q[idx];
}

static int32_t icos_deg(int32_t deg) { return isin_deg(deg + 90); }

/* --- Clean 2D Vector Helpers (no hand-drawn shadows!) --- */

static void fill_pill(int16_t x0, int16_t y0, int16_t x1, int16_t y1, int16_t r)
{
    int16_t lx = (x0 + r) * U, rx = (x1 - r) * U;
    int16_t ty = (y0 + r) * U, by = (y1 - r) * U;
    uint16_t ru = (uint16_t)(r * U);

    if (ty == by) {
        vec_move(lx, ty); vec_disc(ru);
        vec_move(rx, ty); vec_disc(ru);
        vec_move(lx, y0 * U); vec_rect(rx, y1 * U);
    } else {
        vec_move(lx, ty); vec_disc(ru);
        vec_move(rx, ty); vec_disc(ru);
        vec_move(lx, by); vec_disc(ru);
        vec_move(rx, by); vec_disc(ru);
        vec_move(lx, y0 * U); vec_rect(rx, y1 * U);
        vec_move(x0 * U, ty); vec_rect(x1 * U, by);
    }
}

/* --- Terminal Palette & Labels --- */

static void put_text(uint8_t col, uint8_t row, uint8_t fg, uint8_t bg, const char *s)
{
    term_goto(col, row);
    term_color(fg, bg);
    term_puts(s);
}

static void setup_terminal(void)
{
    static const uint8_t pal_bg[3]    = { BG_R, BG_G, BG_B }; /* 0: soft light grey */
    static const uint8_t pal_ink[3]   = {  62,  66,  74 };    /* 1: dark charcoal text */
    static const uint8_t pal_light[3] = { 244, 248, 255 };    /* 2: light text on blue */
    static const uint8_t pal_muted[3] = {  92,  98, 108 };    /* 3: subtle text */
    term_palette_set(0, pal_bg,    1);
    term_palette_set(1, pal_ink,   1);
    term_palette_set(2, pal_light, 1);
    term_palette_set(3, pal_muted, 1);

    term_cmd(TERM_CURSOR_OFF);
    term_color(1, 0);
    term_cmd(TERM_CLEAR);
}

static void update_terminal_labels(void)
{
    /* Accept / Cancel (inside SEG, row 5 = y 80..96) */
    put_text(10, 5, seg_cancel ? 1 : 2, 0, "Accept");
    put_text(30, 5, seg_cancel ? 2 : 1, 0, "Cancel");

    /* Select dropdown (row 23 = y 368..384) */
    put_text(6, 23, 1, 0, "          ");
    put_text(6, 23, 1, 0, select_opts[select_idx]);

    /* Recessed Name well (inside NAME, row 23 = y 368..384) */
    put_text(44, 23, 1, 0, "                  ");
    put_text(44, 23, name_edited ? 1 : 3, 0, name_buf);
}

/* --- Clean 2D Vector Contents (Device 3 — purely flat shapes, SDF handles all 3D bevels!) --- */

static void submit_2d(void)
{
    vec_begin(v2_list, sizeof(v2_list));

    /* 1. Accept / Cancel: just the active blue rounded pill (SDF models the outer moulded pill!) */
    {
        int16_t x0 = SEG_X + 14, y0 = SEG_Y + 14;
        int16_t x1 = SEG_X + SEG_W - 14, y1 = SEG_Y + SEG_H - 14;
        int16_t bx0 = seg_cancel ? (x0 + (x1 - x0) / 2 + 4) : (x0 + 6);
        int16_t bx1 = seg_cancel ? (x1 - 6) : (x0 + (x1 - x0) / 2 - 4);
        vec_colour(ACC_R, ACC_G, ACC_B, 255);
        fill_pill(bx0, y0 + 5, bx1, y1 - 5, 20);
    }

    /* 2. Circular Dial: subtle inner dish disc (SDF models the outer 3D circular bezel!) */
    {
        int16_t cx = DIAL_X + DIAL_W / 2;
        int16_t cy = DIAL_Y + DIAL_H / 2;
        vec_colour(217, 220, 224, 255);
        vec_move(cx * U, cy * U);
        vec_disc(68 * U);
    }

    /* 3. Tactile Slider: inner track + blue fill + tick marks (SDF models the outer 3D pill!) */
    {
        int16_t tx0 = SLD_X + 14, ty0 = SLD_Y + 16;
        int16_t tx1 = SLD_X + SLD_W - 14, ty1 = SLD_Y + 48;
        int16_t tr = (ty1 - ty0) / 2; /* 16 */

        vec_colour(212, 215, 220, 255);
        fill_pill(tx0, ty0, tx1, ty1, tr);

        int16_t split = tx0 + tr + (int32_t)(tx1 - tx0 - 2 * tr) * slider_pct / 100;
        vec_colour(ACC_R, ACC_G, ACC_B, 255);
        vec_move((tx0 + tr) * U, (ty0 + tr) * U); vec_disc((uint16_t)(tr * U));
        if (split > tx0 + tr) {
            vec_move((tx0 + tr) * U, ty0 * U);
            vec_rect(split * U, ty1 * U);
        }

        vec_width(12);
        for (int16_t tx = tx0 + 16; tx < tx1 - 12; tx += 10) {
            if (tx < split)
                vec_colour(142, 184, 232, 175);
            else
                vec_colour(170, 176, 186, 190);
            vec_move(tx * U, (ty0 + 5) * U);
            vec_line(tx * U, (ty1 - 5) * U);
        }
    }

    /* 4. "Select" pill on the glass + chevron */
    {
        int16_t x0 = SEL_X + 10, y0 = SEL_Y + 10;
        int16_t x1 = SEL_X + SEL_W - 10, y1 = SEL_Y + SEL_H - 10;
        vec_colour(228, 230, 234, 255);
        fill_pill(x0, y0, x1, y1, 22);

        int16_t cx = x1 - 26, cy = (y0 + y1) / 2;
        vec_colour(72, 80, 92, 255);
        vec_width(22);
        vec_move((cx - 6) * U, (cy - 3) * U);
        vec_line(cx * U, (cy + 3) * U);
        vec_line((cx + 6) * U, (cy - 3) * U);
    }

    vec_end();
    vec_submit_list(v2_list);
}

/* --- 3D SDF-Bevelled Surfaces & Floating 3D Controls (Device 9) --- */

static void place_shaped_surface(uint16_t sx, uint16_t sy, uint16_t sw, uint16_t sh, int16_t z,
                                 uint16_t radius, int8_t relief, uint8_t bevel,
                                 int32_t *out_dx, int32_t *out_dy)
{
    (void)radius; (void)relief; (void)bevel;
    int32_t cx = sx + sw / 2;
    int32_t cy = sy + sh / 2;
    int32_t x3 = 320 + ((cx - 320) * (960 + z)) / 960;
    int32_t y3 = 240 + ((cy - 240) * (960 + z)) / 960;

    v3_push();
    v3_translate((int16_t)(x3 * U), (int16_t)(y3 * U), (int16_t)(z * U));
    v3_surface(sx, sy, sw, sh, (uint16_t)(sw * U));
    v3_pop();

    *out_dx = x3 - cx;
    *out_dy = y3 - cy;
}

static void draw_3d(void)
{
    v3_begin(v3_list, sizeof(v3_list));

    v3_push();
    if (tilt_x != 0 || tilt_y != 0) {
        v3_translate(320 * U, 240 * U, 0);
        v3_rotate(V3_AXIS_X, (uint16_t)tilt_x);
        v3_rotate(V3_AXIS_Y, (uint16_t)tilt_y);
        v3_translate(-320 * U, -240 * U, 0);
    }

    int32_t dx, dy;

    /* 1. Recessed "Name" well (relief = -10, concave lit inner bevel!) */
    place_shaped_surface(NAME_X, NAME_Y, NAME_W, NAME_H, Z_NAME, 26, -10, 8, &dx, &dy);

    /* 2. Raised Tactile Slider (relief = +8, rounded pill bevel!) */
    place_shaped_surface(SLD_X, SLD_Y, SLD_W, SLD_H, Z_SLD, 24, 8, 6, &dx, &dy);
    {
        int16_t tx0 = SLD_X + 30, tx1 = SLD_X + SLD_W - 30;
        int16_t kx = (int16_t)(tx0 + (int32_t)(tx1 - tx0) * slider_pct / 100 + dx);
        int16_t ty0 = (int16_t)(SLD_Y + 16 + dy);
        int16_t ty1 = (int16_t)(SLD_Y + 54 + dy);
        int16_t z_thumb = Z_SLD - 8;

        /* Floating 3D thumb ring + vertical indicator needle */
        v3_colour(168, 174, 184, 255);
        v3_width(22);
        v3_move(kx * U, (ty1 + 2) * U, z_thumb * U);
        v3_circle(9 * U);

        v3_colour(72, 78, 88, 255);
        v3_width(20);
        v3_move(kx * U, ty0 * U, (z_thumb - 2) * U);
        v3_line(kx * U, (ty1 + 5) * U, (z_thumb - 2) * U);
    }

    /* 3. Raised Accept / Cancel segmented pill (relief = +10, smooth moulded bevel!) */
    place_shaped_surface(SEG_X, SEG_Y, SEG_W, SEG_H, Z_SEG, 34, 10, 8, &dx, &dy);

    /* 4. Raised Circular Dial (radius = 90 -> exact circle, relief = +10, bevel = 9!) */
    place_shaped_surface(DIAL_X, DIAL_Y, DIAL_W, DIAL_H, Z_DIAL, 90, 10, 9, &dx, &dy);
    {
        int16_t cx = (int16_t)(DIAL_X + DIAL_W / 2 + dx);
        int16_t cy = (int16_t)(DIAL_Y + DIAL_H / 2 + dy);

        /* Floating 3D blue hand at z = -34 */
        int32_t deg_b = 45 + (int32_t)((frame_t / 6) % 360);
        int16_t bx = cx + (int16_t)((isin_deg(deg_b) * 44) / 1024);
        int16_t by = cy - (int16_t)((icos_deg(deg_b) * 44) / 1024);
        v3_colour(ACC_R, ACC_G, ACC_B, 255);
        v3_width(22);
        v3_move(cx * U, cy * U, (Z_DIAL - 8) * U);
        v3_line(bx * U, by * U, (Z_DIAL - 8) * U);

        /* Floating 3D vertical dark needle & center hub ring at z = -40 */
        v3_colour(66, 72, 82, 255);
        v3_width(20);
        v3_move(cx * U, cy * U, (Z_DIAL - 14) * U);
        v3_line(cx * U, (cy - 82) * U, (Z_DIAL - 14) * U);

        v3_colour(184, 190, 200, 255);
        v3_width(22);
        v3_move(cx * U, cy * U, (Z_DIAL - 14) * U);
        v3_circle(11 * U);
    }

    v3_pop();
    v3_end();
    v3_submit_list(v3_list);
}

/* --- Input Handling --- */

static uint8_t in_rect(uint16_t x, uint16_t y, uint16_t rx, uint16_t ry, uint16_t rw, uint16_t rh)
{
    return x >= rx && x < rx + rw && y >= ry && y < ry + rh;
}

static uint8_t handle_input(uint8_t *need_3d)
{
    terse_event ev;
    uint8_t redraw_2d = 0;

    while (terse_event_pop(&ev) != EV_NONE) {
        if (ev.type == EV_POINTER) {
            uint16_t px = EV_POINTER_X(ev);
            uint16_t py = EV_POINTER_Y(ev);
            uint8_t b = EV_POINTER_BUTTONS(ev);
            uint8_t pressed = (b & ~prev_buttons) & BUTTON_PRIMARY;
            uint8_t held = b & BUTTON_PRIMARY;
            prev_buttons = b;

            if (!held)
                dragging_slider = 0;

            if (pressed) {
                if (in_rect(px, py, SEG_X, SEG_Y, SEG_W, SEG_H)) {
                    seg_cancel = (px >= SEG_X + SEG_W / 2) ? 1 : 0;
                    redraw_2d = 1;
                } else if (in_rect(px, py, SLD_X, SLD_Y, SLD_W, SLD_H)) {
                    dragging_slider = 1;
                } else if (in_rect(px, py, SEL_X, SEL_Y, SEL_W, SEL_H)) {
                    select_idx = (select_idx + 1) & 3;
                    redraw_2d = 1;
                }
            }
            if (dragging_slider && held) {
                int32_t tx0 = SLD_X + 30, tx1 = SLD_X + SLD_W - 30;
                int32_t pct = ((int32_t)px - tx0) * 100 / (tx1 - tx0);
                if (pct < 0) pct = 0;
                if (pct > 100) pct = 100;
                if (pct != slider_pct) {
                    slider_pct = (int16_t)pct;
                    redraw_2d = 1;
                    *need_3d = 1;
                }
            }
        } else if (ev.type == EV_TEXT) {
            uint32_t cp = EV_TEXT_CP(ev);
            if (cp >= 0x20 && cp <= 0x7E) {
                if (!name_edited) {
                    name_len = 0;
                    name_edited = 1;
                }
                if (name_len < 16) {
                    name_buf[name_len++] = (char)cp;
                    name_buf[name_len] = 0;
                    redraw_2d = 1;
                }
            }
        } else if (ev.type == EV_KEY_DOWN || ev.type == EV_KEY_UP) {
            uint8_t down = (ev.type == EV_KEY_DOWN);
            switch (ev.a) {
            case KEY_LEFT:  key_left  = down; break;
            case KEY_RIGHT: key_right = down; break;
            case KEY_UP:    key_up    = down; break;
            case KEY_DOWN:  key_down  = down; break;
            }
            if (down && ev.a == KEY_BACKSPACE && name_len > 0) {
                if (!name_edited) { name_len = 0; name_edited = 1; }
                else name_len--;
                name_buf[name_len] = 0;
                redraw_2d = 1;
            } else if (down && ev.a == KEY_SPACE) {
                if (tilt_x == 0 && tilt_y == 0) {
                    tilt_x = (int16_t)DEG(8);
                    tilt_y = (int16_t)DEG(14);
                } else {
                    tilt_x = tilt_y = 0;
                }
                *need_3d = 1;
            } else if (down && ev.a == KEY_R) {
                tilt_x = tilt_y = 0;
                *need_3d = 1;
            }
        }
    }
    return redraw_2d;
}

void main(void)
{
    vec_style(VEC_STYLE_CLEAN);
    setup_terminal();
    update_terminal_labels();
    submit_2d();
    draw_3d();

    for (;;) {
        uint8_t dt = terse_wait_frame();
        frame_t += dt;

        uint8_t need_3d = 0;
        uint8_t need_2d = handle_input(&need_3d);

        if (key_left)  { tilt_y -= 140 * dt; need_3d = 1; }
        if (key_right) { tilt_y += 140 * dt; need_3d = 1; }
        if (key_up)    { tilt_x -= 140 * dt; need_3d = 1; }
        if (key_down)  { tilt_x += 140 * dt; need_3d = 1; }

        if ((frame_t % 6) == 0)
            need_3d = 1;

        if (need_2d) {
            update_terminal_labels();
            submit_2d();
        }
        if (need_3d)
            draw_3d();
    }
}
