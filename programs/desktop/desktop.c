/* desktop: the host's built-in shell in the style of the 1990s Common Desktop
 * Environment (device 8, SPEC §machines): each machine in a window with a
 * bevelled frame and a title bar, four workspaces, a front panel along the
 * bottom, minimised windows as desktop icons with their live picture, a
 * style manager with the classic palettes, and sessions kept as snapshots.
 * Built with clang (see build.sh).
 *
 * Look. The frames, title bars, buttons, the front panel, icons and menus
 * are faces of the 3D display (device 9): a host that fills and lights
 * faces (terse-host --3d-fill, --3d-shadows; on by default for this
 * shell) shows them as solid Motif bevels with drop shadows; another shows
 * their edges as line art. Text is the terminal's (device 2), so a title
 * bar's text sits on a row: windows move in steps of a row up and down.
 * The backdrop is the terminal's background with a pattern drawn with the
 * 2D vector display (device 3). Nothing is drawn again unless something
 * changed (a move, the focus, a workspace, the clock's minute).
 *
 * Windows. A machine's picture is 4:3 (SPEC §machines.screens), so a window is
 * its picture plus a border and a title bar, and resizing keeps 4:3. The
 * stacking order is device 8's (`stack`): each window's frame is its whole
 * rectangle, so its title bar and borders stay over the windows below and
 * presses there come to the shell. Menus, drawers and dialogs are drawn in
 * the shell's own frame (`stack` of handle 0), over every picture.
 *
 * Mouse: a press on a picture raises and focuses its window; drag a title
 * bar to move, a border or corner to resize (4:3), double-click a title
 * to maximise or restore; the title bar's buttons: the window menu (left),
 * minimise, maximise and close (right). A minimised window is an icon on
 * the desktop showing its live picture; a click restores it, a drag moves
 * it. The front panel: the clock and the date, launchers (Manual, Reader,
 * Soft reader, Sheet, Low Bell, Stillwind, all programs, the style
 * manager), the workspace buttons One to Four, and drawers (the tabs above
 * three launchers) that pop up lists: reading, all programs (and the
 * programs of the feeds the user follows, and states Tersenet saved), and
 * the session. A press on the backdrop with the second button opens the
 * workspace menu.
 *
 * Keyboard. Keys go to the window with the focus. The host's home key
 * gives them to the desktop (no window is active): then Tab and Alt+Tab
 * go to the next window, Shift with them to the previous, Alt+F4 closes
 * the top window, Alt+Space (or Space) opens its window menu,
 * Ctrl+Alt+Left and Right (or Left and Right) switch workspaces, 1 to 4
 * go to that workspace, S saves the session, Esc gives the keyboard back
 * to the top window. A host that keeps these window keys for the shell
 * (the home event carries the key, SPEC §machines.input) lets them work
 * while a window has the focus too. In a menu: Up, Down, Enter, Esc.
 *
 * Open requests, the question about a program a machine asks to start,
 * halted machines and Tersenet's automatic snapshots behave as in the
 * tiling shell (programs/shell): the question is a dialog with Yes and No
 * (Y, N, Esc); a halted window says why in its frame, and its window
 * menu restores the state Tersenet saved.
 *
 * Records (SPEC §content.records): "style" (palette, backdrop) and
 * "session" (the windows: their workspaces, places, sizes, which are
 * minimised or maximised, the stacking order and the focus; the machines
 * themselves are snapshots in slots 0, 1, ...). A session kept from an
 * earlier run is offered in a dialog when the desktop starts. */

#include <stdint.h>
#include "terse.h"
#include "manual_id.h"

#define BUDGET 125000u
#define MAX_PROGS 20
#define MAX_FEED_PROGS 12
#define MAX_NAMES 16

/* Geometry, in screen units. */
#define PANEL_Y 410      /* the front panel: from here to the bottom */
#define DESK_B 408       /* windows and icons stay above this */
#define BRD 4            /* a window's border */
#define BEV 2            /* the bevel of a border */
#define TB 20            /* its title bar */
#define BTN 18           /* a title bar button */
#define MIN_PW 160       /* the smallest picture (4:3) */
#define MAX_PW 492       /* a maximised window's picture */
#define DEF_PW 320
#define IW 72            /* an icon */
#define IH 70
#define WORKSPACES 4
#define LEVEL 24         /* sixteenths of depth between stacked windows */

#define KEY_D 0x07
#define KEY_N 0x11
#define KEY_S 0x16
#define KEY_Y 0x1C
#define KEY_1 0x1E
#define KEY_4 0x21
#define KEY_F4 0x3D

typedef struct {
    int16_t x, y, w, h;
} rect;

static uint8_t in_rect(rect r, int16_t x, int16_t y) { return x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h; }
static uint8_t overlap(rect a, rect b) { return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h; }

/* --- Palettes (the style manager) ---------------------------------------- */

typedef struct {
    const char *name;
    uint8_t bg[3], act[3], back[3];
} palette;

static const palette palettes[] = {
    { "Default", { 174, 178, 195 }, { 112, 120, 166 }, { 98, 118, 150 } },
    { "Alpine", { 166, 186, 176 }, { 84, 126, 108 }, { 70, 102, 94 } },
    { "Broica", { 198, 180, 152 }, { 146, 106, 76 }, { 116, 92, 70 } },
    { "Crimson", { 194, 172, 172 }, { 150, 42, 60 }, { 102, 50, 58 } },
    { "Charcoal", { 130, 132, 140 }, { 70, 74, 90 }, { 50, 52, 60 } },
    { "Desert", { 214, 198, 166 }, { 172, 132, 82 }, { 148, 120, 84 } },
    { "Lilac", { 194, 180, 208 }, { 124, 98, 158 }, { 102, 86, 130 } },
    { "Olive", { 182, 182, 144 }, { 114, 114, 60 }, { 84, 88, 52 } },
};
#define PALETTES 8
static const char *const backdrops[] = { "Solid", "Dots", "Diagonal", "Grid", "Bricks" };
#define BACKDROPS 5
static uint8_t pal, backdrop = 1;

/* Terminal palette entries the desktop sets (16 on). */
enum { C_BACK = 16, C_INK, C_LIGHT, C_DIM, C_ACTIVE_INK };

static void shade(uint8_t out[3], const uint8_t in[3], uint16_t k) /* k/256 */
{
    for (uint8_t i = 0; i < 3; i++) {
        uint32_t v = (uint32_t)in[i] * k / 256;
        out[i] = v > 255 ? 255 : v;
    }
}

static void set_palette(void)
{
    const palette *p = &palettes[pal];
    uint8_t rgb[5][3] = {
        { p->back[0], p->back[1], p->back[2] }, { 0, 0, 0 }, { 250, 250, 250 }, { 70, 72, 80 }, { 255, 255, 255 },
    };
    term_palette_set(C_BACK, rgb, 5);
}

/* --- Programs and machines (as in programs/shell) ----------------------- */

static uint8_t prog_id[MAX_PROGS][32];
static uint8_t prog_title[MAX_PROGS][17];
static uint8_t prog_n, prog_known[MAX_PROGS], prog_asked[MAX_PROGS];
static content_req prog_req[MAX_PROGS];
static uint8_t prog_hdr[MAX_PROGS][32];

typedef struct {
    uint8_t key[32];
    uint8_t len, local;
    uint8_t name[48];
} feed_prog;
static feed_prog fprog[MAX_FEED_PROGS];
static uint8_t fprog_n;
static uint8_t progs_buf[MAX_FEED_PROGS * 160];
static content_req progs_req;
static uint8_t progs_handle, progs_again = 1;

typedef struct {
    uint8_t key[32];
    uint8_t len;
    uint8_t name[48];
} feed_name;
static feed_name names[MAX_NAMES];
static uint8_t names_n;
static uint8_t names_buf[MAX_NAMES * 83];
static content_req names_req;
static uint8_t names_handle, names_again = 1;

static mach_record info[MACH_MAX + 1];
static uint8_t mtitle[MACH_MAX + 1][17], mtitle_state[MACH_MAX + 1], mtitle_handle[MACH_MAX + 1];
static uint8_t mtitle_hdr[MACH_MAX + 1][32];
static content_req mtitle_req[MACH_MAX + 1];
static uint8_t mname[MACH_MAX + 1][17];
static uint8_t prog_ix[MACH_MAX + 1];
static uint8_t xp[MACH_MAX + 1];

static mach_snapshot_record auto_rec[MACH_MAX];
static uint8_t auto_n, auto_list[MACH_MAX];

static terse_event ev;
static uint8_t full_text;

static uint32_t slen(const char *s)
{
    uint32_t n = 0;
    while (s[n])
        n++;
    return n;
}

static uint32_t title_len(const uint8_t *t)
{
    uint32_t n = 0;
    while (n < 16 && t[n])
        n++;
    return n;
}

static uint8_t prog_of(const uint8_t *id)
{
    for (uint8_t i = 0; i < prog_n; i++)
        if (!memcmp(prog_id[i], id, 32))
            return i;
    return MAX_PROGS;
}

/* A built-in by its image title, MAX_PROGS if none. */
static uint8_t prog_named(const char *t)
{
    uint32_t n = slen(t);
    for (uint8_t i = 0; i < prog_n; i++)
        if (prog_known[i] && title_len(prog_title[i]) == n && !memcmp(prog_title[i], t, n))
            return i;
    return MAX_PROGS;
}

static const uint8_t *title_of(uint8_t h)
{
    static const uint8_t unknown[] = "?";
    uint8_t p = prog_ix[h];
    if (p < MAX_PROGS && prog_known[p])
        return prog_title[p];
    if (mtitle_state[h] == 2 && mtitle[h][0])
        return mtitle[h];
    return mname[h][0] ? mname[h] : unknown;
}

/* --- Windows ------------------------------------------------------------- */

typedef struct {
    uint8_t ws, min, max, known;
    int16_t x, y;       /* the frame's top left */
    int16_t pw;         /* the picture's width; its height is 3/4 of it */
    int16_t sx, sy, spw; /* before maximising */
    int16_t ix, iy;     /* the icon */
} window;
static window win[MACH_MAX + 1];
static uint8_t zord[MACH_MAX], zn; /* handles in use, from the bottom */
static uint8_t focus;               /* 0: the desktop has the keyboard */
static uint8_t cur_ws;
static uint8_t cascade;

enum { OJ_IDLE, OJ_GET, OJ_LOAD, OJ_ASK };
static uint8_t oj, oj_from, oj_h;

static uint8_t in_use(uint8_t h) { return info[h].state != MACH_NONE; }
/* A machine waiting for the user's answer is in use but not shown. */
static uint8_t shown(uint8_t h) { return in_use(h) && !(h == oj_h && (oj == OJ_LOAD || oj == OJ_ASK)); }
static uint8_t live(uint8_t h)
{
    uint8_t s = info[h].state;
    return s == MACH_LOADING || s == MACH_RUNNING || s == MACH_PAUSED;
}
static uint8_t has_picture(uint8_t h)
{
    uint8_t s = info[h].state;
    return s >= MACH_RUNNING && s <= MACH_FAULTED;
}
/* On the current workspace and not minimised. */
static uint8_t open_here(uint8_t h) { return shown(h) && win[h].ws == cur_ws && !win[h].min; }
static uint8_t icon_here(uint8_t h) { return shown(h) && win[h].ws == cur_ws && win[h].min; }

static int16_t ph_of(int16_t pw) { return pw * 3 / 4; }
static rect frame_of(uint8_t h)
{
    window *w = &win[h];
    rect r = { w->x, w->y, w->pw + 2 * BRD, ph_of(w->pw) + TB + 2 * BRD };
    return r;
}
static rect picture_of(uint8_t h)
{
    window *w = &win[h];
    rect r = { w->x + BRD, w->y + BRD + TB, w->pw, ph_of(w->pw) };
    return r;
}
static rect icon_of(uint8_t h)
{
    rect r = { win[h].ix, win[h].iy, IW, IH };
    return r;
}
static rect thumb_of(uint8_t h)
{
    rect r = { win[h].ix + 4, win[h].iy + 4, 64, 48 };
    return r;
}

/* A frame's top is on 16r - 6, so that its title's text is on row r. */
static int16_t snap_y(int16_t y)
{
    int16_t r = (y + 6 + 8) / 16;
    if (r < 1)
        r = 1;
    return r * 16 - 6;
}

static void clamp_window(uint8_t h)
{
    window *w = &win[h];
    if (w->pw < MIN_PW)
        w->pw = MIN_PW;
    if (w->pw > MAX_PW)
        w->pw = MAX_PW;
    w->pw &= ~3;
    int16_t fw = w->pw + 2 * BRD, fh = ph_of(w->pw) + TB + 2 * BRD;
    /* Wholly on the screen: a picture cut at its edge would be scaled. */
    if (w->x > 640 - fw)
        w->x = 640 - fw;
    if (w->x < 0)
        w->x = 0;
    w->y = snap_y(w->y);
    while (w->y + fh > DESK_B && w->y > 10)
        w->y -= 16;
}

static uint8_t top_here(void)
{
    for (int8_t i = zn - 1; i >= 0; i--)
        if (open_here(zord[i]))
            return zord[i];
    return 0;
}

static void z_remove(uint8_t h)
{
    uint8_t j = 0;
    for (uint8_t i = 0; i < zn; i++)
        if (zord[i] != h)
            zord[j++] = zord[i];
    zn = j;
}

static void z_top(uint8_t h)
{
    z_remove(h);
    zord[zn++] = h;
}

/* --- What must be done again --------------------------------------------- */

static uint8_t geom_dirty = 1; /* places and frames */
static uint8_t draw_dirty = 1; /* the 3D list and the text */
static uint8_t back_dirty = 1; /* the backdrop's pattern */

/* The window `h` is new: its place on the current workspace. */
static void new_window(uint8_t h)
{
    window *w = &win[h];
    if (w->known)
        return;
    /* Cascaded two rows apart: each title stays on a row of its own. */
    uint8_t k = cascade++ % 5;
    w->ws = cur_ws;
    w->min = w->max = 0;
    w->pw = DEF_PW;
    w->x = 24 + 36 * k;
    w->y = 10 + 32 * k;
    w->ix = 640 - (IW + 8) * (1 + (h - 1) / 5);
    w->iy = 10 + 80 * ((h - 1) % 5);
    w->known = 1;
    clamp_window(h);
    z_top(h);
}

/* --- Places and the stacking order -------------------------------------- */

static uint8_t popup_on;
static rect popup_r;

/* Every window's place and frame (device 8), in the stacking order. */
static void place_all(void)
{
    for (uint8_t h = 1; h <= MACH_MAX; h++)
        if (in_use(h) && (!shown(h) || win[h].ws != cur_ws)) {
            mach_place(h, 0, 0, 0, 0);
            mach_stack(h, 0, 0, 0, 0);
        }
    for (uint8_t i = 0; i < zn; i++) {
        uint8_t h = zord[i];
        if (!shown(h) || win[h].ws != cur_ws)
            continue;
        rect f = win[h].min ? icon_of(h) : frame_of(h);
        rect p = win[h].min ? thumb_of(h) : picture_of(h);
        if (!has_picture(h))
            p.w = p.h = 0; /* loading, failed, halted: words in the frame */
        /* The frame clamped to the screen as device 8 clamps it. */
        int16_t x0 = f.x < 0 ? 0 : f.x, x1 = f.x + f.w > 640 ? 640 : f.x + f.w;
        int16_t px0 = p.x < 0 ? 0 : p.x;
        int16_t pw = p.x < 0 ? p.w + p.x : p.w;
        if (px0 + pw > 640)
            pw = 640 - px0;
        /* A picture cut at the screen's edge would be scaled: none then. */
        if (pw != p.w)
            pw = 0;
        mach_place(h, px0, p.y, pw > 0 ? pw : 0, pw > 0 ? p.h : 0);
        mach_stack(h, x0, f.y, x1 > x0 ? x1 - x0 : 0, f.h);
    }
    if (popup_on)
        mach_stack(0, popup_r.x, popup_r.y, popup_r.w, popup_r.h);
    else
        mach_stack(0, 0, 0, 0, 0);
    geom_dirty = 0;
}

/* --- Drawing: cells ------------------------------------------------------ */

static uint32_t cells[80 * 30];
/* The top window's text, apart (draw_all): the cells under its frame. */
static uint32_t top_cells[80 * 30];
/* Where the text is written: cells, or top_cells for the top window. */
static uint32_t *tgt = cells;
static uint32_t cell(uint16_t ch, uint8_t fg) { return ch | (uint32_t)fg << 16 | (uint32_t)C_BACK << 24; }

static uint16_t utf8_next(const uint8_t **p)
{
    const uint8_t *s = *p;
    uint16_t c = s[0];
    uint8_t n = 1;
    if (c >= 0xE0 && (s[1] & 0xC0) == 0x80 && (s[2] & 0xC0) == 0x80) {
        c = (c & 0x0F) << 12 | (s[1] & 0x3F) << 6 | (s[2] & 0x3F);
        n = 3;
    } else if (c >= 0xC0 && (s[1] & 0xC0) == 0x80) {
        c = (c & 0x1F) << 6 | (s[1] & 0x3F);
        n = 2;
    } else if (c >= 0x80) {
        c = 0xFFFD;
    }
    *p = s + n;
    return c;
}

/* Blanks the cells that a rectangle touches. */
static void clear_cells(rect r)
{
    int16_t c0 = r.x / 8, c1 = (r.x + r.w + 7) / 8, r0 = r.y / 16, r1 = (r.y + r.h + 15) / 16;
    if (r.x < 0)
        c0 = 0;
    if (c1 > 80)
        c1 = 80;
    if (r1 > 30)
        r1 = 30;
    uint32_t blank = cell(' ', C_INK);
    for (int16_t y = r0 < 0 ? 0 : r0; y < r1; y++)
        for (uint32_t *c = tgt + y * 80 + c0, *e = tgt + y * 80 + c1; c < e; c++)
            *c = blank;
}

/* Writes UTF-8 `s` (at most n bytes, or to a 0) at a cell, cut at column
 * `end`; returns the cells written. */
static uint8_t text_at(int16_t col, int16_t row, int16_t end, const uint8_t *s, uint32_t n, uint8_t fg)
{
    const uint8_t *p = s, *e = s + n;
    uint8_t k = 0;
    if (row < 0 || row >= 30)
        return 0;
    if (end > 80)
        end = 80;
    while (p < e && *p && col < end) {
        uint16_t c = utf8_next(&p);
        if (c >= 0x1100 && term_is_wide(c))
            c = '?';
        if (col >= 0)
            tgt[row * 80 + col] = cell(c, fg);
        col++;
        k++;
    }
    return k;
}

static uint8_t str_at(int16_t col, int16_t row, int16_t end, const char *s, uint8_t fg)
{
    return text_at(col, row, end, (const uint8_t *)s, slen(s), fg);
}

/* Text centred across the cells x0 to x1 (screen units), on row `row`. */
static void text_centred(int16_t x0, int16_t x1, int16_t row, const uint8_t *s, uint32_t n, uint8_t fg)
{
    int16_t c0 = (x0 + 7) / 8, c1 = x1 / 8;
    if (c0 < 0)
        c0 = 0;
    if (c1 > 80)
        c1 = 80;
    if (c1 <= c0)
        return;
    /* Count the characters. */
    uint32_t k = 0;
    const uint8_t *p = s, *e = s + n;
    while (p < e && *p) {
        utf8_next(&p);
        k++;
    }
    int16_t room = c1 - c0, col = c0 + (k < (uint32_t)room ? (room - (int16_t)k) / 2 : 0);
    if (k > (uint32_t)room && room > 1) {
        text_at(col, row, c1 - 1, s, n, fg);
        tgt[row * 80 + c1 - 1] = cell(0x2026, fg);
        return;
    }
    text_at(col, row, c1, s, n, fg);
}

/* --- Drawing: the 3D list ------------------------------------------------ */

static uint8_t v3buf[16000];
static uint8_t v2buf[12000];

/* (x, y) at depth z (sixteenths, negative: towards the viewer) placed so
 * that the reference eye sees it at (x, y) on the glass. */
static void p3(int16_t out[3], int32_t x, int32_t y, int32_t z)
{
    int32_t s = 960 * 16 + z;
    out[0] = 320 * 16 + (x * 16 - 320 * 16) * s / (960 * 16);
    out[1] = 240 * 16 + (y * 16 - 240 * 16) * s / (960 * 16);
    out[2] = z;
}

static void colour3(const uint8_t c[3]) { v3_colour(c[0], c[1], c[2], 255); }

/* A raised (or, `sunk`, pressed) box: four mitred bevels and a flat cap,
 * from depth zb up to zt; light top and left, dark bottom and right as
 * Motif draws them. */
static void box(rect r, int16_t zb, int16_t zt, uint8_t bev, const uint8_t c[3], uint8_t sunk)
{
    int16_t o[4][3], in[4][3];
    p3(o[0], r.x, r.y, zb);
    p3(o[1], r.x + r.w, r.y, zb);
    p3(o[2], r.x + r.w, r.y + r.h, zb);
    p3(o[3], r.x, r.y + r.h, zb);
    p3(in[0], r.x + bev, r.y + bev, zt);
    p3(in[1], r.x + r.w - bev, r.y + bev, zt);
    p3(in[2], r.x + r.w - bev, r.y + r.h - bev, zt);
    p3(in[3], r.x + bev, r.y + r.h - bev, zt);
    uint8_t hi[3], lo[3];
    shade(hi, c, sunk ? 150 : 330);
    shade(lo, c, sunk ? 330 : 140);
    colour3(hi);
    v3_face4(o[0], o[1], in[1], in[0]);
    v3_face4(o[3], o[0], in[0], in[3]);
    colour3(lo);
    v3_face4(o[1], o[2], in[2], in[1]);
    v3_face4(o[2], o[3], in[3], in[2]);
    colour3(c);
    v3_face4(in[0], in[1], in[2], in[3]);
    /* A dark outline a unit outside, at the base: a crisp edge on filled
     * faces, the line art where faces are not filled (clear of the faces'
     * corners, so that a host that colours faces from their edges keeps
     * the faces' own colours). */
    int16_t a[3], b[3], d[3], e[3];
    p3(a, r.x - 1, r.y - 1, zb);
    p3(b, r.x + r.w + 1, r.y - 1, zb);
    p3(d, r.x + r.w + 1, r.y + r.h + 1, zb);
    p3(e, r.x - 1, r.y + r.h + 1, zb);
    shade(lo, c, sunk ? 200 : 90);
    colour3(lo);
    v3_width(16);
    v3_move(a[0], a[1], a[2]);
    v3_line(b[0], b[1], b[2]);
    v3_line(d[0], d[1], d[2]);
    v3_line(e[0], e[1], e[2]);
    v3_line(a[0], a[1], a[2]);
}

/* A flat plate at depth z (one face). */
static void plate(rect r, int16_t z, const uint8_t c[3])
{
    int16_t a[3], b[3], d[3], e[3];
    p3(a, r.x, r.y, z);
    p3(b, r.x + r.w, r.y, z);
    p3(d, r.x + r.w, r.y + r.h, z);
    p3(e, r.x, r.y + r.h, z);
    colour3(c);
    v3_face4(a, b, d, e);
}

static void line3(int32_t x0, int32_t y0, int32_t x1, int32_t y1, int16_t z)
{
    int16_t a[3], b[3];
    p3(a, x0, y0, z);
    p3(b, x1, y1, z);
    v3_move(a[0], a[1], a[2]);
    v3_line(b[0], b[1], b[2]);
}

/* Motif's edges on a cap at depth z, `in` units inside its rectangle:
 * light top and left, dark bottom and right (pressed: the other way).
 * Drawn in both looks: on filled faces a crisp edge, without fill the
 * line art. */
static void edges(rect r, int16_t z, uint8_t in, const uint8_t c[3], uint8_t sunk)
{
    int16_t x0 = r.x + in, y0 = r.y + in, x1 = r.x + r.w - in, y1 = r.y + r.h - in;
    int16_t a[3], b[3], d[3], e[3];
    p3(a, x0, y1, z);
    p3(b, x0, y0, z);
    p3(d, x1, y0, z);
    p3(e, x1, y1, z);
    uint8_t hi[3], lo[3];
    shade(hi, c, sunk ? 110 : 360);
    shade(lo, c, sunk ? 360 : 110);
    colour3(hi);
    v3_move(a[0], a[1], a[2]);
    v3_line(b[0], b[1], b[2]);
    v3_line(d[0], d[1], d[2]);
    colour3(lo);
    v3_line(e[0], e[1], e[2]);
    v3_line(a[0], a[1], a[2]);
}

/* --- The front panel ----------------------------------------------------- */

enum { L_MANUAL, L_READER, L_SOFT, L_SHEET, L_LOWBELL, L_STILLWIND, L_PROGRAMS, L_STYLE, LAUNCHERS };
static const int16_t launcher_x[LAUNCHERS] = { 100, 146, 192, 404, 450, 496, 544, 590 };
static const char *const launcher_name[LAUNCHERS] = { "Manual", "Reader", "Soft reader", "Sheet", "Low Bell", "Stillwind", "Programs", "Style Manager" };
static const char *const launcher_prog[LAUNCHERS] = { "reader", "reader", "soft-reader", "sheet", "lowbell", "stillwind", 0, 0 };
/* Drawers: their tabs above these launchers. */
enum { D_READING, D_PROGRAMS, D_SESSION, DRAWERS };
static const uint8_t drawer_at[DRAWERS] = { L_READER, L_PROGRAMS, L_STYLE };
static const char *const ws_name[WORKSPACES] = { "One", "Two", "Three", "Four" };

static rect launcher_rect(uint8_t i)
{
    rect r = { launcher_x[i], 424, 44, 50 };
    return r;
}
static rect tab_rect(uint8_t d)
{
    rect r = { launcher_x[drawer_at[d]] + 4, 412, 36, 10 };
    return r;
}
static rect ws_rect(uint8_t i)
{
    rect r = { (int16_t)(244 + 80 * (i & 1)), (int16_t)(i < 2 ? 414 : 446), 76, 26 };
    return r;
}
static const rect clock_r = { 6, 418, 44, 56 }, date_r = { 52, 418, 44, 56 }, panel_r = { 0, PANEL_Y, 640, 70 };

static uint8_t pressed_launcher = 0xFF;

/* The launchers' pictures, in lines on their caps (units in a 44 x 50 box). */
static void icon_lines(uint8_t i, rect r, int16_t z)
{
    int16_t x = r.x, y = r.y;
    v3_width(20);
    v3_colour(30, 34, 44, 255);
    switch (i) {
    case L_MANUAL: /* a book */
        line3(x + 12, y + 12, x + 30, y + 12, z);
        line3(x + 30, y + 12, x + 30, y + 38, z);
        line3(x + 30, y + 38, x + 12, y + 38, z);
        line3(x + 12, y + 38, x + 12, y + 12, z);
        line3(x + 15, y + 12, x + 15, y + 38, z);
        line3(x + 19, y + 19, x + 27, y + 19, z);
        line3(x + 19, y + 23, x + 27, y + 23, z);
        break;
    case L_READER: /* a page of text */
    case L_SOFT:
        line3(x + 13, y + 10, x + 27, y + 10, z);
        line3(x + 27, y + 10, x + 32, y + 15, z);
        line3(x + 32, y + 15, x + 32, y + 40, z);
        line3(x + 32, y + 40, x + 13, y + 40, z);
        line3(x + 13, y + 40, x + 13, y + 10, z);
        for (int16_t k = 0; k < 4; k++)
            line3(x + 17, y + 18 + 5 * k, x + (i == L_SOFT && k == 3 ? 23 : 28), y + 18 + 5 * k, z);
        if (i == L_SOFT)
            line3(x + 24, y + 34, x + 29, y + 34, z);
        break;
    case L_SHEET: /* a grid */
        for (int16_t k = 0; k < 4; k++) {
            line3(x + 10, y + 12 + 8 * k, x + 34, y + 12 + 8 * k, z);
            line3(x + 10 + 8 * k, y + 12, x + 10 + 8 * k, y + 36, z);
        }
        break;
    case L_LOWBELL: /* a bell */
        line3(x + 22, y + 9, x + 22, y + 12, z);
        line3(x + 16, y + 16, x + 22, y + 12, z);
        line3(x + 22, y + 12, x + 28, y + 16, z);
        line3(x + 16, y + 16, x + 14, y + 33, z);
        line3(x + 28, y + 16, x + 30, y + 33, z);
        line3(x + 10, y + 36, x + 34, y + 36, z);
        line3(x + 10, y + 36, x + 14, y + 33, z);
        line3(x + 34, y + 36, x + 30, y + 33, z);
        line3(x + 20, y + 40, x + 24, y + 40, z);
        break;
    case L_STILLWIND: /* hills and wind */
        line3(x + 8, y + 36, x + 18, y + 22, z);
        line3(x + 18, y + 22, x + 24, y + 30, z);
        line3(x + 24, y + 30, x + 30, y + 24, z);
        line3(x + 30, y + 24, x + 36, y + 36, z);
        line3(x + 8, y + 36, x + 36, y + 36, z);
        line3(x + 10, y + 13, x + 26, y + 13, z);
        line3(x + 14, y + 17, x + 34, y + 17, z);
        break;
    case L_PROGRAMS: /* four windows */
        for (int16_t k = 0; k < 4; k++) {
            int16_t a = x + 10 + 13 * (k & 1), b = y + 12 + 13 * (k >> 1);
            line3(a, b, a + 10, b, z);
            line3(a + 10, b, a + 10, b + 10, z);
            line3(a + 10, b + 10, a, b + 10, z);
            line3(a, b + 10, a, b, z);
        }
        break;
    case L_STYLE: /* a palette with dabs */
        line3(x + 10, y + 18, x + 22, y + 11, z);
        line3(x + 22, y + 11, x + 34, y + 18, z);
        line3(x + 34, y + 18, x + 32, y + 34, z);
        line3(x + 32, y + 34, x + 18, y + 38, z);
        line3(x + 18, y + 38, x + 10, y + 30, z);
        line3(x + 10, y + 30, x + 10, y + 18, z);
        v3_colour(200, 40, 40, 255);
        line3(x + 16, y + 21, x + 18, y + 21, z);
        v3_colour(40, 120, 200, 255);
        line3(x + 22, y + 18, x + 24, y + 18, z);
        v3_colour(40, 160, 60, 255);
        line3(x + 28, y + 22, x + 30, y + 22, z);
        break;
    }
}

static uint8_t clock_min = 0xFF;

static void draw_panel(void)
{
    const palette *p = &palettes[pal];
    box(panel_r, 0, -6, 3, p->bg, 0);
    uint8_t well[3];
    shade(well, p->bg, 230);
    /* The clock: a dial and two hands. */
    box(clock_r, -6, -15, 3, p->bg, 1);
    uint32_t t = terse_time();
    uint32_t m = t / 60 % 60, hr = t / 3600 % 12;
    int16_t cx = clock_r.x + 22, cy = clock_r.y + 26, z = -15;
    v3_colour(30, 34, 44, 255);
    v3_width(16);
    for (uint8_t k = 0; k < 12; k += 3) {
        static const int8_t dx[4] = { 0, 1, 0, -1 }, dy[4] = { -1, 0, 1, 0 };
        line3(cx + dx[k / 3] * 14, cy + dy[k / 3] * 14, cx + dx[k / 3] * 17, cy + dy[k / 3] * 17, z);
    }
    /* Hands: sines from a table of 15 steps of 6 degrees (x 64). */
    static const int8_t sin6[16] = { 0, 7, 13, 20, 26, 32, 38, 43, 48, 52, 55, 58, 61, 63, 64, 64 };
    for (uint8_t k = 0; k < 2; k++) {
        uint32_t a = k ? m : hr * 5 + m / 12; /* in minutes of the dial, 0-59 */
        uint8_t q = a / 15, f = a % 15;
        int16_t s = sin6[f], c = sin6[15 - f];
        int16_t x = q == 0 ? s : q == 1 ? c : q == 2 ? -s : -c;
        int16_t y = q == 0 ? -c : q == 1 ? s : q == 2 ? c : -s;
        int16_t len = k ? 15 : 10;
        v3_width(k ? 20 : 32);
        line3(cx, cy, cx + x * len / 64, cy + y * len / 64, z);
    }
    clock_min = m;
    /* The date. */
    box(date_r, -6, -15, 3, well, 0);
    for (uint8_t i = 0; i < LAUNCHERS; i++) {
        rect r = launcher_rect(i);
        uint8_t down = pressed_launcher == i;
        box(r, -6, down ? -9 : -15, 3, p->bg, down);
        icon_lines(i, r, down ? -9 : -15);
    }
    for (uint8_t d = 0; d < DRAWERS; d++) {
        rect r = tab_rect(d);
        box(r, -6, -12, 2, p->bg, 0);
        /* An arrow up. */
        v3_colour(30, 34, 44, 255);
        v3_width(20);
        line3(r.x + 12, r.y + 7, r.x + 18, r.y + 3, -12);
        line3(r.x + 18, r.y + 3, r.x + 24, r.y + 7, -12);
    }
}

/* The workspace buttons: drawn with every full drawing (not kept with
 * the panel), the current one pressed in. */
static void draw_ws(void)
{
    const palette *p = &palettes[pal];
    for (uint8_t i = 0; i < WORKSPACES; i++) {
        uint8_t cur = i == cur_ws;
        box(ws_rect(i), -6, cur ? -9 : -15, 3, cur ? p->act : p->bg, cur);
    }
}

static void panel_text(void)
{
    static const char *const months[12] = { "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec" };
    /* The date from Unix days (civil from days, Howard Hinnant's method). */
    int32_t z = (int32_t)(terse_time() / 86400) + 719468;
    int32_t era = z / 146097, doe = z - era * 146097;
    int32_t yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    int32_t doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    int32_t mp = (5 * doy + 2) / 153, d = doy - (153 * mp + 2) / 5 + 1, mo = mp < 10 ? mp + 3 : mp - 9;
    str_at(date_r.x / 8 + 1, 27, 80, months[mo - 1], C_INK);
    char dd[3] = { (char)('0' + d / 10), (char)('0' + d % 10), 0 };
    str_at(date_r.x / 8 + 2, 28, 80, d < 10 ? dd + 1 : dd, C_INK);
    for (uint8_t i = 0; i < WORKSPACES; i++) {
        rect r = ws_rect(i);
        text_centred(r.x, r.x + r.w, (r.y + 2) / 16, (const uint8_t *)ws_name[i], slen(ws_name[i]), C_INK);
    }
}

/* --- Windows: drawing ---------------------------------------------------- */

static const char *failure_name(uint8_t f)
{
    static const char *const n[] = { "could not start", "not found", "not a valid image",
                                     "needs a device this host does not have", "no room for another machine",
                                     "no usable snapshot" };
    return f < 6 ? n[f] : n[0];
}

static const char *device_name(uint8_t slot)
{
    static const char *const n[] = { "a device", "the system device", "the terminal", "the vector display",
                                     "the content device", "a device", "the sound device", "the page",
                                     "the machines device", "the 3D display", "full text" };
    return slot < 11 ? n[slot] : n[0];
}

static uint8_t auto_of(uint8_t h)
{
    mach_snapshot_record *r = &auto_rec[h - 1];
    return r->present && !memcmp(r->image, info[h].image, 32);
}

/* The title bar's buttons: menu at the left; minimise, maximise, close at
 * the right. */
enum { TB_MENU, TB_MIN, TB_MAX, TB_CLOSE, TB_BUTTONS };
static rect tb_button(uint8_t h, uint8_t b)
{
    rect f = frame_of(h);
    int16_t y = f.y + BRD + 1;
    int16_t x = b == TB_MENU ? f.x + BRD + 1 : f.x + f.w - BRD - 1 - (BTN + 1) * (TB_BUTTONS - b);
    rect r = { x, y, BTN, BTN };
    return r;
}

/* A window's depth by its place among this workspace's windows: each
 * nearer than the one below by more than a window's own depth (20), so
 * that its faces hide the lower one's; shallow, so that drop shadows
 * stay short. Menus and dialogs above every window. */
static int16_t level_z(uint8_t level) { return -(int16_t)(96 + LEVEL * level); }
#define POPUP_Z (-300)

static void draw_window(uint8_t h, uint8_t level)
{
    const palette *p = &palettes[pal];
    uint8_t active = h == focus;
    const uint8_t *c = active ? p->act : p->bg;
    rect f = frame_of(h);
    int16_t zb = level_z(level), zf = zb - 10, zt = zb - 16, zc = zb - 18, zl = zb - 20;
    box(f, zb, zf, BEV, c, 0);
    /* The title bar, between its buttons. */
    rect tb = { f.x + BRD + BTN + 2, f.y + BRD, f.w - 2 * BRD - (BTN + 1) * 4 - 2, TB };
    box(tb, zf, zt, 2, c, 0);
    for (uint8_t b = 0; b < TB_BUTTONS; b++) {
        rect r = tb_button(h, b);
        plate(r, zt, c);
        edges(r, zc, 1, c, 0);
        int16_t x = r.x, y = r.y;
        v3_colour(active ? 250 : 20, active ? 250 : 22, active ? 250 : 30, 255);
        v3_width(24);
        switch (b) {
        case TB_MENU: /* a bar */
            line3(x + 4, y + 9, x + 14, y + 9, zl);
            break;
        case TB_MIN: /* a dot */
            line3(x + 8, y + 9, x + 10, y + 9, zl);
            line3(x + 8, y + 10, x + 10, y + 10, zl);
            break;
        case TB_MAX: /* a square */
            line3(x + 4, y + 4, x + 14, y + 4, zl);
            line3(x + 14, y + 4, x + 14, y + 14, zl);
            line3(x + 14, y + 14, x + 4, y + 14, zl);
            line3(x + 4, y + 14, x + 4, y + 4, zl);
            break;
        case TB_CLOSE: /* a cross */
            line3(x + 5, y + 5, x + 13, y + 13, zl);
            line3(x + 13, y + 5, x + 5, y + 13, zl);
            break;
        }
    }
    /* The resize corners: grooves across the border. */
    uint8_t lo[3];
    shade(lo, c, 120);
    colour3(lo);
    v3_width(16);
    int16_t x0 = f.x, y0 = f.y, x1 = f.x + f.w, y1 = f.y + f.h, g = 22;
    line3(x0 + g, y0, x0 + g, y0 + BRD, zf);
    line3(x1 - g, y0, x1 - g, y0 + BRD, zf);
    line3(x0 + g, y1 - BRD, x0 + g, y1, zf);
    line3(x1 - g, y1 - BRD, x1 - g, y1, zf);
    line3(x0, y0 + g, x0 + BRD, y0 + g, zf);
    line3(x1 - BRD, y0 + g, x1, y0 + g, zf);
    line3(x0, y1 - g, x0 + BRD, y1 - g, zf);
    line3(x1 - BRD, y1 - g, x1, y1 - g, zf);
    if (!has_picture(h)) {
        /* No picture (loading, failed, halted): a well for the words. */
        uint8_t well[3];
        shade(well, p->bg, 200);
        box(picture_of(h), zf, zf + 6, 2, well, 1);
    }
}

/* The widest part of the title bar's row from *x0 to *x1 that the
 * windows above h leave uncovered (in whole cells, as their text covers
 * it), so that a title partly under another window is centred where it
 * can be read. */
static void title_span(uint8_t h, int16_t row, int16_t *x0, int16_t *x1)
{
    int16_t a[MACH_MAX + 2], b[MACH_MAX + 2];
    uint8_t n = 1, i = 0;
    a[0] = *x0;
    b[0] = *x1;
    while (i < zn && zord[i] != h)
        i++;
    for (i++; i < zn; i++) {
        uint8_t g = zord[i];
        if (!open_here(g))
            continue;
        rect o = frame_of(g);
        if (row < o.y / 16 || row >= (o.y + o.h + 15) / 16)
            continue;
        int16_t c0 = o.x / 8 * 8, c1 = (o.x + o.w + 7) / 8 * 8;
        uint8_t m = n;
        for (uint8_t k = 0; k < m; k++) {
            if (c1 <= a[k] || c0 >= b[k])
                continue;
            if (c0 > a[k] && c1 < b[k] && n < MACH_MAX + 2) {
                a[n] = c1; /* split: the right part goes at the end */
                b[n++] = b[k];
                b[k] = c0;
            } else if (c0 > a[k]) {
                b[k] = c0;
            } else if (c1 < b[k]) {
                a[k] = c1;
            } else {
                b[k] = a[k]; /* all covered */
            }
        }
    }
    int16_t best = -1;
    for (uint8_t k = 0; k < n; k++)
        if (b[k] - a[k] > best) {
            best = b[k] - a[k];
            *x0 = a[k];
            *x1 = b[k];
        }
}

static void window_text(uint8_t h)
{
    rect f = frame_of(h), pic = picture_of(h);
    clear_cells(f);
    uint8_t fg = h == focus ? C_ACTIVE_INK : C_INK;
    rect tb = { f.x + BRD + BTN + 2, f.y + BRD, f.w - 2 * BRD - (BTN + 1) * 4 - 2, TB };
    uint8_t t[40];
    uint32_t n = 0;
    if (xp[h]) {
        const char *m = full_text ? "\xE2\x9A\x97 " : "\xC2\xA4 ";
        while (*m)
            t[n++] = (uint8_t)*m++;
    }
    const uint8_t *tt = title_of(h);
    uint32_t k = title_len(tt);
    memcpy(t + n, tt, k);
    n += k;
    uint8_t s = info[h].state;
    const char *suffix = s == MACH_PAUSED ? " (paused)" : s == MACH_EXITED ? " (exited)" : s == MACH_FAULTED ? " (faulted)" : "";
    while (*suffix)
        t[n++] = (uint8_t)*suffix++;
    int16_t x0 = tb.x, x1 = tb.x + tb.w;
    title_span(h, (tb.y + 2) / 16, &x0, &x1);
    if (x1 - x0 >= 24) /* a sliver: no title */
        text_centred(x0, x1, (tb.y + 2) / 16, t, n, fg);
    if (has_picture(h))
        return;
    /* Words where the picture would be. */
    int16_t row = (pic.y + pic.h / 2) / 16 - 1, col = (pic.x + 15) / 8, end = (pic.x + pic.w) / 8;
    if (s == MACH_LOADING) {
        str_at(col, row, end, "Starting\xE2\x80\xA6", C_INK);
    } else if (s == MACH_FAILED) {
        str_at(col, row, end, "Could not start:", C_INK);
        str_at(col, row + 1, end, failure_name(info[h].failure), C_INK);
    } else if (s == MACH_HALTED) {
        str_at(col, row - 1, end, "Stopped by Tersenet:", C_INK);
        str_at(col, row, end, device_name(info[h].exit_code), C_INK);
        str_at(col, row + 1, end, "kept making frames late.", C_INK);
        str_at(col, row + 2, end, auto_of(h) ? "Its state was saved: see the menu." : "Its state was not saved.", C_INK);
    }
}

static void draw_icon(uint8_t h)
{
    const palette *p = &palettes[pal];
    rect r = icon_of(h);
    box(r, -6, -15, 3, h == focus ? p->act : p->bg, 0);
    rect th = thumb_of(h);
    uint8_t well[3];
    shade(well, p->bg, 160);
    box((rect){ th.x - 1, th.y - 1, th.w + 2, th.h + 2 }, -15, -12, 1, well, 1);
}

static void icon_text(uint8_t h)
{
    rect r = icon_of(h);
    clear_cells(r);
    text_centred(r.x + 2, r.x + r.w - 2, (r.y + 54) / 16, title_of(h), 16, h == focus ? C_ACTIVE_INK : C_INK);
}

/* --- Popups: menus, drawers, dialogs ------------------------------------- */

enum { POP_NONE, POP_MENU, POP_DRAWER, POP_ROOT, POP_STYLE, POP_ASK, POP_OFFER };
/* Actions of menu items. */
enum {
    A_NONE, A_RESTORE, A_MINIMISE, A_MAXIMISE, A_LOWER, A_WS0, A_WS1, A_WS2, A_WS3, A_CLOSE, A_RESTORE_AUTO,
    A_MANUAL, A_PROG, A_FEED, A_AUTO, A_SAVE, A_SESSION, A_DISCARD, A_STYLE, A_PALETTE, A_BACKDROP, A_YES, A_NO, A_LATER,
};
#define MAX_ITEMS 24
static uint8_t pop, pop_n, pop_sel, pop_for, pop_keyboard;
static uint8_t item_act[MAX_ITEMS], item_arg[MAX_ITEMS];
static const uint8_t *item_text[MAX_ITEMS];
static uint8_t item_len[MAX_ITEMS];
static const char *pop_title;
static uint8_t question[300];
static uint16_t q_n;
static uint8_t sess_n; /* the session offered: its number of windows (0: none) */

static void item(uint8_t act, uint8_t arg, const void *text, uint8_t len)
{
    if (pop_n >= MAX_ITEMS)
        return;
    item_act[pop_n] = act;
    item_arg[pop_n] = arg;
    item_text[pop_n] = text;
    item_len[pop_n++] = len;
}
static void item_s(uint8_t act, uint8_t arg, const char *s) { item(act, arg, s, (uint8_t)slen(s)); }

/* The rows of a dialog's question (wrapped at `cols`): their starts. */
static uint16_t q_row[8];
static uint8_t q_rows;
static void wrap_question(uint8_t cols)
{
    uint16_t at = 0;
    q_rows = 0;
    while (at < q_n && q_rows < 7) {
        q_row[q_rows++] = at;
        /* Count characters up to `cols`, breaking at the last space. */
        uint16_t i = at, last_space = 0;
        uint8_t k = 0;
        while (i < q_n && k < cols) {
            if (question[i] == ' ')
                last_space = i;
            const uint8_t *p = question + i;
            utf8_next(&p);
            i = p - question;
            k++;
        }
        if (i < q_n && last_space > at)
            i = last_space + 1;
        at = i;
    }
    q_row[q_rows] = q_n;
}

/* The popup's rectangle and items' rows: a column of rows of text. */
static int16_t pop_x, pop_row0, pop_cols;

static void layout_popup(int16_t x, int16_t bottom_row, int16_t top_row_hint, uint8_t cols)
{
    uint8_t rows = pop_n + (pop_title ? 2 : 0);
    if (pop == POP_ASK || pop == POP_OFFER)
        rows = q_rows + 4;
    int16_t row0 = bottom_row >= 0 ? bottom_row - rows + 1 : top_row_hint;
    if (row0 < 1)
        row0 = 1;
    if (row0 + rows > 25)
        row0 = 25 - rows;
    int16_t w = cols * 8 + 24;
    if (x + w > 636)
        x = 636 - w;
    if (x < 4)
        x = 4;
    pop_x = x;
    pop_row0 = row0;
    pop_cols = cols;
    popup_r.x = x;
    popup_r.y = row0 * 16 - 8;
    popup_r.w = w;
    popup_r.h = rows * 16 + 16;
}

static uint8_t pop_row_of(uint8_t i) { return pop_row0 + (pop_title ? 2 : 0) + i; }

static void open_popup(uint8_t kind)
{
    pop = kind;
    popup_on = 1;
    pop_sel = 0;
    geom_dirty = draw_dirty = 1;
    /* The keyboard comes to the desktop while a popup is open. */
    mach_focus(0);
}

static void close_popup(void)
{
    if (!pop)
        return;
    pop = POP_NONE;
    popup_on = 0;
    pressed_launcher = 0xFF;
    geom_dirty = draw_dirty = 1;
    if (focus && live(focus))
        mach_focus(focus);
}

static void draw_popup(void)
{
    const palette *p = &palettes[pal];
    int16_t zb = POPUP_Z;
    box(popup_r, zb, zb - 24, 3, p->bg, 0);
    if (pop_title) {
        rect t = { popup_r.x + 4, pop_row0 * 16 - 2, popup_r.w - 8, 20 };
        box(t, zb - 24, zb - 32, 2, p->act, 0);
    }
    if (pop == POP_ASK || pop == POP_OFFER) {
        for (uint8_t i = 0; i < pop_n; i++) {
            int16_t bw = 72, gap = 12, x0 = popup_r.x + popup_r.w - (bw + gap) * (pop_n - i);
            rect r = { x0, (pop_row0 + q_rows + 3) * 16 - 4, bw, 24 };
            box(r, zb - 24, zb - (i == pop_sel ? 40 : 34), 2, i == pop_sel ? p->act : p->bg, 0);
        }
        return;
    }
    if (pop_sel < pop_n && item_act[pop_sel] != A_NONE) {
        rect s = { popup_r.x + 6, pop_row_of(pop_sel) * 16, popup_r.w - 12, 16 };
        box(s, zb - 24, zb - 30, 1, p->act, 0);
    }
    if (pop == POP_STYLE) {
        /* Swatches beside the palettes. */
        for (uint8_t i = 0; i < pop_n; i++)
            if (item_act[i] == A_PALETTE) {
                rect r = { popup_r.x + popup_r.w - 40, pop_row_of(i) * 16 + 2, 28, 12 };
                plate(r, zb - 32, palettes[item_arg[i]].act);
                /* Sunk edges a unit outside (clear of the corners, whose
                 * edges give a filled face its colour): the swatch shows
                 * on a row of its own colour. */
                v3_width(16);
                edges((rect){ r.x - 1, r.y - 1, r.w + 2, r.h + 2 }, zb - 32, 0, p->bg, 1);
            }
    }
}

static void popup_text(void)
{
    clear_cells(popup_r);
    int16_t c0 = pop_x / 8 + 2, c1 = c0 + pop_cols;
    if (pop_title)
        text_centred(popup_r.x, popup_r.x + popup_r.w, pop_row0, (const uint8_t *)pop_title, slen(pop_title), C_ACTIVE_INK);
    if (pop == POP_ASK || pop == POP_OFFER) {
        for (uint8_t r = 0; r < q_rows; r++)
            text_at(c0, pop_row0 + 2 + r, c1, question + q_row[r], q_row[r + 1] - q_row[r], C_INK);
        for (uint8_t i = 0; i < pop_n; i++) {
            int16_t bw = 72, gap = 12, x0 = popup_r.x + popup_r.w - (bw + gap) * (pop_n - i);
            text_centred(x0, x0 + bw, pop_row0 + q_rows + 3, item_text[i], item_len[i], i == pop_sel ? C_ACTIVE_INK : C_INK);
        }
        return;
    }
    for (uint8_t i = 0; i < pop_n; i++) {
        uint8_t fg = i == pop_sel && item_act[i] != A_NONE ? C_ACTIVE_INK : item_act[i] == A_NONE && pop_for != 0xFF ? C_DIM : C_INK;
        uint8_t col = c0;
        /* The current palette and backdrop are marked. */
        if ((item_act[i] == A_PALETTE && item_arg[i] == pal) || (item_act[i] == A_BACKDROP && item_arg[i] == backdrop))
            cells[pop_row_of(i) * 80 + c0 - 1] = cell(full_text ? 0x2713 : '*', fg);
        text_at(col, pop_row_of(i), c1, item_text[i], item_len[i], fg);
    }
}

/* --- Drawing it all ------------------------------------------------------ */

/* The backdrop's pattern (device 3), in the palette's darker shade. */
static void draw_backdrop(void)
{
    const palette *p = &palettes[pal];
    uint8_t c[3];
    shade(c, p->back, 200);
    vec_begin(v2buf, sizeof v2buf - 1);
    vec_colour(c[0], c[1], c[2], 255);
    vec_width(16);
    switch (backdrop) {
    case 1: /* dots */
        for (int16_t y = 8; y < PANEL_Y; y += 16)
            for (int16_t x = (y & 16) ? 12 : 0; x < 640; x += 24) {
                vec_move(x * 16, y * 16);
                vec_line(x * 16 + 16, y * 16);
            }
        break;
    case 2: /* diagonal lines */
        for (int16_t k = -PANEL_Y; k < 640; k += 24) {
            vec_move(k * 16, PANEL_Y * 16);
            vec_line((k + PANEL_Y) * 16, 0);
        }
        break;
    case 3: /* a grid */
        for (int16_t x = 0; x < 640; x += 32) {
            vec_move(x * 16, 0);
            vec_line(x * 16, PANEL_Y * 16);
        }
        for (int16_t y = 0; y < PANEL_Y; y += 32) {
            vec_move(0, y * 16);
            vec_line(640 * 16, y * 16);
        }
        break;
    case 4: /* bricks */
        for (int16_t y = 0; y < PANEL_Y; y += 16) {
            vec_move(0, y * 16);
            vec_line(640 * 16, y * 16);
            for (int16_t x = (y & 16) ? 16 : 0; x < 640; x += 32) {
                vec_move(x * 16, y * 16);
                vec_line(x * 16, (y + 16) * 16);
            }
        }
        break;
    }
    vec_limit++;
    vec_end();
    vec_submit_list(v2buf);
    back_dirty = 0;
}

/* The front panel is first in the 3D list and on rows 26-29 of the
 * text, which nothing else uses: both are made again only when what it
 * shows changes (the palette, the workspace, a button held, the minute). */
static uint32_t panel_key = 0xFFFFFFFF;
static uint16_t panel_len;
#define PANEL_ROW 26

/* The top window's text is kept apart, in top_cells, and written over
 * the rest row by row. While a drag moves or resizes the top window and
 * nothing else changes, everything below it (the panel, icons, the other
 * windows: their list and their text) is kept from the last full drawing
 * and only the top window is drawn again. */
static uint8_t only_top;
static uint8_t base_top;            /* the top window the base was made under (0: none kept) */
static uint16_t base_len;

/* The top window's text (window_text into top_cells), written over the
 * cells already written. */
static void top_text(uint8_t h)
{
    rect f = frame_of(h);
    tgt = top_cells;
    window_text(h);
    tgt = cells;
    int16_t c0 = f.x < 0 ? 0 : f.x / 8, c1 = (f.x + f.w + 7) / 8, r0 = f.y < 0 ? 0 : f.y / 16, r1 = (f.y + f.h + 15) / 16;
    if (c1 > 80)
        c1 = 80;
    if (r1 > PANEL_ROW)
        r1 = PANEL_ROW;
    for (int16_t y = r0; y < r1 && c1 > c0; y++)
        term_cells_write(y * 80 + c0, top_cells + y * 80 + c0, c1 - c0);
}

static void draw_all(void)
{
    uint32_t key = pal | (uint32_t)pressed_launcher << 8 | (terse_time() / 60 % 60) << 24;
    uint8_t panel = key != panel_key;
    uint16_t rows = panel ? 30 : PANEL_ROW;
    uint8_t top = pop ? 0 : top_here();
    if (only_top && !panel && top && top == base_top) {
        v3_begin(v3buf, sizeof v3buf - 1);
        v3_ptr = v3buf + base_len;
        uint8_t level = 0;
        for (uint8_t i = 0; i < zn; i++)
            level += open_here(zord[i]) && zord[i] != top;
        draw_window(top, level);
        v3_limit++;
        v3_end();
        v3_submit_list(v3buf);
        term_cells_write(0, cells, PANEL_ROW * 80);
        top_text(top);
        draw_dirty = only_top = 0;
        return;
    }
    only_top = 0;
    base_top = 0;
    uint32_t blank = cell(' ', C_INK);
    for (uint32_t *c = cells, *e = cells + rows * 80; c < e; c += 4) {
        c[0] = blank;
        c[1] = blank;
        c[2] = blank;
        c[3] = blank;
    }
    v3_begin(v3buf, sizeof v3buf - 1);
    if (panel) {
        draw_panel();
        panel_text();
        panel_len = v3_ptr - v3buf;
        panel_key = key;
    } else {
        v3_ptr = v3buf + panel_len;
    }
    draw_ws();
    /* Then the icons, the windows in the stacking order and any popup. */
    for (uint8_t h = 1; h <= MACH_MAX; h++)
        if (icon_here(h)) {
            draw_icon(h);
            icon_text(h);
        }
    uint8_t level = 0;
    for (uint8_t i = 0; i < zn; i++) {
        uint8_t h = zord[i];
        if (!open_here(h))
            continue;
        if (h == top) {
            /* What is below the top window, kept for drags. */
            base_len = v3_ptr - v3buf;
            base_top = top;
        }
        draw_window(h, level++);
        if (h != top)
            window_text(h);
    }
    if (pop) {
        draw_popup();
        popup_text();
    }
    v3_limit++;
    v3_end();
    v3_submit_list(v3buf);
    term_cells_write(0, cells, rows * 80);
    if (top)
        top_text(top);
    draw_dirty = 0;
}

/* --- Focus, raising, workspaces ----------------------------------------- */

/* Raises window h (restoring it if minimised, going to its workspace)
 * and gives it the keyboard if its machine can take it; h = 0: the
 * desktop takes the keyboard. */
static void focus_window(uint8_t h)
{
    focus = 0;
    if (h && shown(h)) {
        cur_ws = win[h].ws;
        win[h].min = 0;
        z_top(h);
        if (live(h) && mach_focus(h))
            focus = h;
    }
    if (!focus)
        mach_focus(0);
    geom_dirty = draw_dirty = 1;
}

static void focus_top(void)
{
    uint8_t t = top_here();
    if (t)
        focus_window(t);
    else {
        focus = 0;
        mach_focus(0);
        draw_dirty = 1;
    }
}

static void switch_ws(uint8_t n)
{
    if (n >= WORKSPACES)
        return;
    close_popup();
    cur_ws = n;
    focus_top();
    geom_dirty = draw_dirty = 1;
}

static void minimise(uint8_t h)
{
    win[h].min = 1;
    if (focus == h)
        focus = 0;
    focus_top();
}

static void maximise(uint8_t h)
{
    window *w = &win[h];
    if (w->max) {
        w->x = w->sx;
        w->y = w->sy;
        w->pw = w->spw;
        w->max = 0;
    } else {
        w->sx = w->x;
        w->sy = w->y;
        w->spw = w->pw;
        w->pw = MAX_PW;
        /* Left of the icons' column, which it would cover. */
        w->x = 640 - (IW + 8) - (MAX_PW + 2 * BRD) - 4;
        w->y = 10;
        w->max = 1;
    }
    clamp_window(h);
    focus_window(h);
}

static void close_window(uint8_t h)
{
    if (!in_use(h))
        return;
    mach_stop(h);
    info[h].state = MACH_NONE;
    win[h].known = 0;
    z_remove(h);
    if (focus == h)
        focus = 0;
    focus_top();
}

static void lower_window(uint8_t h)
{
    z_remove(h);
    for (uint8_t i = zn; i > 0; i--)
        zord[i] = zord[i - 1];
    zord[0] = h;
    zn++;
    focus_top();
}

/* The next (d = 1) or previous window on this workspace, minimised ones
 * too, in the stacking order. */
static void cycle(int8_t d)
{
    uint8_t list[MACH_MAX], n = 0;
    for (uint8_t i = 0; i < zn; i++)
        if (shown(zord[i]) && win[zord[i]].ws == cur_ws)
            list[n++] = zord[i];
    if (!n)
        return;
    /* The top is list[n - 1]: next is the one below it (the bottom of the
     * stack comes up), previous the bottom one. */
    uint8_t h = d > 0 ? list[n > 1 ? n - 2 : 0] : list[0];
    if (d > 0 && n > 1) {
        /* Send the top to the bottom so that repeated presses go round. */
        lower_window(list[n - 1]);
    }
    focus_window(h);
}

/* --- Starting programs --------------------------------------------------- */

static uint8_t bmsg[80], bmsg_n;
static uint32_t msg_until;

static void bar_msg(const char *a, const uint8_t *b, uint32_t bn)
{
    bmsg_n = 0;
    while (*a && bmsg_n < sizeof bmsg)
        bmsg[bmsg_n++] = (uint8_t)*a++;
    while (b && bn-- && *b && bmsg_n < sizeof bmsg)
        bmsg[bmsg_n++] = *b++;
    msg_until = terse_frame() + 180;
    draw_dirty = 1;
}

/* Starts `name` of feed `key` by identity, with the blob `arg` (if any);
 * paused and kept out of sight unless `run`. Returns the handle, 0 if none
 * is free. */
static uint8_t open_start(const uint8_t *key, const uint8_t *name, uint8_t len, const uint8_t *arg, uint8_t run)
{
    uint32_t h = mach_start_named(key, name, len);
    if (!h || h > MACH_MAX) {
        bar_msg(h ? "Not a program name" : "No room for another program: close a window first", 0, 0);
        return 0;
    }
    if (arg)
        mach_argument(h, arg);
    info[h].state = MACH_LOADING;
    memset(info[h].image, 0, 32);
    uint8_t n = len < 16 ? len : 16;
    memcpy(mname[h], name, n);
    mname[h][n] = 0;
    mtitle_state[h] = 0;
    prog_ix[h] = MAX_PROGS;
    win[h].known = 0;
    if (run) {
        new_window(h);
        focus_window(h);
    } else {
        mach_run(h, 0);
        oj_h = h;
        oj = OJ_LOAD;
    }
    return h;
}

static void start_builtin(const char *title)
{
    static const uint8_t zero[32];
    open_start(zero, (const uint8_t *)title, (uint8_t)slen(title), 0, 1);
}

static void open_manual(void)
{
    static const uint8_t zero[32];
    open_start(zero, (const uint8_t *)"reader", 6, manual_index, 1);
}

static void start_prog(uint8_t p)
{
    static const uint8_t zero[32];
    if (prog_known[p] && prog_title[p][0] != '?') {
        open_start(zero, prog_title[p], title_len(prog_title[p]), 0, 1);
        return;
    }
    uint8_t h = mach_start(prog_id[p]);
    if (!h) {
        bar_msg("No room for another program: close a window first", 0, 0);
        return;
    }
    info[h].state = MACH_LOADING;
    memcpy(info[h].image, prog_id[p], 32);
    mname[h][0] = 0;
    mtitle_state[h] = 0;
    win[h].known = 0;
    new_window(h);
    focus_window(h);
}

/* --- Open requests (as programs/shell) ----------------------------------- */

#define REQ_GAP 60
#define REFUSED_GAP 600
#define HDR_LEN (TDOC_HEAD + 48)
#define MAX_FORMATS 8
static uint8_t open_wait;
static uint32_t open_next[MACH_MAX + 1];
static uint8_t oj_req[82], oj_hdr[HDR_LEN];
static uint8_t oj_doc;
static content_req oj_creq;
static uint8_t oj_chandle;
static uint8_t fmt_key[MAX_FORMATS][32], fmt_name[MAX_FORMATS][48], fmt_len[MAX_FORMATS], fmt_n;

static const feed_name *name_of(const uint8_t *key)
{
    for (uint8_t i = 0; i < names_n; i++)
        if (!memcmp(names[i].key, key, 32))
            return &names[i];
    return 0;
}

static void q_add(const uint8_t *p, uint32_t n)
{
    while (n-- && q_n < sizeof question)
        question[q_n++] = *p++;
}
static void q_str(const char *s) { q_add((const uint8_t *)s, slen(s)); }
static void q_short(const uint8_t *key)
{
    static const char hex[] = "0123456789abcdef";
    for (uint8_t i = 0; i < 3; i++) {
        uint8_t h[2] = { (uint8_t)hex[key[i] >> 4], (uint8_t)hex[key[i] & 15] };
        q_add(h, 2);
    }
    q_str("\xE2\x80\xA6");
    for (uint8_t i = 29; i < 32; i++) {
        uint8_t h[2] = { (uint8_t)hex[key[i] >> 4], (uint8_t)hex[key[i] & 15] };
        q_add(h, 2);
    }
}

static void read_xp(uint8_t h)
{
    uint8_t e[32];
    uint32_t r;
    xp[h] = 0;
    for (uint8_t i = 0; (r = mach_experimental(h, i, e)) && r <= MACH_XP_GRANTED; i++)
        if (r > xp[h])
            xp[h] = r;
}

static void ask(void)
{
    q_n = 0;
    const uint8_t *t = title_of(oj_from);
    q_add(t, title_len(t));
    if (oj_req[0] == OPEN_BLOB && oj_hdr[0] == 'T' && oj_hdr[1] == 'E') {
        q_str(" asks to start an unpublished program ");
        q_add(oj_hdr + 16, title_len(oj_hdr + 16));
        q_str(" (");
        q_short(oj_req + 1);
        q_str(").");
    } else {
        const uint8_t *key = oj_doc ? oj_hdr + 5 : oj_req + 1;
        const uint8_t *name = oj_doc ? oj_hdr + TDOC_HEAD : oj_req + 34;
        q_str(" asks to start ");
        q_add(name, oj_doc ? oj_hdr[37] : oj_req[33]);
        q_str(" by ");
        const feed_name *n = name_of(key);
        if (n && n->len) {
            q_add(n->name, n->len);
            q_str(" ");
        }
        q_short(key);
        q_str(oj_doc ? " to open a document." : ".");
    }
    read_xp(oj_h);
    if (xp[oj_h])
        q_str(xp[oj_h] == MACH_XP_GRANTED ? " It uses an experimental device: not part of Tersenet's standard."
                                          : " It can use an experimental device; here it runs without it.");
    oj = OJ_ASK;
    close_popup();
    pop_n = 0;
    pop_title = "Start a program?";
    item_s(A_YES, 0, "Yes");
    item_s(A_NO, 0, "No");
    wrap_question(40);
    layout_popup(160, -1, 8, 40);
    open_popup(POP_ASK);
}

static void open_done(void)
{
    oj = OJ_IDLE;
    oj_h = 0;
    geom_dirty = draw_dirty = 1;
}

static void answer(uint8_t yes)
{
    if (oj != OJ_ASK)
        return;
    pop = POP_NONE;
    popup_on = 0;
    if (!yes) {
        open_next[oj_from] = terse_frame() + REFUSED_GAP;
        if (oj_h) {
            mach_stop(oj_h);
            info[oj_h].state = MACH_NONE;
        }
        uint8_t back = oj_from;
        open_done();
        focus_window(live(back) ? back : 0);
        return;
    }
    if (oj_doc && fmt_n < MAX_FORMATS) {
        memcpy(fmt_key[fmt_n], oj_hdr + 5, 32);
        fmt_len[fmt_n] = oj_hdr[37];
        memcpy(fmt_name[fmt_n++], oj_hdr + TDOC_HEAD, oj_hdr[37]);
    }
    uint8_t h = oj_h;
    mach_run(h, 1);
    open_done();
    win[h].known = 0;
    new_window(h);
    focus_window(h);
}

static uint8_t format_allowed(void)
{
    for (uint8_t i = 0; i < fmt_n; i++)
        if (!memcmp(fmt_key[i], oj_hdr + 5, 32) && fmt_len[i] == oj_hdr[37]
            && !memcmp(fmt_name[i], oj_hdr + TDOC_HEAD, fmt_len[i]))
            return 1;
    return 0;
}

static void blob_head(void)
{
    static const uint8_t zero[32];
    const uint8_t *id = oj_req + 1;
    oj = OJ_IDLE;
    if (oj_creq.status != STATUS_DONE) {
        bar_msg(oj_creq.status == STATUS_NOT_FOUND ? "Could not open: not found" : "Could not open: the fetch failed", 0, 0);
        return;
    }
    uint32_t n = oj_creq.length;
    if (n >= 32 && !memcmp(oj_hdr, "TERS", 4)) {
        uint8_t h = mach_start(id);
        if (!h) {
            bar_msg("No room for another program: close a window first", 0, 0);
            return;
        }
        mach_run(h, 0);
        info[h].state = MACH_LOADING;
        memcpy(info[h].image, id, 32);
        mname[h][0] = 0;
        mtitle_state[h] = 0;
        oj_h = h;
        oj = OJ_LOAD;
        return;
    }
    if (n >= TDOC_HEAD + 1 && !memcmp(oj_hdr, "TDOC", 4) && !oj_hdr[4] && oj_hdr[37] && oj_hdr[37] <= 48
        && n >= TDOC_HEAD + oj_hdr[37]) {
        const uint8_t *name = oj_hdr + TDOC_HEAD;
        if (!memcmp(oj_hdr + 5, zero, 32)) {
            open_start(zero, name, oj_hdr[37], id, 1);
            return;
        }
        oj_doc = 1;
        uint8_t ok = format_allowed();
        if (open_start(oj_hdr + 5, name, oj_hdr[37], id, ok) && !ok)
            return;
        oj_doc = 0;
        return;
    }
    open_start(zero, (const uint8_t *)"reader", 6, id, 1);
}

static void take_request(void)
{
    static const uint8_t zero[32];
    if (oj != OJ_IDLE || !open_wait)
        return;
    uint8_t h = 1;
    while (!(open_wait >> (h - 1) & 1))
        h++;
    open_wait &= ~(1 << (h - 1));
    if (!mach_request(h, oj_req))
        return;
    uint32_t now = terse_frame();
    if (h != focus || (int32_t)(now - open_next[h]) < 0)
        return;
    open_next[h] = now + REQ_GAP;
    oj_from = h;
    oj_h = 0;
    oj_doc = 0;
    if (oj_req[0] == OPEN_PROGRAM) {
        uint8_t builtin = !memcmp(oj_req + 1, zero, 32);
        open_start(oj_req + 1, oj_req + 34, oj_req[33], 0, builtin);
        return;
    }
    if ((oj_chandle = content_get(&oj_creq, oj_req + 1, 0, HDR_LEN, oj_hdr)))
        oj = OJ_GET;
    else
        bar_msg("Could not open: the desktop is busy", 0, 0);
}

static void open_changed(uint8_t h, uint8_t state)
{
    if (oj != OJ_LOAD || h != oj_h)
        return;
    if (state == MACH_PAUSED) {
        ask();
        return;
    }
    mach_stop(h);
    info[h].state = MACH_NONE;
    open_done();
    uint8_t image = oj_req[0] == OPEN_BLOB && !oj_doc;
    bar_msg("Could not start ", oj_doc ? oj_hdr + TDOC_HEAD : image ? oj_hdr + 16 : oj_req + 34,
            oj_doc ? oj_hdr[37] : image ? 16 : oj_req[33]);
}

/* --- Records: style and session ----------------------------------------- */

static content_req style_req, style_save_req;
static uint8_t style_buf[2], style_handle;

static void save_style(void)
{
    style_buf[0] = pal;
    style_buf[1] = backdrop;
    record_save(&style_save_req, "style", style_buf, 2);
}

#define SESS_HEAD 3
#define SESS_WIN 14
static content_req sess_req, sess_save_req, sess_del_req;
static uint8_t sess_buf[SESS_HEAD + SESS_WIN * MACH_MAX], sess_handle, sess_save_handle;
static uint8_t save_left, save_bad, save_n;

static void put16(uint8_t *p, int16_t v)
{
    p[0] = (uint8_t)v;
    p[1] = (uint8_t)((uint16_t)v >> 8);
}
static int16_t get16(const uint8_t *p) { return (int16_t)(p[0] | p[1] << 8); }

/* Every running or paused window into slots 0, 1, ... in the stacking
 * order; the record follows once all are stored. */
static void save_session(void)
{
    uint8_t n = 0;
    if (save_left)
        return;
    for (uint8_t i = 0; i < zn; i++) {
        uint8_t h = zord[i], s = info[h].state;
        if (shown(h) && (s == MACH_RUNNING || s == MACH_PAUSED) && mach_snapshot(h, n)) {
            uint8_t *b = sess_buf + SESS_HEAD + SESS_WIN * n;
            window *w = &win[h];
            b[0] = w->ws;
            b[1] = w->min | w->max << 1 | (h == focus) << 2;
            put16(b + 2, w->x);
            put16(b + 4, w->y);
            put16(b + 6, w->pw);
            put16(b + 8, w->ix);
            put16(b + 10, w->iy);
            put16(b + 12, w->max ? w->spw : 0);
            n++;
        }
    }
    if (!n) {
        bar_msg("No programs to save", 0, 0);
        return;
    }
    sess_buf[0] = 1;
    sess_buf[1] = n;
    sess_buf[2] = cur_ws;
    save_left = save_n = n;
    save_bad = 0;
    sess_n = 0;
}

static void snapshot_done(uint8_t status)
{
    if (!save_left)
        return;
    save_bad |= status != 1;
    if (--save_left)
        return;
    if (save_bad) {
        bar_msg("Could not save the session", 0, 0);
        return;
    }
    for (uint8_t k = save_n; k < MACH_MAX; k++)
        mach_snapshot_delete(k);
    sess_save_handle = record_save(&sess_save_req, "session", sess_buf, SESS_HEAD + SESS_WIN * save_n);
}

static void restore_session(void)
{
    uint8_t n = sess_n, fh = 0;
    mach_snapshot_record si;
    sess_n = 0;
    for (uint8_t k = 0; k < n; k++) {
        uint32_t h = mach_restore(k);
        if (!h) {
            bar_msg("No room for another program: close a window first", 0, 0);
            break;
        }
        info[h].state = MACH_LOADING;
        memset(info[h].image, 0, 32);
        uint8_t len = mach_snapshot_info(k, &si) && si.name_len ? si.name_len : 0;
        if (len > 16)
            len = 16;
        memcpy(mname[h], si.name, len);
        mname[h][len] = 0;
        mtitle_state[h] = 0;
        prog_ix[h] = MAX_PROGS;
        const uint8_t *b = sess_buf + SESS_HEAD + SESS_WIN * k;
        window *w = &win[h];
        w->ws = b[0] < WORKSPACES ? b[0] : 0;
        w->min = b[1] & 1;
        w->max = b[1] >> 1 & 1;
        w->x = get16(b + 2);
        w->y = get16(b + 4);
        w->pw = get16(b + 6);
        w->ix = get16(b + 8);
        w->iy = get16(b + 10);
        w->spw = get16(b + 12);
        w->sx = 24;
        w->sy = 10;
        w->known = 1;
        clamp_window(h);
        z_top(h);
        if (b[1] & 4)
            fh = h;
    }
    cur_ws = sess_buf[2] < WORKSPACES ? sess_buf[2] : 0;
    if (fh)
        focus_window(fh);
    else
        focus_top();
    geom_dirty = draw_dirty = 1;
}

static void discard_session(void)
{
    for (uint8_t k = 0; k < sess_n; k++)
        mach_snapshot_delete(k);
    record_delete(&sess_del_req, "session");
    sess_n = 0;
    bar_msg("Session discarded", 0, 0);
}

/* --- Automatic snapshots ------------------------------------------------- */

static void refresh_auto(void)
{
    mach_snapshot_record r;
    uint8_t changed = 0;
    for (uint8_t k = 0; k < MACH_MAX; k++) {
        mach_snapshot_info(MACH_AUTO_SLOT(1) + k, &r);
        mach_snapshot_record *o = &auto_rec[k];
        if (r.present != o->present || r.frames != o->frames || r.time != o->time || memcmp(r.image, o->image, 4)
            || r.name_len != o->name_len) {
            memcpy(o, &r, sizeof r);
            changed = 1;
        }
    }
    if (!changed)
        return;
    auto_n = 0;
    for (uint8_t k = 0; k < MACH_MAX; k++)
        if (auto_rec[k].present)
            auto_list[auto_n++] = MACH_AUTO_SLOT(1) + k;
    draw_dirty = 1;
}

static const uint8_t *snapshot_title(const mach_snapshot_record *r)
{
    static uint8_t t[17];
    if (r->name_len) {
        uint8_t n = r->name_len < 16 ? r->name_len : 16;
        memcpy(t, r->name, n);
        t[n] = 0;
        return t;
    }
    uint8_t p = prog_of(r->image);
    return p < MAX_PROGS && prog_known[p] ? prog_title[p] : (const uint8_t *)"?";
}

static void restore_auto(uint8_t slot)
{
    mach_snapshot_record *r = &auto_rec[slot - MACH_AUTO_SLOT(1)];
    uint8_t old = slot - MACH_AUTO_SLOT(0);
    window keep = win[old];
    uint8_t had = 0;
    if (info[old].state == MACH_HALTED && !memcmp(info[old].image, r->image, 32)) {
        mach_stop(old);
        info[old].state = MACH_NONE;
        z_remove(old);
        had = 1;
    }
    uint32_t h = mach_restore(slot);
    if (!h) {
        bar_msg("No room for another program: close a window first", 0, 0);
        return;
    }
    info[h].state = MACH_LOADING;
    memset(info[h].image, 0, 32);
    const uint8_t *t = r->name_len ? snapshot_title(r) : (const uint8_t *)"";
    memcpy(mname[h], t, title_len(t));
    mname[h][title_len(t)] = 0;
    mtitle_state[h] = 0;
    prog_ix[h] = MAX_PROGS;
    if (had) {
        win[h] = keep;
        z_top(h);
    } else {
        win[h].known = 0;
        new_window(h);
    }
    focus_window(h);
}

/* --- Menus and drawers --------------------------------------------------- */

static void window_menu(uint8_t h, uint8_t keyboard)
{
    close_popup();
    pop_n = 0;
    pop_title = 0;
    pop_for = h;
    item_s(win[h].min || win[h].max ? A_RESTORE : A_NONE, 0, "Restore");
    item_s(win[h].min ? A_NONE : A_MINIMISE, 0, "Minimise");
    item_s(win[h].max ? A_NONE : A_MAXIMISE, 0, "Maximise");
    item_s(A_LOWER, 0, "Lower");
    for (uint8_t i = 0; i < WORKSPACES; i++) {
        static const char *const to[WORKSPACES] = { "To workspace One", "To workspace Two", "To workspace Three", "To workspace Four" };
        item_s(win[h].ws == i ? A_NONE : A_WS0 + i, 0, to[i]);
    }
    if (info[h].state == MACH_HALTED && auto_of(h))
        item_s(A_RESTORE_AUTO, 0, "Restore saved state");
    item_s(A_CLOSE, 0, "Close            Alt+F4");
    rect r = win[h].min ? icon_of(h) : tb_button(h, TB_MENU);
    layout_popup(r.x, -1, (r.y + r.h + 15) / 16 + 1, 23);
    pop_keyboard = keyboard;
    open_popup(POP_MENU);
    if (keyboard)
        while (pop_sel < pop_n && item_act[pop_sel] == A_NONE)
            pop_sel++;
}

static void drawer(uint8_t d)
{
    close_popup();
    pop_n = 0;
    pop_title = 0;
    pop_for = d;
    if (d == D_READING) {
        item_s(A_MANUAL, 0, "Manual");
        uint8_t p = prog_named("reader");
        if (p < MAX_PROGS)
            item(A_PROG, p, "Reader", 6);
        p = prog_named("soft-reader");
        if (p < MAX_PROGS)
            item(A_PROG, p, "Soft reader", 11);
    } else if (d == D_PROGRAMS) {
        item_s(A_MANUAL, 0, "Manual");
        for (uint8_t i = 0; i < prog_n && pop_n < MAX_ITEMS - 2; i++)
            item(prog_known[i] ? A_PROG : A_NONE, i, prog_known[i] ? prog_title[i] : (const uint8_t *)"\xE2\x80\xA6",
                 prog_known[i] ? title_len(prog_title[i]) : 3);
        for (uint8_t i = 0; i < fprog_n && pop_n < MAX_ITEMS - 1; i++)
            item(A_FEED, i, fprog[i].name, fprog[i].len > 20 ? 20 : fprog[i].len);
        for (uint8_t i = 0; i < auto_n && pop_n < MAX_ITEMS; i++) {
            const uint8_t *t = snapshot_title(&auto_rec[auto_list[i] - MACH_AUTO_SLOT(1)]);
            static uint8_t saved[MACH_MAX][24];
            uint8_t n = title_len(t);
            memcpy(saved[i], "Saved: ", 7);
            memcpy(saved[i] + 7, t, n);
            item(A_AUTO, auto_list[i], saved[i], 7 + n);
        }
    } else {
        item_s(A_STYLE, 0, "Style Manager");
        item_s(A_SAVE, 0, "Save session");
        item_s(sess_n ? A_SESSION : A_NONE, 0, "Restore session");
        item_s(sess_n ? A_DISCARD : A_NONE, 0, "Discard session");
    }
    rect t = tab_rect(d);
    layout_popup(t.x - 16, 25, 0, 22);
    open_popup(POP_DRAWER);
}

static void root_menu(int16_t x, int16_t y)
{
    close_popup();
    pop_n = 0;
    pop_title = "Workspace";
    item_s(A_MANUAL, 0, "Manual");
    item_s(A_STYLE, 0, "Style Manager");
    item_s(A_SAVE, 0, "Save session");
    item_s(sess_n ? A_SESSION : A_NONE, 0, "Restore session");
    layout_popup(x, -1, y / 16, 18);
    open_popup(POP_ROOT);
}

static void style_manager(void)
{
    close_popup();
    pop_n = 0;
    pop_title = "Style Manager";
    item_s(A_NONE, 0, "Colour");
    for (uint8_t i = 0; i < PALETTES; i++)
        item_s(A_PALETTE, i, palettes[i].name);
    item_s(A_NONE, 0, "Backdrop");
    for (uint8_t i = 0; i < BACKDROPS; i++)
        item_s(A_BACKDROP, i, backdrops[i]);
    layout_popup(200, -1, 3, 24);
    open_popup(POP_STYLE);
    pop_sel = 1 + pal;
}

static void offer_session(void)
{
    close_popup();
    q_n = 0;
    q_str("Restore your last session (");
    char d[2] = { (char)('0' + sess_n), 0 };
    q_str(d);
    q_str(sess_n == 1 ? " program)?" : " programs)?");
    pop_n = 0;
    pop_title = "Session";
    item_s(A_SESSION, 0, "Restore");
    item_s(A_DISCARD, 0, "Discard");
    item_s(A_LATER, 0, "Not now");
    wrap_question(44);
    layout_popup(140, -1, 9, 44);
    open_popup(POP_OFFER);
}

/* Carries out item i of the popup. */
static void choose(uint8_t i)
{
    if (i >= pop_n)
        return;
    uint8_t a = item_act[i], arg = item_arg[i], kind = pop, h = pop_for;
    if (a == A_NONE)
        return;
    if (kind == POP_ASK) {
        answer(a == A_YES);
        return;
    }
    if (kind != POP_STYLE || a == A_STYLE)
        close_popup();
    switch (a) {
    case A_RESTORE:
        if (win[h].min)
            focus_window(h);
        else if (win[h].max)
            maximise(h);
        break;
    case A_MINIMISE: minimise(h); break;
    case A_MAXIMISE: maximise(h); break;
    case A_LOWER: lower_window(h); break;
    case A_WS0: case A_WS1: case A_WS2: case A_WS3:
        win[h].ws = a - A_WS0;
        if (focus == h)
            focus = 0;
        focus_top();
        break;
    case A_CLOSE: close_window(h); break;
    case A_RESTORE_AUTO: restore_auto(MACH_AUTO_SLOT(h)); break;
    case A_MANUAL: open_manual(); break;
    case A_PROG: start_prog(arg); break;
    case A_FEED: open_start(fprog[arg].key, fprog[arg].name, fprog[arg].len, 0, 1); break;
    case A_AUTO: restore_auto(arg); break;
    case A_SAVE: save_session(); break;
    case A_SESSION: restore_session(); break;
    case A_DISCARD: discard_session(); break;
    case A_STYLE: style_manager(); break;
    case A_PALETTE:
        pal = arg;
        set_palette();
        save_style();
        back_dirty = draw_dirty = 1;
        pop_sel = i;
        break;
    case A_BACKDROP:
        backdrop = arg;
        save_style();
        back_dirty = draw_dirty = 1;
        pop_sel = i;
        break;
    default: break;
    }
}

static void popup_key(uint8_t key)
{
    if (pop == POP_ASK && (key == KEY_Y || key == KEY_N)) {
        answer(key == KEY_Y);
        return;
    }
    if (key == KEY_ESCAPE) {
        if (pop == POP_ASK)
            answer(0);
        else
            close_popup();
        return;
    }
    uint8_t across = pop == POP_ASK || pop == POP_OFFER;
    int8_t d = 0;
    if (key == KEY_DOWN || (across && key == KEY_RIGHT) || key == KEY_TAB)
        d = 1;
    else if (key == KEY_UP || (across && key == KEY_LEFT))
        d = -1;
    if (d) {
        uint8_t s = pop_sel;
        for (uint8_t k = 0; k < pop_n; k++) {
            s = (s + pop_n + d) % pop_n;
            if (item_act[s] != A_NONE)
                break;
        }
        pop_sel = s;
        draw_dirty = 1;
        return;
    }
    if (key == KEY_ENTER || key == KEY_SPACE)
        choose(pop_sel);
}

/* The item at (x, y), or MAX_ITEMS. */
static uint8_t popup_item_at(int16_t x, int16_t y)
{
    if (pop == POP_ASK || pop == POP_OFFER) {
        for (uint8_t i = 0; i < pop_n; i++) {
            int16_t bw = 72, gap = 12, x0 = popup_r.x + popup_r.w - (bw + gap) * (pop_n - i);
            rect r = { x0, (pop_row0 + q_rows + 3) * 16 - 4, bw, 24 };
            if (in_rect(r, x, y))
                return i;
        }
        return MAX_ITEMS;
    }
    int16_t row = y / 16 - pop_row_of(0);
    return row >= 0 && row < pop_n && x >= popup_r.x && x < popup_r.x + popup_r.w ? row : MAX_ITEMS;
}

/* --- The pointer --------------------------------------------------------- */

enum { DRAG_NONE, DRAG_MOVE, DRAG_SIZE, DRAG_ICON, DRAG_PRESS };
static uint8_t drag, drag_h, drag_corner, drag_moved;
static int16_t drag_dx, drag_dy, anchor_x, anchor_y;
static uint8_t buttons_was;
static uint32_t last_click_frame;
static uint8_t last_click_h;

/* Which part of window h's frame (x, y) is on: 0 none, 1 title, 2 border
 * (drag_corner: bit 0 left, bit 1 top, bit 2 right, bit 3 bottom), 3 + b a
 * title bar button. */
static uint8_t frame_part(uint8_t h, int16_t x, int16_t y)
{
    rect f = frame_of(h);
    if (!in_rect(f, x, y))
        return 0;
    for (uint8_t b = 0; b < TB_BUTTONS; b++)
        if (in_rect(tb_button(h, b), x, y))
            return 3 + b;
    int16_t g = 20;
    uint8_t c = (x < f.x + BRD) | (y < f.y + BRD) << 1 | (x >= f.x + f.w - BRD) << 2 | (y >= f.y + f.h - BRD) << 3;
    /* Near a corner along a border: that corner. */
    if (c) {
        if (x < f.x + g)
            c |= 1;
        if (x >= f.x + f.w - g)
            c |= 4;
        if (y < f.y + g)
            c |= 2;
        if (y >= f.y + f.h - g)
            c |= 8;
        drag_corner = c;
        return 2;
    }
    if (y < f.y + BRD + TB)
        return 1;
    return 0; /* over the picture (no picture yet: the well) */
}

/* The window whose frame is at (x, y) on this workspace, topmost first. */
static uint8_t window_at(int16_t x, int16_t y)
{
    for (int8_t i = zn - 1; i >= 0; i--) {
        uint8_t h = zord[i];
        if (open_here(h) && in_rect(frame_of(h), x, y))
            return h;
    }
    return 0;
}

static uint8_t icon_at(int16_t x, int16_t y)
{
    for (int8_t i = zn - 1; i >= 0; i--) {
        uint8_t h = zord[i];
        if (icon_here(h) && in_rect(icon_of(h), x, y))
            return h;
    }
    return 0;
}

static void press(int16_t x, int16_t y, uint8_t b)
{
    if (pop) {
        if (in_rect(popup_r, x, y)) {
            uint8_t i = popup_item_at(x, y);
            if (i < MAX_ITEMS && item_act[i] != A_NONE) {
                pop_sel = i;
                draw_dirty = 1;
                drag = DRAG_PRESS;
                drag_h = 0xFE; /* chosen at the release */
            }
            return;
        }
        if (pop == POP_ASK || pop == POP_OFFER)
            return; /* a dialog waits for its answer */
        close_popup();
        /* A press on the tab that opened a drawer only closes it. */
        for (uint8_t d = 0; d < DRAWERS; d++)
            if (in_rect(tab_rect(d), x, y))
                return;
    }
    uint8_t h = window_at(x, y);
    if (h) {
        uint8_t part = frame_part(h, x, y);
        if (h != focus || h != top_here())
            focus_window(h);
        if (b & BUTTON_SECONDARY) {
            window_menu(h, 0);
            return;
        }
        if (part == 1) {
            uint32_t now = terse_frame();
            if (last_click_h == h && now - last_click_frame < 24) {
                last_click_h = 0;
                maximise(h);
                return;
            }
            last_click_h = h;
            last_click_frame = now;
            drag = DRAG_MOVE;
            drag_h = h;
            drag_dx = x - win[h].x;
            drag_dy = y - win[h].y;
        } else if (part == 2) {
            rect f = frame_of(h);
            drag = DRAG_SIZE;
            drag_h = h;
            /* The opposite corner stays. */
            anchor_x = drag_corner & 1 ? f.x + f.w : f.x;
            anchor_y = drag_corner & 2 ? f.y + f.h : f.y;
        } else if (part >= 3) {
            drag = DRAG_PRESS;
            drag_h = h;
            drag_corner = part - 3;
            if (part - 3 == TB_MENU)
                window_menu(h, 0);
        }
        return;
    }
    h = icon_at(x, y);
    if (h) {
        drag = DRAG_ICON;
        drag_h = h;
        drag_moved = 0;
        drag_dx = x - win[h].ix;
        drag_dy = y - win[h].iy;
        return;
    }
    if (y >= PANEL_Y) {
        for (uint8_t i = 0; i < WORKSPACES; i++)
            if (in_rect(ws_rect(i), x, y)) {
                switch_ws(i);
                return;
            }
        for (uint8_t d = 0; d < DRAWERS; d++)
            if (in_rect(tab_rect(d), x, y)) {
                drawer(d);
                return;
            }
        for (uint8_t i = 0; i < LAUNCHERS; i++)
            if (in_rect(launcher_rect(i), x, y)) {
                pressed_launcher = i;
                draw_dirty = 1;
                drag = DRAG_PRESS;
                drag_h = 0xF0 | i;
                return;
            }
        return;
    }
    if (b & BUTTON_SECONDARY) {
        root_menu(x, y);
        return;
    }
    /* The backdrop: the keyboard to the desktop. */
    focus = 0;
    mach_focus(0);
    draw_dirty = 1;
}

static void drag_to(int16_t x, int16_t y)
{
    window *w = &win[drag_h];
    if (drag == DRAG_MOVE) {
        int16_t nx = x - drag_dx, ny = snap_y(y - drag_dy);
        if (nx == w->x && ny == w->y)
            return;
        w->x = nx;
        w->y = ny;
        w->max = 0;
        clamp_window(drag_h);
        only_top = !draw_dirty;
        geom_dirty = draw_dirty = 1;
        return;
    } else if (drag == DRAG_SIZE) {
        int16_t dx = x > anchor_x ? x - anchor_x : anchor_x - x, dy = y > anchor_y ? y - anchor_y : anchor_y - y;
        int16_t pw_x = dx - 2 * BRD, pw_y = (dy - TB - 2 * BRD) * 4 / 3;
        int16_t pw = drag_corner & 5 ? pw_x : pw_y;
        if ((drag_corner & 5) && (drag_corner & 10) && pw_y > pw)
            pw = pw_y;
        if (pw < MIN_PW)
            pw = MIN_PW;
        if (pw > MAX_PW)
            pw = MAX_PW;
        pw &= ~3;
        int16_t fw = pw + 2 * BRD, fh = ph_of(pw) + TB + 2 * BRD;
        int16_t nx = drag_corner & 1 ? anchor_x - fw : anchor_x;
        int16_t ny = drag_corner & 2 ? anchor_y - fh : anchor_y;
        if (pw == w->pw && nx == w->x && snap_y(ny) == w->y)
            return;
        w->pw = pw;
        w->x = nx;
        w->y = ny;
        w->max = 0;
        clamp_window(drag_h);
        only_top = !draw_dirty;
        geom_dirty = draw_dirty = 1;
        return;
    } else if (drag == DRAG_ICON) {
        int16_t nx = x - drag_dx, ny = ((y - drag_dy - 10 + 8) / 16) * 16 + 10;
        if (nx < 0)
            nx = 0;
        if (nx > 640 - IW)
            nx = 640 - IW;
        if (ny < 10)
            ny = 10;
        if (ny > DESK_B - IH)
            ny = ((DESK_B - IH - 10) / 16) * 16 + 10;
        if (nx == w->ix && ny == w->iy)
            return;
        w->ix = nx;
        w->iy = ny;
        drag_moved = 1;
    } else {
        return;
    }
    geom_dirty = draw_dirty = 1;
}

static void release(int16_t x, int16_t y)
{
    uint8_t d = drag, h = drag_h;
    drag = DRAG_NONE;
    if (d == DRAG_ICON && !drag_moved) {
        focus_window(h);
        return;
    }
    if (d != DRAG_PRESS)
        return;
    if (h == 0xFE) {
        uint8_t i = popup_item_at(x, y);
        if (i == pop_sel)
            choose(i);
        return;
    }
    if (h >= 0xF0) {
        uint8_t i = h & 0x0F;
        pressed_launcher = 0xFF;
        draw_dirty = 1;
        if (!in_rect(launcher_rect(i), x, y))
            return;
        if (i == L_MANUAL)
            open_manual();
        else if (i == L_PROGRAMS)
            drawer(D_PROGRAMS);
        else if (i == L_STYLE)
            style_manager();
        else
            start_builtin(launcher_prog[i]);
        return;
    }
    if (!in_rect(tb_button(h, drag_corner), x, y))
        return;
    if (drag_corner == TB_MIN)
        minimise(h);
    else if (drag_corner == TB_MAX)
        maximise(h);
    else if (drag_corner == TB_CLOSE)
        close_window(h);
}

static void pointer(int16_t x, int16_t y, uint8_t b)
{
    uint8_t pressed = b & ~buttons_was;
    buttons_was = b;
    if (pressed) {
        press(x, y, b);
        return;
    }
    if (b && drag) {
        drag_to(x, y);
        return;
    }
    if (!b && drag)
        release(x, y);
    /* Over a menu: the item under the pointer is chosen. */
    if (pop && in_rect(popup_r, x, y) && pop != POP_STYLE) {
        uint8_t i = popup_item_at(x, y);
        if (i < MAX_ITEMS && item_act[i] != A_NONE && i != pop_sel) {
            pop_sel = i;
            draw_dirty = 1;
        }
    }
}

/* --- Keys (the desktop has the keyboard) --------------------------------- */

static void key(uint8_t k, uint8_t mods)
{
    if (pop) {
        popup_key(k);
        return;
    }
    uint8_t alt = mods & MOD_ALT, ctrl = mods & MOD_CONTROL;
    uint8_t t = top_here();
    switch (k) {
    case KEY_TAB:
        cycle(mods & MOD_SHIFT ? -1 : 1);
        return;
    case KEY_F4:
        if (alt && t)
            close_window(t);
        return;
    case KEY_SPACE:
        if (t)
            window_menu(t, 1);
        return;
    case KEY_LEFT:
    case KEY_RIGHT:
        if (!alt || ctrl)
            switch_ws((cur_ws + (k == KEY_RIGHT ? 1 : WORKSPACES - 1)) % WORKSPACES);
        return;
    case KEY_ESCAPE:
        if (t)
            focus_window(t);
        return;
    case KEY_S:
        save_session();
        return;
    default:
        if (k >= KEY_1 && k <= KEY_4)
            switch_ws(k - KEY_1);
        return;
    }
}

/* --- Feeds' programs and names ------------------------------------------- */

static void take_programs(void)
{
    uint32_t at = 0, len = progs_req.length;
    fprog_n = 0;
    while (at + 2 + 109 <= len && fprog_n < MAX_FEED_PROGS) {
        const uint8_t *r = progs_buf + at;
        const uint8_t *e = r + 2;
        uint8_t n = e[108];
        feed_prog *f = &fprog[fprog_n++];
        memcpy(f->key, e, 32);
        f->len = n > 48 ? 48 : n;
        memcpy(f->name, e + 109, f->len);
        f->local = r[1] & TIMELINE_LOCAL;
        at += 1 + r[0];
    }
}

static void take_names(void)
{
    uint32_t at = 0, len = names_req.length;
    names_n = 0;
    while (at + 2 + 32 <= len && names_n < MAX_NAMES) {
        const uint8_t *r = names_buf + at;
        feed_name *n = &names[names_n++];
        memcpy(n->key, r + 2, 32);
        n->len = r[0] - 33 > 48 ? 48 : r[0] - 33;
        memcpy(n->name, r + 34, n->len);
        at += 1 + r[0];
    }
}

/* --- Events -------------------------------------------------------------- */

static void handle(void)
{
    switch (ev.type) {
    case EV_HOME:
        /* The keyboard is the desktop's; a window key the host kept for
         * the shell comes with it. */
        if (oj == OJ_ASK) {
            answer(0);
        }
        focus = 0;
        draw_dirty = 1;
        if (ev.a)
            key(ev.a, ev.b);
        else
            close_popup();
        break;
    case EV_OPEN_REQUESTED:
        if (ev.a >= 1 && ev.a <= MACH_MAX)
            open_wait |= 1 << (ev.a - 1);
        break;
    case EV_MACHINE_CHANGED: {
        uint8_t h = ev.a;
        info[h].state = ev.b;
        open_changed(h, ev.b);
        if (ev.b == MACH_HALTED) {
            mach_info(h, &info[h]);
            refresh_auto();
            bar_msg("Tersenet stopped ", title_of(h), title_len(title_of(h)));
        }
        if (h == focus && !live(h))
            focus = 0;
        geom_dirty = draw_dirty = 1;
        break;
    }
    case EV_MACHINE_PRESSED: {
        uint8_t h = ev.a;
        if (pop && pop != POP_ASK && pop != POP_OFFER)
            close_popup();
        if (pop)
            break;
        if (h >= 1 && h <= MACH_MAX && shown(h) && (h != focus || h != top_here() || win[h].min))
            focus_window(h);
        break;
    }
    case EV_KEY_DOWN:
        key(ev.a, ev.b);
        break;
    case EV_POINTER:
        pointer(EV_POINTER_X(ev), EV_POINTER_Y(ev), EV_POINTER_BUTTONS(ev));
        break;
    case EV_FEEDS_UPDATED:
        progs_again = names_again = 1;
        break;
    case EV_SNAPSHOT_DONE:
        snapshot_done(ev.b);
        break;
    case EV_CONTENT_DONE:
        if (oj == OJ_GET && ev.a == oj_chandle && oj_creq.status != STATUS_PENDING) {
            oj_chandle = 0;
            blob_head();
        } else if (ev.a == progs_handle && progs_req.status != STATUS_PENDING) {
            progs_handle = 0;
            if (progs_req.status == STATUS_DONE)
                take_programs();
        } else if (ev.a == names_handle && names_req.status != STATUS_PENDING) {
            names_handle = 0;
            if (names_req.status == STATUS_DONE)
                take_names();
        } else if (ev.a == sess_handle && sess_req.status != STATUS_PENDING) {
            sess_handle = 0;
            uint8_t *b = sess_buf;
            if (sess_req.status == STATUS_DONE && b[0] == 1 && b[1] && b[1] <= MACH_MAX
                && sess_req.length == SESS_HEAD + SESS_WIN * b[1]) {
                sess_n = b[1];
                if (!pop && !oj)
                    offer_session();
            }
        } else if (ev.a == sess_save_handle && sess_save_req.status != STATUS_PENDING) {
            sess_save_handle = 0;
            bar_msg(sess_save_req.status == STATUS_DONE ? "Session saved" : "Could not save the session", 0, 0);
        } else if (ev.a == style_handle && style_req.status != STATUS_PENDING) {
            style_handle = 0;
            if (style_req.status == STATUS_DONE && style_req.length == 2 && style_buf[0] < PALETTES && style_buf[1] < BACKDROPS) {
                pal = style_buf[0];
                backdrop = style_buf[1];
                set_palette();
                back_dirty = draw_dirty = 1;
            }
        }
        for (uint8_t h = 1; h <= MACH_MAX; h++) {
            if (mtitle_state[h] == 1 && mtitle_handle[h] == ev.a && mtitle_req[h].status != STATUS_PENDING) {
                mtitle_state[h] = 2;
                mtitle[h][0] = 0;
                if (mtitle_req[h].status == STATUS_DONE && mtitle_req[h].length == 32) {
                    memcpy(mtitle[h], mtitle_hdr[h] + 16, 16);
                    mtitle[h][16] = 0;
                }
                draw_dirty = 1;
            }
        }
        for (uint8_t i = 0; i < prog_n; i++) {
            if (prog_asked[i] == ev.a && !prog_known[i] && prog_req[i].status != STATUS_PENDING) {
                prog_asked[i] = 0;
                if (prog_req[i].status == STATUS_DONE)
                    memcpy(prog_title[i], prog_hdr[i] + 16, 16);
                else
                    memcpy(prog_title[i], "?", 2);
                prog_known[i] = 1;
                draw_dirty = 1;
            }
        }
        break;
    }
}

/* The message line: over the top of the desktop for three seconds, in
 * the shell's frame. Drawn as a one-row popup when no other is open. */
static void show_message(void)
{
    if (!bmsg_n || pop)
        return;
    pop_n = 0;
    pop_title = 0;
    item(A_NONE, 0, bmsg, bmsg_n);
    uint8_t cols = bmsg_n > 60 ? 60 : bmsg_n;
    layout_popup(320 - cols * 4 - 12, -1, 1, cols);
    pop = POP_MENU;
    popup_on = 1;
    pop_for = 0xFF; /* a message: in ink */
    pop_sel = MAX_ITEMS;
    geom_dirty = 1;
}

int main(void)
{
    full_text = terse_has_full_text();
    term_cmd(TERM_CURSOR_OFF);
    vec_style(VEC_STYLE_CLEAN);
    set_palette();
    while (prog_n < MAX_PROGS && mach_builtin(prog_n, prog_id[prog_n]))
        prog_n++;
    style_handle = record_load(&style_req, "style", 0, 2, style_buf);
    sess_handle = record_load(&sess_req, "session", 0, sizeof sess_buf, sess_buf);
    if (terse_argument(oj_req + 1)) {
        oj_req[0] = OPEN_BLOB;
        prog_ix[0] = MAX_PROGS;
        memcpy(mname[0], "terse-host", 10);
        if ((oj_chandle = content_get(&oj_creq, oj_req + 1, 0, HDR_LEN, oj_hdr)))
            oj = OJ_GET;
    }
    uint8_t last_state[MACH_MAX + 1] = { 0 };
    uint8_t showing_msg = 0;
    for (;;) {
        if (progs_again && !progs_handle && (progs_handle = content_programs(&progs_req, 0, sizeof progs_buf, progs_buf)))
            progs_again = 0;
        if (names_again && !names_handle && (names_handle = content_names(&names_req, 0, sizeof names_buf, names_buf)))
            names_again = 0;
        for (uint8_t h = 1; h <= MACH_MAX; h++) {
            if (mtitle_state[h] == 0 && (has_picture(h) || info[h].state == MACH_HALTED) && prog_ix[h] == MAX_PROGS
                && (mtitle_handle[h] = content_get(&mtitle_req[h], info[h].image, 0, 32, mtitle_hdr[h])))
                mtitle_state[h] = 1;
        }
        for (uint8_t i = 0; i < prog_n; i++)
            if (!prog_known[i] && !prog_asked[i])
                prog_asked[i] = content_get(&prog_req[i], prog_id[i], 0, 32, prog_hdr[i]);
        while (terse_event_pop(&ev))
            handle();
        take_request();
        for (uint8_t h = 1; h <= MACH_MAX; h++) {
            mach_info(h, &info[h]);
            if (info[h].state != last_state[h]) {
                uint8_t s = info[h].state;
                if (s == MACH_NONE) {
                    mtitle_state[h] = 0;
                    if (win[h].known) {
                        win[h].known = 0;
                        z_remove(h);
                        if (focus == h)
                            focus = 0;
                    }
                } else if (shown(h) && !win[h].known) {
                    new_window(h);
                }
                last_state[h] = s;
                prog_ix[h] = prog_of(info[h].image);
                read_xp(h);
                geom_dirty = draw_dirty = 1;
            }
        }
        if (terse_frame() % 15 == 0)
            refresh_auto();
        /* The clock's minute. */
        if (terse_time() / 60 % 60 != clock_min)
            draw_dirty = 1;
        /* The message: shown while it lasts. */
        if (bmsg_n && (int32_t)(terse_frame() - msg_until) >= 0) {
            bmsg_n = 0;
            if (showing_msg) {
                pop = POP_NONE;
                popup_on = 0;
                showing_msg = 0;
                geom_dirty = draw_dirty = 1;
            }
        }
        if (bmsg_n && !pop) {
            show_message();
            showing_msg = 1;
            draw_dirty = 1;
        }
        if (showing_msg && pop != POP_MENU)
            showing_msg = 0;
        if (geom_dirty)
            place_all();
        if (back_dirty)
            draw_backdrop();
        if (draw_dirty)
            draw_all();
        terse_wait_frame();
    }
}
