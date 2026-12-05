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
 * their edges as line art. The launchers lie flat on the panel as CDE's
 * do, and they and the drawers' items have coloured pictures in the
 * spirit of CDE's icons (filled shapes, dark outlines, light edges, a
 * soft shadow; see Icons), as do the clock's dial and the date's
 * calendar page. Text is the terminal's (device 2), so a title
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
 * Applications and Shared Files are windows of the desktop's own (Shell
 * windows): the same frames and title bars, stacked among the programs'
 * windows as device 8's shell windows; any size, their content (a grid
 * of pictures with names) laid out for it.
 *
 * Mouse: a press on a picture raises and focuses its window; drag a title
 * bar to move, a border or corner to resize (4:3), double-click a title
 * to maximise or restore; the title bar's buttons: the window menu (left),
 * minimise, maximise and close (right). A minimised window is an icon on
 * the desktop showing its live picture; a click restores it, a drag moves
 * it. The front panel: the clock and the date, launchers (Manual, Simple reader,
 * Reader, Sheet, Low Bell, Stillwind, all programs, the style
 * manager), the workspace buttons One to Four, and drawers (the tabs above
 * three launchers) that pop up lists: reading, all programs (and the
 * programs of the feeds the user follows, and states Tersenet saved), and
 * the session. A press on the backdrop with the second button opens the
 * workspace menu. What the pointer is over is lit (see Hover): a
 * launcher raised, a button lit, an item in the selection colour; after
 * a short while on a launcher its name shows under it.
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

/* terse build: --ram-pages 20 --device 2:0 --device 3:0 --device 4:0 --device 8:0 --device 9:0 --optional 10:0 --hint screen=1024x768 */

#include <stdint.h>
#include "terse.h"
#include "manual_id.h"

#define BUDGET 125000u
#define MAX_PROGS 20
#define MAX_FEED_PROGS 12
#define MAX_NAMES 16
#define MAX_ITEMS 24 /* in a menu or drawer */

/* Geometry, in screen units (adapts dynamically to terse_screen_size():
 * 640x480 minimum/default, or 1024x768 when granted by the host). */
static int16_t SW = 640, SH = 480;
static int16_t SCOLS = 80, SROWS = 30;
static int16_t PANEL_Y = 410, DESK_B = 408, PANEL_X0 = 0, PANEL_ROW_V = 25;
static int16_t MAX_PW = 492, DEF_PW = 320;
#define BRD 4            /* a window's border */
#define BEV 2            /* the bevel of a border */
#define TB 20            /* its title bar */
#define BTN 18           /* a title bar button */
#define MIN_PW 160       /* the smallest picture (4:3) */
#define IW 72            /* an icon */
#define IH 70
#define WORKSPACES 4
#define LEVEL 24         /* sixteenths of depth between stacked windows */
/* The desktop's own windows (Shell windows): device 8's shell windows. */
#define W_APPS MACH_SHELL_WINDOW(1)
#define W_FILES MACH_SHELL_WINDOW(2)
#define NWIN (MACH_MAX + 2)
static uint8_t is_sw(uint8_t h) { return h > MACH_MAX; }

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
static uint32_t prog_size[MAX_PROGS];
static uint8_t prog_n, prog_known[MAX_PROGS], prog_asked[MAX_PROGS];
static content_req prog_req[MAX_PROGS];
static uint8_t prog_hdr[MAX_PROGS][32];
/* The built-ins: first those the host carries (`builtin`, prog_base of
 * them), then the program feed's (programs records with PROGRAM_BUILTIN,
 * SPEC §content.feeds), which the host gets from the relays: prog_local
 * says whether its image is here yet. */
static uint8_t prog_base, prog_local[MAX_PROGS];
static uint8_t prog_label[MAX_PROGS][24];

/* Custom program icons from SPEC §image.hints (`icon-blob=<n>`) + §image.blobs. */
#define PICON_POOL 4096
#define PICON_TAIL 3072
#define PICON_MAX 1024
static uint8_t picon_pool[PICON_POOL];
static uint16_t picon_off[MAX_PROGS], picon_len[MAX_PROGS], picon_used;
static uint8_t picon_state[MAX_PROGS]; /* 0: unchecked, 1: queued, 2: done */
static uint8_t picon_tail[PICON_TAIL];
static content_req picon_req;
static uint8_t picon_h, picon_cur, picon_phase; /* phase 1: tail, phase 2: blob */

typedef struct {
    uint8_t key[32];
    uint8_t len, local;
    uint8_t name[48];
} feed_prog;
static feed_prog fprog[MAX_FEED_PROGS];
static uint8_t fprog_n;
static uint8_t progs_buf[(MAX_PROGS + MAX_FEED_PROGS) * 160];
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

/* The name shown for a program, by its image's title: the two readers
 * have names of their own ("soft-reader" is the Reader, "reader" the
 * Simple reader); others their title. NUL-terminated within 16 bytes, as
 * titles are (title_len). */
static const uint8_t *shown_title(const uint8_t *t)
{
    uint32_t n = title_len(t);
    if (n == 11 && !memcmp(t, "soft-reader", 11))
        return (const uint8_t *)"Reader";
    if (n == 6 && !memcmp(t, "reader", 6))
        return (const uint8_t *)"Simple reader";
    return t;
}

static const uint8_t *prog_display_name(const uint8_t *t, uint8_t *out_len)
{
    const uint8_t *d = shown_title(t);
    *out_len = (uint8_t)title_len(d);
    return d;
}

static const uint8_t *title_of(uint8_t h)
{
    static const uint8_t unknown[] = "?";
    if (is_sw(h))
        return (const uint8_t *)(h == W_APPS ? "Applications" : "Shared Files");
    uint8_t p = prog_ix[h];
    if (p < MAX_PROGS && prog_known[p])
        return shown_title(prog_title[p]);
    if (mtitle_state[h] == 2 && mtitle[h][0])
        return mtitle[h];
    return mname[h][0] ? mname[h] : unknown;
}

/* --- Windows ------------------------------------------------------------- */

typedef struct {
    uint8_t ws, min, max, known;
    int16_t x, y;       /* the frame's top left */
    int16_t pw, ph;     /* the picture's size (a machine's: 4:3) */
    int16_t sx, sy, spw, sph; /* before maximising */
    int16_t ix, iy;     /* the icon */
} window;
/* The shell windows (SPEC §machines.shell): Applications and Shared Files
 * are windows of the desktop's own, drawn in its screen and stacked among
 * the machines' windows as device 8's shell windows 9 and 10, so that
 * they have the same frames, title bars and buttons, move, resize,
 * minimise, raise and go round with Alt+Tab as any program's window.
 * Their content is laid out for their size: resizing one reflows it. */
static window win[NWIN + 1];
static uint8_t zord[NWIN], zn; /* windows open, from the bottom */
static uint8_t sw_open[NWIN - MACH_MAX];
static uint8_t focus;               /* 0: the desktop has the keyboard */
static uint8_t cur_ws;
static uint8_t cascade;

enum { OJ_IDLE, OJ_GET, OJ_LOAD, OJ_ASK };
static uint8_t oj, oj_from, oj_h;

static uint8_t in_use(uint8_t h) { return is_sw(h) ? sw_open[h - W_APPS] : info[h].state != MACH_NONE; }
/* A machine waiting for the user's answer is in use but not shown. */
static uint8_t shown(uint8_t h) { return in_use(h) && !(h == oj_h && (oj == OJ_LOAD || oj == OJ_ASK)); }
static uint8_t live(uint8_t h)
{
    if (is_sw(h))
        return 0;
    uint8_t s = info[h].state;
    return s == MACH_LOADING || s == MACH_RUNNING || s == MACH_PAUSED;
}
/* A shell window's content counts as its picture. */
static uint8_t has_picture(uint8_t h)
{
    if (is_sw(h))
        return 1;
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
    rect r = { w->x, w->y, w->pw + 2 * BRD, w->ph + TB + 2 * BRD };
    return r;
}
static rect picture_of(uint8_t h)
{
    window *w = &win[h];
    rect r = { w->x + BRD, w->y + BRD + TB, w->pw, w->ph };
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

/* A shell window's content: at least two grid cells across and one down,
 * at most the desktop above the panel. */
#define SW_MIN_W 200
#define SW_MIN_H 72
static int16_t sw_max_w(void) { return SW - 2 * BRD; }
static int16_t sw_max_h(void) { return DESK_B - 10 - TB - 2 * BRD; }

static void clamp_window(uint8_t h)
{
    window *w = &win[h];
    if (is_sw(h)) {
        if (w->pw > sw_max_w())
            w->pw = sw_max_w();
        if (w->pw < SW_MIN_W)
            w->pw = SW_MIN_W;
        if (w->ph > sw_max_h())
            w->ph = sw_max_h();
        if (w->ph < SW_MIN_H)
            w->ph = SW_MIN_H;
    } else {
        if (w->pw < MIN_PW)
            w->pw = MIN_PW;
        if (w->pw > MAX_PW)
            w->pw = MAX_PW;
        w->pw &= ~3;
        w->ph = ph_of(w->pw);
    }
    int16_t fw = w->pw + 2 * BRD, fh = w->ph + TB + 2 * BRD;
    /* Wholly on the screen: a picture cut at its edge would be scaled. */
    if (w->x > SW - fw)
        w->x = SW - fw;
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

/* The grid of a shell window's content (Applications, Shared Files):
 * cells GRID_CW wide and GRID_CH high, as many across as fit. */
#define GRID_COLS 4
#define GRID_CW   96
#define GRID_CH   48

/* The window `h` is new: its place on the current workspace. */
static void new_window(uint8_t h)
{
    window *w = &win[h];
    if (w->known)
        return;
    w->ws = cur_ws;
    w->min = w->max = 0;
    if (is_sw(h)) {
        /* Four cells across, Applications five rows down, Shared Files
         * three; near the top, a little apart. */
        w->pw = GRID_COLS * GRID_CW + 20; /* and the scroll bar */
        w->ph = (h == W_APPS ? 5 : 3) * GRID_CH + 22;
        w->x = (SW - w->pw - 2 * BRD) / 2 + (h == W_FILES ? 24 : -24);
        w->y = h == W_FILES ? 58 : 26;
    } else {
        /* Cascaded two rows apart: each title stays on a row of its own. */
        uint8_t k = cascade++ % 5;
        w->pw = DEF_PW;
        w->x = 24 + 36 * k;
        w->y = 10 + 32 * k;
    }
    /* The icons: a column of five at the right, then another. */
    w->ix = SW - (IW + 8) * (1 + (h - 1) / 5);
    w->iy = 10 + 80 * ((h - 1) % 5);
    w->known = 1;
    clamp_window(h);
    z_top(h);
}

/* --- Places and the stacking order -------------------------------------- */

static uint8_t popup_on;
static rect popup_r;

/* Every window's place and frame (device 8), in the stacking order: a
 * shell window's frame is its whole window (or icon), where the
 * desktop's screen shows its content. */
static void place_all(void)
{
    for (uint8_t h = 1; h <= NWIN; h++)
        if (is_sw(h) ? !shown(h) || win[h].ws != cur_ws : in_use(h) && (!shown(h) || win[h].ws != cur_ws)) {
            if (!is_sw(h))
                mach_place(h, 0, 0, 0, 0);
            mach_stack(h, 0, 0, 0, 0);
        }
    for (uint8_t i = 0; i < zn; i++) {
        uint8_t h = zord[i];
        if (!shown(h) || win[h].ws != cur_ws)
            continue;
        rect f = win[h].min ? icon_of(h) : frame_of(h);
        if (is_sw(h)) {
            mach_stack(h, f.x, f.y, f.w, f.h);
            continue;
        }
        rect p = win[h].min ? thumb_of(h) : picture_of(h);
        if (!has_picture(h))
            p.w = p.h = 0; /* loading, failed, halted: words in the frame */
        /* The frame clamped to the screen as device 8 clamps it. */
        int16_t x0 = f.x < 0 ? 0 : f.x, x1 = f.x + f.w > SW ? SW : f.x + f.w;
        int16_t px0 = p.x < 0 ? 0 : p.x;
        int16_t pw = p.x < 0 ? p.w + p.x : p.w;
        if (px0 + pw > SW)
            pw = SW - px0;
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

static uint32_t cells[128 * 48];
/* The top window's text, apart (draw_all): the cells under its frame. */
static uint32_t top_cells[128 * 48];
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
    if (c1 > SCOLS)
        c1 = SCOLS;
    if (r1 > SROWS)
        r1 = SROWS;
    uint32_t blank = cell(' ', C_INK);
    for (int16_t y = r0 < 0 ? 0 : r0; y < r1; y++)
        for (uint32_t *c = tgt + y * SCOLS + c0, *e = tgt + y * SCOLS + c1; c < e; c++)
            *c = blank;
}

/* Writes UTF-8 `s` (at most n bytes, or to a 0) at a cell, cut at column
 * `end`; returns the cells written. */
static uint8_t text_at(int16_t col, int16_t row, int16_t end, const uint8_t *s, uint32_t n, uint8_t fg)
{
    const uint8_t *p = s, *e = s + n;
    uint8_t k = 0;
    if (row < 0 || row >= SROWS)
        return 0;
    if (end > SCOLS)
        end = SCOLS;
    while (p < e && *p && col < end) {
        uint16_t c = utf8_next(&p);
        if (c >= 0x1100 && term_is_wide(c))
            c = '?';
        if (col >= 0)
            tgt[row * SCOLS + col] = cell(c, fg);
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
    if (c1 > SCOLS)
        c1 = SCOLS;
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
        tgt[row * SCOLS + c1 - 1] = cell(0x2026, fg);
        return;
    }
    text_at(col, row, c1, s, n, fg);
}

/* --- Drawing: the 3D list ------------------------------------------------ */

static uint8_t v3buf[16000];
static uint8_t v2buf[12000];

/* (x, y) at depth z (sixteenths, negative: towards the viewer) placed so
 * that the reference eye sees it at (x, y) on the glass. */
static void p3s(int16_t out[3], int32_t x, int32_t y, int32_t z) /* x, y in sixteenths */
{
    int32_t s = 960 * 16 + z;
    out[0] = (SW * 8) + (x - (SW * 8)) * s / (960 * 16);
    out[1] = (SH * 8) + (y - (SH * 8)) * s / (960 * 16);
    out[2] = z;
}
static void p3(int16_t out[3], int32_t x, int32_t y, int32_t z) { p3s(out, x * 16, y * 16, z); }

static void colour3(const uint8_t c[3]) { v3_colour(c[0], c[1], c[2], 255); }

/* The faces and segments in the 3D list so far, which §vector3d.list caps
 * (256 faces, 131,072 faces x segments): kept with the parts of the list
 * that are kept between drawings. */
typedef struct {
    uint16_t f, s;
} v3n;
static v3n nk;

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
    nk.f += 5;
    nk.s += 4;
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
    nk.f++;
}

static void line3(int32_t x0, int32_t y0, int32_t x1, int32_t y1, int16_t z)
{
    int16_t a[3], b[3];
    p3(a, x0, y0, z);
    p3(b, x1, y1, z);
    v3_move(a[0], a[1], a[2]);
    v3_line(b[0], b[1], b[2]);
    nk.s++;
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
    nk.s += 4;
}

/* --- The front panel ----------------------------------------------------- */

enum { L_FILES, L_EDITOR, L_READER, L_SOFT, L_STYLE, L_PROGRAMS, L_HELP, L_TRASH, LAUNCHERS };
static const int16_t launcher_x[LAUNCHERS] = { 100, 146, 192, 404, 450, 496, 544, 590 };
static const char *const launcher_name[LAUNCHERS] = {
    "File Manager", "Text Editor", "Simple reader",
    "Reader", "Style Manager", "Applications", "Help", "Trash"
};
static const char *const launcher_prog[LAUNCHERS] = {
    0, 0, "reader",
    "soft-reader", 0, 0, "reader", 0
};
/* Drawers: their tabs above these launchers. */
enum { D_READING, D_PROGRAMS, D_SESSION, DRAWERS };
static const uint8_t drawer_at[DRAWERS] = { L_EDITOR, L_PROGRAMS, L_STYLE };
static const char *const ws_name[WORKSPACES] = { "One", "Two", "Three", "Four" };

static rect launcher_rect(uint8_t i)
{
    rect r = { (int16_t)(PANEL_X0 + launcher_x[i]), (int16_t)(PANEL_Y + 14), 44, 50 };
    return r;
}
static rect tab_rect(uint8_t d)
{
    rect r = { (int16_t)(PANEL_X0 + launcher_x[drawer_at[d]] + 4), (int16_t)(PANEL_Y + 2), 36, 10 };
    return r;
}
static rect ws_rect(uint8_t i)
{
    rect r = { (int16_t)(PANEL_X0 + 244 + 80 * (i & 1)), (int16_t)(PANEL_Y + (i < 2 ? 4 : 36)), 76, 26 };
    return r;
}
static rect clock_r = { 6, 418, 44, 56 }, date_r = { 52, 418, 44, 56 }, panel_r = { 0, 410, 640, 70 };

static uint8_t pressed_launcher = 0xFF;

/* Hover. The control under the pointer (with no button held) is lit in
 * the CDE manner: a launcher, the clock or the date raised, a drawer's
 * tab, a workspace button or a title bar button lit, a desktop icon
 * outlined, a menu's or a drawer's item and a shell window's grid item
 * in the selection colour. Only the shell's own areas get the pointer
 * (SPEC §machines.input): over a program's picture nothing comes, so
 * what was lit stays lit until the pointer comes back to the shell, or
 * a press on the picture (a machine pressed event) puts it out.
 *
 * The highlights are the last part of the 3D list (after hl_len): a
 * change of hover draws only that part and writes only the text cells of
 * the item it left and the item it came to (draw_hover). After a short
 * hover on a launcher, its name shows under it (the tip; not after a
 * press on it, until the pointer has been on another control). */
enum { HV_NONE, HV_LAUNCHER, HV_TAB, HV_WS, HV_CLOCK, HV_DATE, HV_ICON, HV_TBB, HV_GRID };
static uint8_t hv, hv_a, hv_b;          /* the kind, its handle or index, a button or an item */
static uint8_t hover_dirty;             /* the highlights to draw again (draw_hover) */
static uint8_t ptr_away = 1;            /* no pointer seen yet, or it went to a picture */
static uint32_t hv_since;               /* the frame the hover began */
static uint8_t tip = 0xFF, tip_drawn = 0xFF; /* the launcher whose name shows; its text written */
static uint32_t tip_key; static uint8_t tip_held; /* no name after a press, until another control */
#define TIP_DELAY 36                    /* frames */
static uint16_t hl_len;                 /* the 3D list before the highlights */
static v3n hl_n;
static int16_t win_zb[NWIN + 1];        /* each window's depth when last drawn */
/* What the text cells show lit: a popup's item, a hovered grid item, the
 * selected item of the shell window with the keyboard. */
static uint8_t d_pop = 0xFF, d_gh, d_gi, d_fh, d_fi;

/* --- Icons --------------------------------------------------------------
 * Coloured pictures in the spirit of the 1990s CDE icons: filled shapes
 * (faces) with dark outlines, light and dark accents and a soft shadow,
 * drawn on a grid of 64 x 64 steps: on the front panel a step is half a
 * screen unit (a picture 32 units wide), in a drawer less than a quarter.
 *
 * A host that fills faces colours each from the lines whose two ends are
 * at its corners, or else from the colour in effect when it was given: so
 * a shape's outline runs a little outside it, its corners clear of the
 * face's, and the face keeps its own colour. A host that does not fill
 * faces shows the outlines and the accents as line art (the faces still
 * hide what is behind them). */

enum {
    IC_HELP, IC_NEWS, IC_BOOK, IC_SHEET, IC_BELL, IC_TOWER, IC_FOLDER, IC_PALETTE, IC_SPARKS, IC_SKETCH, IC_HOLO,
    IC_REPORTS, IC_SHIP, IC_FISH, IC_MAIL, IC_HELLO, IC_NOTE, IC_WINDOW, IC_APPS, IC_DISK, IC_TRASH, IC_NONE,
};

static const uint8_t K_INK[3] = { 26, 28, 36 }, K_PAPER[3] = { 240, 238, 230 }, K_WHITE[3] = { 255, 255, 255 },
                     K_GREY_L[3] = { 212, 214, 218 }, K_GREY[3] = { 166, 168, 176 }, K_GREY_D[3] = { 112, 116, 128 },
                     K_SLATE[3] = { 88, 100, 132 }, K_TEAL[3] = { 48, 140, 150 }, K_TEAL_L[3] = { 120, 206, 214 },
                     K_BLUE[3] = { 52, 86, 180 }, K_SKY[3] = { 148, 188, 224 }, K_RED[3] = { 204, 52, 48 },
                     K_WINE[3] = { 150, 40, 48 }, K_MAGENTA[3] = { 196, 62, 176 }, K_ORANGE[3] = { 236, 128, 40 },
                     K_YELLOW[3] = { 242, 206, 58 }, K_GOLD[3] = { 222, 170, 58 }, K_GOLD_D[3] = { 156, 106, 30 },
                     K_GOLD_L[3] = { 250, 230, 150 }, K_GREEN[3] = { 72, 156, 80 },
                     K_TAN[3] = { 206, 170, 116 }, K_BROWN[3] = { 128, 86, 48 };

static int32_t ic_x, ic_y; /* the grid's top left on the glass, sixteenths */
static int32_t ic_k;       /* a step on the glass, 256ths of a sixteenth */
static int16_t ic_z;       /* the depth of the next shape */
static int16_t ic_floor;   /* the depth of what the picture lies on */
static uint8_t ic_small;   /* in a drawer: no shadow, fewer accents */
static uint8_t ic_local;   /* made for the cache: the grid's top left at 0, 0 */
static uint16_t ic_w;          /* the line width in effect */
static const uint8_t *ic_c;   /* the colour in effect (0: another) */

static void ic_width(uint16_t w)
{
    if (w != ic_w)
        v3_width(w);
    ic_w = w;
}

/* The grid's points as the reference eye sees them on the glass (p3s,
 * which is a scale about the screen's middle at any one depth: taken at
 * the picture's depth for all its shapes, a few sixteenths apart). */
static int32_t ic_gx(int8_t x) { return ic_x + (x * ic_k >> 8); }
static int32_t ic_gy(int8_t y) { return ic_y + (y * ic_k >> 8); }
static void ic_at(int16_t o[3], int32_t x, int32_t y, int16_t z)
{
    o[0] = (int16_t)x;
    o[1] = (int16_t)y;
    o[2] = z;
}

/* A picture's grid: its top left (x, y) in sixteenths, k eighths of a
 * sixteenth a step, lying at depth `floor`. */
static void ic_setup(int32_t x, int32_t y, int32_t k, int16_t floor)
{
    int32_t s = 960 * 16 + floor;
    /* Made for a cache: relative to the point a copy is moved to. */
    int32_t c = ic_local ? 0 : SW * 8, d = ic_local ? 0 : SH * 8;
    ic_x = c + (x - c) * s / (960 * 16);
    ic_y = d + (y - d) * s / (960 * 16);
    ic_k = k * 32 * s / (960 * 16);
    ic_floor = floor;
    ic_w = 0xFFFF;
    ic_c = 0;
}

/* The faces of a convex shape of n corners (3 to 8) at depth z. */
static void ic_faces(uint8_t n, const int16_t v[][3])
{
    uint8_t k = 1;
    for (; k + 2 < n; k += 2, nk.f++)
        v3_face4(v[0], v[k], v[k + 1], v[k + 2]);
    if (k + 1 < n) {
        v3_face3(v[0], v[k], v[k + 1]);
        nk.f++;
    }
}


static void ic_colour(const uint8_t c[3])
{
    if (c != ic_c)
        colour3(c);
    ic_c = c;
}

/* --- Custom icon renderer for ARTICLE.md `path` blobs (64x64 grid) ------- */

static int32_t ic_gxf(int32_t x16) { return ic_x + (x16 * ic_k >> 12); }
static int32_t ic_gyf(int32_t y16) { return ic_y + (y16 * ic_k >> 12); }

static uint8_t hex_nib(uint8_t c)
{
    if (c >= '0' && c <= '9') return (uint8_t)(c - '0');
    if (c >= 'a' && c <= 'f') return (uint8_t)(c - 'a' + 10);
    if (c >= 'A' && c <= 'F') return (uint8_t)(c - 'A' + 10);
    return 0xFF;
}

static void p_skip_sep(const uint8_t *s, uint16_t len, uint16_t *at)
{
    while (*at < len) {
        uint8_t c = s[*at];
        if (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == ',')
            (*at)++;
        else
            break;
    }
}

/* Parses a decimal number into sixteenths (fixed 28.4). Returns 1 if parsed. */
static uint8_t p_num16(const uint8_t *s, uint16_t len, uint16_t *at, int32_t *out)
{
    p_skip_sep(s, len, at);
    if (*at >= len)
        return 0;
    uint16_t i = *at;
    int32_t sign = 1;
    if (s[i] == '-') { sign = -1; i++; }
    else if (s[i] == '+') { i++; }
    int32_t whole = 0, frac = 0, fdiv = 1;
    uint8_t any = 0;
    while (i < len && s[i] >= '0' && s[i] <= '9') {
        if (whole < 100000) whole = whole * 10 + (s[i] - '0');
        any = 1;
        i++;
    }
    if (i < len && s[i] == '.') {
        i++;
        while (i < len && s[i] >= '0' && s[i] <= '9') {
            if (fdiv < 10000) { frac = frac * 10 + (s[i] - '0'); fdiv *= 10; }
            any = 1;
            i++;
        }
    }
    if (!any)
        return 0;
    *at = i;
    int32_t v = whole * 16 + (frac * 16 + fdiv / 2) / fdiv;
    *out = sign < 0 ? -v : v;
    return 1;
}

/* Parses a colour word: `none`, `fg`, `#rgb`, `#rrggbb`, `#rrggbbaa`. */
static uint8_t p_color(const uint8_t *s, uint16_t len, uint16_t *at, uint8_t rgb[3], uint8_t *on)
{
    p_skip_sep(s, len, at);
    uint16_t i = *at;
    if (i + 4 <= len && !memcmp(s + i, "none", 4)) {
        *on = 0;
        *at = i + 4;
        return 1;
    }
    if (i + 2 <= len && !memcmp(s + i, "fg", 2)) {
        rgb[0] = K_INK[0]; rgb[1] = K_INK[1]; rgb[2] = K_INK[2];
        *on = 1;
        *at = i + 2;
        return 1;
    }
    if (i < len && s[i] == '#') {
        i++;
        uint16_t start = i;
        while (i < len && hex_nib(s[i]) != 0xFF)
            i++;
        uint16_t d = i - start;
        if (d == 3) {
            rgb[0] = (uint8_t)(hex_nib(s[start]) * 17);
            rgb[1] = (uint8_t)(hex_nib(s[start + 1]) * 17);
            rgb[2] = (uint8_t)(hex_nib(s[start + 2]) * 17);
            *on = 1;
            *at = i;
            return 1;
        }
        if (d == 6 || d == 8) {
            rgb[0] = (uint8_t)((hex_nib(s[start]) << 4) | hex_nib(s[start + 1]));
            rgb[1] = (uint8_t)((hex_nib(s[start + 2]) << 4) | hex_nib(s[start + 3]));
            rgb[2] = (uint8_t)((hex_nib(s[start + 4]) << 4) | hex_nib(s[start + 5]));
            *on = (d == 8 && hex_nib(s[start + 6]) == 0 && hex_nib(s[start + 7]) == 0) ? 0 : 1;
            *at = i;
            return 1;
        }
    }
    return 0;
}

static void p_flush(const int16_t *spx, const int16_t *spy, uint8_t n, uint8_t closed,
                    uint8_t has_fill, const uint8_t fill_c[3],
                    uint8_t has_stroke, const uint8_t stroke_c[3], uint16_t stroke_w)
{
    if (!n)
        return;
    if (has_fill && n >= 3) {
        int16_t v0[3], va[3], vb[3];
        ic_at(v0, ic_gxf(spx[0]), ic_gyf(spy[0]), ic_z);
        colour3(fill_c);
        ic_c = 0;
        for (uint8_t k = 1; k + 1 < n; k++) {
            ic_at(va, ic_gxf(spx[k]), ic_gyf(spy[k]), ic_z);
            ic_at(vb, ic_gxf(spx[k + 1]), ic_gyf(spy[k + 1]), ic_z);
            v3_face3(v0, va, vb);
            nk.f++;
        }
        ic_z -= 3;
    }
    if (has_stroke && n >= 2) {
        colour3(stroke_c);
        ic_c = 0;
        ic_width(stroke_w);
        int16_t a[3];
        ic_at(a, ic_gxf(spx[0]), ic_gyf(spy[0]), ic_z);
        v3_move(a[0], a[1], a[2]);
        for (uint8_t k = 1; k < n; k++) {
            ic_at(a, ic_gxf(spx[k]), ic_gyf(spy[k]), ic_z);
            v3_line(a[0], a[1], a[2]);
            nk.s++;
        }
        if (closed && n >= 3) {
            ic_at(a, ic_gxf(spx[0]), ic_gyf(spy[0]), ic_z);
            v3_line(a[0], a[1], a[2]);
            nk.s++;
        }
        ic_z -= 2;
    }
}

static void draw_path_icon(const uint8_t *src, uint16_t len, int16_t x, int16_t y, uint8_t size, int16_t z)
{
    ic_setup(x * 16, y * 16, size * 2, z);
    ic_small = size < 24;
    ic_z = z - (ic_small ? 3 : 8);

    uint16_t at = 0;
    int32_t vw = 64, vh = 64;
    p_skip_sep(src, len, &at);
    /* Optional leading ```path W H fence line. */
    if (at + 3 <= len && !memcmp(src + at, "```", 3)) {
        at += 3;
        while (at < len && (src[at] == ' ' || src[at] == '\t')) at++;
        if (at + 4 <= len && !memcmp(src + at, "path", 4)) {
            at += 4;
            int32_t w16, h16;
            if (p_num16(src, len, &at, &w16) && p_num16(src, len, &at, &h16) && w16 >= 16 && h16 >= 16) {
                vw = w16 >> 4;
                vh = h16 >> 4;
            }
        }
        while (at < len && src[at] != '\n') at++;
    }

    uint8_t has_fill = 0, has_stroke = 1;
    uint8_t fill_c[3] = { 26, 28, 36 }, stroke_c[3] = { 26, 28, 36 };
    uint16_t stroke_w = ic_small ? 14 : 18;
    int16_t spx[32], spy[32];
    uint8_t sp_n = 0;
    int32_t cx = 0, cy = 0, sx = 0, sy = 0;
    uint8_t cmd = 0;

    while (at < len) {
        p_skip_sep(src, len, &at);
        if (at >= len)
            break;
        if (at + 3 <= len && !memcmp(src + at, "```", 3))
            break;
        /* Words: fill, stroke, layer. */
        if (at + 4 <= len && !memcmp(src + at, "fill", 4) && (at + 4 == len || src[at + 4] <= ' ')) {
            p_flush(spx, spy, sp_n, 0, has_fill, fill_c, has_stroke, stroke_c, stroke_w);
            sp_n = 0; cmd = 0;
            at += 4;
            p_color(src, len, &at, fill_c, &has_fill);
            continue;
        }
        if (at + 6 <= len && !memcmp(src + at, "stroke", 6) && (at + 6 == len || src[at + 6] <= ' ')) {
            p_flush(spx, spy, sp_n, 0, has_fill, fill_c, has_stroke, stroke_c, stroke_w);
            sp_n = 0; cmd = 0;
            at += 6;
            p_color(src, len, &at, stroke_c, &has_stroke);
            uint16_t save = at;
            int32_t w16;
            if (p_num16(src, len, &at, &w16)) {
                int32_t w = w16 * size / 32;
                if (w <= 0) has_stroke = 0;
                else stroke_w = (uint16_t)(w < 10 ? 10 : w > 64 ? 64 : w);
            } else {
                at = save;
                stroke_w = ic_small ? 14 : 18;
            }
            continue;
        }
        if (at + 5 <= len && !memcmp(src + at, "layer", 5) && (at + 5 == len || src[at + 5] <= ' ')) {
            p_flush(spx, spy, sp_n, 0, has_fill, fill_c, has_stroke, stroke_c, stroke_w);
            sp_n = 0; cmd = 0;
            at += 5;
            int32_t ign;
            p_num16(src, len, &at, &ign);
            continue;
        }

        uint8_t c = src[at];
        if ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z')) {
            cmd = c;
            at++;
        }
        if (!cmd) {
            at++;
            continue;
        }
        uint8_t rel = (cmd >= 'a');
        uint8_t up = rel ? (uint8_t)(cmd - 32) : cmd;
        if (up == 'Z') {
            p_flush(spx, spy, sp_n, 1, has_fill, fill_c, has_stroke, stroke_c, stroke_w);
            sp_n = 0;
            cx = sx; cy = sy;
            cmd = 0;
            continue;
        }
        int32_t a, b, c1, d1, e1, f1;
        if (up == 'M' || up == 'L') {
            if (!p_num16(src, len, &at, &a) || !p_num16(src, len, &at, &b)) { cmd = 0; continue; }
            int32_t nx = rel ? cx + a : a, ny = rel ? cy + b : b;
            if (up == 'M') {
                p_flush(spx, spy, sp_n, 0, has_fill, fill_c, has_stroke, stroke_c, stroke_w);
                sp_n = 0;
                sx = nx; sy = ny;
                cmd = rel ? 'l' : 'L';
            }
            cx = nx; cy = ny;
            if (sp_n < 32) {
                spx[sp_n] = (int16_t)(cx * 64 / vw);
                spy[sp_n] = (int16_t)(cy * 64 / vh);
                sp_n++;
            }
        } else if (up == 'H' || up == 'V') {
            if (!p_num16(src, len, &at, &a)) { cmd = 0; continue; }
            if (up == 'H') cx = rel ? cx + a : a;
            else cy = rel ? cy + a : a;
            if (sp_n < 32) {
                spx[sp_n] = (int16_t)(cx * 64 / vw);
                spy[sp_n] = (int16_t)(cy * 64 / vh);
                sp_n++;
            }
        } else if (up == 'Q') {
            if (!p_num16(src, len, &at, &a) || !p_num16(src, len, &at, &b)
                || !p_num16(src, len, &at, &c1) || !p_num16(src, len, &at, &d1)) { cmd = 0; continue; }
            int32_t x0 = cx, y0 = cy;
            int32_t x1 = rel ? cx + a : a, y1 = rel ? cy + b : b;
            int32_t x2 = rel ? cx + c1 : c1, y2 = rel ? cy + d1 : d1;
            for (int32_t t = 1; t <= 4; t++) {
                int32_t u = 4 - t;
                int32_t px = (u * u * x0 + 2 * u * t * x1 + t * t * x2) / 16;
                int32_t py = (u * u * y0 + 2 * u * t * y1 + t * t * y2) / 16;
                if (sp_n < 32) {
                    spx[sp_n] = (int16_t)(px * 64 / vw);
                    spy[sp_n] = (int16_t)(py * 64 / vh);
                    sp_n++;
                }
            }
            cx = x2; cy = y2;
        } else if (up == 'C') {
            if (!p_num16(src, len, &at, &a) || !p_num16(src, len, &at, &b)
                || !p_num16(src, len, &at, &c1) || !p_num16(src, len, &at, &d1)
                || !p_num16(src, len, &at, &e1) || !p_num16(src, len, &at, &f1)) { cmd = 0; continue; }
            int32_t x0 = cx, y0 = cy;
            int32_t x1 = rel ? cx + a : a, y1 = rel ? cy + b : b;
            int32_t x2 = rel ? cx + c1 : c1, y2 = rel ? cy + d1 : d1;
            int32_t x3 = rel ? cx + e1 : e1, y3 = rel ? cy + f1 : f1;
            for (int32_t t = 1; t <= 4; t++) {
                int32_t u = 4 - t;
                int32_t px = (u * u * u * x0 + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x3) / 64;
                int32_t py = (u * u * u * y0 + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y3) / 64;
                if (sp_n < 32) {
                    spx[sp_n] = (int16_t)(px * 64 / vw);
                    spy[sp_n] = (int16_t)(py * 64 / vh);
                    sp_n++;
                }
            }
            cx = x3; cy = y3;
        } else {
            cmd = 0;
        }
    }
    p_flush(spx, spy, sp_n, 0, has_fill, fill_c, has_stroke, stroke_c, stroke_w);
}

/* Parses TBL + TLH at the end of `buf[..n]`; writes the `icon-blob` blob ID
 * into `out_id` and returns 1 if found. */
static uint8_t parse_icon_blob_id(const uint8_t *buf, uint32_t n, uint8_t out_id[32])
{
    if (n < 9)
        return 0;
    uint32_t end = n;
    /* Check for TBL (SPEC §image.blobs). */
    if (end < 4 || memcmp(buf + end - 3, "TBL", 3) != 0)
        return 0;
    uint8_t nb = buf[end - 4];
    if (nb == 0 || nb > 64 || end < 4 + (uint32_t)nb * 36)
        return 0;
    uint32_t tbl_start = end - 4 - (uint32_t)nb * 36;
    /* Check for TLH (SPEC §image.hints) immediately before TBL. */
    if (tbl_start < 5 || memcmp(buf + tbl_start - 3, "TLH", 3) != 0)
        return 0;
    uint16_t hlen = (uint16_t)buf[tbl_start - 5] | ((uint16_t)buf[tbl_start - 4] << 8);
    if (hlen == 0 || hlen > 256 || tbl_start < 5 + (uint32_t)hlen)
        return 0;
    const uint8_t *h = buf + tbl_start - 5 - hlen;
    /* Scan lines for `icon-blob=<decimal>`. */
    uint16_t i = 0;
    while (i < hlen) {
        uint16_t ls = i;
        while (i < hlen && h[i] != '\n') i++;
        uint16_t ll = i - ls;
        if (i < hlen) i++;
        if (ll > 10 && !memcmp(h + ls, "icon-blob=", 10)) {
            uint32_t idx = 0;
            uint8_t ok = 1;
            for (uint16_t k = 10; k < ll; k++) {
                if (h[ls + k] < '0' || h[ls + k] > '9') { ok = 0; break; }
                idx = idx * 10 + (uint32_t)(h[ls + k] - '0');
            }
            if (ok && idx < nb) {
                memcpy(out_id, buf + tbl_start + idx * 36, 32);
                return 1;
            }
        }
    }
    return 0;
}

static void picon_pump(void)
{
    if (picon_h)
        return;
    for (uint8_t i = 0; i < prog_n; i++) {
        if (picon_state[i] == 1) {
            picon_cur = i;
            picon_phase = 1;
            uint32_t sz = prog_size[i];
            uint32_t off = sz > PICON_TAIL ? sz - PICON_TAIL : 0;
            uint32_t len = sz - off;
            if (!len) { picon_state[i] = 2; continue; }
            picon_h = (uint8_t)content_get(&picon_req, prog_id[i], off, len, picon_tail);
            if (!picon_h)
                return;
            return;
        }
    }
}

/* An outline round a convex shape (v: its n corners on the glass): its
 * corners 15 sixteenths out from the shape's in each direction away from
 * the middle (20 when only one), so that they are more than a unit and a
 * fifth from them and the faces keep their own colours. */
static void ic_ring(uint8_t n, int16_t v[][3])
{
    int32_t cx = 0, cy = 0;
    for (uint8_t i = 0; i < n; i++) {
        cx += v[i][0];
        cy += v[i][1];
    }
    cx /= n;
    cy /= n;
    ic_colour(K_INK);
    ic_width(ic_small ? 12 : 20);
    nk.s += n;
    for (uint8_t i = 0; i <= n; i++) {
        const int16_t *p = v[i < n ? i : 0];
        int32_t dx = p[0] - cx, dy = p[1] - cy;
        int16_t ox = dx > 4 ? 15 : dx < -4 ? -15 : 0, oy = dy > 4 ? 15 : dy < -4 ? -15 : 0;
        if (!ox)
            oy = oy * 4 / 3;
        if (!oy)
            ox = ox * 4 / 3;
        if (i)
            v3_line(p[0] + ox, p[1] + oy, ic_z + 3);
        else
            v3_move(p[0] + ox, p[1] + oy, ic_z + 3);
    }
}

/* The corners xy (x, y pairs on the grid) on the glass at depth z. */
static void ic_corners(uint8_t n, const int8_t *xy, int16_t v[][3], int16_t z)
{
    for (uint8_t i = 0; i < n; i++)
        ic_at(v[i], ic_gx(xy[2 * i]), ic_gy(xy[2 * i + 1]), z);
}

/* The outline of a shape drawn in parts. */
static void ic_outline(uint8_t n, const int8_t *xy)
{
    int16_t v[8][3];
    ic_corners(n, xy, v, ic_z);
    ic_ring(n, v);
}

/* A filled convex shape (n corners, 3 to 8, or a shape seen whole from
 * its first corner) in colour c, outlined when `line`. Each shape lies a
 * little nearer than the last; its outline and the lines drawn on it
 * between the two. */
static void ic_poly(uint8_t n, const int8_t *xy, const uint8_t c[3], uint8_t line)
{
    int16_t v[8][3];
    ic_corners(n, xy, v, ic_z);
    ic_colour(c);
    ic_faces(n, v);
    ic_z -= 4; /* a face hides what is more than 2 sixteenths beyond it */
    if (line)
        ic_ring(n, v);
}
static void ic_shape(uint8_t n, const int8_t *xy, const uint8_t c[3]) { ic_poly(n, xy, c, 1); }
static void ic_rect(int8_t x0, int8_t y0, int8_t x1, int8_t y1, const uint8_t c[3])
{
    const int8_t xy[8] = { x0, y0, x1, y0, x1, y1, x0, y1 };
    ic_poly(4, xy, c, 1);
}
/* A rectangle without an outline (a part of a shape). */
static void ic_fill(int8_t x0, int8_t y0, int8_t x1, int8_t y1, const uint8_t c[3])
{
    const int8_t xy[8] = { x0, y0, x1, y0, x1, y1, x0, y1 };
    ic_poly(4, xy, c, 0);
}

/* Lines on the last shape, in colour c and width w (sixteenths; thinner
 * in a drawer): a polyline through n points. */
static void ic_lines(const uint8_t c[3], uint16_t w, uint8_t n, const int8_t *xy)
{
    ic_colour(c);
    ic_width(ic_small ? (w * 3 / 4 < 10 ? 10 : w * 3 / 4) : w);
    nk.s += n - 1;
    for (uint8_t i = 0; i < n; i++) {
        int32_t x = ic_gx(xy[2 * i]), y = ic_gy(xy[2 * i + 1]);
        if (i)
            v3_line(x, y, ic_z + 3);
        else
            v3_move(x, y, ic_z + 3);
    }
}
static void ic_line(const uint8_t c[3], uint16_t w, int8_t x0, int8_t y0, int8_t x1, int8_t y1)
{
    const int8_t xy[4] = { x0, y0, x1, y1 };
    ic_lines(c, w, 2, xy);
}

/* The shadow the picture casts on what it lies on: a shape (n corners)
 * down and to the right, see-through. */
static void ic_shadow(uint8_t n, const int8_t *xy)
{
    int16_t v[8][3];
    for (uint8_t i = 0; i < n; i++)
        ic_at(v[i], ic_gx(xy[2 * i]) + 20, ic_gy(xy[2 * i + 1]) + 28, ic_floor - 1);
    v3_colour(0, 0, 0, 64);
    ic_c = 0;
    ic_faces(n, v);
}
static void ic_shadow_rect(int8_t x0, int8_t y0, int8_t x1, int8_t y1)
{
    const int8_t xy[8] = { x0, y0, x1, y0, x1, y1, x0, y1 };
    ic_shadow(4, xy);
}

#define P(...) ((const int8_t[]){ __VA_ARGS__ })

/* Picture `ic` with its grid's top left at (x, y) screen units, `size`
 * units wide, lying at depth z (the picture comes towards the viewer from
 * there). Below 24 units (a drawer's) a plainer picture: at most three
 * faces and nine lines. On the panel at most seven faces and 25 lines:
 * the 3D list's caps (§vector3d.list) are shared with the windows. */
static void icon(uint8_t ic, int16_t x, int16_t y, uint8_t size, int16_t z)
{
    if (ic == IC_NONE)
        return;
    ic_setup(x * 16, y * 16, size * 2, z);
    ic_small = size < 24;
    ic_z = z - (ic_small ? 3 : 8);
    uint8_t s = ic_small;
    switch (ic) {
    case IC_HELP: /* books on a shelf and a question mark */
        if (s) {
            ic_rect(12, 4, 52, 60, K_BLUE);
            ic_lines(K_WHITE, 48, 6, P(22, 22, 26, 14, 38, 14, 42, 22, 32, 32, 32, 40));
            ic_line(K_WHITE, 48, 32, 50, 32, 50);
            break;
        }
        ic_shadow_rect(6, 6, 58, 58);
        ic_rect(6, 12, 22, 58, K_TEAL);
        ic_rect(22, 4, 40, 58, K_BLUE);
        ic_rect(40, 14, 58, 58, K_GREY_D);
        ic_rect(22, 26, 48, 56, K_PAPER);
        ic_lines(K_INK, 40, 6, P(29, 36, 31, 31, 39, 31, 42, 36, 35, 41, 35, 45));
        ic_line(K_INK, 44, 35, 50, 35, 50);
        break;
    case IC_NEWS: /* a newspaper: masthead, picture, columns */
        if (!s)
            ic_shadow_rect(7, 6, 54, 61);
        ic_rect(7, 6, 54, 61, K_PAPER);
        ic_fill(12, 11, 49, 20, K_TEAL);
        if (s) {
            ic_lines(K_GREY_D, 16, 4, P(12, 30, 49, 30, 49, 42, 12, 42));
            break;
        }
        ic_line(K_WHITE, 20, 17, 15, 44, 15);
        ic_fill(12, 25, 29, 42, K_SKY);
        ic_poly(3, P(13, 41, 20, 30, 28, 41), K_GREEN, 0);
        ic_line(K_GREY_D, 16, 34, 28, 49, 28);
        ic_line(K_GREY_D, 16, 34, 35, 49, 35);
        ic_line(K_GREY_D, 16, 12, 48, 49, 48);
        ic_line(K_GREY_D, 16, 12, 55, 40, 55);
        break;
    case IC_BOOK: /* an open book with a ribbon */
        if (s) {
            ic_shape(6, P(32, 16, 60, 8, 60, 52, 32, 58, 4, 52, 4, 8), K_PAPER);
            ic_line(K_GREY_D, 16, 32, 22, 32, 52);
            break;
        }
        ic_shadow_rect(3, 20, 61, 56);
        ic_shape(6, P(32, 22, 61, 18, 61, 52, 32, 57, 3, 52, 3, 18), K_WINE);
        ic_shape(6, P(32, 18, 57, 12, 57, 47, 32, 51, 7, 47, 7, 12), K_PAPER);
        ic_line(K_GREY_D, 16, 32, 22, 32, 47);
        for (int8_t k = 0; k < 2; k++) {
            int8_t d = (int8_t)(9 * k);
            ic_line(K_GREY_D, 14, 12, (int8_t)(24 + d), 27, (int8_t)(27 + d));
            ic_line(K_GREY_D, 14, 37, (int8_t)(27 + d), 52, (int8_t)(24 + d));
        }
        ic_rect(42, 43, 47, 61, K_GOLD);
        break;
    case IC_SHEET: /* a spreadsheet: header row and column, a cell chosen */
        if (!s)
            ic_shadow_rect(8, 8, 56, 56);
        ic_rect(8, 8, 56, 56, K_PAPER);
        ic_fill(9, 9, 55, 18, K_TEAL);
        if (s) {
            ic_line(K_GREY_D, 16, 28, 20, 28, 54);
            ic_line(K_GREY_D, 16, 10, 37, 54, 37);
            break;
        }
        ic_fill(9, 18, 18, 55, K_GREY_L);
        for (int8_t k = 0; k < 3; k++) {
            static const int8_t gx[3] = { 18, 30, 43 }, gy[3] = { 27, 36, 45 };
            ic_line(K_GREY_D, 12, gx[k], 10, gx[k], 54);
            ic_line(K_GREY_D, 12, 10, gy[k], 54, gy[k]);
        }
        ic_rect(30, 27, 43, 36, K_YELLOW);
        break;
    case IC_BELL: /* a brass bell and its clapper */
        if (!s) {
            ic_rect(28, 2, 36, 9, K_BROWN);
            ic_rect(28, 46, 36, 56, K_BROWN);
        }
        ic_shape(6, P(25, 7, 39, 7, 46, 16, 49, 43, 15, 43, 18, 16), K_GOLD);
        if (s) {
            ic_fill(6, 43, 58, 52, K_GOLD_D);
            break;
        }
        ic_line(K_GOLD_L, 40, 24, 17, 21, 38);
        ic_shape(4, P(9, 41, 55, 41, 58, 48, 6, 48), K_GOLD_D);
        break;
    case IC_TOWER: /* a tower with a pennant on a hill, wind */
        if (s) {
            ic_fill(2, 48, 62, 62, K_GREEN);
            ic_shape(4, P(22, 16, 42, 16, 46, 60, 18, 60), K_GREY_L);
            ic_poly(3, P(33, 2, 50, 8, 33, 14), K_RED, 0);
            break;
        }
        ic_line(K_TEAL_L, 20, 3, 14, 16, 14);
        ic_line(K_TEAL_L, 20, 48, 20, 61, 20);
        ic_shape(5, P(32, 39, 62, 52, 62, 62, 2, 62, 2, 52), K_GREEN);
        ic_shape(4, P(24, 20, 40, 20, 42, 52, 22, 52), K_GREY_L);
        ic_rect(19, 10, 45, 22, K_GREY);
        ic_line(K_INK, 20, 32, 11, 32, 16);
        ic_fill(29, 42, 35, 52, K_BROWN);
        ic_line(K_INK, 20, 26, 12, 26, 1);
        ic_shape(3, P(27, 1, 40, 4, 27, 8), K_RED);
        break;
    case IC_FOLDER: /* a folder with coloured tabs and papers */
        if (s) {
            ic_fill(8, 10, 30, 22, K_RED);
            ic_rect(4, 20, 56, 56, K_GREY_L);
            break;
        }
        ic_shape(4, P(13, 17, 43, 4, 50, 18, 20, 31), K_PAPER);
        ic_line(K_BLUE, 32, 43, 9, 46, 14);
        ic_fill(8, 14, 21, 23, K_RED);
        ic_fill(21, 14, 34, 23, K_MAGENTA);
        ic_fill(34, 14, 48, 23, K_GREEN);
        ic_outline(4, P(8, 14, 48, 14, 48, 23, 8, 23));
        ic_rect(4, 23, 56, 58, K_GREY_L);
        ic_lines(K_WHITE, 16, 3, P(7, 55, 7, 26, 53, 26));
        ic_rect(21, 32, 39, 43, K_PAPER);
        ic_fill(22, 33, 38, 38, K_RED);
        break;
    case IC_PALETTE: /* a painter's palette with crisp paint dabs and brush */
        if (s) {
            ic_shape(6, P(16, 8, 46, 8, 60, 32, 46, 56, 16, 56, 4, 32), K_PAPER);
            ic_fill(18, 18, 28, 28, K_RED);
            ic_fill(34, 18, 44, 28, K_BLUE);
            ic_fill(26, 34, 36, 44, K_GREEN);
            break;
        }
        ic_shadow_rect(8, 10, 56, 54);
        ic_shape(8, P(16, 8, 42, 6, 58, 18, 60, 38, 48, 54, 24, 56, 8, 44, 6, 24), K_PAPER);
        ic_fill(16, 16, 26, 25, K_RED);
        ic_fill(30, 12, 40, 21, K_YELLOW);
        ic_fill(44, 20, 53, 29, K_BLUE);
        ic_fill(41, 35, 50, 44, K_GREEN);
        ic_fill(27, 42, 36, 51, K_MAGENTA);
        ic_rect(13, 33, 22, 42, K_SLATE);
        ic_lines(K_BROWN, 36, 2, P(24, 52, 54, 10));
        ic_line(K_TEAL, 44, 52, 13, 58, 5);
        break;
    case IC_SPARKS: /* a burst: two squares and a hot middle */
        ic_shape(4, P(32, 2, 62, 32, 32, 62, 2, 32), K_ORANGE);
        ic_fill(14, 14, 50, 50, K_YELLOW);
        ic_poly(4, P(32, 22, 42, 32, 32, 42, 22, 32), K_PAPER, 0);
        break;
    case IC_SKETCH: /* a page and a pencil */
        ic_rect(8, 6, 44, 56, K_PAPER);
        ic_poly(4, P(25, 50, 49, 22, 56, 28, 32, 56), K_YELLOW, 0);
        ic_lines(K_INK, 16, 3, P(25, 50, 20, 61, 32, 56));
        break;
    case IC_HOLO: /* a cube of light */
        ic_poly(4, P(32, 4, 54, 15, 32, 26, 10, 15), K_TEAL_L, 0);
        ic_poly(4, P(10, 15, 32, 26, 32, 52, 10, 41), K_TEAL, 0);
        ic_poly(4, P(32, 26, 54, 15, 54, 41, 32, 52), K_SLATE, 0);
        ic_outline(6, P(32, 4, 54, 15, 54, 41, 32, 52, 10, 41, 10, 15));
        break;
    case IC_REPORTS: /* a page with a bar chart */
        ic_rect(10, 6, 54, 58, K_PAPER);
        ic_fill(16, 34, 28, 52, K_RED);
        ic_fill(34, 16, 46, 52, K_BLUE);
        break;
    case IC_SHIP: /* a wedge of a ship and its canopy */
        ic_shape(4, P(32, 6, 60, 46, 32, 56, 4, 46), K_GREY_L);
        ic_poly(4, P(32, 18, 38, 32, 32, 38, 26, 32), K_SKY, 0);
        break;
    case IC_FISH: /* a fish */
        ic_poly(3, P(14, 32, 2, 18, 2, 46), K_ORANGE, 0);
        ic_shape(6, P(22, 18, 44, 18, 58, 32, 44, 46, 22, 46, 12, 32), K_ORANGE);
        ic_line(K_INK, 40, 44, 28, 44, 28);
        break;
    case IC_MAIL: /* an envelope */
        ic_rect(4, 14, 60, 52, K_PAPER);
        ic_lines(K_INK, 16, 3, P(8, 18, 32, 36, 56, 18));
        break;
    case IC_HELLO: /* a speech bubble */
        ic_poly(3, P(15, 38, 30, 38, 10, 58), K_PAPER, 0);
        ic_rect(4, 6, 60, 42, K_PAPER);
        ic_line(K_BLUE, 24, 22, 24, 42, 24);
        break;
    case IC_NOTE: /* a note */
        ic_fill(34, 6, 40, 46, K_INK);
        ic_poly(4, P(40, 6, 54, 14, 54, 22, 40, 14), K_INK, 0);
        ic_shape(4, P(18, 40, 40, 38, 38, 54, 16, 56), K_BLUE);
        break;
    case IC_WINDOW: /* a window with a title bar */
        ic_rect(4, 8, 60, 56, K_PAPER);
        ic_fill(5, 9, 59, 20, K_TEAL);
        break;
    case IC_APPS: /* CDE Application Manager: cabinet with 4 coloured app tiles */
        if (s) {
            ic_rect(6, 6, 58, 58, K_GREY_L);
            ic_fill(12, 12, 30, 30, K_BLUE);
            ic_fill(34, 12, 52, 30, K_TEAL);
            ic_fill(12, 34, 30, 52, K_GOLD);
            ic_fill(34, 34, 52, 52, K_RED);
            break;
        }
        ic_shadow_rect(6, 6, 58, 58);
        ic_rect(6, 6, 58, 58, K_GREY_L);
        ic_fill(11, 11, 30, 30, K_BLUE);
        ic_fill(34, 11, 53, 30, K_TEAL);
        ic_fill(11, 34, 30, 53, K_GOLD);
        ic_fill(34, 34, 53, 53, K_RED);
        ic_lines(K_WHITE, 16, 3, P(9, 55, 9, 9, 55, 9));
        break;
    case IC_DISK: /* a floppy disk */
        ic_rect(8, 6, 56, 58, K_SLATE);
        ic_fill(20, 7, 44, 22, K_GREY_L);
        ic_fill(14, 32, 50, 57, K_PAPER);
        break;
    case IC_TRASH: /* a trash can and its lid */
        ic_shape(4, P(14, 16, 50, 16, 46, 60, 18, 60), K_GREY_L);
        ic_fill(9, 9, 55, 17, K_GREY);
        break;
    }
}

/* The drawers' pictures are made in idle frames and kept, and copied
 * into the list with a translation to their place (a copy of a whole
 * drawer's costs a few percent of a frame, making them half a frame):
 * each picture alone (a drawer whose items changed since), and each
 * drawer's pictures together, in their places relative to its top left,
 * one more item an idle frame. Both are kept in words, so that copies
 * copy words. */
#define POPUP_Z (-420) /* menus, drawers and dialogs (level_z) */
#define DRAWER_ICON_Z (POPUP_Z - 32)
#define ICACHE 4096
static uint32_t icache[ICACHE / 4];
static uint16_t icache_used, icache_off[IC_NONE], icache_len[IC_NONE];
static v3n icache_n[IC_NONE];
static uint8_t icache_next; /* the next picture to make */

typedef struct {
    uint16_t base, cap, len;
    uint8_t n, built, bad; /* items, items made, no room */
    uint16_t sig; /* items_sig of the items made */
    v3n cnt;
} dblock;
static uint32_t dblk_buf[6656 / 4];
static dblock dblk[DRAWERS] = { { 0, 768 }, { 768, 5120 }, { 5888, 768 } };
static uint8_t dblk_d, dblk_wait;

/* Makes picture `ic` (on the grid at x, y units from the point a copy is
 * moved to, at the drawers' depth) at the end of buf (`len` of `cap`
 * bytes used); its faces and segments added to *n. Returns the new
 * length, or 0 if there was no room. */
static uint16_t icon_make(uint8_t *buf, uint16_t len, uint16_t cap, uint8_t ic, int16_t x, int16_t y, v3n *n)
{
    uint8_t *ptr = v3_ptr, *lim = v3_limit, ov = v3_overflow;
    v3n keep = nk;
    v3_begin(buf + len, cap - len);
    nk = *n;
    ic_local = 1;
    icon(ic, x, y, 14, DRAWER_ICON_Z);
    ic_local = 0;
    uint16_t end = v3_overflow ? 0 : (uint16_t)(v3_ptr - buf);
    if (end)
        *n = nk;
    v3_ptr = ptr;
    v3_limit = lim;
    v3_overflow = ov;
    nk = keep;
    return end;
}

static void icache_make(uint8_t ic)
{
    v3n n = { 0, 0 };
    uint16_t end = icon_make((uint8_t *)icache, icache_used, ICACHE, ic, 0, 0, &n);
    if (!end)
        return;
    icache_off[ic] = icache_used;
    icache_len[ic] = end - icache_used;
    icache_n[ic] = n;
    icache_used = (end + 3) & ~3u;
}

/* Copies `len` bytes of list (word-aligned) moved by (x, y) sixteenths on
 * the glass, if there is room: Pushes first, so that the copy's bytes
 * land on the same alignment as their source. */
static void v3_copy(const uint32_t *src, uint16_t len, int16_t x, int16_t y, v3n n)
{
    uint8_t pad = (uint8_t)(-(uint32_t)(v3_ptr + 8) & 3);
    if ((uint32_t)(v3_limit - v3_ptr) < len + 16u)
        return;
    for (uint8_t i = 0; i <= pad; i++)
        v3_push();
    v3_translate(x, y, 0);
    memcpy(v3_ptr, src, len);
    v3_ptr += len;
    for (uint8_t i = 0; i <= pad; i++)
        v3_pop();
    nk.f += n.f;
    nk.s += n.s;
}

/* A drawer's picture at (x, y) units, at the drawers' depth. */
static void icon_small(uint8_t ic, int16_t x, int16_t y)
{
    if (ic >= IC_NONE)
        return;
    if (!icache_len[ic])
        icache_make(ic);
    int16_t o[3];
    p3s(o, x * 16, y * 16, DRAWER_ICON_Z);
    if (icache_len[ic])
        v3_copy(icache + icache_off[ic] / 4, icache_len[ic], o[0], o[1], icache_n[ic]);
    else
        icon(ic, x, y, 14, DRAWER_ICON_Z);
}

/* The picture of a program, by its image's title. */
static uint8_t icon_of_title(const uint8_t *t)
{
    static const char *const names[] = { "reader", "soft-reader", "sheet", "lowbell", "stillwind", "sparks", "sketch",
                                         "holo", "reports", "arcelite", "reef", "fetch", "hello", "tune" };
    static const uint8_t ics[] = { IC_NEWS, IC_BOOK, IC_SHEET, IC_BELL, IC_TOWER, IC_SPARKS, IC_SKETCH,
                                   IC_HOLO, IC_REPORTS, IC_SHIP, IC_FISH, IC_MAIL, IC_HELLO, IC_NOTE };
    static const uint8_t lens[] = { 6, 11, 5, 7, 9, 6, 6, 4, 7, 8, 4, 5, 5, 4 };
    uint32_t n = title_len(t);
    for (uint8_t i = 0; i < sizeof ics; i++)
        if (lens[i] == n && names[i][0] == t[0] && !memcmp(names[i], t, n))
            return ics[i];
    return IC_WINDOW;
}

static const uint8_t launcher_icon[LAUNCHERS] = { IC_FOLDER, IC_SKETCH, IC_NEWS, IC_BOOK, IC_PALETTE, IC_APPS, IC_HELP, IC_TRASH };

static uint8_t clock_min = 0xFF;
/* Where the launchers and the clock start in the panel's part of the 3D
 * list: a button held or let go draws again from the launchers, a new
 * minute only the clock. */
static uint16_t launch_off, clock_off;
static v3n launch_n, clock_n;

static void draw_clock(void)
{
    const palette *p = &palettes[pal];
    /* The clock: an octagonal dial, its marks and two hands. */
    ic_setup((clock_r.x + 4) * 16, (clock_r.y + 8) * 16, 64, -6);
    ic_small = 0;
    ic_z = -12;
    uint8_t dial[3];
    shade(dial, p->bg, 200);
    ic_shape(8, P(21, 0, 51, 0, 72, 21, 72, 51, 51, 72, 21, 72, 0, 51, 0, 21), dial);
    uint32_t t = terse_time();
    uint32_t m = t / 60 % 60, hr = t / 3600 % 12;
    int16_t cx = clock_r.x + 22, cy = clock_r.y + 26, z = ic_z;
    /* Sines from a table of 15 steps of 6 degrees (x 64). */
    static const int8_t sin6[16] = { 0, 7, 13, 20, 26, 32, 38, 43, 48, 52, 55, 58, 61, 63, 64, 64 };
    int16_t ux[60 / 5], uy[60 / 5];
    for (uint8_t k = 0; k < 12; k++) {
        uint8_t q = k / 3, f = k % 3 * 5;
        int16_t s = sin6[f], c = sin6[15 - f];
        ux[k] = q == 0 ? s : q == 1 ? c : q == 2 ? -s : -c;
        uy[k] = q == 0 ? -c : q == 1 ? s : q == 2 ? c : -s;
    }
    colour3(K_WHITE);
    for (uint8_t k = 0; k < 12; k++) {
        uint8_t big = k % 3 == 0;
        v3_width(big ? 24 : 20);
        int16_t r0 = big ? 12 : 14;
        line3(cx + ux[k] * r0 / 64, cy + uy[k] * r0 / 64, cx + ux[k] * 15 / 64, cy + uy[k] * 15 / 64, z);
    }
    /* The hands, light on the dial as CDE's. */
    v3_colour(204, 240, 248, 255);
    for (uint8_t k = 0; k < 2; k++) {
        uint32_t a = k ? m : hr * 5 + m / 12; /* in minutes of the dial, 0-59 */
        uint8_t q = a / 15, f = a % 15;
        int16_t s = sin6[f], c = sin6[15 - f];
        int16_t x = q == 0 ? s : q == 1 ? c : q == 2 ? -s : -c;
        int16_t y = q == 0 ? -c : q == 1 ? s : q == 2 ? c : -s;
        int16_t len = k ? 13 : 9;
        v3_width(k ? 24 : 36);
        line3(cx, cy, cx + x * len / 64, cy + y * len / 64, z - 1);
    }
    clock_min = m;
}

/* The front panel from `part` on: 0 all of it, 1 the launchers and the
 * clock, 2 the clock. */
static void draw_panel(uint8_t part)
{
    const palette *p = &palettes[pal];
    if (part == 0) {
        box(panel_r, 0, -6, 3, p->bg, 0);
        for (uint8_t d = 0; d < DRAWERS; d++) {
            rect r = tab_rect(d);
            box(r, -6, -12, 2, p->bg, 0);
            /* An arrow up. */
            v3_colour(30, 34, 44, 255);
            v3_width(20);
            line3(r.x + 12, r.y + 7, r.x + 18, r.y + 3, -12);
            line3(r.x + 18, r.y + 3, r.x + 24, r.y + 7, -12);
        }
        /* The date: a calendar's page on its rings, the corner turned. */
        ic_setup((date_r.x + 3) * 16, (date_r.y + 4) * 16, 64, -6);
        ic_small = 0;
        ic_z = -16;
        ic_shadow_rect(0, 8, 72, 92);
        ic_rect(0, 8, 72, 92, K_GREY_L);
        ic_lines(K_WHITE, 16, 3, P(3, 89, 3, 11, 69, 11));
        ic_shape(3, P(58, 92, 72, 78, 72, 92), K_WHITE);
        ic_rect(14, 2, 20, 13, K_GREY_D);
        ic_rect(52, 2, 58, 13, K_GREY_D);
        launch_off = v3_ptr - v3buf;
        launch_n = nk;
    }
    if (part <= 1) {
        for (uint8_t i = 0; i < LAUNCHERS; i++) {
            rect r = launcher_rect(i);
            uint8_t down = pressed_launcher == i;
            int16_t zc = down ? -9 : -6;
            if (down) /* CDE's launchers are flat: pressed, sunk */
                box(r, -6, zc, 3, p->bg, 1);
            uint8_t p_idx = launcher_prog[i] ? prog_named(launcher_prog[i]) : MAX_PROGS;
            if (p_idx < MAX_PROGS && picon_len[p_idx])
                draw_path_icon(picon_pool + picon_off[p_idx], picon_len[p_idx], r.x + 6, r.y + 9, 32, zc);
            else
                icon(launcher_icon[i], r.x + 6, r.y + 9, 32, zc);
        }
        clock_off = v3_ptr - v3buf;
        clock_n = nk;
    }
    draw_clock();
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
    str_at(date_r.x / 8 + 1, SROWS - 3, SCOLS, months[mo - 1], C_INK);
    char dd[3] = { (char)('0' + d / 10), (char)('0' + d % 10), 0 };
    str_at(date_r.x / 8 + 2, SROWS - 2, SCOLS, d < 10 ? dd + 1 : dd, C_INK);
    for (uint8_t i = 0; i < WORKSPACES; i++) {
        rect r = ws_rect(i);
        text_centred(r.x, r.x + r.w, (r.y + 2) / 16, (const uint8_t *)ws_name[i], slen(ws_name[i]), C_INK);
    }
}

/* --- Windows: drawing ---------------------------------------------------- */

/* Machine h was started by the name of a built-in of the program feed
 * whose image the host does not hold yet. */
static uint8_t not_here(uint8_t h)
{
    uint8_t p = mname[h][0] ? prog_named((const char *)mname[h]) : MAX_PROGS;
    return p < MAX_PROGS && !prog_local[p];
}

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
    if (is_sw(h))
        return 0;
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
/* The levels a window takes: a shell window's content (its pictures)
 * comes nearer than a window's own depth, so it takes two. */
static uint8_t levels_of(uint8_t h) { return is_sw(h) ? 2 : 1; }

/* A shell window's content (Shell windows, below): its faces at depth z
 * and its text. */
static void sw_draw(uint8_t h, int16_t z);
static void sw_text(uint8_t h);
static const char *sw_title(uint8_t h);

static void draw_window(uint8_t h, uint8_t level)
{
    const palette *p = &palettes[pal];
    uint8_t active = h == focus;
    const uint8_t *c = active ? p->act : p->bg;
    rect f = frame_of(h);
    int16_t zb = level_z(level), zf = zb - 10, zt = zb - 16, zc = zb - 18, zl = zb - 20;
    win_zb[h] = zb;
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
    if (is_sw(h)) {
        sw_draw(h, zf);
    } else if (!has_picture(h)) {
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
    int16_t a[NWIN + 2], b[NWIN + 2];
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
            if (c0 > a[k] && c1 < b[k] && n < NWIN + 2) {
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
    uint8_t t[80];
    uint32_t n = 0;
    if (is_sw(h)) {
        const char *st = sw_title(h);
        while (*st && n < sizeof t)
            t[n++] = (uint8_t)*st++;
        int16_t x0 = tb.x, x1 = tb.x + tb.w;
        title_span(h, (tb.y + 2) / 16, &x0, &x1);
        if (x1 - x0 >= 24)
            text_centred(x0, x1, (tb.y + 2) / 16, t, n, fg);
        sw_text(h);
        return;
    }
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
    } else if (s == MACH_FAILED && info[h].failure == 1 && not_here(h)) {
        str_at(col, row, end, "Not downloaded yet:", C_INK);
        str_at(col, row + 1, end, "Tersenet gets it from a relay.", C_INK);
        str_at(col, row + 2, end, "Connect, then open it again.", C_INK);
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
    /* A shell window has no live picture: its launcher's in the well. */
    if (is_sw(h))
        icon(h == W_APPS ? IC_APPS : IC_FOLDER, th.x + 16, th.y + 2, 32, -16);
}

static void icon_text(uint8_t h)
{
    rect r = icon_of(h);
    clear_cells(r);
    text_centred(r.x + 2, r.x + r.w - 2, (r.y + 54) / 16, title_of(h), 16, h == focus ? C_ACTIVE_INK : C_INK);
}

/* --- Popups: menus, drawers, dialogs ------------------------------------- */

enum { POP_NONE, POP_MENU, POP_DRAWER, POP_ROOT, POP_STYLE, POP_ASK, POP_OFFER, POP_FILE_ACT, POP_CLOCK, POP_CAL };
/* Actions of menu items. */
enum {
    A_NONE, A_RESTORE, A_MINIMISE, A_MAXIMISE, A_LOWER, A_WS0, A_WS1, A_WS2, A_WS3, A_CLOSE, A_RESTORE_AUTO,
    A_MANUAL, A_PROG, A_FEED, A_AUTO, A_SAVE, A_SESSION, A_DISCARD, A_STYLE, A_PALETTE, A_BACKDROP, A_YES, A_NO, A_LATER,
    A_FILES, A_SH_UP, A_SH_DIR, A_SH_FILE, A_SH_OPEN, A_SH_OPEN_SOFT, A_SH_COPY_PATH, A_SH_COPY_DATA, A_SH_DELETE, A_SH_SAMPLE, A_SH_BACK,
    A_CAL_PREV, A_CAL_TODAY, A_CAL_NEXT, A_CLOCK_CLOSE,
};
static uint8_t pop, pop_n, pop_sel, pop_for, pop_keyboard;
static uint8_t item_act[MAX_ITEMS], item_arg[MAX_ITEMS];
static const uint8_t *item_text[MAX_ITEMS];
static uint8_t item_len[MAX_ITEMS];
static const char *pop_title;
static uint8_t question[420];
static uint16_t q_n;
static uint8_t sess_n; /* the session offered: its number of windows (0: none) */
static uint32_t clock_sec;
static int32_t cal_year, cal_month;

static uint8_t pop_is_dialog(uint8_t p) { return p == POP_ASK || p == POP_OFFER || p == POP_CLOCK || p == POP_CAL; }
static uint8_t pop_is_draggable(uint8_t p)
{
    return p == POP_CLOCK || p == POP_CAL || p == POP_STYLE || p == POP_FILE_ACT;
}

/* A built-in's name as the lists show it: with "…" while the host is
 * still getting it (the program feed's, NETWORK.md 4.4). */
static const uint8_t *prog_label_of(uint8_t p, uint8_t max, uint8_t *out_len)
{
    uint8_t dl;
    const uint8_t *dn = prog_display_name(prog_title[p], &dl);
    if (dl > max)
        dl = max;
    if (prog_local[p]) {
        *out_len = dl;
        return dn;
    }
    if (dl > max - 1)
        dl = max - 1;
    memcpy(prog_label[p], dn, dl);
    memcpy(prog_label[p] + dl, "\xE2\x80\xA6", 3);
    *out_len = dl + 3;
    return prog_label[p];
}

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
static uint16_t q_row[13];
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
    int16_t w = cols * 8 + 24;
    if (pop_is_dialog(pop))
        rows = q_rows + 4;
    int16_t row0 = bottom_row >= 0 ? bottom_row - rows + 1 : top_row_hint;
    if (row0 < 1)
        row0 = 1;
    if (row0 + rows > PANEL_ROW_V)
        row0 = PANEL_ROW_V - rows;
    if (x + w > SW - 4)
        x = SW - 4 - w;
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

/* The first n items' actions and arguments, folded: their pictures
 * follow from them (a program's title is known once it is an action). */
static uint16_t items_sig(uint8_t n)
{
    uint16_t h = 0;
    for (uint8_t i = 0; i < n; i++)
        h = (uint16_t)(h * 31 + item_act[i] * 64 + item_arg[i]);
    return h;
}

/* The picture of an item with action `act` and argument `arg`. */
static uint8_t act_icon(uint8_t act, uint8_t arg)
{
    switch (act) {
    case A_MANUAL: return IC_HELP;
    case A_PROG: return icon_of_title(prog_title[arg]);
    case A_FEED: return IC_WINDOW;
    case A_AUTO: case A_SAVE: return IC_DISK;
    case A_STYLE: return IC_PALETTE;
    case A_FILES:
    case A_SH_UP:
    case A_SH_DIR:
    case A_SESSION: return IC_FOLDER;
    case A_SH_FILE: return IC_NEWS;
    case A_SH_SAMPLE: return IC_SKETCH;
    case A_DISCARD: return IC_TRASH;
    }
    return IC_NONE;
}

/* The picture beside a drawer's item. */
static uint8_t item_icon(uint8_t i)
{
    uint8_t ic = act_icon(item_act[i], item_arg[i]);
    if (ic != IC_NONE)
        return ic;
    /* No session kept: its items, greyed, keep their pictures. */
    if (pop_for == D_SESSION && item_len[i])
        return item_text[i][0] == 'R' ? IC_FOLDER : item_text[i][0] == 'D' ? IC_TRASH : IC_NONE;
    return IC_NONE;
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
    if (pop_is_dialog(pop)) {
        if (pop == POP_CLOCK) {
            /* Enlarged octagonal analog clock dial centered in the dialog. */
            int16_t cx = popup_r.x + popup_r.w / 2, cy = (pop_row0 + 5) * 16;
            int16_t z = zb - 34;
            ic_setup((cx - 48) * 16, (cy - 48) * 16, 96 * 2, zb - 28);
            ic_small = 0;
            ic_z = z;
            uint8_t dial[3];
            shade(dial, p->bg, 210);
            ic_shape(8, P(19, 0, 45, 0, 64, 19, 64, 45, 45, 64, 19, 64, 0, 45, 0, 19), dial);
            uint32_t t = terse_time();
            uint32_t sc = t % 60, m = t / 60 % 60, hr = t / 3600 % 12;
            static const int8_t sin6[16] = { 0, 7, 13, 20, 26, 32, 38, 43, 48, 52, 55, 58, 61, 63, 64, 64 };
            /* 12 hour tick marks. */
            colour3(K_WHITE);
            for (uint8_t k = 0; k < 12; k++) {
                uint8_t q = k / 3, f = k % 3 * 5;
                int16_t sv = sin6[f], cv = sin6[15 - f];
                int16_t ux = q == 0 ? sv : q == 1 ? cv : q == 2 ? -sv : -cv;
                int16_t uy = q == 0 ? -cv : q == 1 ? sv : q == 2 ? cv : -sv;
                uint8_t big = k % 3 == 0;
                v3_width(big ? 28 : 20);
                int16_t r0 = big ? 32 : 36;
                line3(cx + ux * r0 / 64, cy + uy * r0 / 64, cx + ux * 42 / 64, cy + uy * 42 / 64, z - 2);
            }
            /* Hour, minute, and second hands. */
            uint8_t hm = (uint8_t)((hr * 5 + m / 12) % 60);
            const uint8_t hs[3] = { hm, (uint8_t)m, (uint8_t)sc };
            const int16_t rl[3] = { 24, 36, 40 };
            const uint16_t rw[3] = { 44, 28, 16 };
            for (uint8_t hi = 0; hi < 3; hi++) {
                uint8_t v = hs[hi], q = v / 15, f = v % 15;
                int16_t sv = sin6[f], cv = sin6[15 - f];
                int16_t ux = q == 0 ? sv : q == 1 ? cv : q == 2 ? -sv : -cv;
                int16_t uy = q == 0 ? -cv : q == 1 ? sv : q == 2 ? cv : -sv;
                colour3(hi == 2 ? K_RED : K_INK);
                v3_width(rw[hi]);
                line3(cx, cy, cx + ux * rl[hi] / 64, cy + uy * rl[hi] / 64, z - 4 - hi);
            }
        }
        for (uint8_t i = 0; i < pop_n; i++) {
            int16_t bw = 72, gap = 12, x0 = popup_r.x + popup_r.w - (bw + gap) * (pop_n - i);
            rect r = { x0, (pop_row0 + q_rows + 3) * 16 - 4, bw, 24 };
            box(r, zb - 24, zb - (i == pop_sel ? 40 : 34), 2, i == pop_sel ? p->act : p->bg, 0);
        }
        return;
    }
    /* The selected item: a highlight (draw_hl). The items' pictures,
     * last but for the highlights: while the list's caps leave room for
     * one and for the highlights (many windows open take most of it). */
    if (pop == POP_DRAWER) {
        dblock *b = &dblk[pop_for];
        uint8_t same = b->n == pop_n && b->built == pop_n && !b->bad && b->sig == items_sig(pop_n);
        if (same && nk.f + b->cnt.f <= 240 && (uint32_t)(nk.f + b->cnt.f) * (nk.s + b->cnt.s) <= 112000) {
            int16_t o[3];
            p3s(o, popup_r.x * 16, pop_row0 * 256, DRAWER_ICON_Z);
            v3_copy(dblk_buf + b->base / 4, b->len, o[0], o[1], b->cnt);
        } else {
            if (!same)
                b->n = 0xFF; /* made again in idle frames */
            for (uint8_t i = 0; i < pop_n; i++) {
                if (nk.f + 3 > 240 || (uint32_t)(nk.f + 3) * (nk.s + 9) > 112000 || v3_limit - v3_ptr < 600)
                    break;
                if (item_act[i] == A_PROG && picon_len[item_arg[i]])
                    draw_path_icon(picon_pool + picon_off[item_arg[i]], picon_len[item_arg[i]], popup_r.x + 10, pop_row_of(i) * 16 + 1, 14, DRAWER_ICON_Z);
                else
                    icon_small(item_icon(i), popup_r.x + 10, pop_row_of(i) * 16 + 1);
            }
        }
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

/* Item i's text in a menu or drawer. */
static void popup_item_text(uint8_t i)
{
    int16_t c0 = pop_x / 8 + 2, c1 = c0 + pop_cols;
    uint8_t fg = i == pop_sel && item_act[i] != A_NONE ? C_ACTIVE_INK : item_act[i] == A_NONE && pop_for != 0xFF ? C_DIM : C_INK;
    uint8_t col = pop == POP_DRAWER ? c0 + 2 : c0; /* after the item's picture */
    /* The current palette and backdrop are marked. */
    if ((item_act[i] == A_PALETTE && item_arg[i] == pal) || (item_act[i] == A_BACKDROP && item_arg[i] == backdrop))
        cells[pop_row_of(i) * SCOLS + c0 - 1] = cell(full_text ? 0x2713 : '*', fg);
    text_at(col, pop_row_of(i), c1, item_text[i], item_len[i], fg);
}

static void popup_text(void)
{
    clear_cells(popup_r);
    int16_t c0 = pop_x / 8 + 2, c1 = c0 + pop_cols;
    if (pop_title)
        text_centred(popup_r.x, popup_r.x + popup_r.w, pop_row0, (const uint8_t *)pop_title, slen(pop_title), C_ACTIVE_INK);
    if (pop_is_dialog(pop)) {
        for (uint8_t r = 0; r < q_rows; r++) {
            uint16_t len = q_row[r + 1] - q_row[r];
            if (len) {
                if (pop == POP_CLOCK)
                    text_centred(popup_r.x, popup_r.x + popup_r.w, pop_row0 + 2 + r, question + q_row[r], len, C_INK);
                else
                    text_at(c0, pop_row0 + 2 + r, c1, question + q_row[r], len, C_INK);
            }
        }
        for (uint8_t i = 0; i < pop_n; i++) {
            int16_t bw = 72, gap = 12, x0 = popup_r.x + popup_r.w - (bw + gap) * (pop_n - i);
            text_centred(x0, x0 + bw, pop_row0 + q_rows + 3, item_text[i], item_len[i], i == pop_sel ? C_ACTIVE_INK : C_INK);
        }
        return;
    }
    for (uint8_t i = 0; i < pop_n; i++)
        popup_item_text(i);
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
    case 1: { /* dots */
        int16_t dy = SW > 640 ? 24 : 16, dx = SW > 640 ? 32 : 24;
        for (int16_t y = 8; y < PANEL_Y; y += dy)
            for (int16_t x = ((y / dy) & 1) ? dx / 2 : 0; x < SW; x += dx) {
                vec_move(x * 16, y * 16);
                vec_line(x * 16 + 16, y * 16);
            }
        break;
    }
    case 2: { /* diagonal lines */
        int16_t dk = SW > 640 ? 32 : 24;
        for (int16_t k = -PANEL_Y; k < SW; k += dk) {
            vec_move(k * 16, PANEL_Y * 16);
            vec_line((k + PANEL_Y) * 16, 0);
        }
        break;
    }
    case 3: /* a grid */
        for (int16_t x = 0; x < SW; x += 32) {
            vec_move(x * 16, 0);
            vec_line(x * 16, PANEL_Y * 16);
        }
        for (int16_t y = 0; y < PANEL_Y; y += 32) {
            vec_move(0, y * 16);
            vec_line(SW * 16, y * 16);
        }
        break;
    case 4: { /* bricks */
        int16_t by = SW > 640 ? 24 : 16, bx = SW > 640 ? 48 : 32;
        for (int16_t y = 0; y < PANEL_Y; y += by) {
            vec_move(0, y * 16);
            vec_line(SW * 16, y * 16);
            for (int16_t x = ((y / by) & 1) ? bx / 2 : 0; x < SW; x += bx) {
                vec_move(x * 16, y * 16);
                vec_line(x * 16, (y + by) * 16);
            }
        }
        break;
    }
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
static v3n panel_n;
#define PANEL_ROW 26

/* The top window's text is kept apart, in top_cells, and written over
 * the rest row by row. While a drag moves or resizes the top window and
 * nothing else changes, everything below it (the panel, icons, the other
 * windows: their list and their text) is kept from the last full drawing
 * and only the top window is drawn again. */
static uint8_t only_top;
static uint8_t base_top;            /* the top window the base was made under (0: none kept) */
static uint16_t base_len;
static v3n base_n;

/* The top window's text (window_text into top_cells), written over the
 * cells already written. */
static void top_text(uint8_t h)
{
    rect f = frame_of(h);
    tgt = top_cells;
    window_text(h);
    tgt = cells;
    int16_t c0 = f.x < 0 ? 0 : f.x / 8, c1 = (f.x + f.w + 7) / 8, r0 = f.y < 0 ? 0 : f.y / 16, r1 = (f.y + f.h + 15) / 16;
    if (c1 > SCOLS)
        c1 = SCOLS;
    if (r1 > PANEL_ROW_V)
        r1 = PANEL_ROW_V;
    for (int16_t y = r0; y < r1 && c1 > c0; y++)
        term_cells_write(y * SCOLS + c0, top_cells + y * SCOLS + c0, c1 - c0);
}

static void apps_items(void);
static void draw_hl(void);
static void hl_done(void);
static void hover_update(void);

static void draw_all(void)
{
    hover_update();
    if (sw_open[W_APPS - W_APPS])
        apps_items();
    uint32_t key = pal | (uint32_t)pressed_launcher << 8 | (terse_time() / 60 % 60) << 24;
    uint8_t panel = key != panel_key;
    uint16_t rows = panel ? (uint16_t)SROWS : (uint16_t)PANEL_ROW_V;
    uint8_t top = pop ? 0 : top_here();
    if (only_top && !panel && top && top == base_top) {
        v3_begin(v3buf, sizeof v3buf - 1);
        v3_ptr = v3buf + base_len;
        nk = base_n;
        uint8_t level = 0;
        for (uint8_t i = 0; i < zn; i++)
            if (open_here(zord[i]) && zord[i] != top)
                level += levels_of(zord[i]);
        draw_window(top, level);
        draw_hl();
        v3_limit++;
        v3_end();
        v3_submit_list(v3buf);
        term_cells_write(0, cells, PANEL_ROW_V * SCOLS);
        top_text(top);
        draw_dirty = only_top = 0;
        hl_done();
        return;
    }
    only_top = 0;
    base_top = 0;
    uint32_t blank = cell(' ', C_INK);
    for (uint32_t *c = cells, *e = cells + rows * SCOLS; c < e; c += 4) {
        c[0] = blank;
        c[1] = blank;
        c[2] = blank;
        c[3] = blank;
    }
    v3_begin(v3buf, sizeof v3buf - 1);
    if (panel) {
        uint8_t part = (key ^ panel_key) & 0xFF ? 0 : (key ^ panel_key) & 0xFF00 ? 1 : 2;
        v3_ptr = v3buf + (part == 0 ? 0 : part == 1 ? launch_off : clock_off);
        nk = part == 0 ? (v3n){ 0, 0 } : part == 1 ? launch_n : clock_n;
        draw_panel(part);
        panel_text();
        tip_drawn = 0xFF; /* its row written blank */
        panel_len = v3_ptr - v3buf;
        panel_n = nk;
        panel_key = key;
    } else {
        v3_ptr = v3buf + panel_len;
        nk = panel_n;
    }
    draw_ws();
    /* Then the icons, the windows in the stacking order and any popup. */
    for (uint8_t h = 1; h <= NWIN; h++)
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
            base_n = nk;
            base_top = top;
        }
        draw_window(h, level);
        level += levels_of(h);
        if (h != top)
            window_text(h);
    }
    if (pop) {
        draw_popup();
        popup_text();
    }
    draw_hl();
    v3_limit++;
    v3_end();
    v3_submit_list(v3buf);
    term_cells_write(0, cells, rows * SCOLS);
    if (top)
        top_text(top);
    draw_dirty = 0;
    hl_done();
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
        /* A shell window's keys are the desktop's own. */
        if (is_sw(h) || (live(h) && mach_focus(h)))
            focus = h;
    }
    if (!focus || is_sw(focus))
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
        w->ph = w->sph;
        w->max = 0;
    } else {
        w->sx = w->x;
        w->sy = w->y;
        w->spw = w->pw;
        w->sph = w->ph;
        /* Left of the icons' column, which it would cover. */
        if (is_sw(h)) {
            w->pw = SW - (IW + 8) - 2 * BRD - 8;
            w->ph = sw_max_h();
            w->x = 4;
        } else {
            w->pw = MAX_PW;
            w->x = SW - (IW + 8) - (MAX_PW + 2 * BRD) - 4;
        }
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
    if (is_sw(h)) {
        sw_open[h - W_APPS] = 0;
    } else {
        mach_stop(h);
        info[h].state = MACH_NONE;
    }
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
    uint8_t list[NWIN], n = 0;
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

static void open_compose(void)
{
    static const uint8_t zero[32];
    static const uint8_t compose_arg[32] = "TERSE:COMPOSE";
    open_start(zero, (const uint8_t *)"soft-reader", 11, compose_arg, 1);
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
    if (!is_sw(h) && info[h].state == MACH_HALTED && auto_of(h))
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

/* A drawer's items (pop_n, item_*), the popup not opened. */
static void drawer_items(uint8_t d)
{
    pop_n = 0;
    pop_title = 0;
    pop_for = d;
    if (d == D_READING) {
        item_s(A_MANUAL, 0, "Manual");
        uint8_t p = prog_named("reader");
        if (p < MAX_PROGS)
            item(A_PROG, p, "Simple reader", 13);
        p = prog_named("soft-reader");
        if (p < MAX_PROGS)
            item(A_PROG, p, "Reader", 6);
    } else if (d == D_PROGRAMS) {
        item_s(A_MANUAL, 0, "Manual");
        for (uint8_t i = 0; i < prog_n && pop_n < MAX_ITEMS - 2; i++) {
            if (prog_known[i]) {
                uint8_t dl;
                const uint8_t *dn = prog_label_of(i, 20, &dl);
                item(A_PROG, i, dn, dl);
            } else {
                item(A_NONE, i, "\xE2\x80\xA6", 3);
            }
        }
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
        item_s(A_FILES, 0, "Shared Files");
        item_s(A_SAVE, 0, "Save session");
        item_s(sess_n ? A_SESSION : A_NONE, 0, "Restore session");
        item_s(sess_n ? A_DISCARD : A_NONE, 0, "Discard session");
    }
}

static void drawer(uint8_t d)
{
    close_popup();
    drawer_items(d);
    rect t = tab_rect(d);
    layout_popup(t.x - 16, PANEL_ROW_V, 0, 24);
    open_popup(POP_DRAWER);
}

/* --- Shell windows: Applications and Shared Files ------------------------ */

/* A shell window's content: a grid of items (a picture over a name), as
 * many across as its width holds, scrolled by rows when they do not all
 * fit (the wheel, the keys, or a press in the bar at the right). */
typedef struct {
    uint8_t n, sel, top; /* the items, the one selected (n: none), the first row shown */
    uint8_t act[MAX_ITEMS], arg[MAX_ITEMS], len[MAX_ITEMS];
    const uint8_t *text[MAX_ITEMS];
} grid;
static grid grids[NWIN - MACH_MAX];
static grid *grid_of(uint8_t h) { return &grids[h - W_APPS]; }

static void g_item(grid *g, uint8_t act, uint8_t arg, const void *text, uint8_t len)
{
    if (g->n >= MAX_ITEMS)
        return;
    g->act[g->n] = act;
    g->arg[g->n] = arg;
    g->text[g->n] = text;
    g->len[g->n++] = len;
}
static void g_item_s(grid *g, uint8_t act, uint8_t arg, const char *s) { g_item(g, act, arg, s, (uint8_t)slen(s)); }

static void do_action(uint8_t a, uint8_t arg, uint8_t h, uint8_t i);

/* The grid's place in window h: its top left cell's x, the text row of
 * its first row, the cells across, the rows shown (at least one). */
#define BAR_W 12
static int16_t grid_x(uint8_t h, uint8_t cols)
{
    rect c = picture_of(h);
    return c.x + (c.w - BAR_W - cols * GRID_CW) / 2;
}
static int16_t grid_row0(uint8_t h) { return (picture_of(h).y + 14) / 16; }
static uint8_t grid_cols(uint8_t h)
{
    int16_t n = (picture_of(h).w - BAR_W - 8) / GRID_CW;
    return n < 1 ? 1 : n > MAX_ITEMS ? MAX_ITEMS : (uint8_t)n;
}
static uint8_t grid_shown(uint8_t h)
{
    rect c = picture_of(h);
    int16_t n = ((c.y + c.h) / 16 - grid_row0(h)) / 3;
    return n < 1 ? 1 : (uint8_t)n;
}
static uint8_t grid_rows(uint8_t h)
{
    grid *g = grid_of(h);
    uint8_t cols = grid_cols(h);
    return g->n ? (uint8_t)((g->n + cols - 1) / cols) : 1;
}

/* The first row shown kept in range, with the selected item in sight. */
static void grid_scroll(uint8_t h, uint8_t follow)
{
    grid *g = grid_of(h);
    uint8_t cols = grid_cols(h), shown = grid_shown(h), rows = grid_rows(h);
    if (follow && g->sel < g->n) {
        uint8_t r = g->sel / cols;
        if (r < g->top)
            g->top = r;
        if (r >= g->top + shown)
            g->top = r - shown + 1;
    }
    if (g->top + shown > rows)
        g->top = rows > shown ? rows - shown : 0;
}

/* The scroll bar: the groove at the right of the content, and its thumb. */
static rect bar_of(uint8_t h)
{
    rect c = picture_of(h);
    rect r = { c.x + c.w - BAR_W + 2, c.y + 4, BAR_W - 6, c.h - 8 };
    return r;
}
static rect thumb_in(uint8_t h)
{
    rect b = bar_of(h);
    uint8_t shown = grid_shown(h), rows = grid_rows(h);
    if (rows <= shown)
        return b;
    int16_t th = b.h * shown / rows, ty = b.y + b.h * grid_of(h)->top / rows;
    if (th < 12)
        th = 12;
    if (ty + th > b.y + b.h)
        ty = b.y + b.h - th;
    rect t = { b.x, ty, b.w, th };
    return t;
}

/* Item i's cell in window h (its plate when selected or lit); w = 0 when
 * it is not shown. */
static rect grid_cell(uint8_t h, uint8_t i)
{
    grid *g = grid_of(h);
    uint8_t cols = grid_cols(h), first = g->top * cols;
    rect s = { 0, 0, 0, 0 };
    if (i < first || i >= g->n || i >= (uint8_t)((g->top + grid_shown(h)) * cols))
        return s;
    uint8_t k = i - first;
    int16_t cx = grid_x(h, cols) + k % cols * GRID_CW, cy = (grid_row0(h) + k / cols * 3) * 16;
    s = (rect){ (int16_t)(cx + 2), cy, GRID_CW - 4, GRID_CH - 2 };
    return s;
}

/* The span x0 to x1 (screen units) where an item's label `t` (n bytes) is
 * centred: its cell's, or, for a label longer than the cell holds
 * ("Simple reader"), a column further on each side, into the cells
 * beside it, whose labels are centred and so short enough not to meet it. */
static void grid_label_span(const uint8_t *t, uint32_t n, int16_t *x0, int16_t *x1)
{
    uint32_t k = 0;
    const uint8_t *p = t, *e = t + n;
    while (p < e && *p) {
        utf8_next(&p);
        k++;
    }
    if (k > (uint32_t)(*x1 / 8 - (*x0 + 7) / 8)) {
        *x0 -= 10;
        *x1 += 10;
    }
}

/* The ink of item i's name: lit when it is selected in the window with
 * the keyboard or under the pointer. */
static uint8_t grid_fg(uint8_t h, uint8_t i)
{
    grid *g = grid_of(h);
    if (g->act[i] == A_NONE)
        return C_DIM;
    return (i == g->sel && h == focus) || (hv == HV_GRID && hv_a == h && hv_b == i) ? C_ACTIVE_INK : C_INK;
}

/* The faces of window h's content at depth z (the window's face): the
 * selected item's plate, the items' pictures, the scroll bar. */
static void sw_draw(uint8_t h, int16_t z)
{
    const palette *p = &palettes[pal];
    grid *g = grid_of(h);
    grid_scroll(h, 0);
    uint8_t cols = grid_cols(h), shown = grid_shown(h);
    int16_t x0 = grid_x(h, cols), row0 = grid_row0(h);
    uint8_t first = g->top * cols, end = (uint8_t)((g->top + shown) * cols);
    if (end > g->n)
        end = g->n;
    if (grid_rows(h) > shown) {
        uint8_t well[3];
        shade(well, p->bg, 200);
        box(bar_of(h), z, z + 4, 1, well, 1);
        box(thumb_in(h), z, z - 4, 1, p->bg, 0);
    }
    /* The selected item (with the keyboard: a highlight, draw_hl). */
    if (h != focus && g->sel >= first && g->sel < end && g->act[g->sel] != A_NONE)
        box(grid_cell(h, g->sel), z, z - 6, 1, p->bg, 0);
    for (uint8_t i = first; i < end; i++) {
        if (g->act[i] == A_NONE)
            continue;
        /* While the list's caps leave room for a picture. */
        if (nk.f + 6 > 250 || (uint32_t)(nk.f + 6) * (nk.s + 16) > 120000 || v3_limit - v3_ptr < 400)
            break;
        uint8_t k = i - first;
        int16_t cx = x0 + k % cols * GRID_CW, cy = (row0 + k / cols * 3) * 16;
        if (g->act[i] == A_PROG && picon_len[g->arg[i]])
            draw_path_icon(picon_pool + picon_off[g->arg[i]], picon_len[g->arg[i]], cx + (GRID_CW - 24) / 2, cy + 4, 24, z - 10);
        else {
            uint8_t ic = act_icon(g->act[i], g->arg[i]);
            if (ic < IC_NONE)
                icon(ic, cx + (GRID_CW - 20) / 2, cy + 6, 20, z - 10);
        }
    }
}

/* The names under the pictures. */
static void sw_text(uint8_t h)
{
    grid *g = grid_of(h);
    uint8_t cols = grid_cols(h), shown = grid_shown(h);
    int16_t x0 = grid_x(h, cols), row0 = grid_row0(h);
    uint8_t first = g->top * cols, end = (uint8_t)((g->top + shown) * cols);
    if (end > g->n)
        end = g->n;
    for (uint8_t i = first; i < end; i++) {
        uint8_t k = i - first;
        int16_t cx = x0 + k % cols * GRID_CW, l0 = cx + 2, l1 = cx + GRID_CW - 2;
        grid_label_span(g->text[i], g->len[i], &l0, &l1);
        text_centred(l0, l1, row0 + k / cols * 3 + 2, g->text[i], g->len[i], grid_fg(h, i));
    }
}

/* The item of window h at (x, y): its index, MAX_ITEMS if none; 0xF0 the
 * scroll bar above its thumb, 0xF1 below. */
static uint8_t sw_item_at(uint8_t h, int16_t x, int16_t y)
{
    grid *g = grid_of(h);
    if (grid_rows(h) > grid_shown(h) && in_rect(bar_of(h), x, y)) {
        rect t = thumb_in(h);
        return y < t.y ? 0xF0 : y >= t.y + t.h ? 0xF1 : MAX_ITEMS;
    }
    uint8_t cols = grid_cols(h);
    int16_t gx = x - grid_x(h, cols), gy = y - grid_row0(h) * 16;
    if (gx < 0 || gy < 0 || !in_rect(picture_of(h), x, y))
        return MAX_ITEMS;
    int16_t gc = gx / GRID_CW, gr = gy / GRID_CH;
    if (gc >= cols || gr >= grid_shown(h))
        return MAX_ITEMS;
    int16_t i = (g->top + gr) * cols + gc;
    return i < g->n ? (uint8_t)i : MAX_ITEMS;
}

/* Scrolls window h by d rows. */
static void sw_scroll(uint8_t h, int8_t d)
{
    grid *g = grid_of(h);
    int16_t t = g->top + d;
    g->top = t < 0 ? 0 : (uint8_t)t;
    grid_scroll(h, 0);
    draw_dirty = 1;
}

/* Carries out item i of window h. */
static void sw_choose(uint8_t h, uint8_t i)
{
    grid *g = grid_of(h);
    if (i >= g->n || g->act[i] == A_NONE)
        return;
    g->sel = i;
    draw_dirty = 1;
    do_action(g->act[i], g->arg[i], h, i);
}

/* A key for the shell window with the focus: the arrows choose an item,
 * Enter or Space carries it out, Page Up and Down scroll, Backspace goes
 * up a folder. */
static void sw_key(uint8_t h, uint8_t k)
{
    grid *g = grid_of(h);
    uint8_t cols = grid_cols(h);
    int8_t d = 0;
    if (k == KEY_RIGHT || k == KEY_TAB) d = 1;
    else if (k == KEY_LEFT) d = -1;
    else if (k == KEY_DOWN) d = (int8_t)cols;
    else if (k == KEY_UP) d = -(int8_t)cols;
    else if (k == KEY_PAGE_DOWN || k == KEY_PAGE_UP) {
        sw_scroll(h, (int8_t)(k == KEY_PAGE_DOWN ? grid_shown(h) : -grid_shown(h)));
        return;
    } else if (k == KEY_ENTER || k == KEY_SPACE) {
        sw_choose(h, g->sel);
        return;
    } else if (k == KEY_BACKSPACE && h == W_FILES) {
        if (g->n && g->act[0] == A_SH_UP)
            sw_choose(h, 0);
        return;
    }
    if (!d || !g->n)
        return;
    int16_t s = g->sel < g->n ? g->sel : 0;
    for (uint8_t n = 0; n < g->n; n++) {
        int16_t t = s + d;
        if (t < 0 || t >= g->n) {
            /* Across an end: round for Left and Right, stop for Up and Down. */
            if (d != 1 && d != -1)
                break;
            t = d == 1 ? 0 : g->n - 1;
        }
        s = t;
        if (g->act[s] != A_NONE)
            break;
    }
    if (g->act[s] != A_NONE)
        g->sel = (uint8_t)s;
    grid_scroll(h, 1);
    draw_dirty = 1;
}

/* Opens shell window h (on the current workspace if it is new) and gives
 * it the keyboard. */
static void sw_show(uint8_t h)
{
    close_popup();
    if (!sw_open[h - W_APPS]) {
        sw_open[h - W_APPS] = 1;
        win[h].known = 0;
        grid_of(h)->top = 0;
        new_window(h);
    }
    focus_window(h);
}

/* Applications: the manual, the built-in programs (the host's, then the
 * program feed's, "…" while they are on their way), the programs of the
 * feeds followed and the states Tersenet saved; made again before each
 * drawing, as titles and pictures arrive. */
static void apps_items(void)
{
    grid *g = grid_of(W_APPS);
    g->n = 0;
    g_item_s(g, A_MANUAL, 0, "Manual");
    for (uint8_t i = 0; i < prog_n && g->n < 18; i++) {
        if (prog_known[i]) {
            uint8_t dl;
            const uint8_t *dn = prog_label_of(i, 14, &dl);
            g_item(g, A_PROG, i, dn, dl);
        } else {
            g_item(g, A_NONE, i, "\xE2\x80\xA6", 3);
        }
    }
    for (uint8_t i = 0; i < fprog_n && g->n < 19; i++)
        g_item(g, A_FEED, i, fprog[i].name, fprog[i].len > 11 ? 11 : fprog[i].len);
    for (uint8_t i = 0; i < auto_n && g->n < 20; i++) {
        const uint8_t *t = snapshot_title(&auto_rec[auto_list[i] - MACH_AUTO_SLOT(1)]);
        static uint8_t saved[MACH_MAX][16];
        uint8_t n = title_len(t);
        if (n > 11)
            n = 11;
        memcpy(saved[i], t, n);
        g_item(g, A_AUTO, auto_list[i], saved[i], n);
    }
}

static void apps_window(void)
{
    apps_items();
    sw_show(W_APPS);
}

/* In a frame with nothing to draw and no popup open: one more of the
 * drawers' pictures made, alone or in its drawer's block; with all made,
 * every 32 such frames a drawer's items are looked at again. */
static void idle_icons(void)
{
    if (icache_next < IC_NONE) {
        if (!icache_len[icache_next])
            icache_make(icache_next);
        icache_next++;
        return;
    }
    if (dblk_wait) {
        dblk_wait--;
        return;
    }
    uint8_t d = dblk_d;
    dblock *b = &dblk[d];
    drawer_items(d);
    if (b->n != pop_n || b->sig != items_sig(b->built)) {
        b->n = pop_n;
        b->built = b->bad = 0;
        b->len = 0;
        b->sig = 0;
        b->cnt = (v3n){ 0, 0 };
    }
    if (b->built < b->n && !b->bad) {
        /* The item's picture copied from the pictures made alone, moved
         * to its place in the drawer. */
        uint8_t i = b->built, ic = item_icon(i);
        if (item_act[i] == A_PROG && picon_len[item_arg[i]]) {
            b->bad = 1;
        } else if (ic < IC_NONE && icache_len[ic]) {
            uint8_t *ptr = v3_ptr, *lim = v3_limit, ov = v3_overflow;
            v3n keep = nk;
            int32_t sc = 960 * 16 + DRAWER_ICON_Z;
            v3_begin((uint8_t *)dblk_buf + b->base + b->len, b->cap - b->len);
            nk = b->cnt;
            v3_copy(icache + icache_off[ic] / 4, icache_len[ic], 160 * sc / (960 * 16), (i * 16 + 1) * 16 * sc / (960 * 16), icache_n[ic]);
            if (v3_overflow || v3_ptr == (uint8_t *)dblk_buf + b->base + b->len)
                b->bad = 1;
            b->len = v3_ptr - ((uint8_t *)dblk_buf + b->base);
            b->cnt = nk;
            v3_ptr = ptr;
            v3_limit = lim;
            v3_overflow = ov;
            nk = keep;
        } else if (ic < IC_NONE) {
            b->bad = 1;
        }
        b->built++;
        b->sig = items_sig(b->built);
        return;
    }
    dblk_d = (d + 1) % DRAWERS;
    if (!dblk_d)
        dblk_wait = 32;
}

static void root_menu(int16_t x, int16_t y)
{
    close_popup();
    pop_n = 0;
    pop_title = "Workspace";
    item_s(A_MANUAL, 0, "Manual");
    item_s(A_FILES, 0, "Shared Files");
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

/* --- Shared local files browser (Device 4 shared records) ---------------- */

#define SH_MAX_REC 64
static content_req sh_list_req, sh_load_req, sh_del_req, sh_save_req, sh_put_req;
static uint8_t sh_list_h, sh_load_h, sh_del_h, sh_save_h, sh_put_h, sh_open_soft, sh_list_again;
static uint8_t sh_list_buf[SHARED_RECORD_SIZE * SH_MAX_REC];
static char sh_prefix[SHARED_PATH_MAX + 4];
static char sh_title[SHARED_PATH_MAX + 12] = "Shared Files";
static char sh_file_title[SHARED_PATH_MAX + 4];
static char sh_row_text[MAX_ITEMS][44];
static char sh_row_path[MAX_ITEMS][SHARED_PATH_MAX + 4];
static uint32_t sh_row_size[MAX_ITEMS];
static char sh_cur_path[SHARED_PATH_MAX + 4];
static uint32_t sh_cur_size;
static uint8_t sh_file_buf[4096];
static uint32_t sh_file_len;
static uint8_t sh_file_ready;

static uint8_t u32_dec(char *dst, uint32_t v)
{
    char tmp[12];
    uint8_t n = 0;
    do {
        tmp[n++] = (char)('0' + (v % 10));
        v /= 10;
    } while (v);
    for (uint8_t i = 0; i < n; i++)
        dst[i] = tmp[n - 1 - i];
    return n;
}

static void shared_files_request(void)
{
    if (sh_list_h) {
        sh_list_again = 1; /* asked again once the listing in hand comes */
        return;
    }
    sh_list_again = 0;
    sh_list_h = (uint8_t)shared_list(&sh_list_req, sh_prefix, 0, sizeof sh_list_buf, sh_list_buf);
}

/* The Shared Files window's title: the folder it shows. */
static void shared_title(void)
{
    uint32_t plen = slen(sh_prefix);
    if (!plen) {
        memcpy(sh_title, "Shared Files", 13);
    } else {
        memcpy(sh_title, "Shared: ", 8);
        uint32_t k = plen > 34 ? 34 : plen;
        memcpy(sh_title + 8, sh_prefix, k);
        sh_title[8 + k] = 0;
    }
}

static const char *sw_title(uint8_t h) { return h == W_APPS ? "Applications" : sh_title; }

/* Shows the folder `prefix` in the Shared Files window (opened and given
 * the keyboard if `show`), its items once the listing comes. */
static void shared_files_go(const char *prefix, uint8_t show)
{
    uint32_t n = prefix ? slen(prefix) : 0;
    if (n > SHARED_PATH_MAX)
        n = SHARED_PATH_MAX;
    if (prefix != sh_prefix && n)
        memcpy(sh_prefix, prefix, n);
    sh_prefix[n] = 0;
    shared_title();
    grid *g = grid_of(W_FILES);
    g->n = 0;
    g->sel = g->top = 0;
    g_item_s(g, A_NONE, 0, "Loading...");
    if (show)
        sw_show(W_FILES);
    draw_dirty = 1;
    shared_files_request();
}

static void shared_files_open(const char *prefix) { shared_files_go(prefix, 1); }

static void shared_files_show(void)
{
    grid *g = grid_of(W_FILES);
    g->n = 0;
    uint32_t plen = slen(sh_prefix);
    shared_title();

    if (plen)
        g_item_s(g, A_SH_UP, 0, ".. (Up)");

    uint32_t count = sh_list_req.length / SHARED_RECORD_SIZE;
    /* Pass 1: unique immediate subdirectories under sh_prefix. */
    for (uint32_t i = 0; i < count && g->n < 19; i++) {
        const char *p = (const char *)(sh_list_buf + i * SHARED_RECORD_SIZE);
        uint32_t n = 0;
        while (n < SHARED_PATH_MAX && p[n])
            n++;
        if (n <= plen)
            continue;
        const char *rest = p + plen;
        uint32_t rlen = n - plen;
        uint32_t slash = 0;
        while (slash < rlen && rest[slash] != '/')
            slash++;
        if (slash >= rlen || slash == 0)
            continue;
        /* Check if this folder prefix was already added. */
        uint32_t new_plen = plen + slash + 1;
        if (new_plen > SHARED_PATH_MAX)
            continue;
        uint8_t dup = 0;
        for (uint8_t j = 0; j < g->n; j++) {
            if (g->act[j] == A_SH_DIR && slen(sh_row_path[j]) == new_plen
                && !memcmp(sh_row_path[j], p, new_plen)) {
                dup = 1;
                break;
            }
        }
        if (dup)
            continue;
        uint8_t idx = g->n;
        memcpy(sh_row_path[idx], p, new_plen);
        sh_row_path[idx][new_plen] = 0;
        uint32_t dn = slash > 10 ? 10 : slash;
        memcpy(sh_row_text[idx], rest, dn);
        sh_row_text[idx][dn] = '/';
        sh_row_text[idx][dn + 1] = 0;
        g_item(g, A_SH_DIR, idx, sh_row_text[idx], (uint8_t)(dn + 1));
    }

    /* Pass 2: files directly in sh_prefix. */
    for (uint32_t i = 0; i < count && g->n < 20; i++) {
        const uint8_t *rec = sh_list_buf + i * SHARED_RECORD_SIZE;
        const char *p = (const char *)rec;
        uint32_t n = 0;
        while (n < SHARED_PATH_MAX && p[n])
            n++;
        if (n <= plen)
            continue;
        const char *rest = p + plen;
        uint32_t rlen = n - plen;
        uint8_t has_slash = 0;
        for (uint32_t k = 0; k < rlen; k++)
            if (rest[k] == '/')
                has_slash = 1;
        if (has_slash)
            continue;
        uint32_t sz = (uint32_t)rec[64] | ((uint32_t)rec[65] << 8) | ((uint32_t)rec[66] << 16) | ((uint32_t)rec[67] << 24);
        uint8_t idx = g->n;
        memcpy(sh_row_path[idx], p, n);
        sh_row_path[idx][n] = 0;
        sh_row_size[idx] = sz;
        uint32_t fn = rlen > 11 ? 11 : rlen;
        memcpy(sh_row_text[idx], rest, fn);
        sh_row_text[idx][fn] = 0;
        g_item(g, A_SH_FILE, idx, sh_row_text[idx], (uint8_t)fn);
    }

    if (g->n == (plen ? 1 : 0)) {
        g_item_s(g, A_NONE, 0, "(empty)");
        if (!plen)
            g_item_s(g, A_SH_SAMPLE, 0, "New sample");
    }
    if (g->sel >= g->n)
        g->sel = 0;
    grid_scroll(W_FILES, 1);
    draw_dirty = 1;
}

/* A file's menu, under its item in the Shared Files window. */
static void shared_file_menu(uint8_t idx)
{
    uint32_t n = slen(sh_row_path[idx]);
    memcpy(sh_cur_path, sh_row_path[idx], n + 1);
    sh_cur_size = sh_row_size[idx];
    sh_file_len = 0;
    sh_file_ready = 0;
    if (!sh_load_h)
        sh_load_h = (uint8_t)shared_load(&sh_load_req, sh_cur_path, 0, sizeof sh_file_buf, sh_file_buf);
    close_popup();
    pop_n = 0;
    uint32_t k = n > 40 ? 40 : n;
    memcpy(sh_file_title, sh_cur_path, k);
    sh_file_title[k] = 0;
    pop_title = sh_file_title;
    item_s(A_SH_OPEN, 0, "Open in Simple reader");
    item_s(A_SH_OPEN_SOFT, 0, "Open in Reader");
    item_s(A_SH_COPY_DATA, 0, "Copy contents to clipboard");
    item_s(A_SH_COPY_PATH, 0, "Copy path to clipboard");
    item_s(A_SH_DELETE, 0, "Delete file");
    item_s(A_SH_BACK, 0, "Back");
    /* Below the file's picture. */
    grid *g = grid_of(W_FILES);
    uint8_t cols = grid_cols(W_FILES), k2 = idx >= g->top * cols ? idx - g->top * cols : 0;
    int16_t x = grid_x(W_FILES, cols) + k2 % cols * GRID_CW;
    int16_t row = grid_row0(W_FILES) + k2 / cols * 3 + 3;
    layout_popup(x, -1, row, 32);
    open_popup(POP_FILE_ACT);
}

/* --- The session ---------------------------------------------------------- */

/* The record "session" (version 2): 2, the number of windows n, the
 * workspace, the number of machines m among them; then each window in
 * the stacking order from the bottom, SESS_WIN bytes: what it is (0: a
 * machine, in the next snapshot slot from 0; W_APPS or W_FILES: the
 * desktop's own), its workspace, flags (1 minimised, 2 maximised, 4 the
 * focus), and as u16 its x, y, picture width and height, icon x and y,
 * and picture width and height before maximising; last the folder the
 * Shared Files window shows: its length and its path. Version 1 (from
 * before the desktop had windows of its own: 1, m, the workspace, then
 * 14 bytes a machine) is read too. */
#define SESS_HEAD 4
#define SESS_WIN 19
#define SESS_MAX (SESS_HEAD + SESS_WIN * NWIN + 1 + SHARED_PATH_MAX)
static content_req sess_req, sess_save_req, sess_del_req;
static uint8_t sess_buf[SESS_MAX], sess_handle, sess_save_handle;
static uint16_t sess_len;
static uint8_t save_left, save_bad, save_n;

static void put16(uint8_t *p, int16_t v)
{
    p[0] = (uint8_t)v;
    p[1] = (uint8_t)((uint16_t)v >> 8);
}
static int16_t get16(const uint8_t *p) { return (int16_t)(p[0] | p[1] << 8); }

/* The record read (sess_req.length bytes in sess_buf), as version 2:
 * its number of windows, 0 if it is not a session. */
static uint8_t take_session(void)
{
    uint8_t *b = sess_buf;
    uint32_t len = sess_req.length;
    if (len >= SESS_HEAD + 1 && b[0] == 2 && b[1] && b[1] <= NWIN && b[3] <= b[1] && b[3] <= MACH_MAX) {
        uint32_t end = SESS_HEAD + SESS_WIN * b[1];
        if (len > end && b[end] <= SHARED_PATH_MAX && len == end + 1 + b[end])
            return b[1];
        return 0;
    }
    if (len >= 3 && b[0] == 1 && b[1] && b[1] <= MACH_MAX && len == 3 + 14 * b[1]) {
        /* Version 1: made over into version 2, from the last window. */
        uint8_t n = b[1];
        for (int8_t k = n - 1; k >= 0; k--) {
            uint8_t old[14], *e = b + SESS_HEAD + SESS_WIN * k;
            memcpy(old, b + 3 + 14 * k, 14);
            e[0] = 0;
            e[1] = old[0];
            e[2] = old[1];
            memcpy(e + 3, old + 2, 4);              /* x, y */
            memcpy(e + 7, old + 6, 2);              /* the width */
            put16(e + 9, ph_of(get16(old + 6)));    /* the height */
            memcpy(e + 11, old + 8, 4);             /* the icon */
            memcpy(e + 15, old + 12, 2);            /* the width before */
            put16(e + 17, ph_of(get16(old + 12)));
        }
        b[3] = n;
        b[0] = 2;
        b[SESS_HEAD + SESS_WIN * n] = 0;
        return n;
    }
    return 0;
}

/* Every running or paused window into slots 0, 1, ... in the stacking
 * order, and the desktop's own windows; the record follows once all are
 * stored. */
static void save_session(void)
{
    uint8_t n = 0, m = 0;
    if (save_left)
        return;
    for (uint8_t i = 0; i < zn; i++) {
        uint8_t h = zord[i];
        if (!shown(h))
            continue;
        if (!is_sw(h)) {
            uint8_t s = info[h].state;
            if (!(s == MACH_RUNNING || s == MACH_PAUSED) || !mach_snapshot(h, m))
                continue;
            m++;
        }
        uint8_t *b = sess_buf + SESS_HEAD + SESS_WIN * n;
        window *w = &win[h];
        b[0] = is_sw(h) ? h : 0;
        b[1] = w->ws;
        b[2] = w->min | w->max << 1 | (h == focus) << 2;
        put16(b + 3, w->x);
        put16(b + 5, w->y);
        put16(b + 7, w->pw);
        put16(b + 9, w->ph);
        put16(b + 11, w->ix);
        put16(b + 13, w->iy);
        put16(b + 15, w->max ? w->spw : 0);
        put16(b + 17, w->max ? w->sph : 0);
        n++;
    }
    if (!n) {
        bar_msg("No programs to save", 0, 0);
        return;
    }
    uint8_t *e = sess_buf + SESS_HEAD + SESS_WIN * n;
    uint8_t plen = (uint8_t)slen(sh_prefix);
    e[0] = plen;
    memcpy(e + 1, sh_prefix, plen);
    sess_len = (uint16_t)(SESS_HEAD + SESS_WIN * n + 1 + plen);
    sess_buf[0] = 2;
    sess_buf[1] = n;
    sess_buf[2] = cur_ws;
    sess_buf[3] = m;
    save_left = save_n = m;
    save_bad = 0;
    sess_n = 0;
    if (!m) {
        /* No machines: no snapshots to wait for (and none kept). */
        for (uint8_t k = 0; k < MACH_MAX; k++)
            mach_snapshot_delete(k);
        sess_save_handle = record_save(&sess_save_req, "session", sess_buf, sess_len);
    }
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
    sess_save_handle = record_save(&sess_save_req, "session", sess_buf, sess_len);
}

static void restore_session(void)
{
    uint8_t n = sess_n, fh = 0, slot = 0;
    mach_snapshot_record si;
    sess_n = 0;
    for (uint8_t k = 0; k < n; k++) {
        const uint8_t *b = sess_buf + SESS_HEAD + SESS_WIN * k;
        uint8_t h = b[0];
        if (is_sw(h) && h <= NWIN) {
            sw_open[h - W_APPS] = 1;
            grid_of(h)->top = 0;
            if (h == W_APPS) {
                apps_items();
            } else {
                const uint8_t *e = sess_buf + SESS_HEAD + SESS_WIN * n;
                char folder[SHARED_PATH_MAX + 1];
                memcpy(folder, e + 1, e[0]);
                folder[e[0]] = 0;
                shared_files_go(folder, 0);
            }
        } else if (h) {
            continue;
        } else {
            uint32_t r = mach_restore(slot++);
            if (!r) {
                bar_msg("No room for another program: close a window first", 0, 0);
                break;
            }
            h = (uint8_t)r;
            info[h].state = MACH_LOADING;
            memset(info[h].image, 0, 32);
            uint8_t len = mach_snapshot_info(slot - 1, &si) && si.name_len ? si.name_len : 0;
            if (len > 16)
                len = 16;
            memcpy(mname[h], si.name, len);
            mname[h][len] = 0;
            mtitle_state[h] = 0;
            prog_ix[h] = MAX_PROGS;
        }
        window *w = &win[h];
        w->ws = b[1] < WORKSPACES ? b[1] : 0;
        w->min = b[2] & 1;
        w->max = b[2] >> 1 & 1;
        w->x = get16(b + 3);
        w->y = get16(b + 5);
        w->pw = get16(b + 7);
        w->ph = get16(b + 9);
        w->ix = get16(b + 11);
        w->iy = get16(b + 13);
        w->spw = get16(b + 15);
        w->sph = get16(b + 17);
        w->sx = 24;
        w->sy = 10;
        w->known = 1;
        clamp_window(h);
        z_top(h);
        if (b[2] & 4)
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

/* --- Enlarged Clock and Month Calendar popups ---------------------------- */

static void civil_from_days(int32_t days, int32_t *yr, int32_t *mo, int32_t *da)
{
    int32_t z = days + 719468;
    int32_t era = (z >= 0 ? z : z - 146096) / 146097;
    uint32_t doe = (uint32_t)(z - era * 146097);
    uint32_t yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    int32_t y = (int32_t)yoe + era * 400;
    uint32_t doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    uint32_t mp = (5 * doy + 2) / 153;
    *da = (int32_t)(doy - (153 * mp + 2) / 5 + 1);
    *mo = (int32_t)(mp < 10 ? mp + 3 : mp - 9);
    *yr = y + (*mo <= 2);
}

static int32_t days_from_civil(int32_t y, int32_t m, int32_t d)
{
    y -= m <= 2;
    int32_t era = (y >= 0 ? y : y - 399) / 400;
    uint32_t yoe = (uint32_t)(y - era * 400);
    uint32_t doy = (153 * (uint32_t)(m > 2 ? m - 3 : m + 9) + 2) / 5 + (uint32_t)d - 1;
    uint32_t doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + (int32_t)doe - 719468;
}

static uint8_t days_in_month(int32_t y, int32_t m)
{
    static const uint8_t dim[12] = { 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 };
    uint8_t d = dim[m - 1];
    if (m == 2 && ((y % 4 == 0 && y % 100 != 0) || y % 400 == 0))
        d = 29;
    return d;
}

static void q_put_row(const char *s, uint16_t len)
{
    if (q_rows >= 12)
        return;
    q_row[q_rows] = q_n;
    if (q_n + len > sizeof question)
        len = (uint16_t)(sizeof question - q_n);
    if (len)
        memcpy(question + q_n, s, len);
    q_n += len;
    q_rows++;
    q_row[q_rows] = q_n;
}

static void clock_popup_fill(void)
{
    static const char *const wdays[7] = { "Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed" };
    static const char *const mons[12] = { "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec" };
    uint32_t t = terse_time();
    clock_sec = t;
    uint32_t hr = t / 3600 % 24, mn = t / 60 % 60, sc = t % 60;
    int32_t days = (int32_t)(t / 86400);
    int32_t y, m, d;
    civil_from_days(days, &y, &m, &d);
    uint8_t wd = (uint8_t)(((days % 7) + 7) % 7);

    q_n = 0;
    q_rows = 0;
    q_row[0] = 0;
    /* 7 blank rows for the enlarged analog dial. */
    for (uint8_t i = 0; i < 7; i++)
        q_put_row("", 0);
    char line1[16];
    line1[0] = (char)('0' + hr / 10);
    line1[1] = (char)('0' + hr % 10);
    line1[2] = ':';
    line1[3] = (char)('0' + mn / 10);
    line1[4] = (char)('0' + mn % 10);
    line1[5] = ':';
    line1[6] = (char)('0' + sc / 10);
    line1[7] = (char)('0' + sc % 10);
    q_put_row(line1, 8);

    char line2[24];
    uint8_t k = 0;
    memcpy(line2 + k, wdays[wd], 3); k += 3;
    line2[k++] = ','; line2[k++] = ' ';
    memcpy(line2 + k, mons[m - 1], 3); k += 3;
    line2[k++] = ' ';
    if (d >= 10) line2[k++] = (char)('0' + d / 10);
    line2[k++] = (char)('0' + d % 10);
    line2[k++] = ' ';
    k += u32_dec(line2 + k, (uint32_t)y);
    q_put_row(line2, k);
}

static void clock_popup(void)
{
    close_popup();
    clock_popup_fill();
    pop_n = 0;
    pop_title = "Clock";
    item_s(A_CLOCK_CLOSE, 0, "Close");
    pop = POP_CLOCK;
    layout_popup(210, -1, 4, 24);
    open_popup(POP_CLOCK);
}

static void calendar_popup(int32_t yr, int32_t mo)
{
    static const char *const mons[12] = {
        "January", "February", "March", "April", "May", "June",
        "July", "August", "September", "October", "November", "December"
    };
    int32_t ty, tm, td;
    civil_from_days((int32_t)(terse_time() / 86400), &ty, &tm, &td);
    if (!yr || !mo) { yr = ty; mo = tm; }
    cal_year = yr;
    cal_month = mo;

    uint8_t was_cal = (pop == POP_CAL);
    int16_t keep_x = pop_x, keep_row = pop_row0;
    close_popup();
    q_n = 0;
    q_rows = 0;
    q_row[0] = 0;

    char hdr[32];
    uint32_t mn = slen(mons[mo - 1]);
    memcpy(hdr, mons[mo - 1], mn);
    hdr[mn] = ' ';
    uint8_t yn = u32_dec(hdr + mn + 1, (uint32_t)yr);
    q_put_row(hdr, (uint16_t)(mn + 1 + yn));
    q_put_row(" Su  Mo  Tu  We  Th  Fr  Sa", 27);

    int32_t first_days = days_from_civil(yr, mo, 1);
    /* 1970-01-01 was Thursday (4); Sunday = 0 .. Saturday = 6. */
    uint8_t wd0 = (uint8_t)((((first_days + 4) % 7) + 7) % 7);
    uint8_t dim = days_in_month(yr, mo);
    uint8_t day = 1;
    for (uint8_t row = 0; row < 6; row++) {
        char buf[32];
        memset(buf, ' ', 28);
        uint8_t any = 0;
        for (uint8_t col = 0; col < 7; col++) {
            if ((row == 0 && col < wd0) || day > dim)
                continue;
            any = 1;
            uint8_t is_today = (yr == ty && mo == tm && day == td);
            uint8_t pos = (uint8_t)(col * 4);
            if (is_today) buf[pos] = '[';
            buf[pos + 1] = day >= 10 ? (char)('0' + day / 10) : ' ';
            buf[pos + 2] = (char)('0' + day % 10);
            if (is_today) buf[pos + 3] = ']';
            day++;
        }
        q_put_row(buf, any ? 28 : 0);
    }

    pop_n = 0;
    pop_title = "Calendar";
    item_s(A_CAL_PREV, 0, "< Prev");
    item_s(A_CAL_TODAY, 0, "Today");
    item_s(A_CAL_NEXT, 0, "Next >");
    pop = POP_CAL;
    layout_popup(was_cal ? keep_x : 176, -1, was_cal ? keep_row : 4, 30);
    open_popup(POP_CAL);
}

static void shared_up(void)
{
    uint32_t n = slen(sh_prefix);
    if (n && sh_prefix[n - 1] == '/')
        n--;
    while (n && sh_prefix[n - 1] != '/')
        n--;
    sh_prefix[n] = 0;
    shared_files_open(sh_prefix);
}

static void shared_create_sample(void)
{
    static const char sample[] =
        "```path 240 120\n"
        "stroke fg 2\n"
        "M 20 20 L 220 20 L 220 100 L 20 100 Z\n"
        "fill #c43\n"
        "M 60 40 L 180 40 L 120 85 Z\n"
        "```\n";
    if (!sh_save_h)
        sh_save_h = (uint8_t)shared_save(&sh_save_req, "diagrams/sample.path", sample, (uint32_t)(sizeof sample - 1));
}

static void offer_session(void)
{
    close_popup();
    q_n = 0;
    q_str("Restore your last session (");
    char d[3] = { (char)('0' + sess_n % 10), 0, 0 };
    if (sess_n >= 10) {
        d[0] = (char)('0' + sess_n / 10);
        d[1] = (char)('0' + sess_n % 10);
    }
    q_str(d);
    /* Programs, or windows when the desktop's own are among them. */
    uint8_t progs = sess_buf[3] == sess_n;
    q_str(sess_n == 1 ? (progs ? " program)?" : " window)?") : progs ? " programs)?" : " windows)?");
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
    do_action(a, arg, h, i);
}

/* Carries out action a with argument arg: of item i of a popup (h: the
 * window its menu is for) or of a shell window's item (h: the window). */
static void do_action(uint8_t a, uint8_t arg, uint8_t h, uint8_t i)
{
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
    case A_FILES: shared_files_open(""); break;
    case A_SH_UP: shared_up(); break;
    case A_SH_DIR: shared_files_open(sh_row_path[arg]); break;
    case A_SH_FILE: shared_file_menu(arg); break;
    case A_SH_OPEN:
    case A_SH_OPEN_SOFT:
        if (!sh_file_ready || !sh_file_len) {
            bar_msg("File not loaded yet, try again", 0, 0);
        } else if (!sh_put_h) {
            sh_open_soft = (a == A_SH_OPEN_SOFT);
            sh_put_h = (uint8_t)content_put(&sh_put_req, sh_file_buf, sh_file_len);
        }
        break;
    case A_SH_COPY_PATH:
        terse_copy(sh_cur_path, slen(sh_cur_path));
        bar_msg("Path copied to clipboard", 0, 0);
        break;
    case A_SH_COPY_DATA:
        if (sh_file_ready) {
            terse_copy(sh_file_buf, sh_file_len);
            bar_msg("File contents copied to clipboard", 0, 0);
        } else {
            bar_msg("Still loading file, try again", 0, 0);
        }
        break;
    case A_SH_DELETE:
        if (!sh_del_h)
            sh_del_h = (uint8_t)shared_delete(&sh_del_req, sh_cur_path);
        break;
    case A_SH_SAMPLE: shared_create_sample(); break;
    case A_SH_BACK: break;
    case A_CLOCK_CLOSE: break;
    case A_CAL_PREV:
        if (cal_month <= 1) calendar_popup(cal_year - 1, 12);
        else calendar_popup(cal_year, cal_month - 1);
        break;
    case A_CAL_TODAY:
        calendar_popup(0, 0);
        break;
    case A_CAL_NEXT:
        if (cal_month >= 12) calendar_popup(cal_year + 1, 1);
        else calendar_popup(cal_year, cal_month + 1);
        break;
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
    uint8_t across = pop_is_dialog(pop);
    int8_t d = 0;
    if (key == KEY_DOWN || (across && key == KEY_RIGHT) || key == KEY_TAB)
        d = 1;
    else if (key == KEY_UP || (across && key == KEY_LEFT))
        d = -1;
    if (d) {
        uint8_t s = pop_sel;
        for (uint8_t k = 0; k < pop_n; k++) {
            int16_t ns = (int16_t)s + d;
            while (ns < 0)
                ns += pop_n;
            s = (uint8_t)(ns % pop_n);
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
    if (pop_is_dialog(pop)) {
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

enum { DRAG_NONE, DRAG_MOVE, DRAG_SIZE, DRAG_ICON, DRAG_PRESS, DRAG_POP, DRAG_ITEM };
static uint8_t drag, drag_h, drag_corner, drag_moved;
static int16_t drag_dx, drag_dy, anchor_x, anchor_y;
static int16_t ptr_x, ptr_y; /* where the pointer was last (the wheel scrolls there) */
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

/* --- Hover (see the state, after the front panel) ------------------------ */

static void set_hover(uint32_t k)
{
    if (k == ((uint32_t)hv << 16 | (uint32_t)hv_a << 8 | hv_b))
        return;
    hv = (uint8_t)(k >> 16);
    hv_a = (uint8_t)(k >> 8);
    hv_b = (uint8_t)k;
    hv_since = terse_frame();
    tip = 0xFF;
    if (k && k != tip_key)
        tip_held = 0;
    hover_dirty = 1;
}

#define HOVER(kind, a, b) ((uint32_t)(kind) << 16 | (uint32_t)(a) << 8 | (b))

/* What the pointer at (x, y) lights: HOVER(kind, a, b), or 0. */
static uint32_t hover_at(int16_t x, int16_t y)
{
    if (pop || drag)
        return 0;
    uint8_t h = window_at(x, y);
    if (h) {
        for (uint8_t b = 0; b < TB_BUTTONS; b++)
            if (in_rect(tb_button(h, b), x, y))
                return HOVER(HV_TBB, h, b);
        /* (The window with the keyboard: its selection follows the
         * pointer, in pointer.) */
        if (is_sw(h) && h != focus) {
            uint8_t i = sw_item_at(h, x, y);
            if (i < MAX_ITEMS && grid_of(h)->act[i] != A_NONE)
                return HOVER(HV_GRID, h, i);
        }
        return 0;
    }
    h = icon_at(x, y);
    if (h)
        return HOVER(HV_ICON, h, 0);
    if (y < PANEL_Y)
        return 0;
    if (in_rect(clock_r, x, y))
        return HOVER(HV_CLOCK, 0, 0);
    if (in_rect(date_r, x, y))
        return HOVER(HV_DATE, 0, 0);
    for (uint8_t i = 0; i < WORKSPACES; i++)
        if (in_rect(ws_rect(i), x, y))
            return HOVER(HV_WS, i, 0);
    for (uint8_t d = 0; d < DRAWERS; d++)
        if (in_rect(tab_rect(d), x, y))
            return HOVER(HV_TAB, d, 0);
    for (uint8_t i = 0; i < LAUNCHERS; i++)
        if (in_rect(launcher_rect(i), x, y))
            return HOVER(HV_LAUNCHER, i, 0);
    return 0;
}

/* Before a full drawing: what is under the pointer now that things may
 * have moved (nothing while a button is held or the pointer is away). */
static void hover_update(void)
{
    set_hover(drag || buttons_was || ptr_away ? 0 : hover_at(ptr_x, ptr_y));
}

/* A launcher's tip: its name on the panel's last row, under it. */
static int16_t tip_col(uint8_t i, uint8_t len)
{
    rect r = launcher_rect(i);
    int16_t c0 = (r.x + r.w / 2) / 8 - len / 2;
    if (c0 + len > SCOLS - 1)
        c0 = SCOLS - 1 - len;
    return c0 < 1 ? 1 : c0;
}

static void tip_text(uint8_t i, uint8_t on)
{
    uint8_t len = (uint8_t)slen(launcher_name[i]);
    int16_t row = SROWS - 1, c0 = tip_col(i, len);
    uint32_t *c = cells + row * SCOLS;
    for (int16_t k = c0; k < c0 + len; k++)
        c[k] = cell(' ', C_INK);
    if (on)
        str_at(c0, row, c0 + len, launcher_name[i], C_INK);
    term_cells_write(row * SCOLS + c0, c + c0, len);
}

/* Raised in Motif's way, flat on the panel: light top and left, dark
 * bottom and right, two units deep. */
static void hl_raised(rect r, int16_t z)
{
    const palette *p = &palettes[pal];
    v3_width(16);
    edges(r, z, 0, p->bg, 0);
    edges(r, z, 1, p->bg, 0);
}

/* A button lit: a lighter cap just over its own, inside its edges. */
static void hl_lit(rect r, int16_t in, int16_t z, const uint8_t c[3])
{
    uint8_t l[3];
    shade(l, c, 320);
    plate((rect){ r.x + in, r.y + in, r.w - 2 * in, r.h - 2 * in }, z, l);
}

/* A light outline `out` units outside r. */
static void hl_outline(rect r, int16_t out, int16_t z)
{
    v3_colour(255, 255, 255, 255);
    v3_width(24);
    int16_t x0 = r.x - out, y0 = r.y - out, x1 = r.x + r.w + out, y1 = r.y + r.h + out;
    line3(x0, y0, x1, y0, z);
    line3(x1, y0, x1, y1, z);
    line3(x1, y1, x0, y1, z);
    line3(x0, y1, x0, y0, z);
}

/* The highlights, the last part of the 3D list: the item chosen in a
 * menu or drawer, the item selected in the shell window with the
 * keyboard, what the pointer is over, the tip. */
static void draw_hl(void)
{
    const palette *p = &palettes[pal];
    hl_len = v3_ptr - v3buf;
    hl_n = nk;
    if (nk.f > 244 || v3_limit - v3_ptr < 600)
        return; /* no room left in the list's caps */
    if (pop && !pop_is_dialog(pop) && pop_sel < pop_n && item_act[pop_sel] != A_NONE) {
        rect s = { popup_r.x + 6, pop_row_of(pop_sel) * 16, popup_r.w - 12, 16 };
        box(s, POPUP_Z - 24, POPUP_Z - 30, 1, p->act, 0);
    }
    if (is_sw(focus) && open_here(focus)) {
        grid *g = grid_of(focus);
        rect s = grid_cell(focus, g->sel);
        if (s.w && g->act[g->sel] != A_NONE)
            box(s, win_zb[focus] - 10, win_zb[focus] - 16, 1, p->act, 0);
    }
    switch (hv) {
    case HV_LAUNCHER:
        if (hv_a != pressed_launcher)
            hl_raised(launcher_rect(hv_a), -7);
        break;
    case HV_CLOCK:
        hl_raised(clock_r, -7);
        break;
    case HV_DATE:
        hl_raised(date_r, -7);
        break;
    case HV_TAB: {
        rect r = tab_rect(hv_a);
        hl_lit(r, 2, -13, p->bg);
        v3_colour(30, 34, 44, 255);
        v3_width(20);
        line3(r.x + 12, r.y + 7, r.x + 18, r.y + 3, -15);
        line3(r.x + 18, r.y + 3, r.x + 24, r.y + 7, -15);
        break;
    }
    case HV_WS:
        if (hv_a == cur_ws)
            hl_lit(ws_rect(hv_a), 3, -10, p->act);
        else
            hl_lit(ws_rect(hv_a), 3, -16, p->bg);
        break;
    case HV_ICON:
        if (icon_here(hv_a))
            hl_outline(icon_of(hv_a), 2, -6);
        break;
    case HV_TBB:
        if (open_here(hv_a))
            hl_lit(tb_button(hv_a, hv_b), 2, win_zb[hv_a] - 17, hv_a == focus ? p->act : p->bg);
        break;
    case HV_GRID:
        if (open_here(hv_a)) {
            rect s = grid_cell(hv_a, hv_b);
            if (s.w)
                box(s, win_zb[hv_a] - 10, win_zb[hv_a] - 16, 1, p->act, 0);
        }
        break;
    }
    if (tip != 0xFF) {
        uint8_t len = (uint8_t)slen(launcher_name[tip]);
        int16_t row = SROWS - 1, c0 = tip_col(tip, len);
        rect r = { (int16_t)(c0 * 8 - 4), (int16_t)(row * 16 + 1), (int16_t)(len * 8 + 8), 14 };
        plate(r, -40, K_PAPER);
        colour3(K_INK);
        v3_width(16);
        line3(r.x - 1, r.y - 1, r.x + r.w + 1, r.y - 1, -40);
        line3(r.x + r.w + 1, r.y - 1, r.x + r.w + 1, r.y + r.h + 1, -40);
        line3(r.x + r.w + 1, r.y + r.h + 1, r.x - 1, r.y + r.h + 1, -40);
        line3(r.x - 1, r.y + r.h + 1, r.x - 1, r.y - 1, -40);
    }
}

/* The selected item of the shell window with the keyboard, if shown. */
static void focus_sel(uint8_t *h, uint8_t *i)
{
    *h = *i = 0;
    if (is_sw(focus) && open_here(focus) && grid_of(focus)->sel < grid_of(focus)->n) {
        *h = focus;
        *i = grid_of(focus)->sel;
    }
}

/* After the highlights are drawn and the text written: what it shows. */
static void hl_done(void)
{
    d_pop = pop ? pop_sel : 0xFF;
    d_gh = hv == HV_GRID ? hv_a : 0;
    d_gi = hv == HV_GRID ? hv_b : 0;
    focus_sel(&d_fh, &d_fi);
    if (tip != tip_drawn) {
        if (tip_drawn != 0xFF)
            tip_text(tip_drawn, 0);
        if (tip != 0xFF)
            tip_text(tip, 1);
        tip_drawn = tip;
    }
    hover_dirty = 0;
}

/* Item i of window h: its name written again, if it can be alone (`go`),
 * or whether it can (!go): the top window's text is apart, in top_cells;
 * another's is in cells, where it can be written unless a window above
 * it (or a popup) covers the cells. Returns 0 if it cannot. */
static uint8_t grid_item_write(uint8_t h, uint8_t i, uint8_t go)
{
    if (!h)
        return 1;
    rect s = grid_cell(h, i);
    if (!s.w)
        return 1;
    int16_t x0 = s.x, x1 = s.x + s.w, row = s.y / 16 + 2;
    grid_label_span(grid_of(h)->text[i], grid_of(h)->len[i], &x0, &x1);
    int16_t c0 = (x0 + 7) / 8, c1 = x1 / 8;
    if (c0 < 0)
        c0 = 0;
    if (c1 > SCOLS)
        c1 = SCOLS;
    if (c1 <= c0 || row < 0 || row >= PANEL_ROW_V)
        return 1;
    uint8_t top = pop ? 0 : top_here();
    uint32_t *buf = h == top ? top_cells : cells;
    if (!go) {
        if (h == top)
            return 1;
        uint8_t k = 0;
        while (k < zn && zord[k] != h)
            k++;
        for (k++; k <= zn; k++) {
            rect o = k < zn ? frame_of(zord[k]) : popup_r;
            if (k < zn ? !open_here(zord[k]) : !pop)
                continue;
            if (row >= o.y / 16 && row < (o.y + o.h + 15) / 16 && c0 < (o.x + o.w + 7) / 8 && c1 > o.x / 8)
                return 0;
        }
        return 1;
    }
    uint32_t *c = buf + row * SCOLS;
    for (int16_t k = c0; k < c1; k++)
        c[k] = cell(' ', C_INK);
    tgt = buf;
    text_centred(x0, x1, row, grid_of(h)->text[i], grid_of(h)->len[i], grid_fg(h, i));
    tgt = cells;
    term_cells_write(row * SCOLS + c0, c + c0, c1 - c0);
    return 1;
}

/* Item i of the open menu or drawer: its text written again. */
static void pop_item_write(uint8_t i)
{
    if (i >= pop_n)
        return;
    int16_t row = pop_row_of(i), c0 = pop_x / 8 + 1, c1 = pop_x / 8 + 2 + pop_cols;
    if (c1 > SCOLS)
        c1 = SCOLS;
    uint32_t *c = cells + row * SCOLS;
    for (int16_t k = c0; k < c1; k++)
        c[k] = cell(' ', C_INK);
    popup_item_text(i);
    term_cells_write(row * SCOLS + c0, c + c0, c1 - c0);
}

/* A change of the highlights alone: the 3D list from hl_len on and the
 * text of the items that were lit and are lit now. A shell window's item
 * whose name another window covers draws everything. */
static void draw_hover(void)
{
    uint8_t gh = hv == HV_GRID ? hv_a : 0, gi = hv == HV_GRID ? hv_b : 0, fh, fi;
    focus_sel(&fh, &fi);
    uint8_t g_ch = gh != d_gh || gi != d_gi, f_ch = fh != d_fh || fi != d_fi;
    if ((g_ch && !(grid_item_write(d_gh, d_gi, 0) && grid_item_write(gh, gi, 0)))
        || (f_ch && !(grid_item_write(d_fh, d_fi, 0) && grid_item_write(fh, fi, 0)))) {
        draw_all();
        return;
    }
    v3_begin(v3buf, sizeof v3buf - 1);
    v3_ptr = v3buf + hl_len;
    nk = hl_n;
    draw_hl();
    v3_limit++;
    v3_end();
    v3_submit_list(v3buf);
    uint8_t ps = pop ? pop_sel : 0xFF;
    if (pop && !pop_is_dialog(pop) && ps != d_pop) {
        pop_item_write(d_pop);
        pop_item_write(ps);
    }
    if (g_ch) {
        grid_item_write(d_gh, d_gi, 1);
        grid_item_write(gh, gi, 1);
    }
    if (f_ch) {
        grid_item_write(d_fh, d_fi, 1);
        grid_item_write(fh, fi, 1);
    }
    hl_done();
}

static void press(int16_t x, int16_t y, uint8_t b)
{
    tip_key = hover_at(x, y);
    tip_held = 1;
    set_hover(0);
    if (pop) {
        if (in_rect(popup_r, x, y)) {
            rect tb = { popup_r.x + 4, pop_row0 * 16 - 2, popup_r.w - 8, 20 };
            if (pop_title && pop_is_draggable(pop) && in_rect(tb, x, y)) {
                drag = DRAG_POP;
                drag_dx = x - popup_r.x;
                drag_dy = y - popup_r.y;
                return;
            }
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
        } else if (is_sw(h)) {
            /* A shell window's item: chosen at the release over it. */
            uint8_t i = sw_item_at(h, x, y);
            if (i == 0xF0 || i == 0xF1) {
                int8_t page = (int8_t)grid_shown(h);
                sw_scroll(h, i == 0xF0 ? -page : page);
            } else if (i < MAX_ITEMS && grid_of(h)->act[i] != A_NONE) {
                grid_of(h)->sel = i;
                draw_dirty = 1;
                drag = DRAG_ITEM;
                drag_h = h;
                drag_corner = i;
            }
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
        if (in_rect(clock_r, x, y)) {
            clock_popup();
            return;
        }
        if (in_rect(date_r, x, y)) {
            calendar_popup(0, 0);
            return;
        }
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
    if (drag == DRAG_POP) {
        int16_t nx = (x - drag_dx) & ~7;
        if (nx < 4)
            nx = 4;
        if (nx + popup_r.w > SW - 4)
            nx = (SW - 4 - popup_r.w) & ~7;
        int16_t rows = (popup_r.h - 16) / 16;
        int16_t row0 = (y - drag_dy + 16) / 16;
        if (row0 < 1)
            row0 = 1;
        if (row0 + rows > PANEL_ROW_V)
            row0 = PANEL_ROW_V - rows;
        if (nx == pop_x && row0 == pop_row0)
            return;
        pop_x = nx;
        pop_row0 = row0;
        popup_r.x = nx;
        popup_r.y = row0 * 16 - 8;
        geom_dirty = draw_dirty = 1;
        return;
    }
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
        if (is_sw(drag_h)) {
            /* Any size: each border moves on its own, the content reflows. */
            int16_t pw = drag_corner & 5 ? dx - 2 * BRD : w->pw, ph = drag_corner & 10 ? dy - TB - 2 * BRD : w->ph;
            if (pw > sw_max_w())
                pw = sw_max_w();
            if (pw < SW_MIN_W)
                pw = SW_MIN_W;
            if (ph > sw_max_h())
                ph = sw_max_h();
            if (ph < SW_MIN_H)
                ph = SW_MIN_H;
            int16_t nx = drag_corner & 1 ? anchor_x - pw - 2 * BRD : anchor_x;
            int16_t ny = anchor_y;
            if (drag_corner & 2) {
                /* The top on a row; the bottom stays. */
                ny = snap_y(anchor_y - ph - TB - 2 * BRD);
                ph = anchor_y - ny - TB - 2 * BRD;
            }
            if (pw == w->pw && ph == w->ph && nx == w->x && ny == w->y)
                return;
            w->pw = pw;
            w->ph = ph;
            w->x = nx;
            w->y = ny;
            w->max = 0;
            clamp_window(drag_h);
            only_top = !draw_dirty;
            geom_dirty = draw_dirty = 1;
            return;
        }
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
        if (nx > SW - IW)
            nx = SW - IW;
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
    if (d == DRAG_ITEM) {
        if (shown(h) && sw_item_at(h, x, y) == drag_corner)
            sw_choose(h, drag_corner);
        return;
    }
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
        if (i == L_FILES)
            shared_files_open("");
        else if (i == L_EDITOR)
            open_compose();
        else if (i == L_HELP)
            open_manual();
        else if (i == L_PROGRAMS)
            apps_window();
        else if (i == L_STYLE)
            style_manager();
        else if (i == L_TRASH)
            shared_files_open("trash/");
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
    ptr_x = x;
    ptr_y = y;
    ptr_away = 0;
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
            if (pop_is_dialog(pop))
                draw_dirty = 1;
            else
                hover_dirty = 1; /* a highlight */
        }
    }
    /* Over the shell window with the keyboard: so is its item. */
    if (!pop && !b && is_sw(focus) && window_at(x, y) == focus) {
        uint8_t i = sw_item_at(focus, x, y);
        grid *g = grid_of(focus);
        if (i < MAX_ITEMS && g->act[i] != A_NONE && i != g->sel) {
            g->sel = i;
            hover_dirty = 1;
        }
    }
    if (!b)
        set_hover(hover_at(x, y));
}

/* --- Keys (the desktop has the keyboard) --------------------------------- */

static void key(uint8_t k, uint8_t mods)
{
    if (pop) {
        popup_key(k);
        return;
    }
    if (is_sw(focus)) {
        sw_key(focus, k);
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

/* One of the program feed's programs (a built-in, SPEC §content.feeds) at
 * prog index p: its name, image ID and size from its entry `e`; its icon
 * kept if the image is the one it had. */
static void take_builtin(uint8_t p, const uint8_t *e, uint8_t local, const uint8_t (*old_id)[32],
                         const uint16_t *old_off, const uint16_t *old_len, const uint8_t *old_state, uint8_t old_n)
{
    uint8_t n = e[108] > 16 ? 16 : e[108];
    memcpy(prog_title[p], e + 109, n);
    prog_title[p][n] = 0;
    memcpy(prog_id[p], e + 44, 32);
    prog_size[p] = (uint32_t)e[41] | (uint32_t)e[42] << 8 | (uint32_t)e[43] << 16;
    prog_known[p] = 1;
    prog_asked[p] = 0;
    prog_local[p] = local;
    picon_off[p] = picon_len[p] = 0;
    picon_state[p] = local ? 1 : 0;
    for (uint8_t i = prog_base; i < old_n; i++) {
        if (!memcmp(old_id[i], prog_id[p], 32) && (old_state[i] == 2 || !local)) {
            picon_off[p] = old_off[i];
            picon_len[p] = old_len[i];
            picon_state[p] = local ? old_state[i] : 0;
        }
    }
}

static void take_programs(void)
{
    static uint8_t old_id[MAX_PROGS][32], old_state[MAX_PROGS];
    static uint16_t old_off[MAX_PROGS], old_len[MAX_PROGS];
    uint8_t old_n = prog_n, cur[32], busy = picon_h && picon_cur < MAX_PROGS;
    if (busy)
        memcpy(cur, prog_id[picon_cur], 32);
    for (uint8_t i = 0; i < old_n; i++) {
        memcpy(old_id[i], prog_id[i], 32);
        old_off[i] = picon_off[i];
        old_len[i] = picon_len[i];
        /* One being fetched now is fetched again. */
        old_state[i] = busy && i == picon_cur ? 1 : picon_state[i];
    }
    uint32_t at = 0, len = progs_req.length;
    fprog_n = 0;
    prog_n = prog_base;
    while (at + 2 + 109 <= len) {
        const uint8_t *r = progs_buf + at;
        const uint8_t *e = r + 2;
        uint8_t local = r[1] & TIMELINE_LOCAL;
        at += 1 + r[0];
        if (r[1] & PROGRAM_BUILTIN) {
            if (prog_n < MAX_PROGS)
                take_builtin(prog_n++, e, local, old_id, old_off, old_len, old_state, old_n);
            continue;
        }
        if (fprog_n >= MAX_FEED_PROGS)
            continue;
        uint8_t n = e[108];
        feed_prog *f = &fprog[fprog_n++];
        memcpy(f->key, e, 32);
        f->len = n > 48 ? 48 : n;
        memcpy(f->name, e + 109, f->len);
        f->local = local;
    }
    if (busy)
        picon_cur = prog_of(cur);
    for (uint8_t h = 1; h <= MACH_MAX; h++)
        prog_ix[h] = prog_of(info[h].image);
    for (uint8_t d = 0; d < DRAWERS; d++)
        dblk[d].n = 0xFF;
    picon_pump();
    draw_dirty = 1; /* Applications lists them */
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
        /* The pointer is over a picture: nothing of the shell's is under it. */
        ptr_away = 1;
        set_hover(0);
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
    case EV_WHEEL: {
        uint8_t h = pop ? 0 : window_at(ptr_x, ptr_y);
        if (is_sw(h) && EV_WHEEL_Y(ev))
            sw_scroll(h, EV_WHEEL_Y(ev) > 0 ? 1 : -1);
        break;
    }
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
            uint8_t n = sess_req.status == STATUS_DONE ? take_session() : 0;
            if (n) {
                sess_n = n;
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
        } else if (ev.a == sh_list_h && sh_list_req.status != STATUS_PENDING) {
            sh_list_h = 0;
            if (sh_list_again)
                shared_files_request(); /* another folder since */
            else if (sh_list_req.status == STATUS_DONE && sw_open[W_FILES - W_APPS])
                shared_files_show();
            else if (sh_list_req.status != STATUS_DONE)
                bar_msg("Could not list shared files", 0, 0);
        } else if (ev.a == sh_load_h && sh_load_req.status != STATUS_PENDING) {
            sh_load_h = 0;
            if (sh_load_req.status == STATUS_DONE) {
                sh_file_len = sh_load_req.length;
                sh_file_ready = 1;
            }
        } else if (ev.a == sh_del_h && sh_del_req.status != STATUS_PENDING) {
            sh_del_h = 0;
            bar_msg(sh_del_req.status == STATUS_DONE ? "Shared file deleted" : "Could not delete file", 0, 0);
            if (sw_open[W_FILES - W_APPS])
                shared_files_go(sh_prefix, 0);
        } else if (ev.a == sh_save_h && sh_save_req.status != STATUS_PENDING) {
            sh_save_h = 0;
            bar_msg(sh_save_req.status == STATUS_DONE ? "Saved diagrams/sample.path" : "Could not save sample", 0, 0);
            if (sw_open[W_FILES - W_APPS])
                shared_files_go(sh_prefix, 0);
        } else if (ev.a == sh_put_h && sh_put_req.status != STATUS_PENDING) {
            sh_put_h = 0;
            if (sh_put_req.status == STATUS_DONE) {
                static const uint8_t zero[32];
                open_start(zero, sh_open_soft ? (const uint8_t *)"soft-reader" : (const uint8_t *)"reader",
                           sh_open_soft ? 11 : 6, sh_put_req.id, 1);
            } else {
                bar_msg("Could not open shared file", 0, 0);
            }
        } else if (ev.a == picon_h && picon_req.status != STATUS_PENDING) {
            picon_h = 0;
            uint8_t i = picon_cur;
            if (i >= MAX_PROGS) {
                /* Its program went from the list meanwhile. */
            } else if (picon_phase == 1) {
                uint8_t bid[32];
                if (picon_req.status == STATUS_DONE && parse_icon_blob_id(picon_tail, picon_req.length, bid)) {
                    uint32_t room = PICON_POOL - picon_used;
                    if (room > PICON_MAX) room = PICON_MAX;
                    if (room >= 8) {
                        picon_phase = 2;
                        picon_h = (uint8_t)content_get(&picon_req, bid, 0, room, picon_pool + picon_used);
                    }
                    if (!picon_h)
                        picon_state[i] = 2;
                } else {
                    picon_state[i] = 2;
                }
            } else {
                picon_state[i] = 2;
                if (picon_req.status == STATUS_DONE && picon_req.length > 0 && picon_req.length <= PICON_MAX
                    && picon_req.length == picon_req.size) {
                    picon_off[i] = picon_used;
                    picon_len[i] = (uint16_t)picon_req.length;
                    picon_used += picon_len[i];
                    for (uint8_t d = 0; d < DRAWERS; d++)
                        dblk[d].n = 0xFF;
                    back_dirty = draw_dirty = 1;
                }
            }
            picon_pump();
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
                if (prog_req[i].status == STATUS_DONE) {
                    memcpy(prog_title[i], prog_hdr[i] + 16, 16);
                    prog_size[i] = prog_req[i].size;
                    picon_state[i] = 1;
                } else {
                    memcpy(prog_title[i], "?", 2);
                }
                prog_known[i] = 1;
                draw_dirty = 1;
            }
        }
        picon_pump();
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
    layout_popup(SW / 2 - cols * 4 - 12, -1, 1, cols);
    pop = POP_MENU;
    popup_on = 1;
    pop_for = 0xFF; /* a message: in ink */
    pop_sel = MAX_ITEMS;
    geom_dirty = 1;
}

int main(void)
{
    uint32_t ss = terse_screen_size();
    SW = (int16_t)(ss >> 16);
    SH = (int16_t)(ss & 0xFFFF);
    if (SW < 640 || SW > 1024) SW = 640;
    if (SH < 480 || SH > 768) SH = 480;
    SCOLS = SW / 8;
    SROWS = SH / 16;
    PANEL_Y = SH - 70;
    DESK_B = SH - 72;
    PANEL_X0 = (SW - 640) / 2;
    PANEL_ROW_V = SROWS - 5;
    DEF_PW = SW >= 960 ? 480 : 320;
    MAX_PW = (int16_t)(((DESK_B - 10 - TB - 2 * BRD) * 4 / 3) & ~3);
    int16_t max_w = (int16_t)((SW - (IW + 8) - 2 * BRD - 8) & ~3);
    if (MAX_PW > max_w)
        MAX_PW = max_w;
    clock_r = (rect){ (int16_t)(PANEL_X0 + 6), (int16_t)(PANEL_Y + 8), 44, 56 };
    date_r = (rect){ (int16_t)(PANEL_X0 + 52), (int16_t)(PANEL_Y + 8), 44, 56 };
    panel_r = (rect){ 0, PANEL_Y, SW, 70 };
    full_text = terse_has_full_text();
    term_cmd(TERM_CURSOR_OFF);
    vec_style(VEC_STYLE_CLEAN);
    set_palette();
    while (prog_n < MAX_PROGS && mach_builtin(prog_n, prog_id[prog_n]))
        prog_local[prog_n++] = 1;
    prog_base = prog_n;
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
        /* The clock's minute (or second when the enlarged Clock is open). */
        if (terse_time() / 60 % 60 != clock_min)
            draw_dirty = 1;
        if (pop == POP_CLOCK && terse_time() != clock_sec) {
            clock_popup_fill();
            draw_dirty = 1;
        }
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
        /* A launcher hovered a while: its name. */
        if (hv == HV_LAUNCHER && tip == 0xFF && !tip_held && hv_a != pressed_launcher && !pop && terse_frame() - hv_since >= TIP_DELAY) {
            tip = hv_a;
            hover_dirty = 1;
        }
        if (draw_dirty)
            draw_all();
        else if (hover_dirty)
            draw_hover();
        else if (!pop)
            idle_icons();
        terse_wait_frame();
    }
}
