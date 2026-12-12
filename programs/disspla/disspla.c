/* disspla: a tribute to the classic 1970s/80s DISSPLA green-phosphor vector
 * graphics showcase, using Terse's 3D vector display (device 9), 2D vector
 * display (device 3), and terminal (device 2) combined via Surfaces.
 *
 * Two 2D panels (the orthographic globe map projection and the spline + shaded
 * bar chart) are drawn on device 2 + device 3 and mapped onto the 3D walls with
 * v3_surface. The floor is a 3D heightfield mesh with v3_face4 hidden-line
 * removal, and the foreground DISSPLA plaque floats on the glass with its own
 * occluding face.
 *
 * Keys: arrows turn the diorama, A toggles gentle animation, P toggles
 * phosphor/clean style, H toggles hidden-line removal, R resets the view. */

#include <stdint.h>
#include "terse.h"

#define U 16 /* sixteenths per screen unit */

#define KEY_A 0x04
#define KEY_H 0x0B
#define KEY_P 0x13
#define KEY_R 0x15

/* 1/65536-turn angles */
#define DEG(d) ((uint16_t)(((int32_t)(d) * 65536) / 360))
#define DEFAULT_YAW   DEG(35)
#define DEFAULT_PITCH DEG(26)

/* 2D Surface source rectangles (screen units, aligned to 8x16 terminal cells).
 * Left wall:  cols 0..27  (w = 224), rows 2..12 (h = 176), aspect 1.273
 * Back wall:  cols 30..78 (w = 392), rows 2..12 (h = 176), aspect 2.227 */
#define MAP_X   0
#define MAP_Y   32
#define MAP_W   224
#define MAP_H   176

#define CHART_X 240
#define CHART_Y 32
#define CHART_W 392
#define CHART_H 176

/* 3D diorama dimensions (screen units) */
#define FLOOR_X0 (-165)
#define FLOOR_X1 ( 165)
#define FLOOR_Z0 ( -95)
#define FLOOR_Z1 (  95)
#define Y_TOP    ( -76)
#define Y_FLOOR  (  72)

/* Terrain grid: 15x10 cells = 150 faces, 16x11 vertices, 325 segments */
#define GX 15
#define GZ 10

static uint8_t v2_list[12288];
static uint8_t v3_list[16384];

static int16_t terrain_y[GZ + 1][GX + 1];

static uint8_t phosphor = 1;
static uint8_t solid = 1;
static uint8_t animate = 0;
static uint8_t key_left, key_right, key_up, key_down;
static uint16_t yaw = DEFAULT_YAW;
static uint16_t pitch = DEFAULT_PITCH;
static uint32_t frame_t = 0;

/* --- Integer trig (table of 64 entries for a quarter turn, scaled by 1024) --- */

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

/* sin(deg) * 1024 */
static int32_t isin_deg(int32_t deg)
{
    deg %= 360;
    if (deg < 0)
        deg += 360;
    int32_t sign = 1;
    if (deg >= 180) {
        deg -= 180;
        sign = -1;
    }
    if (deg > 90)
        deg = 180 - deg;
    /* map 0..90 -> 0..64 */
    int32_t idx = (deg * 64 + 45) / 90;
    if (idx > 64)
        idx = 64;
    return sign * sin_q[idx];
}

static int32_t icos_deg(int32_t deg)
{
    return isin_deg(deg + 90);
}

/* --- Minimal stroke vector font (5x7 grid, coordinates 0..4 x 0..6) --- */
/* Each glyph is a sequence of pairs of (x, y) in a 0..4 by 0..6 cell, packed as
 * (x << 4) | y, with 0xFF = pen up, 0xFE = end. */

static const uint8_t *glyph_strokes(char c)
{
    static const uint8_t g_0[] = { 0x10, 0x30, 0x41, 0x45, 0x36, 0x16, 0x05, 0x01, 0x10, 0xFE };
    static const uint8_t g_1[] = { 0x11, 0x20, 0x26, 0xFF, 0x16, 0x36, 0xFE };
    static const uint8_t g_2[] = { 0x01, 0x10, 0x30, 0x41, 0x42, 0x06, 0x46, 0xFE };
    static const uint8_t g_3[] = { 0x01, 0x10, 0x30, 0x41, 0x42, 0x33, 0x23, 0xFF, 0x33, 0x44, 0x45, 0x36, 0x16, 0x05, 0xFE };
    static const uint8_t g_4[] = { 0x36, 0x30, 0x04, 0x44, 0xFE };
    static const uint8_t g_5[] = { 0x40, 0x00, 0x03, 0x33, 0x44, 0x45, 0x36, 0x16, 0x05, 0xFE };
    static const uint8_t g_6[] = { 0x30, 0x10, 0x01, 0x05, 0x16, 0x36, 0x45, 0x44, 0x33, 0x03, 0xFE };
    static const uint8_t g_7[] = { 0x00, 0x40, 0x26, 0xFE };
    static const uint8_t g_8[] = { 0x13, 0x02, 0x01, 0x10, 0x30, 0x41, 0x42, 0x33, 0x13, 0x04, 0x05, 0x16, 0x36, 0x45, 0x44, 0x33, 0xFE };
    static const uint8_t g_9[] = { 0x43, 0x13, 0x02, 0x01, 0x10, 0x30, 0x41, 0x45, 0x36, 0x16, 0xFE };

    static const uint8_t g_A[] = { 0x06, 0x20, 0x46, 0xFF, 0x14, 0x34, 0xFE };
    static const uint8_t g_B[] = { 0x06, 0x00, 0x30, 0x41, 0x42, 0x33, 0x03, 0xFF, 0x33, 0x44, 0x45, 0x36, 0x06, 0xFE };
    static const uint8_t g_C[] = { 0x41, 0x30, 0x10, 0x01, 0x05, 0x16, 0x36, 0x45, 0xFE };
    static const uint8_t g_D[] = { 0x06, 0x00, 0x20, 0x42, 0x44, 0x26, 0x06, 0xFE };
    static const uint8_t g_E[] = { 0x40, 0x00, 0x06, 0x46, 0xFF, 0x03, 0x33, 0xFE };
    static const uint8_t g_I[] = { 0x10, 0x30, 0xFF, 0x20, 0x26, 0xFF, 0x16, 0x36, 0xFE };
    static const uint8_t g_K[] = { 0x00, 0x06, 0xFF, 0x40, 0x03, 0x46, 0xFE };
    static const uint8_t g_L[] = { 0x00, 0x06, 0x46, 0xFE };
    static const uint8_t g_N[] = { 0x06, 0x00, 0x46, 0x40, 0xFE };
    static const uint8_t g_O[] = { 0x10, 0x30, 0x41, 0x45, 0x36, 0x16, 0x05, 0x01, 0x10, 0xFE };
    static const uint8_t g_P[] = { 0x06, 0x00, 0x30, 0x41, 0x42, 0x33, 0x03, 0xFE };
    static const uint8_t g_R[] = { 0x06, 0x00, 0x30, 0x41, 0x42, 0x33, 0x03, 0xFF, 0x23, 0x46, 0xFE };
    static const uint8_t g_S[] = { 0x41, 0x30, 0x10, 0x01, 0x02, 0x13, 0x33, 0x44, 0x45, 0x36, 0x16, 0x05, 0xFE };
    static const uint8_t g_T[] = { 0x00, 0x40, 0xFF, 0x20, 0x26, 0xFE };
    static const uint8_t g_U[] = { 0x00, 0x05, 0x16, 0x36, 0x45, 0x40, 0xFE };
    static const uint8_t g_V[] = { 0x00, 0x26, 0x40, 0xFE };

    static const uint8_t g_c[] = { 0x43, 0x32, 0x12, 0x03, 0x05, 0x16, 0x36, 0x45, 0xFE };
    static const uint8_t g_e[] = { 0x04, 0x44, 0x43, 0x32, 0x12, 0x03, 0x05, 0x16, 0x36, 0x45, 0xFE };
    static const uint8_t g_i[] = { 0x20, 0x21, 0xFF, 0x22, 0x26, 0xFE };
    static const uint8_t g_k[] = { 0x00, 0x06, 0xFF, 0x32, 0x04, 0x36, 0xFE };
    static const uint8_t g_l[] = { 0x20, 0x25, 0x36, 0xFE };
    static const uint8_t g_m[] = { 0x06, 0x02, 0x12, 0x23, 0x26, 0xFF, 0x23, 0x32, 0x43, 0x46, 0xFE };
    static const uint8_t g_n[] = { 0x06, 0x02, 0x32, 0x43, 0x46, 0xFE };
    static const uint8_t g_o[] = { 0x12, 0x32, 0x43, 0x45, 0x36, 0x16, 0x05, 0x03, 0x12, 0xFE };
    static const uint8_t g_p[] = { 0x07, 0x02, 0x32, 0x43, 0x45, 0x36, 0x06, 0xFE };
    static const uint8_t g_r[] = { 0x06, 0x02, 0xFF, 0x03, 0x12, 0x32, 0x43, 0xFE };
    static const uint8_t g_s[] = { 0x42, 0x12, 0x03, 0x14, 0x34, 0x45, 0x36, 0x06, 0xFE };
    static const uint8_t g_t[] = { 0x20, 0x25, 0x36, 0xFF, 0x12, 0x32, 0xFE };
    static const uint8_t g_u[] = { 0x02, 0x05, 0x16, 0x36, 0x45, 0x42, 0x46, 0xFE };

    switch (c) {
    case '0': return g_0; case '1': return g_1; case '2': return g_2;
    case '3': return g_3; case '4': return g_4; case '5': return g_5;
    case '6': return g_6; case '7': return g_7; case '8': return g_8;
    case '9': return g_9;
    case 'A': return g_A; case 'B': return g_B; case 'C': return g_C;
    case 'D': return g_D; case 'E': return g_E; case 'I': return g_I;
    case 'K': return g_K; case 'L': return g_L; case 'N': return g_N;
    case 'O': return g_O; case 'P': return g_P; case 'R': return g_R;
    case 'S': return g_S; case 'T': return g_T; case 'U': return g_U;
    case 'V': return g_V;
    case 'c': return g_c; case 'e': return g_e; case 'i': return g_i;
    case 'k': return g_k; case 'l': return g_l; case 'm': return g_m;
    case 'n': return g_n; case 'o': return g_o; case 'p': return g_p;
    case 'r': return g_r; case 's': return g_s; case 't': return g_t;
    case 'u': return g_u;
    default:  return 0;
    }
}

/* Draw 2D vector string at (x, y) in sixteenths; if vertical != 0, runs bottom-to-top (-Y). */
static void v2_text(int16_t x, int16_t y, int16_t sx, int16_t sy, uint8_t vertical, const char *s)
{
    int16_t cx = x, cy = y;
    while (*s) {
        const uint8_t *g = glyph_strokes(*s++);
        if (g) {
            uint8_t pen_down = 0;
            while (*g != 0xFE) {
                if (*g == 0xFF) {
                    pen_down = 0;
                } else {
                    int16_t gx = (*g >> 4) & 0x0F;
                    int16_t gy = *g & 0x0F;
                    int16_t px, py;
                    if (!vertical) {
                        px = cx + gx * sx;
                        py = cy + gy * sy;
                    } else {
                        /* rotated 90 deg CCW: glyph +x goes up (-y), glyph +y goes right (+x) */
                        px = cx + gy * sy;
                        py = cy - gx * sx;
                    }
                    if (!pen_down) {
                        vec_move(px, py);
                        pen_down = 1;
                    } else {
                        vec_line(px, py);
                    }
                }
                g++;
            }
        }
        if (!vertical)
            cx += 6 * sx;
        else
            cy -= 6 * sx;
    }
}

/* Draw 3D vector string lying in the floor plane (Y = y_plane).
 * dir = 0: text runs along +X, glyph height along -Z (for front "Price per Unit" axis)
 * dir = 1: text runs along +Z, glyph height along +X (for right "Volume" axis) */
static void v3_floor_text(int16_t x, int16_t y_plane, int16_t z, int16_t sx, int16_t sy, uint8_t dir, const char *s)
{
    int16_t cx = x, cz = z;
    while (*s) {
        const uint8_t *g = glyph_strokes(*s++);
        if (g) {
            uint8_t pen_down = 0;
            while (*g != 0xFE) {
                if (*g == 0xFF) {
                    pen_down = 0;
                } else {
                    int16_t gx = (*g >> 4) & 0x0F;
                    int16_t gy = *g & 0x0F;
                    int16_t px, pz;
                    if (dir == 0) {
                        px = cx + gx * sx;
                        pz = cz - gy * sy;
                    } else {
                        px = cx + gy * sy;
                        pz = cz + gx * sx;
                    }
                    if (!pen_down) {
                        v3_move(px, y_plane, pz);
                        pen_down = 1;
                    } else {
                        v3_line(px, y_plane, pz);
                    }
                }
                g++;
            }
        }
        if (dir == 0)
            cx += 6 * sx;
        else
            cz += 6 * sx;
    }
}

/* --- Terminal text (glass + Surface titles) --- */

static void put_at(uint8_t col, uint8_t row, uint8_t fg, const char *s)
{
    term_goto(col, row);
    term_color(fg, 0);
    term_puts(s);
}

static void setup_terminal(void)
{
    /* Set palette entry 10 to classic bright P31 green phosphor, 2 to medium green, 8 to dim green */
    static const uint8_t pal_bright[3] = { 75, 255, 135 };
    static const uint8_t pal_med[3]    = { 45, 210, 100 };
    static const uint8_t pal_dim[3]    = { 25, 130,  60 };
    term_palette_set(10, pal_bright, 1);
    term_palette_set(2,  pal_med,    1);
    term_palette_set(8,  pal_dim,    1);

    term_cmd(TERM_CURSOR_OFF);
    term_color(10, 0);
    term_cmd(TERM_CLEAR);

    /* Top-left corner on the glass */
    put_at(1, 0, 10, "isco27");

    /* Left wall Surface (cols 0..27, rows 2..12): title at top */
    put_at(5, 2, 10, "16 Map Projections");

    /* Back wall Surface (cols 30..78, rows 2..12): title + x-axis caption */
    put_at(36, 2, 10, "Spline Interpolation and Shaded Bars");
    put_at(43, 12, 10, "Log, Linear or Polar Axes");
}

/* --- 2D Vector Panel 1: Orthographic Globe (inside MAP_X..MAP_X+MAP_W, MAP_Y..MAP_Y+MAP_H) --- */

/* Project (lat, lon) in degrees onto orthographic sphere centered at (cx, cy) with radius R (in sixteenths).
 * Center of view: lat0 = 18 deg N, lon0 = -85 deg W (Americas).
 * Returns 1 if visible (front hemisphere), 0 if behind. */
static uint8_t globe_proj(int32_t lat, int32_t lon, int32_t lon_off,
                          int32_t cx, int32_t cy, int32_t R, int16_t *ox, int16_t *oy)
{
    int32_t lat0 = 18;
    int32_t dlon = lon - (-85 + lon_off);

    int32_t slat = isin_deg(lat), clat = icos_deg(lat);
    int32_t slat0 = isin_deg(lat0), clat0 = icos_deg(lat0);
    int32_t sdlon = isin_deg(dlon), cdlon = icos_deg(dlon);

    /* cos(c) = sin(lat0)*sin(lat) + cos(lat0)*cos(lat)*cos(dlon) (scaled by 1024) */
    int32_t cosc = (slat0 * slat) / 1024 + (((clat0 * clat) / 1024) * cdlon) / 1024;
    if (cosc < -10)
        return 0;

    int32_t x = (clat * sdlon) / 1024;
    int32_t y = (clat0 * slat) / 1024 - (((slat0 * clat) / 1024) * cdlon) / 1024;

    *ox = (int16_t)(cx + (x * R) / 1024);
    *oy = (int16_t)(cy - (y * R) / 1024);
    return 1;
}

static void draw_globe_polyline(const int16_t (*pts)[2], uint8_t n, int32_t lon_off,
                                int32_t cx, int32_t cy, int32_t R)
{
    uint8_t pen = 0;
    for (uint8_t i = 0; i < n; i++) {
        int16_t px, py;
        if (globe_proj(pts[i][0], pts[i][1], lon_off, cx, cy, R, &px, &py)) {
            if (!pen) {
                vec_move(px, py);
                pen = 1;
            } else {
                vec_line(px, py);
            }
        } else {
            pen = 0;
        }
    }
}

/* Marker: small square with a triangle inside (iconic DISSPLA map markers) */
static void draw_map_marker(int16_t x, int16_t y, int16_t s)
{
    vec_move(x - s, y - s);
    vec_line(x + s, y - s);
    vec_line(x + s, y + s);
    vec_line(x - s, y + s);
    vec_line(x - s, y - s);
    /* inner triangle */
    vec_move(x, y - s + 24);
    vec_line(x + s - 24, y + s - 24);
    vec_line(x - s + 24, y + s - 24);
    vec_line(x, y - s + 24);
}

static void draw_map_panel_2d(int32_t lon_off)
{
    /* Recessed shadow-box frame inside the left wall panel */
    int16_t x0 = (MAP_X + 18) * U, x1 = (MAP_X + MAP_W - 18) * U;
    int16_t y0 = (MAP_Y + 26) * U, y1 = (MAP_Y + MAP_H - 12) * U;
    int16_t ix0 = x0 + 14 * U, ix1 = x1 - 14 * U;
    int16_t iy0 = y0 + 10 * U, iy1 = y1 - 10 * U;

    vec_colour(55, 240, 120, 255);
    vec_width(12);
    /* Outer box */
    vec_move(x0, y0); vec_line(x1, y0); vec_line(x1, y1); vec_line(x0, y1); vec_line(x0, y0);
    /* Inner box */
    vec_width(10);
    vec_move(ix0, iy0); vec_line(ix1, iy0); vec_line(ix1, iy1); vec_line(ix0, iy1); vec_line(ix0, iy0);
    /* Bevel corners */
    vec_move(x0, y0); vec_line(ix0, iy0);
    vec_move(x1, y0); vec_line(ix1, iy0);
    vec_move(x1, y1); vec_line(ix1, iy1);
    vec_move(x0, y1); vec_line(ix0, iy1);

    /* Hatching along right and bottom inner bevels (matches reference image) */
    vec_colour(35, 185, 85, 255);
    vec_width(8);
    for (int16_t k = 1; k <= 12; k++) {
        int16_t t = iy0 + (int32_t)(iy1 - iy0) * k / 13;
        int16_t to = y0 + (int32_t)(y1 - y0) * k / 13;
        vec_move(ix1, t); vec_line(x1, to);
    }
    for (int16_t k = 1; k <= 16; k++) {
        int16_t t = ix0 + (int32_t)(ix1 - ix0) * k / 17;
        int16_t to = x0 + (int32_t)(x1 - x0) * k / 17;
        vec_move(t, iy1); vec_line(to, y1);
    }

    /* Orthographic globe */
    int32_t cx = (ix0 + ix1) / 2;
    int32_t cy = (iy0 + iy1) / 2;
    int32_t R = 58 * U;

    vec_colour(65, 255, 135, 255);
    vec_width(14);
    vec_move((int16_t)cx, (int16_t)cy);
    vec_circle((uint16_t)R);

    /* Latitude parallels & longitude meridians */
    vec_colour(35, 185, 90, 255);
    vec_width(8);
    for (int32_t lat = -60; lat <= 60; lat += 30) {
        uint8_t pen = 0;
        for (int32_t lon = -180; lon <= 180; lon += 15) {
            int16_t px, py;
            if (globe_proj(lat, lon, lon_off, cx, cy, R, &px, &py)) {
                if (!pen) { vec_move(px, py); pen = 1; }
                else vec_line(px, py);
            } else {
                pen = 0;
            }
        }
    }
    for (int32_t lon = -180; lon < 180; lon += 30) {
        uint8_t pen = 0;
        for (int32_t lat = -85; lat <= 85; lat += 10) {
            int16_t px, py;
            if (globe_proj(lat, lon, lon_off, cx, cy, R, &px, &py)) {
                if (!pen) { vec_move(px, py); pen = 1; }
                else vec_line(px, py);
            } else {
                pen = 0;
            }
        }
    }

    /* Stylized continents (lat, lon) in degrees: North America, Greenland, South America */
    static const int16_t north_america[][2] = {
        { 70, -162 }, { 71, -135 }, { 68, -110 }, { 62, -94 }, { 55, -82 },
        { 60, -78 }, { 62, -65 }, { 52, -56 }, { 45, -62 }, { 40, -73 },
        { 34, -77 }, { 25, -81 }, { 30, -85 }, { 29, -95 }, { 22, -98 },
        { 18, -94 }, { 21, -87 }, { 15, -84 }, {  9, -79 }, {  8, -83 },
        { 15, -93 }, { 20, -105 }, { 28, -111 }, { 23, -110 }, { 32, -117 },
        { 40, -124 }, { 49, -125 }, { 58, -136 }, { 61, -150 }, { 55, -162 },
        { 64, -166 }, { 70, -162 }
    };
    static const int16_t south_america[][2] = {
        {  9, -79 }, { 11, -72 }, { 10, -62 }, {  5, -52 }, {  0, -49 },
        { -6, -35 }, { -15, -39 }, { -23, -43 }, { -34, -53 }, { -42, -64 },
        { -54, -68 }, { -52, -74 }, { -40, -74 }, { -18, -71 }, { -5, -81 },
        {  3, -78 }, {  9, -79 }
    };
    static const int16_t greenland[][2] = {
        { 60, -44 }, { 68, -53 }, { 77, -68 }, { 82, -35 }, { 72, -22 }, { 60, -44 }
    };
    static const int16_t cuba[][2] = {
        { 22, -84 }, { 23, -80 }, { 20, -74 }, { 20, -78 }, { 22, -84 }
    };

    vec_colour(85, 255, 150, 255);
    vec_width(12);
    draw_globe_polyline(north_america, sizeof(north_america) / sizeof(north_america[0]), lon_off, cx, cy, R);
    draw_globe_polyline(south_america, sizeof(south_america) / sizeof(south_america[0]), lon_off, cx, cy, R);
    draw_globe_polyline(greenland, sizeof(greenland) / sizeof(greenland[0]), lon_off, cx, cy, R);
    draw_globe_polyline(cuba, sizeof(cuba) / sizeof(cuba[0]), lon_off, cx, cy, R);

    /* 4 iconic square+triangle markers on the Americas */
    static const int8_t markers[4][2] = {
        { 38, -112 }, { 34, -88 }, { -4, -76 }, { -18, -56 }
    };
    vec_colour(110, 255, 170, 255);
    vec_width(12);
    for (uint8_t i = 0; i < 4; i++) {
        int16_t px, py;
        if (globe_proj(markers[i][0], markers[i][1], lon_off, cx, cy, R, &px, &py))
            draw_map_marker(px, py, 7 * U);
    }
}

/* --- 2D Vector Panel 2: Spline Interpolation & Shaded Bars --- */

static void draw_chart_panel_2d(void)
{
    /* Chart box inside CHART_X..CHART_X+CHART_W, CHART_Y..CHART_Y+CHART_H */
    int16_t gx0 = (CHART_X + 46) * U;
    int16_t gx1 = (CHART_X + CHART_W - 14) * U;
    int16_t gy0 = (CHART_Y + 24) * U;  /* top: value 25 */
    int16_t gy1 = (CHART_Y + 122) * U; /* bottom: value 0 */

    /* Outer chart frame */
    vec_colour(70, 255, 135, 255);
    vec_width(14);
    vec_move(gx0, gy0); vec_line(gx1, gy0); vec_line(gx1, gy1); vec_line(gx0, gy1); vec_line(gx0, gy0);

    /* Vertical Y-axis label "Broken Lines" */
    vec_colour(60, 240, 120, 255);
    vec_width(10);
    v2_text((CHART_X + 12) * U, (CHART_Y + 122) * U, 18, 16, 1, "Broken Lines");

    /* Y-axis ticks & numeric labels 0..25 + horizontal dotted gridlines */
    static const char *const ylabels[6] = { "0", "5", "10", "15", "20", "25" };
    for (int16_t i = 0; i <= 5; i++) {
        int16_t y = gy1 - (int32_t)(gy1 - gy0) * i / 5;
        vec_colour(65, 255, 135, 255);
        vec_width(10);
        vec_move(gx0 - 4 * U, y);
        vec_line(gx0, y);
        /* Label */
        int16_t lx = (i < 2) ? (gx0 - 14 * U) : (gx0 - 20 * U);
        v2_text(lx, y - 3 * U, 14, 14, 0, ylabels[i]);

        /* Horizontal dotted gridline across chart */
        if (i > 0 && i < 5) {
            vec_colour(30, 165, 75, 255);
            vec_width(8);
            for (int16_t x = gx0 + 6 * U; x < gx1 - 4 * U; x += 10 * U) {
                vec_move(x, y);
                vec_line(x + 2 * U, y);
            }
        }
    }

    /* X-axis ticks and labels: 2000, 10000, 100000 */
    static const struct { int16_t frac; const char *lbl; } xticks[3] = {
        { 0, "2000" }, { 34, "10000" }, { 70, "100000" }
    };
    vec_colour(65, 255, 135, 255);
    vec_width(10);
    for (uint8_t i = 0; i < 3; i++) {
        int16_t x = gx0 + (int32_t)(gx1 - gx0) * xticks[i].frac / 100;
        vec_move(x, gy1); vec_line(x, gy1 + 4 * U);
        v2_text(x - 10 * U, gy1 + 6 * U, 13, 13, 0, xticks[i].lbl);
    }

    /* 10 Shaded/Stippled Bars */
    static const uint8_t bar_h[10] = { 4, 19, 14, 12, 11, 9, 10, 16, 13, 7 };
    int16_t chart_w = gx1 - gx0;
    int16_t chart_h = gy1 - gy0;
    int16_t slot_w = chart_w / 10;
    int16_t bar_w = slot_w * 58 / 100;

    for (uint8_t i = 0; i < 10; i++) {
        int16_t bx0 = gx0 + slot_w * i + (slot_w - bar_w) / 2;
        int16_t bx1 = bx0 + bar_w;
        int16_t by0 = gy1 - (int32_t)chart_h * bar_h[i] / 25;

        /* Bar outline */
        vec_colour(45, 210, 105, 255);
        vec_width(9);
        vec_move(bx0, gy1); vec_line(bx0, by0); vec_line(bx1, by0); vec_line(bx1, gy1);

        /* Stipple / diagonal shading inside bar */
        vec_colour(35, 180, 85, 255);
        vec_width(8);
        uint32_t seed = 0x12345u + i * 7919u;
        for (int16_t sy = by0 + 4 * U; sy < gy1 - 2 * U; sy += 6 * U) {
            for (int16_t sx = bx0 + 3 * U; sx < bx1 - 2 * U; sx += 5 * U) {
                seed = seed * 1664525u + 1013904223u;
                int16_t jx = (int16_t)((seed >> 24) & 3) * 6 - 9;
                int16_t jy = (int16_t)((seed >> 20) & 3) * 6 - 9;
                vec_move(sx + jx, sy + jy);
                vec_line(sx + jx + 12, sy + jy + 6);
            }
        }
    }

    /* Smooth Spline Curve + Square Data-Point Markers */
    /* Control points (x in 0..1000, y in 0..250 tenths) */
    static const int16_t sp_x[8] = {  15,  70, 145, 310, 520, 740, 875, 955 };
    static const int16_t sp_y[8] = {  50, 200, 232, 195, 175, 192, 165,  62 };

    /* Catmull-Rom / quadratic-ish smooth interpolation between control points */
    vec_colour(105, 255, 165, 255);
    vec_width(14);
    for (int i = 0; i < 7; i++) {
        int i0 = i > 0 ? i - 1 : 0;
        int i1 = i;
        int i2 = i + 1;
        int i3 = i + 2 < 8 ? i + 2 : 7;

        for (int s = 0; s <= 6; s++) {
            if (i > 0 && s == 0)
                continue;
            /* t in 0..6, scaled to 0..256 */
            int32_t t = (s * 256) / 6;
            int32_t t2 = (t * t) / 256;
            int32_t t3 = (t2 * t) / 256;

            /* Catmull-Rom basis * 512 */
            int32_t b0 = -t + 2 * t2 - t3;
            int32_t b1 = 512 - 5 * t2 + 3 * t3;
            int32_t b2 = t + 4 * t2 - 3 * t3;
            int32_t b3 = -t2 + t3;

            int32_t px = (b0 * sp_x[i0] + b1 * sp_x[i1] + b2 * sp_x[i2] + b3 * sp_x[i3]) / 512;
            int32_t py = (b0 * sp_y[i0] + b1 * sp_y[i1] + b2 * sp_y[i2] + b3 * sp_y[i3]) / 512;

            int16_t sx = (int16_t)(gx0 + (int32_t)chart_w * px / 1000);
            int16_t sy = (int16_t)(gy1 - (int32_t)chart_h * py / 250);
            if (i == 0 && s == 0)
                vec_move(sx, sy);
            else
                vec_line(sx, sy);
        }
    }

    /* Square markers at each control point */
    vec_colour(120, 255, 175, 255);
    vec_width(12);
    for (int i = 0; i < 8; i++) {
        int16_t sx = (int16_t)(gx0 + (int32_t)chart_w * sp_x[i] / 1000);
        int16_t sy = (int16_t)(gy1 - (int32_t)chart_h * sp_y[i] / 250);
        int16_t r = 3 * U;
        vec_move(sx - r, sy - r);
        vec_line(sx + r, sy - r);
        vec_line(sx + r, sy + r);
        vec_line(sx - r, sy + r);
        vec_line(sx - r, sy - r);
    }
}

static void submit_2d(int32_t lon_off)
{
    vec_begin(v2_list, sizeof(v2_list));
    draw_map_panel_2d(lon_off);
    draw_chart_panel_2d();
    vec_end();
    vec_submit_list(v2_list);
}

/* --- 3D Terrain Heightfield --- */

/* Smooth bump: peak * max(0, 1 - d2/r2)^2 */
static int32_t bump(int32_t dx, int32_t dz, int32_t r2, int32_t h)
{
    int32_t d2 = dx * dx + dz * dz;
    if (d2 >= r2)
        return 0;
    int32_t t = 256 - (d2 * 256) / r2;
    return (h * ((t * t) / 256)) / 256;
}

static void build_terrain(void)
{
    for (int j = 0; j <= GZ; j++) {
        /* z in 0..100 (0 = front, 100 = back) */
        int32_t zv = j * 100 / GZ;
        for (int i = 0; i <= GX; i++) {
            /* x in 0..100 (0 = left, 100 = right) */
            int32_t xv = i * 100 / GX;

            /* Main prominent ridge/plateau on right-middle (matches DISSPLA peak) */
            int32_t h = 0;
            h += bump(xv - 60, zv - 55, 850, 44 * U);
            h += bump(xv - 72, zv - 46, 700, 42 * U);
            h += bump(xv - 82, zv - 36, 550, 24 * U);
            /* Gentle swell on left-back */
            h += bump(xv - 26, zv - 58, 1200, 12 * U);
            /* Valley / trough in front-middle-left */
            h -= bump(xv - 44, zv - 30, 750, 24 * U);
            /* Secondary small dip front-left */
            h -= bump(xv - 20, zv - 28, 550, 10 * U);

            /* Taper smoothly to 0 along the back/left/right borders so it joins the walls cleanly */
            if (i == 0 || i == GX || j == 0 || j == GZ)
                h = h / 4;

            /* Clamp plateau top slightly for that flat-topped DISSPLA ridge look */
            if (h > 42 * U)
                h = 42 * U + (h - 42 * U) / 3;

            /* Remember Y is down, so positive height goes UP (-Y) */
            terrain_y[j][i] = (int16_t)(Y_FLOOR * U - h);
        }
    }
}

/* --- 3D Extruded Hatched Wall Frames --- */

static void draw_wall_frames(void)
{
    int16_t x0 = FLOOR_X0 * U, x1 = FLOOR_X1 * U;
    int16_t z0 = FLOOR_Z0 * U, z1 = FLOOR_Z1 * U;
    int16_t yt = Y_TOP * U, yb = Y_FLOOR * U;
    int16_t th = 16 * U; /* wall thickness */

    v3_colour(65, 255, 135, 255);
    v3_width(14);

    /* Left wall inner face perimeter (x = x0) */
    v3_move(x0, yt, z0); v3_line(x0, yt, z1); v3_line(x0, yb, z1); v3_line(x0, yb, z0); v3_line(x0, yt, z0);
    /* Left wall outer rim (x = x0 - th) */
    v3_move(x0 - th, yt, z0); v3_line(x0 - th, yt, z1 + th);
    v3_move(x0 - th, yb, z0); v3_line(x0 - th, yt, z0);
    v3_move(x0 - th, yb, z0); v3_line(x0, yb, z0);
    v3_move(x0 - th, yt, z0); v3_line(x0, yt, z0);
    v3_move(x0 - th, yt, z1 + th); v3_line(x0, yt, z1);

    /* Back wall inner face perimeter (z = z1) */
    v3_move(x0, yt, z1); v3_line(x1, yt, z1); v3_line(x1, yb, z1); v3_line(x0, yb, z1);
    /* Back wall outer rim (z = z1 + th) */
    v3_move(x0 - th, yt, z1 + th); v3_line(x1 + th, yt, z1 + th);
    v3_line(x1 + th, yb, z1 + th);
    v3_line(x1, yb, z1);
    v3_move(x1, yt, z1); v3_line(x1 + th, yt, z1 + th);

    /* Hatching lines on the extruded rims (classic DISSPLA architectural touch) */
    v3_colour(40, 195, 95, 255);
    v3_width(9);

    /* Left wall front-edge vertical strip hatching */
    for (int k = 1; k < 14; k++) {
        int16_t y = yt + (int32_t)(yb - yt) * k / 14;
        v3_move(x0 - th, y, z0);
        v3_line(x0, y, z0);
    }
    /* Left wall top strip hatching */
    for (int k = 1; k < 12; k++) {
        int16_t z = z0 + (int32_t)(z1 - z0) * k / 12;
        v3_move(x0 - th, yt, z);
        v3_line(x0, yt, z);
    }
    /* Back wall top strip hatching */
    for (int k = 1; k < 18; k++) {
        int16_t x = x0 + (int32_t)(x1 - x0) * k / 18;
        v3_move(x, yt, z1);
        v3_line(x, yt, z1 + th);
    }
    /* Back wall right-edge vertical strip hatching */
    for (int k = 1; k < 14; k++) {
        int16_t y = yt + (int32_t)(yb - yt) * k / 14;
        v3_move(x1, y, z1);
        v3_line(x1 + th, y, z1 + th);
    }
}

/* --- 3D Floor Axis Labels --- */

static void draw_floor_axes(void)
{
    int16_t x0 = FLOOR_X0 * U, x1 = FLOOR_X1 * U;
    int16_t z0 = FLOOR_Z0 * U, z1 = FLOOR_Z1 * U;
    int16_t yf = Y_FLOOR * U;

    v3_colour(65, 255, 135, 255);
    v3_width(12);

    /* Front axis (Price per Unit): ticks at 25, 50, 75, 100 */
    static const char *const plbl[4] = { "25", "50", "75", "100" };
    for (int k = 1; k <= 4; k++) {
        int16_t x = x0 + (int32_t)(x1 - x0) * k / 4;
        v3_move(x, yf, z0);
        v3_line(x, yf, z0 - 8 * U);
        v3_floor_text(x - 10 * U, yf, z0 - 14 * U, 34, 34, 0, plbl[k - 1]);
    }
    v3_width(14);
    v3_floor_text(x0 + 18 * U,  yf, z0 - 38 * U, 44, 44, 0, "Price");
    v3_floor_text(x0 + 150 * U, yf, z0 - 38 * U, 44, 44, 0, "per Unit");

    /* Right axis (Volume): ticks at 20, 40, 60, 80, 100 */
    static const char *const vlbl[5] = { "20", "40", "60", "80", "100" };
    v3_width(12);
    for (int k = 1; k <= 5; k++) {
        int16_t z = z0 + (int32_t)(z1 - z0) * k / 5;
        v3_move(x1, yf, z);
        v3_line(x1 + 8 * U, yf, z);
        v3_floor_text(x1 + 14 * U, yf, z - 8 * U, 32, 32, 1, vlbl[k - 1]);
    }
    v3_width(15);
    v3_floor_text(x1 + 44 * U, yf, z0 + 26 * U, 48, 44, 1, "Volume");
}

/* --- Foreground 2D Overlay Plaque ("DISSPLA") --- */

/* Stylized italic serif vector lettering for "DISSPLA" at z = -4 (just in front of glass) */
static void draw_disspla_plaque(void)
{
    int16_t px0 = 72 * U, px1 = 294 * U;
    int16_t py0 = 362 * U, py1 = 424 * U;
    int16_t pz  = -4 * U;

    /* Opaque occluding face behind the plaque so it cleanly covers "50" / "per" behind it */
    int16_t c[4][3] = {
        { px0, py0, pz + 4 }, { px1, py0, pz + 4 }, { px1, py1, pz + 4 }, { px0, py1, pz + 4 }
    };
    v3_face4(c[0], c[1], c[2], c[3]);

    /* Outer border */
    v3_colour(75, 255, 140, 255);
    v3_width(14);
    v3_move(px0, py0, pz);
    v3_line(px1, py0, pz);
    v3_line(px1, py1, pz);
    v3_line(px0, py1, pz);
    v3_line(px0, py0, pz);

    /* Italic "DISSPLA" letters: sheared right at top for classic italic serif look */
    static const char title[] = "DISSPLA";
    int16_t sx = 68, sy = 96;
    int16_t start_x = px0 + 18 * U;
    int16_t start_y = py0 + 13 * U;

    v3_colour(105, 255, 165, 255);
    v3_width(16);
    for (int i = 0; title[i]; i++) {
        const uint8_t *g = glyph_strokes(title[i]);
        int16_t cx = start_x + i * 28 * U;
        if (g) {
            uint8_t pen = 0;
            while (*g != 0xFE) {
                if (*g == 0xFF) {
                    pen = 0;
                } else {
                    int16_t gx = (*g >> 4) & 0x0F;
                    int16_t gy = *g & 0x0F;
                    /* Italic slant: top (gy=0) shifted right, bottom (gy=6) shifted left */
                    int16_t slant = (6 - gy) * 18;
                    int16_t lx = cx + gx * sx + slant;
                    int16_t ly = start_y + gy * sy;
                    if (!pen) {
                        v3_move(lx, ly, pz);
                        pen = 1;
                    } else {
                        v3_line(lx, ly, pz);
                    }
                }
                g++;
            }
        }
    }
}

/* --- Complete 3D Frame --- */

static void draw_3d(void)
{
    v3_begin(v3_list, sizeof(v3_list));

    v3_push();
    v3_translate(310 * U, 232 * U, 165 * U);
    v3_scale(342); /* keep entire diorama + floor labels behind glass z = 0 */
    v3_rotate(V3_AXIS_X, pitch);
    v3_rotate(V3_AXIS_Y, yaw);

    /* 1. Left Wall Surface (Map Projections) */
    v3_push();
    v3_translate(FLOOR_X0 * U, ((Y_TOP + Y_FLOOR) / 2) * U, 0);
    v3_rotate(V3_AXIS_Y, (uint16_t)(65536 - 16384)); /* -90 deg: faces +X */
    v3_surface(MAP_X, MAP_Y, MAP_W, MAP_H, 184 * U);
    v3_pop();

    /* 2. Back Wall Surface (Spline & Shaded Bars) */
    v3_push();
    v3_translate(0, ((Y_TOP + Y_FLOOR) / 2) * U, FLOOR_Z1 * U);
    v3_surface(CHART_X, CHART_Y, CHART_W, CHART_H, 322 * U);
    v3_pop();

    /* 3. Extruded 3D Wall Frames & Hatching */
    draw_wall_frames();

    /* 4. 3D Terrain Surface Mesh (faces first for hidden-line removal) */
    if (solid) {
        for (int j = 0; j < GZ; j++) {
            int16_t z0 = FLOOR_Z0 * U + (int32_t)(FLOOR_Z1 - FLOOR_Z0) * U * j / GZ;
            int16_t z1 = FLOOR_Z0 * U + (int32_t)(FLOOR_Z1 - FLOOR_Z0) * U * (j + 1) / GZ;
            for (int i = 0; i < GX; i++) {
                int16_t x0 = FLOOR_X0 * U + (int32_t)(FLOOR_X1 - FLOOR_X0) * U * i / GX;
                int16_t x1 = FLOOR_X0 * U + (int32_t)(FLOOR_X1 - FLOOR_X0) * U * (i + 1) / GX;
                int16_t a[3] = { x0, terrain_y[j][i],         z0 };
                int16_t b[3] = { x1, terrain_y[j][i + 1],     z0 };
                int16_t c[3] = { x1, terrain_y[j + 1][i + 1], z1 };
                int16_t d[3] = { x0, terrain_y[j + 1][i],     z1 };
                v3_face4(a, b, c, d);
            }
        }
    }

    /* Terrain grid lines along X */
    v3_colour(60, 245, 125, 255);
    v3_width(9);
    for (int j = 0; j <= GZ; j++) {
        int16_t z = FLOOR_Z0 * U + (int32_t)(FLOOR_Z1 - FLOOR_Z0) * U * j / GZ;
        for (int i = 0; i <= GX; i++) {
            int16_t x = FLOOR_X0 * U + (int32_t)(FLOOR_X1 - FLOOR_X0) * U * i / GX;
            if (i == 0)
                v3_move(x, terrain_y[j][i], z);
            else
                v3_line(x, terrain_y[j][i], z);
        }
    }
    /* Terrain grid lines along Z */
    for (int i = 0; i <= GX; i++) {
        int16_t x = FLOOR_X0 * U + (int32_t)(FLOOR_X1 - FLOOR_X0) * U * i / GX;
        for (int j = 0; j <= GZ; j++) {
            int16_t z = FLOOR_Z0 * U + (int32_t)(FLOOR_Z1 - FLOOR_Z0) * U * j / GZ;
            if (j == 0)
                v3_move(x, terrain_y[j][i], z);
            else
                v3_line(x, terrain_y[j][i], z);
        }
    }

    /* 5. 3D Floor Axis Labels */
    draw_floor_axes();

    v3_pop();

    /* 6. Foreground DISSPLA Plaque on the glass */
    draw_disspla_plaque();

    v3_end();
    v3_submit_list(v3_list);
}

static void handle_input(void)
{
    terse_event ev;
    while (terse_event_pop(&ev) != EV_NONE) {
        if (ev.type != EV_KEY_DOWN && ev.type != EV_KEY_UP)
            continue;
        uint8_t down = (ev.type == EV_KEY_DOWN);
        switch (ev.a) {
        case KEY_LEFT:  key_left  = down; break;
        case KEY_RIGHT: key_right = down; break;
        case KEY_UP:    key_up    = down; break;
        case KEY_DOWN:  key_down  = down; break;
        }
        if (!down)
            continue;
        if (ev.a == KEY_P) {
            phosphor ^= 1;
            v3_style(phosphor ? VEC_STYLE_PHOSPHOR : VEC_STYLE_CLEAN);
        } else if (ev.a == KEY_H) {
            solid ^= 1;
        } else if (ev.a == KEY_A) {
            animate ^= 1;
        } else if (ev.a == KEY_R) {
            yaw = DEFAULT_YAW;
            pitch = DEFAULT_PITCH;
            animate = 0;
        }
    }
}

void main(void)
{
    v3_style(VEC_STYLE_PHOSPHOR);
    v3_persistence(40);
    setup_terminal();
    build_terrain();
    submit_2d(0);
    draw_3d();

    for (;;) {
        uint8_t dt = terse_wait_frame();
        handle_input();

        uint8_t moved = 0;
        if (key_left)  { yaw -= 200 * dt; moved = 1; }
        if (key_right) { yaw += 200 * dt; moved = 1; }
        if (key_up)    { pitch -= 200 * dt; moved = 1; }
        if (key_down)  { pitch += 200 * dt; moved = 1; }

        if (animate) {
            frame_t += dt;
            /* Gentle globe rotation when animated */
            if ((frame_t % 4) == 0)
                submit_2d((int32_t)(frame_t / 2));
            moved = 1;
        }

        if (moved || !animate)
            draw_3d();
    }
}
