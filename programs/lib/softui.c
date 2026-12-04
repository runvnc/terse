/* softui.c: reusable tactile Soft-UI controls for Terse. */

#include <stdint.h>
#include "terse.h"
#include "softui.h"

static uint8_t sui_dark = 0;

static void apply_palette(void)
{
    static const uint8_t pal_light[6][3] = {
        { SUI_BG_R,  SUI_BG_G,  SUI_BG_B  }, /* 0: classic CDE cool slate grey */
        { SUI_INK_R, SUI_INK_G, SUI_INK_B }, /* 1: crisp Unix charcoal ink */
        { 248, 250, 252 },                   /* 2: bright white on CDE accent */
        {  72,  78,  88 },                   /* 3: muted secondary text */
        { SUI_ACC_R, SUI_ACC_G, SUI_ACC_B }, /* 4: CDE steel-teal blue */
        { 176,  52,  52 },                   /* 5: Motif error crimson */
    };
    static const uint8_t pal_dark[6][3] = {
        {  42,  46,  54 }, /* 0: dark CDE workstation charcoal */
        { 226, 232, 240 }, /* 1: crisp off-white ink */
        { 248, 250, 254 }, /* 2: bright white on accent */
        { 140, 150, 166 }, /* 3: muted slate text */
        {  76, 136, 178 }, /* 4: luminous CDE steel-teal */
        { 226,  98,  98 }, /* 5: soft crimson */
    };
    term_palette_set(0, sui_dark ? pal_dark : pal_light, 6);
}

void sui_init_palette(void)
{
    sui_dark = 0;
    apply_palette();
    term_cmd(TERM_CURSOR_OFF);
    term_color(SUI_PAL_INK, SUI_PAL_BG);
    term_cmd(TERM_CLEAR);
}

void sui_set_dark(uint8_t dark)
{
    sui_dark = dark ? 1 : 0;
    apply_palette();
}

uint8_t sui_is_dark(void) { return sui_dark; }

void sui_bg_rgb(uint8_t out[3])
{
    if (sui_dark) { out[0] = 42; out[1] = 46; out[2] = 54; }
    else          { out[0] = SUI_BG_R; out[1] = SUI_BG_G; out[2] = SUI_BG_B; }
}

uint8_t sui_in_rect(sui_rect r, uint16_t px, uint16_t py)
{
    return px >= r.x && px < r.x + r.w && py >= r.y && py < r.y + r.h;
}

/* 90-degree crisp rectangle fill (CDE / Motif style) */
void sui_fill_pill(int16_t x0, int16_t y0, int16_t x1, int16_t y1, int16_t radius)
{
    (void)radius;
    vec_move(x0 * SUI_U, y0 * SUI_U);
    vec_rect(x1 * SUI_U, y1 * SUI_U);
}

void sui_term_clear_rect(sui_rect r, uint8_t bg)
{
    uint8_t c0 = (uint8_t)(r.x / 8), r0 = (uint8_t)(r.y / 16);
    uint8_t cols = (uint8_t)(r.w / 8), rows = (uint8_t)(r.h / 16);
    for (uint8_t row = 0; row < rows; row++)
        term_fill(c0, r0 + row, cols, ' ', SUI_PAL_INK, bg);
}

void sui_term_put(uint8_t col, uint8_t row, uint8_t fg, uint8_t bg, const char *s)
{
    term_goto(col, row);
    term_color(fg, bg);
    term_puts(s);
}

static uint16_t slen(const char *s)
{
    uint16_t n = 0;
    while (s[n]) n++;
    return n;
}

void sui_term_center(sui_rect r, uint8_t fg, uint8_t bg, const char *s)
{
    uint16_t n = slen(s);
    int16_t px = (int16_t)(r.x + r.w / 2) - (int16_t)(n * 4);
    int16_t col = (px + 4) / 8;
    if (col < 0) col = 0;
    uint8_t row = (uint8_t)((r.y + r.h / 2 >= 8 ? r.y + r.h / 2 - 8 : 0) / 16);
    sui_term_put((uint8_t)col, row, fg, bg, s);
}

/* Perspective-compensated 3D point (input x, y in sixteenths, z in screen units) */
static void p3_at(int16_t out[3], int32_t xu, int32_t yu, int16_t z)
{
    int32_t s = 960 + (int32_t)z;
    out[0] = (int16_t)(320 * SUI_U + ((xu - 320 * SUI_U) * s) / 960);
    out[1] = (int16_t)(240 * SUI_U + ((yu - 240 * SUI_U) * s) / 960);
    out[2] = (int16_t)(z * SUI_U);
}

/* Sharp 90-degree CDE / Motif bevelled 3D box (5 v3_face4 quads: 4 mitered bevels + flat cap) */
void sui_pill_mesh_3d(sui_rect r, int16_t z_base, int16_t z_top, uint16_t radius,
                      uint8_t bevel, uint8_t cr, uint8_t cg, uint8_t cb)
{
    (void)radius;
    int32_t x0 = (int32_t)r.x * SUI_U, y0 = (int32_t)r.y * SUI_U;
    int32_t x1 = (int32_t)(r.x + r.w) * SUI_U, y1 = (int32_t)(r.y + r.h) * SUI_U;
    int32_t bev = (int32_t)bevel * SUI_U;

    int16_t o[4][3], in[4][3];
    p3_at(o[0], x0, y0, z_base);
    p3_at(o[1], x1, y0, z_base);
    p3_at(o[2], x1, y1, z_base);
    p3_at(o[3], x0, y1, z_base);

    p3_at(in[0], x0 + bev, y0 + bev, z_top);
    p3_at(in[1], x1 - bev, y0 + bev, z_top);
    p3_at(in[2], x1 - bev, y1 - bev, z_top);
    p3_at(in[3], x0 + bev, y1 - bev, z_top);

    v3_colour(cr, cg, cb, 255);
    /* Top, right, bottom, left 45-degree mitered CDE bevels */
    v3_face4(o[0], o[1], in[1], in[0]);
    v3_face4(o[1], o[2], in[2], in[1]);
    v3_face4(o[2], o[3], in[3], in[2]);
    v3_face4(o[3], o[0], in[0], in[3]);
    /* Flat front cap */
    v3_face4(in[0], in[1], in[2], in[3]);
}

/* Hollow 4-wall recessed 90-degree 3D frame (no front cap: reveals a v3_surface behind it) */
void sui_well_frame_3d(sui_rect r, int16_t z_outer, int16_t z_inner, uint8_t rim)
{
    int32_t x0 = (int32_t)(r.x - rim) * SUI_U, y0 = (int32_t)(r.y - rim) * SUI_U;
    int32_t x1 = (int32_t)(r.x + r.w + rim) * SUI_U, y1 = (int32_t)(r.y + r.h + rim) * SUI_U;
    int32_t ix0 = (int32_t)r.x * SUI_U, iy0 = (int32_t)r.y * SUI_U;
    int32_t ix1 = (int32_t)(r.x + r.w) * SUI_U, iy1 = (int32_t)(r.y + r.h) * SUI_U;

    int16_t o[4][3], in[4][3];
    p3_at(o[0], x0, y0, z_outer);
    p3_at(o[1], x1, y0, z_outer);
    p3_at(o[2], x1, y1, z_outer);
    p3_at(o[3], x0, y1, z_outer);

    p3_at(in[0], ix0, iy0, z_inner);
    p3_at(in[1], ix1, iy0, z_inner);
    p3_at(in[2], ix1, iy1, z_inner);
    p3_at(in[3], ix0, iy1, z_inner);

    uint8_t c[3];
    if (sui_dark) { c[0] = 52; c[1] = 58; c[2] = 68; }
    else          { c[0] = 186; c[1] = 190; c[2] = 196; }
    v3_colour(c[0], c[1], c[2], 255);
    v3_face4(o[0], o[1], in[1], in[0]);
    v3_face4(o[1], o[2], in[2], in[1]);
    v3_face4(o[2], o[3], in[3], in[2]);
    v3_face4(o[3], o[0], in[0], in[3]);
}

/* Perspective-compensated v3_surface pushed back (z > 0) or forward (z < 0) */
void sui_page_surface_3d(sui_rect r, int16_t z)
{
    int32_t cx = r.x + r.w / 2;
    int32_t cy = r.y + r.h / 2;
    int32_t s = 960 + (int32_t)z;
    int32_t x3 = 320 + ((cx - 320) * s) / 960;
    int32_t y3 = 240 + ((cy - 240) * s) / 960;
    int32_t w3 = ((int32_t)r.w * s) / 960;
    v3_push();
    v3_translate((int16_t)(x3 * SUI_U), (int16_t)(y3 * SUI_U), (int16_t)(z * SUI_U));
    v3_surface(r.x, r.y, r.w, r.h, (uint16_t)(w3 * SUI_U));
    v3_pop();
}

/* Compact 5x7 3D vector stroke font (each 4 chars = segment x0,y0 -> x1,y1 on 0..4 x 0..6) */
static const char *glyph_strokes(char ch)
{
    switch (ch) {
    case 'A': return "06020220204242460444";
    case 'B': return "0006003030414142423303333344444545363606";
    case 'C': return "4130301010010105051616363645";
    case 'D': return "000600303041414545363606";
    case 'E': return "4000000606460333";
    case 'F': return "400000060333";
    case 'G': return "413030101001010505161636364545434323";
    case 'H': return "000640460343";
    case 'I': return "103020261636";
    case 'J': return "10403035352626161605";
    case 'K': return "000640030346";
    case 'L': return "00060646";
    case 'M': return "0600002323404046";
    case 'N': return "060000464640";
    case 'O': return "10303041414545363616160505010110";
    case 'P': return "060000303041414242333303";
    case 'Q': return "103030414145453636161605050101102446";
    case 'R': return "0600003030414142423333032346";
    case 'S': return "41303010100101020213133333444445453636161605";
    case 'T': return "00402026";
    case 'U': return "00050516163636454540";
    case 'V': return "00262640";
    case 'W': return "0006062323464640";
    case 'X': return "00464006";
    case 'Y': return "002340232326";
    case 'Z': return "004040060646";
    case 'a': return "1232324343464414140505161646";
    case 'b': return "00060312123232434345453636161605";
    case 'c': return "4332321212030305051616363645";
    case 'd': return "40464332321212030305051616363645";
    case 'e': return "04444443433232121203030505161636";
    case 'f': return "3020201111160333";
    case 'g': return "4246463737174332321212030305051616363645";
    case 'h': return "00060312123232434346";
    case 'i': return "20212226";
    case 'j': return "3031323636272717";
    case 'k': return "000632041446";
    case 'l': return "2026";
    case 'm': return "0206031212232326233232434346";
    case 'n': return "02060312123232434346";
    case 'o': return "12323243434545363616160505030312";
    case 'p': return "02070312123232434345453636161605";
    case 'q': return "42474332321212030305051616363645";
    case 'r': return "0206031212323243";
    case 's': return "4212120303141434344545363606";
    case 't': return "202525360232";
    case 'u': return "02050516163636454246";
    case 'v': return "02262642";
    case 'w': return "020505161624243636454542";
    case 'x': return "02464206";
    case 'y': return "02264217";
    case 'z': return "024242060646";
    case '0': return "103030414145453636161605050101100541";
    case '1': return "112020261636";
    case '2': return "011010303041414242060646";
    case '3': return "01101030304141424233332333444445453636161605";
    case '4': return "363030040444";
    case '5': return "40000003033333444445453636161605";
    case '6': return "301010010105051616363645454444333303";
    case '7': return "00404016";
    case '8': return "103030414142423333131302020101101304040505161636364545444433";
    case '9': return "45363616424542333313130202010110103030414142";
    case '<': return "31131335";
    case '>': return "11333315";
    case ':': return "22222525";
    case '.': return "2526";
    case '/': return "0640";
    case '-': return "1333";
    case '+': return "21250343";
    case '@': return "342424131322223333344441301001051636";
    case '[': return "301010161636";
    case ']': return "103030363616";
    case '(': return "301212141436";
    case ')': return "103232343416";
    case '%': return "064011123435";
    case '|': return "2026";
    case '?': return "0110103030414142422323242626";
    default:  return 0;
    }
}

void sui_text_3d(int16_t x, int16_t y, int16_t z, uint8_t cr, uint8_t cg, uint8_t cb, const char *s)
{
    v3_colour(cr, cg, cb, 255);
    v3_width(18);
    int32_t cx = (int32_t)x * SUI_U;
    int32_t cy = (int32_t)y * SUI_U;
    for (; *s; s++) {
        const char *g = glyph_strokes(*s);
        if (g) {
            for (; g[0] && g[1] && g[2] && g[3]; g += 4) {
                int16_t a[3], b[3];
                p3_at(a, cx + (g[0] - '0') * 20, cy + (g[1] - '0') * 24, z);
                p3_at(b, cx + (g[2] - '0') * 20, cy + (g[3] - '0') * 24, z);
                v3_move(a[0], a[1], a[2]);
                v3_line(b[0], b[1], b[2]);
            }
        }
        cx += 7 * SUI_U;
    }
}

void sui_text_center_3d(sui_rect r, int16_t z, uint8_t cr, uint8_t cg, uint8_t cb, const char *s)
{
    uint16_t n = slen(s);
    int16_t tw = (int16_t)(n > 0 ? n * 7 - 2 : 0);
    int16_t x = (int16_t)(r.x + ((int16_t)r.w - tw) / 2);
    int16_t y = (int16_t)(r.y + ((int16_t)r.h - 9) / 2);
    sui_text_3d(x, y, z, cr, cg, cb, s);
}

static void sui_neutral_rgb(uint8_t out[3])
{
    if (sui_dark) { out[0] = 62; out[1] = 68; out[2] = 78; }
    else          { out[0] = 196; out[1] = 200; out[2] = 206; }
}

static void sui_accent_rgb(uint8_t out[3])
{
    if (sui_dark) { out[0] = 76; out[1] = 136; out[2] = 178; }
    else          { out[0] = SUI_ACC_R; out[1] = SUI_ACC_G; out[2] = SUI_ACC_B; }
}

static void sui_recess_rgb(uint8_t out[3])
{
    if (sui_dark) { out[0] = 28; out[1] = 32; out[2] = 38; }
    else          { out[0] = 156; out[1] = 160; out[2] = 168; }
}

/* 2D CDE / Motif bevel frame fallback (for non-3d-fill mode) */
static void cde_bevel_2d(int16_t x0, int16_t y0, int16_t x1, int16_t y1, uint8_t recessed)
{
    uint8_t hr = sui_dark ? 96 : 232, hg = sui_dark ? 104 : 236, hb = sui_dark ? 116 : 242;
    uint8_t sr = sui_dark ? 20 : 104, sg = sui_dark ? 22 : 108, sb = sui_dark ? 28 : 116;
    vec_width(24);
    /* Top & left */
    vec_colour(recessed ? sr : hr, recessed ? sg : hg, recessed ? sb : hb, 255);
    vec_move(x0 * SUI_U, y1 * SUI_U);
    vec_line(x0 * SUI_U, y0 * SUI_U);
    vec_line(x1 * SUI_U, y0 * SUI_U);
    /* Bottom & right */
    vec_colour(recessed ? hr : sr, recessed ? hg : sg, recessed ? hb : sb, 255);
    vec_move(x1 * SUI_U, y0 * SUI_U);
    vec_line(x1 * SUI_U, y1 * SUI_U);
    vec_line(x0 * SUI_U, y1 * SUI_U);
}

/* --- Segmented Control --- */

void sui_segmented_2d(sui_rect r, uint8_t count, uint8_t active)
{
    if (!count || active >= count) return;
    uint8_t nc[3], ac[3];
    sui_neutral_rgb(nc);
    sui_accent_rgb(ac);
    vec_colour(nc[0], nc[1], nc[2], 255);
    sui_fill_pill((int16_t)(r.x + 6), (int16_t)(r.y + 6), (int16_t)(r.x + r.w - 6), (int16_t)(r.y + r.h - 6), 0);
    cde_bevel_2d((int16_t)(r.x + 6), (int16_t)(r.y + 6), (int16_t)(r.x + r.w - 6), (int16_t)(r.y + r.h - 6), 0);

    int16_t pad = 10;
    int16_t inner_x = (int16_t)(r.x + pad);
    int16_t inner_w = (int16_t)(r.w - 2 * pad);
    int16_t seg_w = inner_w / count;
    int16_t bx0 = inner_x + seg_w * active + 1;
    int16_t bx1 = bx0 + seg_w - 2;
    int16_t by0 = (int16_t)(r.y + 10);
    int16_t by1 = (int16_t)(r.y + r.h - 10);
    vec_colour(ac[0], ac[1], ac[2], 255);
    sui_fill_pill(bx0, by0, bx1, by1, 0);
    cde_bevel_2d(bx0, by0, bx1, by1, 0);
}

void sui_segmented_term(sui_rect r, uint8_t count, const char *const *labels, uint8_t active)
{
    sui_term_clear_rect(r, SUI_PAL_BG);
    if (!count) return;
    int16_t pad = 11;
    uint16_t inner_w = r.w - 2 * pad;
    uint16_t seg_w = inner_w / count;
    for (uint8_t i = 0; i < count; i++) {
        sui_rect sr = { (uint16_t)(r.x + pad + seg_w * i), r.y, seg_w, r.h };
        sui_term_center(sr, i == active ? SUI_PAL_LIGHT : SUI_PAL_INK, SUI_PAL_BG, labels[i]);
    }
}

void sui_segmented_3d(sui_rect r, int16_t z, uint8_t count, const char *const *labels, uint8_t active)
{
    uint8_t nc[3], ac[3];
    sui_neutral_rgb(nc);
    sui_accent_rgb(ac);
    sui_rect track = { (uint16_t)(r.x + 6), (uint16_t)(r.y + 6), (uint16_t)(r.w - 12), (uint16_t)(r.h - 12) };
    sui_pill_mesh_3d(track, 0, z, track.h / 2, 4, nc[0], nc[1], nc[2]);

    int16_t pad = 11;
    int16_t seg_w = count ? (int16_t)(r.w - 2 * pad) / count : 0;
    if (count && active < count) {
        sui_rect pill = {
            (uint16_t)(r.x + pad + seg_w * active + 1),
            (uint16_t)(r.y + 10),
            (uint16_t)(seg_w - 2),
            (uint16_t)(r.h - 20)
        };
        sui_pill_mesh_3d(pill, z, (int16_t)(z - 6), pill.h / 2, 3, ac[0], ac[1], ac[2]);
    }
    if (labels) {
        for (uint8_t i = 0; i < count; i++) {
            sui_rect sr = { (uint16_t)(r.x + pad + seg_w * i), r.y, (uint16_t)seg_w, r.h };
            if (i == active)
                sui_text_center_3d(sr, (int16_t)(z - 7), 248, 250, 252, labels[i]);
            else if (sui_dark)
                sui_text_center_3d(sr, (int16_t)(z - 1), 226, 232, 240, labels[i]);
            else
                sui_text_center_3d(sr, (int16_t)(z - 1), SUI_INK_R, SUI_INK_G, SUI_INK_B, labels[i]);
        }
    }
}

int8_t sui_segmented_hit(sui_rect r, uint8_t count, uint16_t px, uint16_t py)
{
    if (!count || !sui_in_rect(r, px, py)) return -1;
    int16_t pad = 10;
    int32_t rel = (int32_t)px - (int32_t)(r.x + pad);
    int32_t inner_w = (int32_t)(r.w - 2 * pad);
    if (rel < 0) return 0;
    if (rel >= inner_w) return (int8_t)(count - 1);
    return (int8_t)(rel * count / inner_w);
}

/* --- Pill Button --- */

void sui_button_2d(sui_rect r, uint8_t primary)
{
    uint8_t c[3];
    if (primary) sui_accent_rgb(c);
    else         sui_neutral_rgb(c);
    int16_t x0 = (int16_t)(r.x + 6), y0 = (int16_t)(r.y + 7);
    int16_t x1 = (int16_t)(r.x + r.w - 6), y1 = (int16_t)(r.y + r.h - 7);
    vec_colour(c[0], c[1], c[2], 255);
    sui_fill_pill(x0, y0, x1, y1, 0);
    cde_bevel_2d(x0, y0, x1, y1, 0);
}

void sui_button_term(sui_rect r, const char *label, uint8_t primary)
{
    sui_term_clear_rect(r, SUI_PAL_BG);
    sui_term_center(r, primary ? SUI_PAL_LIGHT : SUI_PAL_INK, SUI_PAL_BG, label);
}

void sui_button_3d_on(sui_rect r, int16_t z_base, int16_t z_top, const char *label, uint8_t primary)
{
    uint8_t c[3];
    if (primary) sui_accent_rgb(c);
    else         sui_neutral_rgb(c);
    sui_rect btn = { (uint16_t)(r.x + 6), (uint16_t)(r.y + 7), (uint16_t)(r.w - 12), (uint16_t)(r.h - 14) };
    sui_pill_mesh_3d(btn, z_base, z_top, btn.h / 2, 4, c[0], c[1], c[2]);
    if (label) {
        if (primary)
            sui_text_center_3d(r, (int16_t)(z_top - 1), 248, 250, 252, label);
        else if (sui_dark)
            sui_text_center_3d(r, (int16_t)(z_top - 1), 226, 232, 240, label);
        else
            sui_text_center_3d(r, (int16_t)(z_top - 1), SUI_INK_R, SUI_INK_G, SUI_INK_B, label);
    }
}

void sui_button_3d(sui_rect r, int16_t z, const char *label, uint8_t primary)
{
    sui_button_3d_on(r, 0, z, label, primary);
}

/* --- Circular Icon Button --- */

void sui_icon_btn_2d(sui_rect r, uint8_t icon, uint8_t accent)
{
    int16_t cx = (int16_t)(r.x + r.w / 2);
    int16_t cy = (int16_t)(r.y + r.h / 2);
    int16_t x0 = (int16_t)(r.x + 2), y0 = (int16_t)(r.y + 2);
    int16_t x1 = (int16_t)(r.x + r.w - 2), y1 = (int16_t)(r.y + r.h - 2);
    uint8_t c[3];
    if (accent) sui_accent_rgb(c);
    else        sui_neutral_rgb(c);

    vec_colour(c[0], c[1], c[2], 255);
    sui_fill_pill(x0, y0, x1, y1, 0);
    cde_bevel_2d(x0, y0, x1, y1, 0);

    /* Crisp icon strokes */
    if (accent)
        vec_colour(246, 248, 252, 255);
    else if (sui_dark)
        vec_colour(216, 224, 236, 255);
    else
        vec_colour(SUI_INK_R, SUI_INK_G, SUI_INK_B, 255);
    vec_width(24);

    if (icon == SUI_ICON_BACK) {
        vec_move((cx + 2) * SUI_U, (cy - 5) * SUI_U);
        vec_line((cx - 3) * SUI_U, cy * SUI_U);
        vec_line((cx + 2) * SUI_U, (cy + 5) * SUI_U);
    } else if (icon == SUI_ICON_PLUS) {
        vec_move((cx - 5) * SUI_U, cy * SUI_U); vec_line((cx + 5) * SUI_U, cy * SUI_U);
        vec_move(cx * SUI_U, (cy - 5) * SUI_U); vec_line(cx * SUI_U, (cy + 5) * SUI_U);
    } else if (icon == SUI_ICON_CLOSE) {
        vec_move((cx - 4) * SUI_U, (cy - 4) * SUI_U); vec_line((cx + 4) * SUI_U, (cy + 4) * SUI_U);
        vec_move((cx + 4) * SUI_U, (cy - 4) * SUI_U); vec_line((cx - 4) * SUI_U, (cy + 4) * SUI_U);
    } else if (icon == SUI_ICON_HELP) {
        /* Small "?" curve + dot */
        vec_move((cx - 3) * SUI_U, (cy - 4) * SUI_U);
        vec_line((cx - 1) * SUI_U, (cy - 6) * SUI_U);
        vec_line((cx + 2) * SUI_U, (cy - 6) * SUI_U);
        vec_line((cx + 3) * SUI_U, (cy - 3) * SUI_U);
        vec_line(cx * SUI_U, cy * SUI_U);
        vec_line(cx * SUI_U, (cy + 2) * SUI_U);
        vec_move(cx * SUI_U, (cy + 5) * SUI_U);
        vec_line(cx * SUI_U, (cy + 6) * SUI_U);
    } else if (icon == SUI_ICON_REFRESH) {
        vec_width(20);
        vec_move(cx * SUI_U, cy * SUI_U);
        vec_circle(5 * SUI_U);
    } else if (icon == SUI_ICON_THEME) {
        /* Crescent moon in light mode, sun ring in dark mode */
        vec_width(20);
        vec_move(cx * SUI_U, cy * SUI_U);
        vec_circle(5 * SUI_U);
        if (!sui_dark) {
            vec_colour(232, 234, 238, 255);
            vec_move((cx + 3) * SUI_U, (cy - 2) * SUI_U);
            vec_disc(4 * SUI_U);
        } else {
            vec_move(cx * SUI_U, cy * SUI_U);
            vec_disc(2 * SUI_U);
        }
    }
}

static void v3_seg_at(int16_t x0, int16_t y0, int16_t x1, int16_t y1, int16_t z)
{
    int16_t a[3], b[3];
    p3_at(a, (int32_t)x0 * SUI_U, (int32_t)y0 * SUI_U, z);
    p3_at(b, (int32_t)x1 * SUI_U, (int32_t)y1 * SUI_U, z);
    v3_move(a[0], a[1], a[2]);
    v3_line(b[0], b[1], b[2]);
}

void sui_icon_btn_3d_on(sui_rect r, int16_t z_base, int16_t z_top, uint8_t icon, uint8_t accent)
{
    uint8_t c[3];
    if (accent) sui_accent_rgb(c);
    else        sui_neutral_rgb(c);
    sui_rect disc = { (uint16_t)(r.x + 2), (uint16_t)(r.y + 2), (uint16_t)(r.w - 4), (uint16_t)(r.h - 4) };
    uint16_t rad = (disc.w < disc.h ? disc.w : disc.h) / 2;
    sui_pill_mesh_3d(disc, z_base, z_top, rad, 4, c[0], c[1], c[2]);

    /* Float crisp 3D vector icon strokes just in front of the bevelled disc */
    int16_t cx = (int16_t)(r.x + r.w / 2);
    int16_t cy = (int16_t)(r.y + r.h / 2);
    int16_t iz = (int16_t)(z_top - 1);
    if (accent)        v3_colour(246, 248, 252, 255);
    else if (sui_dark) v3_colour(220, 228, 240, 255);
    else               v3_colour(SUI_INK_R, SUI_INK_G, SUI_INK_B, 255);
    v3_width(24);

    if (icon == SUI_ICON_BACK) {
        v3_seg_at(cx + 2, cy - 5, cx - 3, cy, iz);
        v3_seg_at(cx - 3, cy, cx + 2, cy + 5, iz);
    } else if (icon == SUI_ICON_PLUS) {
        v3_seg_at(cx - 5, cy, cx + 5, cy, iz);
        v3_seg_at(cx, cy - 5, cx, cy + 5, iz);
    } else if (icon == SUI_ICON_CLOSE) {
        v3_seg_at(cx - 4, cy - 4, cx + 4, cy + 4, iz);
        v3_seg_at(cx + 4, cy - 4, cx - 4, cy + 4, iz);
    } else if (icon == SUI_ICON_HELP) {
        v3_seg_at(cx - 3, cy - 4, cx - 1, cy - 6, iz);
        v3_seg_at(cx - 1, cy - 6, cx + 2, cy - 6, iz);
        v3_seg_at(cx + 2, cy - 6, cx + 3, cy - 3, iz);
        v3_seg_at(cx + 3, cy - 3, cx, cy, iz);
        v3_seg_at(cx, cy, cx, cy + 2, iz);
        v3_seg_at(cx, cy + 5, cx, cy + 6, iz);
    } else if (icon == SUI_ICON_REFRESH || icon == SUI_ICON_THEME) {
        int16_t p[3];
        p3_at(p, (int32_t)cx * SUI_U, (int32_t)cy * SUI_U, iz);
        v3_width(20);
        v3_move(p[0], p[1], p[2]);
        v3_circle((uint16_t)(5 * SUI_U));
    }
}

void sui_icon_btn_3d(sui_rect r, int16_t z, uint8_t icon, uint8_t accent)
{
    sui_icon_btn_3d_on(r, 0, z, icon, accent);
}

/* --- Recessed Text Input --- */

void sui_input_init(sui_input_state *st, uint8_t max_len)
{
    st->len = 0;
    st->max_len = max_len > sizeof(st->text) - 1 ? sizeof(st->text) - 1 : max_len;
    st->text[0] = 0;
}

uint8_t sui_input_key(sui_input_state *st, const terse_event *ev)
{
    if (ev->type == EV_TEXT) {
        uint32_t cp = EV_TEXT_CP(*ev);
        if (cp >= 0x20 && cp <= 0x7E && st->len < st->max_len) {
            st->text[st->len++] = (char)cp;
            st->text[st->len] = 0;
            return 1;
        }
    } else if (ev->type == EV_KEY_DOWN && ev->a == KEY_BACKSPACE && st->len > 0) {
        st->text[--st->len] = 0;
        return 1;
    }
    return 0;
}

void sui_input_2d(sui_rect r, uint8_t focused)
{
    /* The field itself, recessed (seen where a host does not fill 3D faces). */
    int16_t x0 = (int16_t)(r.x + 6), y0 = (int16_t)(r.y + 7);
    int16_t x1 = (int16_t)(r.x + r.w - 6), y1 = (int16_t)(r.y + r.h - 7);
    if (sui_dark) vec_colour(30, 34, 42, 255);
    else          vec_colour(232, 234, 238, 255);
    sui_fill_pill(x0, y0, x1, y1, 0);
    cde_bevel_2d(x0, y0, x1, y1, 1);
    if (focused) {
        /* Subtle blue focus accent along bottom interior */
        vec_colour(SUI_ACC_R, SUI_ACC_G, SUI_ACC_B, 180);
        vec_width(20);
        vec_move((r.x + 22) * SUI_U, (r.y + r.h - 10) * SUI_U);
        vec_line((r.x + r.w - 22) * SUI_U, (r.y + r.h - 10) * SUI_U);
    }
}

void sui_input_term(sui_rect r, const sui_input_state *st, const char *placeholder, uint8_t focused)
{
    sui_term_clear_rect(r, SUI_PAL_BG);
    uint8_t col = (uint8_t)(r.x / 8 + 2);
    uint8_t row = (uint8_t)((r.y + r.h / 2 - 8) / 16);
    uint8_t max_vis = (uint8_t)(r.w / 8 > 5 ? r.w / 8 - 5 : 1);

    if (st->len == 0) {
        sui_term_put(col, row, SUI_PAL_MUTED, SUI_PAL_BG, placeholder);
    } else {
        const char *p = st->text;
        uint8_t show = st->len;
        if (show > max_vis) {
            p += show - max_vis;
            show = max_vis;
        }
        term_goto(col, row);
        term_color(SUI_PAL_INK, SUI_PAL_BG);
        term_write(p, show);
        if (focused && show < max_vis) {
            term_color(SUI_PAL_ACCENT, SUI_PAL_BG);
            term_putc('|');
        }
    }
}

void sui_input_3d(sui_rect r, int16_t z, const sui_input_state *st, const char *placeholder, uint8_t focused)
{
    uint8_t rc[3];
    sui_recess_rgb(rc);
    sui_rect well = { (uint16_t)(r.x + 6), (uint16_t)(r.y + 7), (uint16_t)(r.w - 12), (uint16_t)(r.h - 14) };
    /* Recessed inward: outer rim at z, inner floor deeper at z + 8 */
    sui_pill_mesh_3d(well, z, (int16_t)(z + 8), well.h / 2, 4, rc[0], rc[1], rc[2]);

    int16_t tx = (int16_t)(r.x + 16);
    int16_t ty = (int16_t)(r.y + (r.h - 9) / 2);
    int16_t tz = (int16_t)(z + 7);
    if (!st || st->len == 0) {
        if (placeholder)
            sui_text_3d(tx, ty, tz, sui_dark ? 136 : 76, sui_dark ? 146 : 82, sui_dark ? 162 : 92, placeholder);
    } else {
        uint8_t max_vis = (uint8_t)(r.w > 40 ? (r.w - 36) / 7 : 1);
        const char *p = st->text;
        uint8_t show = st->len;
        if (show > max_vis) { p += show - max_vis; show = max_vis; }
        char tmp[130];
        for (uint8_t i = 0; i < show; i++) tmp[i] = p[i];
        if (focused && show < max_vis) tmp[show++] = '|';
        tmp[show] = 0;
        sui_text_3d(tx, ty, tz, sui_dark ? 226 : SUI_INK_R, sui_dark ? 232 : SUI_INK_G, sui_dark ? 240 : SUI_INK_B, tmp);
    }
}

/* --- Tactile Slider / Reading Scrubber --- */

void sui_slider_2d(sui_rect r, uint16_t permille)
{
    if (permille > 1000) permille = 1000;
    int16_t tx0 = (int16_t)(r.x + 12), ty0 = (int16_t)(r.y + 12);
    int16_t tx1 = (int16_t)(r.x + r.w - 12), ty1 = (int16_t)(r.y + r.h - 12);
    int16_t tr = (ty1 - ty0) / 2;
    if (tr < 4) tr = 4;

    if (sui_dark)
        vec_colour(30, 34, 42, 255);
    else
        vec_colour(210, 214, 220, 255);
    sui_fill_pill(tx0, ty0, tx1, ty1, tr);

    int16_t split = tx0 + tr + (int32_t)(tx1 - tx0 - 2 * tr) * permille / 1000;
    vec_colour(sui_dark ? 86 : SUI_ACC_R, sui_dark ? 148 : SUI_ACC_G, sui_dark ? 220 : SUI_ACC_B, 255);
    vec_move((tx0 + tr) * SUI_U, (ty0 + tr) * SUI_U); vec_disc((uint16_t)(tr * SUI_U));
    if (split > tx0 + tr) {
        vec_move((tx0 + tr) * SUI_U, ty0 * SUI_U);
        vec_rect(split * SUI_U, ty1 * SUI_U);
    }

    /* Subtle vertical tick marks */
    vec_width(10);
    for (int16_t tx = tx0 + 14; tx < tx1 - 10; tx += 12) {
        if (tx < split)
            vec_colour(142, 184, 232, 170);
        else if (sui_dark)
            vec_colour(68, 76, 90, 180);
        else
            vec_colour(172, 178, 188, 180);
        vec_move(tx * SUI_U, (ty0 + 4) * SUI_U);
        vec_line(tx * SUI_U, (ty1 - 4) * SUI_U);
    }

    /* Crisp vertical needle at thumb */
    if (sui_dark)
        vec_colour(230, 236, 245, 255);
    else
        vec_colour(64, 72, 84, 255);
    vec_width(20);
    vec_move(split * SUI_U, (ty0 - 1) * SUI_U);
    vec_line(split * SUI_U, (ty1 + 1) * SUI_U);
}

void sui_slider_3d(sui_rect r, int16_t z, uint16_t permille)
{
    if (permille > 1000) permille = 1000;
    uint8_t rc[3], nc[3];
    sui_recess_rgb(rc);
    sui_neutral_rgb(nc);
    sui_rect track = { (uint16_t)(r.x + 12), (uint16_t)(r.y + 14), (uint16_t)(r.w - 24), (uint16_t)(r.h - 28) };
    sui_pill_mesh_3d(track, 0, 5, track.h / 2, 3, rc[0], rc[1], rc[2]);

    int16_t tr = (int16_t)(track.h / 2);
    int16_t kx = (int16_t)(track.x + tr + (int32_t)(track.w - 2 * tr) * permille / 1000);
    int16_t ky = (int16_t)(r.y + r.h / 2);
    sui_rect knob = { (uint16_t)(kx - 11), (uint16_t)(ky - 11), 22, 22 };
    sui_pill_mesh_3d(knob, 0, z, 11, 3, nc[0], nc[1], nc[2]);
}

uint16_t sui_slider_value_at(sui_rect r, uint16_t px)
{
    int32_t tx0 = (int32_t)r.x + 20, tx1 = (int32_t)(r.x + r.w) - 20;
    if (tx1 <= tx0) return 0;
    int32_t v = ((int32_t)px - tx0) * 1000 / (tx1 - tx0);
    if (v < 0) v = 0;
    if (v > 1000) v = 1000;
    return (uint16_t)v;
}

/* --- Toggle Switch --- */

void sui_toggle_2d(sui_rect r, uint8_t on)
{
    int16_t x0 = (int16_t)r.x, y0 = (int16_t)r.y;
    int16_t x1 = (int16_t)(r.x + r.w), y1 = (int16_t)(r.y + r.h);
    int16_t rad = (y1 - y0) / 2;

    if (on)
        vec_colour(sui_dark ? 86 : SUI_ACC_R, sui_dark ? 148 : SUI_ACC_G, sui_dark ? 220 : SUI_ACC_B, 255);
    else if (sui_dark)
        vec_colour(56, 62, 74, 255);
    else
        vec_colour(198, 202, 210, 255);
    sui_fill_pill(x0, y0, x1, y1, rad);

    int16_t kx = on ? (x1 - rad) : (x0 + rad);
    int16_t ky = y0 + rad;
    vec_colour(244, 246, 250, 255);
    vec_move(kx * SUI_U, ky * SUI_U);
    vec_disc((uint16_t)((rad - 3) * SUI_U));
}

/* --- Floating Pop-Up Modal Card --- */

void sui_popup_2d(sui_rect r)
{
    uint8_t nc[3], ac[3];
    sui_neutral_rgb(nc);
    sui_accent_rgb(ac);
    int16_t x0 = (int16_t)(r.x + 6), y0 = (int16_t)(r.y + 6);
    int16_t x1 = (int16_t)(r.x + r.w - 6), y1 = (int16_t)(r.y + r.h - 6);
    vec_colour(nc[0], nc[1], nc[2], 255);
    sui_fill_pill(x0, y0, x1, y1, 0);
    cde_bevel_2d(x0, y0, x1, y1, 0);
    /* Classic CDE titlebar strip */
    vec_colour(ac[0], ac[1], ac[2], 255);
    sui_fill_pill(x0 + 6, y0 + 6, x1 - 6, y0 + 38, 0);
    /* Close 'x' square button at top-right */
    sui_rect close_r = { (uint16_t)(r.x + r.w - 44), (uint16_t)(r.y + 16), 28, 28 };
    sui_icon_btn_2d(close_r, SUI_ICON_CLOSE, 0);
}

void sui_popup_3d(sui_rect r, int16_t z, const char *title)
{
    uint8_t nc[3], ac[3];
    sui_neutral_rgb(nc);
    sui_accent_rgb(ac);
    sui_rect card = { (uint16_t)(r.x + 6), (uint16_t)(r.y + 6), (uint16_t)(r.w - 12), (uint16_t)(r.h - 12) };
    sui_pill_mesh_3d(card, 0, z, 0, 5, nc[0], nc[1], nc[2]);
    /* Raised CDE steel-teal titlebar band across the top of the dialog */
    sui_rect titlebar = { (uint16_t)(card.x + 6), (uint16_t)(card.y + 6), (uint16_t)(card.w - 12), 34 };
    sui_pill_mesh_3d(titlebar, z, (int16_t)(z - 4), 0, 3, ac[0], ac[1], ac[2]);
    if (title)
        sui_text_3d((int16_t)(titlebar.x + 12), (int16_t)(titlebar.y + 13), (int16_t)(z - 5), 248, 250, 252, title);
}
