/* soft_reader.c: the Reader, Tersenet's feed and article reader with CDE
 * style controls (image title `soft-reader`; the terminal reader,
 * programs/reader, is the Simple reader).
 *
 * Built on `reader_core` (feeds, timeline, search, ARTICLE.md to a page)
 * and `softui` (bevelled 3D controls).
 *
 * Views: Home (the timeline: followed feeds and your own posts), Discover
 * (new posts and the people with listed feeds on your relays, asked again
 * every 10 seconds while shown, or a search), Following (the feeds you
 * follow), an article, a feed. Dialogs: your profile (your public name,
 * listed or not), write a post (or a reply: R in an article; NETWORK
 * 4.10), follow a feed by its address. Writing before you have a name
 * asks for the name first. The page scrolls by wheel, keys and dragging;
 * a link or a row opens on release, so a drag over it only scrolls. */

/* terse build: --title soft-reader --ram-pages 45 --device 2:0 --device 3:0 --device 4:0 --device 7:0 --device 9:0 --device 10:0 --blob icon.path --hint icon-blob=0 --hint 3d-fill=wanted */

#include <stdint.h>
#include "terse.h"
#include "../lib/reader_core.h"
#include "../lib/softui.h"
#include "manual_id.h"

#define KEY_1 0x1E
#define KEY_2 0x1F
#define KEY_3 0x20
#define KEY_C 0x06
#define KEY_D 0x07
#define KEY_F 0x09
#define KEY_M 0x10
#define KEY_O 0x12
#define KEY_P 0x13
#define KEY_R 0x15
#define KEY_W 0x1A
#define KEY_SLASH 0x38

enum { VIEW_HOME = 0, VIEW_DISCOVER = 1, VIEW_FOLLOWING = 2, VIEW_ARTICLE = 3, VIEW_FEED = 4 };
enum { MODAL_NONE = 0, MODAL_FOLLOW = 1, MODAL_ME = 2, MODAL_WRITE = 3 };

/* Top bar */
static const sui_rect R_NAV     = {  12,   0, 324,  48 };
static const sui_rect R_BACK    = {  12,   0, 112,  48 };
static const sui_rect R_ME      = { 340,   0, 152,  48 };
static const sui_rect R_WRITE   = { 494,   0,  96,  48 };
static const sui_rect R_HELP    = { 594,   6,  36,  36 };

/* Discover's search row */
static const sui_rect R_SRCH_IN = {  12,  50, 512,  48 };
static const sui_rect R_SRCH_GO = { 528,  50, 100,  48 };

/* The page: its frame and the region inside it */
static const sui_rect R_PAGE    = {  20,  56, 600, 372 };
static const sui_rect R_PAGE_S  = {  20, 102, 600, 326 };

/* Bottom bar */
static const sui_rect R_SCRUB   = {  12, 432, 508,  48 };
static const sui_rect R_REPLY   = { 524, 432, 104,  48 };
static const sui_rect R_ACT     = {  12, 432, 208,  48 };

/* Follow-by-address dialog */
static const sui_rect R_MODAL      = { 112, 112, 416, 224 };
static const sui_rect R_MOD_CLOSE  = { 484, 128,  28,  28 };
static const sui_rect R_MOD_INPUT  = { 136, 176, 368,  48 };
static const sui_rect R_MOD_CANCEL = { 264, 272, 104,  48 };
static const sui_rect R_MOD_OK     = { 380, 272, 128,  48 };

/* Profile dialog */
static const sui_rect R_ME_BOX    = {  80,  64, 480, 336 };
static const sui_rect R_ME_CLOSE  = { 516,  80,  28,  28 };
static const sui_rect R_ME_INPUT  = { 104, 144, 432,  48 };
static const sui_rect R_ME_LIST   = { 112, 210,  52,  24 };
static const sui_rect R_ME_LIST_H = { 104, 202, 432,  40 };
static const sui_rect R_ME_DARK   = { 112, 250,  52,  24 };
static const sui_rect R_ME_DARK_H = { 104, 242, 432,  40 };
static const sui_rect R_ME_CANCEL = { 296, 336, 112,  48 };
static const sui_rect R_ME_OK     = { 416, 336, 128,  48 };

/* Write dialog */
static const sui_rect R_WR_BOX    = {  16,  52, 608, 380 };
static const sui_rect R_WR_CLOSE  = { 580,  68,  28,  28 };
static const sui_rect R_WR_TITLE  = {  40, 106, 560,  48 };
static const sui_rect R_WR_BODY   = {  40, 160, 560, 208 };
static const sui_rect R_WR_CANCEL = { 376, 376, 104,  48 };
static const sui_rect R_WR_OK     = { 488, 376, 120,  48 };
/* The body's text in terminal cells, inside R_WR_BODY */
#define BODY_COL  7
#define BODY_ROW 11
#define BODY_COLS 64
#define BODY_ROWS 11

static const char *const nav_labels[3] = { "Home", "Discover", "Following" };

/* Article themes, light and dark */
static const rc_article_theme light_theme = {
    .title       = {  20,  24,  30 },
    .heading     = {  28,  34,  42 },
    .body        = {  34,  40,  48 },
    .meta        = {  72,  78,  88 },
    .code        = {  42,  78, 110 },
    .link        = {  40,  94, 134 },
    .link_active = { 176,  86,  24 },
    .rule        = { 132, 136, 144 },
    .badge       = {  60, 108, 140 },
};

static const rc_article_theme dark_theme = {
    .title       = { 234, 240, 248 },
    .heading     = { 216, 224, 236 },
    .body        = { 196, 204, 218 },
    .meta        = { 140, 150, 166 },
    .code        = { 132, 182, 218 },
    .link        = { 102, 168, 214 },
    .link_active = { 242, 176,  84 },
    .rule        = {  74,  82,  96 },
    .badge       = {  96, 160, 204 },
};

static const rc_article_theme *cur_theme(void) { return sui_is_dark() ? &dark_theme : &light_theme; }

static rc_store store;
static uint8_t doc_buf[RC_DOC_CAP];
static uint8_t v2_list[8192];
static uint8_t v3_list[16384];

/* UI state */
static uint8_t view = VIEW_HOME;
static uint8_t prev_list_view = VIEW_HOME;
static uint8_t modal = MODAL_NONE;
static uint8_t me_listed = 1;
static uint8_t write_after_name = 0; /* the profile dialog was opened by Write */
static sui_input_state search_in;
static sui_input_state modal_in;
static char body[1800];
static uint16_t body_len = 0;
static uint8_t write_focus = 0; /* 0 = title, 1 = body */
static uint8_t write_reply = 0;
static uint8_t write_reply_to[32];

/* Selection (keyboard) in the lists: Home, Following, Discover */
static uint16_t sel_tl = 0, sel_feed = 0, sel_disc = 0;
static uint8_t kbd_sel = 0; /* the selection is shown once the arrows move it */
static uint16_t active_link = 0;
static page_place place;

/* The feed shown in the feed view */
static uint8_t detail_key[32];
static char detail_hints[68];
static uint8_t detail_hints_len = 0;

/* Page scrolling, and a press on the page: a drag scrolls, a release
 * without one opens the anchor pressed. */
static int32_t scroll_y = 0;
static uint32_t page_h = 0;
static uint16_t page_view_h = 364;
static uint8_t dragging_scrub = 0;
static uint8_t prev_buttons = 0;
static uint8_t page_press = 0, page_moved = 0;
static uint16_t press_y = 0;
static int32_t press_scroll = 0;
static uint16_t press_anchor = 0;
/* A tap that hit no text (a press and a release without a drag, beside
 * a row's words): it opens the row it fell in, found from where the rows
 * of the list are laid out (asked with locate, 8 a frame, after each
 * layout). */
static uint8_t tap_pending = 0;
static uint16_t tap_y = 0;
#define MAX_ROWS 96
static uint16_t row_anchor[MAX_ROWS];
static uint32_t row_y[MAX_ROWS];
static uint8_t row_n = 0, row_asked = 0;
static uint16_t scroll_to = 0; /* the anchor the selection wants in view */

static void add_row(uint16_t anchor)
{
    if (row_n < MAX_ROWS) {
        row_anchor[row_n] = anchor;
        row_y[row_n++] = PAGE_ABSENT;
    }
}

static void locate_rows(void)
{
    for (uint8_t k = 0; k < 7 && row_asked < row_n; k++) {
        if (page_locate(row_anchor[row_asked]))
            return;
        row_asked++;
    }
}

/* The row a tap at screen y fell in, 0 if none. */
static uint16_t row_at(uint16_t y, uint16_t top)
{
    if (y < top) return 0;
    uint32_t py = (uint32_t)(y - top) + (uint32_t)scroll_y;
    uint16_t found = 0;
    for (uint8_t k = 0; k < row_n; k++)
        if (row_y[k] != PAGE_ABSENT && row_y[k] <= py + 2 && py < row_y[k] + 44)
            found = row_anchor[k];
    return found;
}

static uint8_t dirty_ui = 1;
static uint8_t dirty_page = 1;
static uint8_t skip_next_text = 0;
static uint32_t frame_no = 0;
static uint32_t disc_asked = 0;  /* the frame Discover last asked the relays */
static uint32_t status_at = 0;   /* the frame the status line was last seen to change */
static char status_seen[96];
static uint8_t check_self_sub = 0;

/* This program's own record "me" (SPEC §content.records): flags (bit 0
 * listed, bit 1 dark theme), then the public name it last published; the
 * name is shown when the host gives no name for the user's own feed. */
static content_req req_me;
static uint8_t me_state = 0; /* 0 to ask, 1 loading, 2 known, 3 saving */
static uint8_t me_rec[52];
static char me_name[49];
static uint8_t me_name_len = 0;

/* --- Small helpers --- */

static uint32_t cstr_len(const char *s)
{
    uint32_t n = 0;
    while (s[n]) n++;
    return n;
}

static void doc_str(const char *s)
{
    uint32_t n = cstr_len(s);
    if (n) doc_text(s, n);
}

static void doc_c(const uint8_t c[3]) { doc_colour(c[0], c[1], c[2]); }
static void page_bg(uint8_t out[3]);

static void say(uint8_t err, const char *msg)
{
    rc_sb sb;
    rc_sb_init(&sb, store.status, sizeof(store.status));
    rc_sb_s(&sb, msg);
    store.status_err = err;
    dirty_ui = 1;
}

/* The user's public name: the one the host knows for the own feed, else
 * the one this program last published. */
static const char *own_name(uint8_t *len)
{
    static char buf[49];
    if (store.has_id) {
        uint8_t n = 0;
        const uint8_t *p = rc_feed_name(&store, store.own_key, &n, 0);
        if (n) {
            rc_sb sb;
            rc_sb_init(&sb, buf, sizeof(buf));
            rc_sb_clean_line(&sb, p, n);
            *len = (uint8_t)sb.len;
            return buf;
        }
    }
    *len = me_name_len;
    return me_name;
}

static uint8_t is_own(const uint8_t *key) { return store.has_id && memcmp(key, store.own_key, 32) == 0; }

static void save_me(void)
{
    if (me_state == 1 || me_state == 3)
        return;
    me_rec[0] = (uint8_t)((me_listed ? 1 : 0) | (sui_is_dark() ? 2 : 0));
    memcpy(me_rec + 1, me_name, me_name_len);
    if (record_save(&req_me, "me", me_rec, 1u + me_name_len))
        me_state = 3;
}

static void poll_me(void)
{
    if (me_state == 0) {
        if (record_load(&req_me, "me", 0, sizeof(me_rec), me_rec))
            me_state = 1;
        else
            me_state = 2;
    } else if (me_state == 1 && req_me.status != STATUS_PENDING) {
        me_state = 2;
        if (req_me.status == STATUS_DONE && req_me.length >= 1) {
            uint32_t n = req_me.length - 1;
            if (n > 48) n = 48;
            memcpy(me_name, me_rec + 1, n);
            me_name[n] = 0;
            me_name_len = (uint8_t)n;
            me_listed = me_rec[0] & 1;
            if ((me_rec[0] >> 1 & 1) != sui_is_dark()) {
                sui_set_dark(me_rec[0] >> 1 & 1);
                dirty_page = 1;
            }
            dirty_ui = 1;
        }
    } else if (me_state == 3 && req_me.status != STATUS_PENDING) {
        me_state = 2;
    }
}

static void toggle_theme(void)
{
    sui_set_dark(!sui_is_dark());
    dirty_ui = 1;
    dirty_page = 1;
    save_me();
}

static void set_scroll(int32_t y)
{
    int32_t max_s = page_h > page_view_h ? (int32_t)(page_h - page_view_h) : 0;
    if (y < 0) y = 0;
    if (y > max_s) y = max_s;
    if (y != scroll_y) {
        scroll_y = y;
        page_scroll(scroll_y);
        if (view == VIEW_ARTICLE)
            dirty_ui = 1;
    }
}

/* Discover asks the relays again for what is new. Not for a search: a
 * find puts its query where its results go (SPEC §content.feeds), over
 * the results shown. */
static void ask_discover(void)
{
    if (store.pend_sf || store.pend_se || store.query_len)
        return;
    disc_asked = frame_no;
    rc_search_refresh(&store);
}

static void open_view(uint8_t v)
{
    if (v == VIEW_HOME || v == VIEW_DISCOVER || v == VIEW_FOLLOWING)
        prev_list_view = v;
    view = v;
    scroll_y = 0;
    page_h = 0;
    active_link = 0;
    dirty_page = 1;
    dirty_ui = 1;
    if (v == VIEW_DISCOVER && frame_no - disc_asked > 120)
        ask_discover();
}

static void open_modal(uint8_t m)
{
    modal = m;
    page_press = 0;
    sui_input_init(&modal_in, m == MODAL_FOLLOW ? 100 : m == MODAL_WRITE ? 120 : 48);
    if (m == MODAL_ME) {
        uint8_t n;
        const char *nm = own_name(&n);
        memcpy(modal_in.text, nm, n);
        modal_in.text[n] = 0;
        modal_in.len = n;
    }
    if (m == MODAL_WRITE) {
        body[0] = 0;
        body_len = 0;
        write_focus = 0;
        write_reply = 0;
    }
    dirty_ui = 1;
    dirty_page = 1;
}

static void close_modal(void)
{
    modal = MODAL_NONE;
    write_after_name = 0;
    dirty_ui = 1;
    dirty_page = 1;
}

/* Write: asks for the name first if the user has none. */
static void start_write(void)
{
    uint8_t n;
    own_name(&n);
    if (!n) {
        open_modal(MODAL_ME);
        write_after_name = 1;
        return;
    }
    open_modal(MODAL_WRITE);
}

/* --- The pages --- */

static void doc_heading(const char *s, uint8_t first)
{
    const rc_article_theme *th = cur_theme();
    doc_paragraph(DOC_START, 0, first ? 4 : 22, 0);
    doc_font(DOC_SANS, DOC_BOLD);
    doc_size(12);
    doc_c(th->badge);
    doc_str(s);
}

static void doc_note(const char *s)
{
    const rc_article_theme *th = cur_theme();
    doc_paragraph(DOC_START, 0, 8, 0);
    doc_font(DOC_SANS, 0);
    doc_size(15);
    doc_c(th->meta);
    doc_str(s);
}

static void doc_action(uint16_t anchor, const char *s)
{
    const rc_article_theme *th = cur_theme();
    add_row(anchor);
    doc_paragraph(DOC_START, 0, 10, 0);
    doc_anchor(anchor);
    doc_font(DOC_SANS, DOC_BOLD);
    doc_size(16);
    doc_c(th->link);
    doc_str(s);
    doc_anchor(0);
}

/* A post (a timeline or find record) as two lines: its title, then who
 * and when. */
static void doc_post(uint16_t anchor, const uint8_t *r, uint8_t sel, uint8_t first)
{
    const rc_article_theme *th = cur_theme();
    char line[220];
    rc_sb sb;
    uint8_t tlen;
    const uint8_t *tp = rc_rec_title(r, &tlen);
    uint8_t is_doc = rc_rec_kind(r) == ENTRY_DOCUMENT;

    add_row(anchor);
    sel = sel && kbd_sel;
    doc_paragraph(DOC_START, 4, first ? 6 : 14, DOC_NOWRAP | DOC_ELLIPSIS);
    doc_anchor(anchor);
    doc_font(DOC_SANS, DOC_BOLD);
    doc_size(17);
    doc_c(sel ? th->link : th->title);
    rc_sb_init(&sb, line, sizeof(line));
    if (sel) rc_sb_s(&sb, "\xE2\x96\xB8 ");
    if (is_doc) rc_sb_s(&sb, "\xE2\x97\x86 ");
    if (tlen) rc_sb_clean_line(&sb, tp, tlen);
    else      rc_sb_s(&sb, "(untitled)");
    doc_text(line, sb.len);
    doc_text("\n", 1);
    doc_font(DOC_SANS, 0);
    doc_size(13);
    doc_c(th->meta);
    rc_sb_init(&sb, line, sizeof(line));
    if (is_own(rc_rec_feed(r))) rc_sb_s(&sb, "You  \xC2\xB7  ");
    rc_sb_feed(&sb, &store, rc_rec_feed(r));
    rc_sb_s(&sb, "  \xC2\xB7  ");
    rc_sb_date(&sb, rc_rec_time(r));
    if (is_doc) rc_sb_s(&sb, "  \xC2\xB7  document");
    doc_text(line, sb.len);
    doc_anchor(0);
}

/* A person (a feed): their name, then the short key and whether followed. */
static void doc_person(uint16_t anchor, const uint8_t *key, const uint8_t *name, uint8_t nlen, uint8_t sel, uint8_t first)
{
    const rc_article_theme *th = cur_theme();
    char line[160];
    rc_sb sb;
    add_row(anchor);
    sel = sel && kbd_sel;
    doc_paragraph(DOC_START, 4, first ? 6 : 12, DOC_NOWRAP | DOC_ELLIPSIS);
    doc_anchor(anchor);
    doc_font(DOC_SANS, DOC_BOLD);
    doc_size(17);
    doc_c(sel ? th->link : th->title);
    rc_sb_init(&sb, line, sizeof(line));
    if (sel) rc_sb_s(&sb, "\xE2\x96\xB8 ");
    if (nlen) rc_sb_clean_line(&sb, name, nlen);
    else      rc_sb_s(&sb, "(no name)");
    doc_text(line, sb.len);
    doc_text("\n", 1);
    doc_font(DOC_MONO, 0);
    doc_size(12);
    doc_c(th->meta);
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_short_key(&sb, key);
    if (is_own(key)) rc_sb_s(&sb, "  \xC2\xB7  you");
    else if (rc_is_subscribed(&store, key)) rc_sb_s(&sb, "  \xC2\xB7  following");
    doc_text(line, sb.len);
    doc_anchor(0);
}

/* Home anchors: 1.. timeline entries; 1001 name, 1002 write, 1003
 * Discover, 1004 manual. */
static void build_home_page(void)
{
    const rc_article_theme *th = cur_theme();
    doc_begin(doc_buf, sizeof(doc_buf));
    uint8_t nlen;
    own_name(&nlen);
    if (store.tl_loading && store.tl_n == 0) {
        doc_note("Loading\xE2\x80\xA6");
    } else if (store.tl_n == 0) {
        doc_paragraph(DOC_START, 0, 8, 0);
        doc_font(DOC_SANS, DOC_BOLD); doc_size(22); doc_c(th->title);
        doc_str(nlen ? "Nothing here yet" : "Welcome to Tersenet");
        doc_note(nlen ? "Your own posts and the posts of the people you follow appear here."
                      : "Choose the name your posts appear under, then write your first post. "
                        "People who follow you get it as soon as you publish.");
        if (!nlen) doc_action(1001, "1.  Choose your name");
        doc_action(1002, nlen ? "Write a post" : "2.  Write your first post");
        doc_action(1003, nlen ? "See who else is here, in Discover" : "3.  See who else is here, in Discover");
        doc_action(1004, "Read the manual");
    } else {
        for (uint16_t i = 0; i < store.tl_n && !doc_overflow; i++)
            doc_post((uint16_t)(i + 1), store.tl_buf + store.tl_at[i], i == sel_tl, i == 0);
    }
    doc_end();
    page_submit_doc(doc_buf);
}

/* Following anchors: 1.. the subscribed feeds. */
static void build_following_page(void)
{
    doc_begin(doc_buf, sizeof(doc_buf));
    if (store.sub_n == 0) {
        doc_paragraph(DOC_START, 0, 8, 0);
        doc_font(DOC_SANS, DOC_BOLD); doc_size(22); doc_c(cur_theme()->title);
        doc_str("You follow no one yet");
        doc_note("Find people in Discover and follow them, or follow a feed by its address (below). "
                 "Their new posts then arrive in Home as they publish.");
        doc_action(1003, "Open Discover");
    }
    for (uint16_t i = 0; i < store.sub_n && !doc_overflow; i++) {
        const uint8_t *key = store.sub_buf + i * 36;
        uint8_t n = 0;
        const uint8_t *nm = rc_feed_name(&store, key, &n, 0);
        doc_person((uint16_t)(i + 1), key, nm, n, i == sel_feed, i == 0);
    }
    doc_end();
    page_submit_doc(doc_buf);
}

/* Discover anchors: 401.. posts (se), 201.. people (sf), 1.. local
 * matches (a search), 901 more people, 902 more posts. */
static uint16_t disc_count(void) { return (uint16_t)(store.se_n + store.sf_n); }

static void find_state(uint8_t loading, uint8_t err, uint16_t n, const char *none)
{
    if (n)
        return;
    if (loading)
        doc_note("Asking your relays\xE2\x80\xA6");
    else if (err == 1)
        doc_note("No relay answered. Discover needs a connection to a relay.");
    else if (err == 2)
        doc_note("Your relays did not answer this (a relay of an earlier version cannot list everyone).");
    else
        doc_note(none);
}

static void build_discover_page(void)
{
    char line[160];
    rc_sb sb;
    uint8_t q = store.query_len;
    doc_begin(doc_buf, sizeof(doc_buf));

    rc_sb_init(&sb, line, sizeof(line));
    if (q) { rc_sb_s(&sb, "POSTS MATCHING \xE2\x80\x9C"); rc_sb_s(&sb, store.query); rc_sb_s(&sb, "\xE2\x80\x9D"); }
    else   rc_sb_s(&sb, "NEW POSTS ON YOUR RELAYS");
    doc_heading(line, 1);
    find_state(store.se_loading, store.se_err, store.se_n,
               q ? "No post title matches." : "No posts yet from people who are listed. Be the first: Write.");
    for (uint16_t i = 0; i < store.se_n && !doc_overflow; i++)
        doc_post((uint16_t)(401 + i), store.se_buf + store.se_at[i], i == sel_disc, i == 0);
    if (store.se_has_more)
        doc_action(902, "More posts\xE2\x80\xA6");

    rc_sb_init(&sb, line, sizeof(line));
    if (q) { rc_sb_s(&sb, "PEOPLE MATCHING \xE2\x80\x9C"); rc_sb_s(&sb, store.query); rc_sb_s(&sb, "\xE2\x80\x9D"); }
    else   rc_sb_s(&sb, "PEOPLE ON YOUR RELAYS");
    doc_heading(line, 0);
    find_state(store.sf_loading, store.sf_err, store.sf_n,
               q ? "No listed name matches." : "No one is listed yet.");
    for (uint16_t i = 0; i < store.sf_n && !doc_overflow; i++) {
        const uint8_t *r = store.sf_buf + store.sf_at[i];
        uint8_t tlen;
        const uint8_t *tp = rc_rec_title(r, &tlen);
        doc_person((uint16_t)(201 + i), rc_rec_feed(r), tp, tlen, (uint16_t)(store.se_n + i) == sel_disc, i == 0);
    }
    if (store.sf_has_more)
        doc_action(901, "More people\xE2\x80\xA6");

    if (q && store.local_n) {
        doc_heading("IN YOUR HOME", 0);
        for (uint16_t i = 0; i < store.local_n && i < 150 && !doc_overflow; i++)
            doc_post((uint16_t)(1 + i), store.tl_buf + store.tl_at[store.local_hits[i]], 0, i == 0);
    }
    if (!q) {
        doc_paragraph(DOC_START, 0, 22, 0);
        doc_font(DOC_SANS, 0); doc_size(12); doc_c(cur_theme()->meta);
        doc_str("Shown: people whose profile is listed, and their newest posts. Updated every 10 seconds.");
    }
    doc_end();
    page_submit_doc(doc_buf);
}

/* Feed anchors: 1 follow or unfollow; 401.. this feed's posts among
 * Discover's. */
static void build_feed_page(void)
{
    const rc_article_theme *th = cur_theme();
    char line[200];
    rc_sb sb;
    doc_begin(doc_buf, sizeof(doc_buf));

    uint8_t nlen = 0;
    const uint8_t *nm = rc_feed_name(&store, detail_key, &nlen, 0);
    doc_paragraph(DOC_START, 0, 4, 0);
    doc_font(DOC_SANS, DOC_BOLD); doc_size(24); doc_c(th->title);
    rc_sb_init(&sb, line, sizeof(line));
    if (nlen) rc_sb_clean_line(&sb, nm, nlen);
    else      rc_sb_short_key(&sb, detail_key);
    doc_text(line, sb.len);

    doc_paragraph(DOC_START, 0, 6, 0);
    doc_font(DOC_SANS, 0); doc_size(14); doc_c(th->meta);
    doc_str(is_own(detail_key) ? "This is you."
            : rc_is_subscribed(&store, detail_key) ? "You follow this feed: its new posts arrive in Home."
                                                   : "You do not follow this feed.");
    if (!is_own(detail_key))
        doc_action(1, rc_is_subscribed(&store, detail_key) ? "Unfollow" : "Follow");

    doc_paragraph(DOC_START, 0, 18, 0);
    doc_font(DOC_SANS, 0); doc_size(12); doc_c(th->meta);
    doc_str("Address (give it to others to follow this feed):");
    doc_paragraph(DOC_START, 0, 2, 0);
    doc_font(DOC_MONO, 0); doc_size(12); doc_c(th->body);
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_s(&sb, "terse:feed/");
    rc_sb_hex(&sb, detail_key, 32);
    if (detail_hints_len) {
        rc_sb_s(&sb, "@");
        rc_sb_bytes(&sb, (const uint8_t *)detail_hints, detail_hints_len);
    }
    doc_text(line, sb.len);

    uint8_t any = 0;
    for (uint16_t i = 0; i < store.se_n && !doc_overflow; i++) {
        const uint8_t *r = store.se_buf + store.se_at[i];
        if (memcmp(rc_rec_feed(r), detail_key, 32))
            continue;
        if (!any) doc_heading("RECENT POSTS", 0);
        doc_post((uint16_t)(401 + i), r, 0, !any);
        any = 1;
    }
    doc_end();
    page_submit_doc(doc_buf);
}

static void refresh_page(void)
{
    if (modal != MODAL_NONE) {
        /* The dialogs cover the page; it is not shown behind them. */
        page_region(0, 0, 0, 0);
        return;
    }
    uint8_t bg[3];
    page_bg(bg);
    page_background(bg[0], bg[1], bg[2], 255);
    sui_rect fr = view == VIEW_DISCOVER ? R_PAGE_S : R_PAGE;
    page_view_h = (uint16_t)(fr.h - 8);
    row_n = 0;
    row_asked = 0;
    page_region(fr.x + 14u, fr.y + 4u, fr.w - 24u, page_view_h);

    if (view == VIEW_HOME)
        build_home_page();
    else if (view == VIEW_FOLLOWING)
        build_following_page();
    else if (view == VIEW_DISCOVER)
        build_discover_page();
    else if (view == VIEW_FEED)
        build_feed_page();
    else {
        rc_compile_article(&store, doc_buf, sizeof(doc_buf), cur_theme(), active_link);
        page_submit_doc(doc_buf);
    }
    page_scroll(scroll_y);
}

/* --- Chrome: terminal text, 2D shapes, 3D controls --- */

/* The page's colour, also of the margin around it inside its frame. */
static void page_bg(uint8_t out[3])
{
    if (sui_is_dark()) { out[0] = 34; out[1] = 38; out[2] = 46; }
    else               { out[0] = 226; out[1] = 228; out[2] = 232; }
}

/* The margin between the frame and the page's rectangle, in the page's
 * colour (the page has no margin of its own). */
static void page_margin_2d(sui_rect fr)
{
    uint8_t bg[3];
    page_bg(bg);
    vec_colour(bg[0], bg[1], bg[2], 255);
    int16_t x0 = (int16_t)fr.x, y0 = (int16_t)fr.y, x1 = (int16_t)(fr.x + fr.w), y1 = (int16_t)(fr.y + fr.h);
    sui_fill_pill(x0, y0, (int16_t)(x0 + 14), y1, 0);
    sui_fill_pill((int16_t)(x1 - 10), y0, x1, y1, 0);
    sui_fill_pill(x0, y0, x1, (int16_t)(y0 + 4), 0);
    sui_fill_pill(x0, (int16_t)(y1 - 4), x1, y1, 0);
}

static uint16_t scroll_permille(void)
{
    if (page_h <= page_view_h)
        return 1000;
    int32_t p = scroll_y * 1000 / (int32_t)(page_h - page_view_h);
    return (uint16_t)(p < 0 ? 0 : p > 1000 ? 1000 : p);
}

/* A recessed 2D frame (the page's well). */
static void well_2d(sui_rect r)
{
    int16_t x0 = (int16_t)r.x, y0 = (int16_t)r.y, x1 = (int16_t)(r.x + r.w), y1 = (int16_t)(r.y + r.h);
    uint8_t dark = sui_is_dark();
    vec_width(32);
    vec_colour(dark ? 18 : 112, dark ? 20 : 116, dark ? 26 : 124, 255);
    vec_move(x0 * SUI_U, y1 * SUI_U);
    vec_line(x0 * SUI_U, y0 * SUI_U);
    vec_line(x1 * SUI_U, y0 * SUI_U);
    vec_colour(dark ? 92 : 236, dark ? 100 : 240, dark ? 112 : 244, 255);
    vec_line(x1 * SUI_U, y1 * SUI_U);
    vec_line(x0 * SUI_U, y1 * SUI_U);
}

/* A switch in 3D: a recessed track, the knob at its end. */
static void toggle_3d(sui_rect r, int16_t z, uint8_t on)
{
    uint8_t dark = sui_is_dark();
    if (on)
        sui_pill_mesh_3d(r, z, (int16_t)(z - 2), r.h / 2, 2, dark ? 76 : SUI_ACC_R, dark ? 136 : SUI_ACC_G, dark ? 178 : SUI_ACC_B);
    else
        sui_pill_mesh_3d(r, z, (int16_t)(z - 2), r.h / 2, 2, dark ? 28 : 150, dark ? 32 : 154, dark ? 38 : 162);
    sui_rect k = { (uint16_t)(on ? r.x + r.w - r.h + 2 : r.x + 2), (uint16_t)(r.y + 2), (uint16_t)(r.h - 4), (uint16_t)(r.h - 4) };
    sui_pill_mesh_3d(k, (int16_t)(z - 2), (int16_t)(z - 8), k.h / 2, 2, 244, 246, 250);
}

static void ink_rgb(uint8_t *r, uint8_t *g, uint8_t *b)
{
    if (sui_is_dark()) { *r = 226; *g = 232; *b = 240; }
    else               { *r = SUI_INK_R; *g = SUI_INK_G; *b = SUI_INK_B; }
}

/* A label of at most `max` characters for the profile button. */
static void me_label(char *out, uint8_t max)
{
    uint8_t n;
    const char *nm = own_name(&n);
    rc_sb sb;
    rc_sb_init(&sb, out, (uint32_t)max + 4);
    if (!n) {
        rc_sb_s(&sb, "Your name");
        return;
    }
    if (n > max) {
        rc_sb_bytes(&sb, (const uint8_t *)nm, (uint32_t)max - 2);
        rc_sb_s(&sb, "..");
    } else {
        rc_sb_bytes(&sb, (const uint8_t *)nm, n);
    }
}

static void term_text(uint8_t col, uint8_t row, uint8_t fg, const char *s)
{
    sui_term_put(col, row, fg, SUI_PAL_BG, s);
}

/* The body of the write dialog, word-wrapped, its last BODY_ROWS lines. */
static void draw_body(void)
{
    static uint16_t starts[64];
    uint16_t nl = 0, i = 0;
    starts[nl++] = 0;
    while (i < body_len && nl < 64) {
        /* One line from i: up to BODY_COLS characters, broken at the
         * last space if the line is full, or at a newline. */
        uint16_t end = i, last_space = 0xFFFF;
        while (end < body_len && body[end] != '\n' && end - i < BODY_COLS) {
            if (body[end] == ' ') last_space = end;
            end++;
        }
        if (end < body_len && body[end] == '\n')
            i = (uint16_t)(end + 1);
        else if (end < body_len && last_space != 0xFFFF && last_space > i)
            i = (uint16_t)(last_space + 1);
        else
            i = end;
        if (i >= body_len && !(body_len && body[body_len - 1] == '\n'))
            break;
        starts[nl++] = i;
    }
    uint16_t first = nl > BODY_ROWS ? (uint16_t)(nl - BODY_ROWS) : 0;
    if (body_len == 0) {
        term_text(BODY_COL, BODY_ROW, SUI_PAL_MUTED,
                  write_focus == 1 ? "|" : "Write here. A blank line starts a new paragraph.");
        return;
    }
    char line[BODY_COLS + 2];
    for (uint16_t l = first; l < nl; l++) {
        uint16_t a = starts[l];
        uint16_t b = l + 1 < nl ? starts[l + 1] : body_len;
        uint8_t k = 0;
        for (uint16_t j = a; j < b && k < BODY_COLS; j++)
            if (body[j] != '\n') line[k++] = body[j];
        while (k && line[k - 1] == ' ' && l + 1 < nl) k--;
        if (l + 1 == nl && write_focus == 1 && k < BODY_COLS) line[k++] = '|';
        line[k] = 0;
        term_text(BODY_COL, (uint8_t)(BODY_ROW + l - first), SUI_PAL_INK, line);
    }
}

static void render_ui(void)
{
    uint8_t ir, ig, ib;
    ink_rgb(&ir, &ig, &ib);
    char lbl[24];
    me_label(lbl, 16);

    term_color(SUI_PAL_INK, SUI_PAL_BG);
    term_cmd(TERM_CLEAR);

    /* --- 2D: the page's well, the 2D faces of the controls (seen where a
     * host does not fill 3D faces) --- */
    vec_begin(v2_list, sizeof(v2_list));
    uint8_t listing = view <= VIEW_FOLLOWING;
    if (modal == MODAL_NONE) {
        page_margin_2d(view == VIEW_DISCOVER ? R_PAGE_S : R_PAGE);
        well_2d(view == VIEW_DISCOVER ? R_PAGE_S : R_PAGE);
        if (listing) sui_segmented_2d(R_NAV, 3, view);
        else         sui_button_2d(R_BACK, 0);
        sui_button_2d(R_ME, 0);
        sui_button_2d(R_WRITE, 1);
        sui_icon_btn_2d(R_HELP, SUI_ICON_HELP, 0);
        if (view == VIEW_DISCOVER) {
            sui_input_2d(R_SRCH_IN, 1);
            sui_button_2d(R_SRCH_GO, 1);
        } else if (view == VIEW_ARTICLE) {
            sui_slider_2d(R_SCRUB, scroll_permille());
            sui_button_2d(R_REPLY, 0);
        } else if (view == VIEW_FOLLOWING) {
            sui_button_2d(R_ACT, 0);
        } else if (view == VIEW_FEED && !is_own(detail_key)) {
            sui_button_2d(R_ACT, !rc_is_subscribed(&store, detail_key));
        }
    } else if (modal == MODAL_WRITE) {
        sui_popup_2d(R_WR_BOX);
        sui_input_2d(R_WR_TITLE, write_focus == 0);
        sui_input_2d(R_WR_BODY, write_focus == 1);
        sui_button_2d(R_WR_CANCEL, 0);
        sui_button_2d(R_WR_OK, 1);
    } else if (modal == MODAL_ME) {
        sui_popup_2d(R_ME_BOX);
        sui_input_2d(R_ME_INPUT, 1);
        sui_toggle_2d(R_ME_LIST, me_listed);
        sui_toggle_2d(R_ME_DARK, sui_is_dark());
        sui_button_2d(R_ME_CANCEL, 0);
        sui_button_2d(R_ME_OK, 1);
    } else {
        sui_popup_2d(R_MODAL);
        sui_input_2d(R_MOD_INPUT, 1);
        sui_button_2d(R_MOD_CANCEL, 0);
        sui_button_2d(R_MOD_OK, 1);
    }
    vec_end();
    vec_submit_list(v2_list);

    /* --- 3D: the controls, their labels on them --- */
    v3_begin(v3_list, sizeof(v3_list));
    if (modal == MODAL_NONE) {
        if (listing) sui_segmented_3d(R_NAV, -10, 3, nav_labels, view);
        else         sui_button_3d(R_BACK, -10, "< Back", 0);
        sui_button_3d(R_ME, -10, lbl, 0);
        sui_button_3d(R_WRITE, -12, "Write", 1);
        sui_icon_btn_3d(R_HELP, -10, SUI_ICON_HELP, 0);
        if (view == VIEW_DISCOVER) {
            sui_input_3d(R_SRCH_IN, 0, &search_in, "Search posts and people", 1);
            sui_button_3d(R_SRCH_GO, -12, "Search", 1);
        } else if (view == VIEW_ARTICLE) {
            sui_slider_3d(R_SCRUB, -12, scroll_permille());
            sui_button_3d(R_REPLY, -10, "Reply", 0);
        } else if (view == VIEW_FOLLOWING) {
            sui_button_3d(R_ACT, -10, "Follow an address", 0);
        } else if (view == VIEW_FEED && !is_own(detail_key)) {
            uint8_t sub = rc_is_subscribed(&store, detail_key);
            sui_button_3d(R_ACT, -10, sub ? "Unfollow" : "Follow", !sub);
        }
    } else if (modal == MODAL_WRITE) {
        sui_popup_3d(R_WR_BOX, -16, write_reply ? "Write a reply" : "Write a post");
        sui_icon_btn_3d_on(R_WR_CLOSE, -20, -25, SUI_ICON_CLOSE, 0);
        sui_input_3d(R_WR_TITLE, -24, &modal_in, "Title", write_focus == 0);
        sui_input_3d(R_WR_BODY, -24, 0, 0, write_focus == 1);
        sui_button_3d_on(R_WR_CANCEL, -16, -24, "Cancel", 0);
        sui_button_3d_on(R_WR_OK, -16, -24, "Publish", 1);
    } else if (modal == MODAL_ME) {
        sui_popup_3d(R_ME_BOX, -16, write_after_name ? "Choose your name" : "Your profile");
        sui_icon_btn_3d_on(R_ME_CLOSE, -20, -25, SUI_ICON_CLOSE, 0);
        sui_input_3d(R_ME_INPUT, -24, &modal_in, "Your public name", 1);
        toggle_3d(R_ME_LIST, -18, me_listed);
        toggle_3d(R_ME_DARK, -18, sui_is_dark());
        sui_button_3d_on(R_ME_CANCEL, -16, -24, "Cancel", 0);
        sui_button_3d_on(R_ME_OK, -16, -24, write_after_name ? "Next" : "Publish", 1);
    } else {
        sui_popup_3d(R_MODAL, -16, "Follow a feed");
        sui_icon_btn_3d_on(R_MOD_CLOSE, -20, -25, SUI_ICON_CLOSE, 0);
        sui_input_3d(R_MOD_INPUT, -24, &modal_in, "terse:feed/<key>[@relay]", 1);
        sui_button_3d_on(R_MOD_CANCEL, -16, -24, "Cancel", 0);
        sui_button_3d_on(R_MOD_OK, -16, -24, "Follow", 1);
    }
    v3_end();
    v3_submit_list(v3_list);

    /* --- Terminal text: hints, the status line, the dialogs' words --- */
    char line[100];
    rc_sb sb;
    if (modal == MODAL_WRITE) {
        draw_body();
        uint8_t n;
        const char *nm = own_name(&n);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_s(&sb, "As ");
        rc_sb_bytes(&sb, (const uint8_t *)nm, n > 24 ? 24 : n);
        if (store.has_id) {
            rc_sb_s(&sb, " ");
            rc_sb_short_key(&sb, store.own_key);
        }
        term_text(4, 24, SUI_PAL_MUTED, line);
        term_text(4, 25, SUI_PAL_MUTED, "Tab: title/text  Ctrl+Enter: publish");
    } else if (modal == MODAL_ME) {
        term_text(13, write_after_name ? 7 : 8, SUI_PAL_INK,
                  write_after_name ? "Your posts appear under this name." : "Shown with your posts, beside your key.");
        if (write_after_name)
            term_text(13, 8, SUI_PAL_MUTED, "You can change it later.");
        term_text(22, 13, SUI_PAL_INK, "Listed: others find you in Discover");
        term_text(22, 16, SUI_PAL_INK, "Dark theme");
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_s(&sb, "Your feed: ");
        if (store.has_id) rc_sb_short_key(&sb, store.own_key);
        else              rc_sb_s(&sb, "made when you first publish");
        term_text(13, 18, SUI_PAL_MUTED, line);
        term_text(13, 19, SUI_PAL_MUTED, "Its key stays on this device: only it");
        term_text(13, 20, SUI_PAL_MUTED, "can publish as you.");
    } else if (modal == MODAL_FOLLOW) {
        term_text(17, 9, SUI_PAL_MUTED, "Paste or type a feed's address:");
    } else {
        /* The status line, in the bottom bar beside its buttons. */
        uint8_t col = (view == VIEW_FOLLOWING || (view == VIEW_FEED && !is_own(detail_key))) ? 29 : 3;
        if (view == VIEW_ARTICLE) {
            /* The scrubber and Reply fill the bar. */
        } else if (store.pend_mut) {
            term_text(col, 28, SUI_PAL_ACCENT, "Working\xE2\x80\xA6 (answer the host's question below if it asks)");
        } else if (store.status[0]) {
            term_text(col, 28, store.status_err ? SUI_PAL_ERR : SUI_PAL_ACCENT, store.status);
        } else if (view == VIEW_HOME) {
            term_text(col, 28, SUI_PAL_MUTED, "W write   2 discover   ? manual   D dark");
        } else if (view == VIEW_DISCOVER) {
            term_text(col, 28, SUI_PAL_MUTED, "Type to search   Esc: back to what is new");
        }
    }
}

/* --- Actions --- */

static void open_entry(const uint8_t *r)
{
    if (rc_rec_kind(r) == ENTRY_DOCUMENT) {
        rc_hand_blob_to_shell(&store, rc_rec_blob(r));
        dirty_ui = 1;
        return;
    }
    rc_article_ref ref;
    rc_ref_from_record(&ref, r);
    rc_open_article(&store, &ref, 0, 0);
    open_view(VIEW_ARTICLE);
}

static void open_feed(const uint8_t key[32], const char *hints, uint8_t hlen)
{
    memcpy(detail_key, key, 32);
    if (hlen > sizeof(detail_hints) - 1) hlen = sizeof(detail_hints) - 1;
    if (hlen && hints) memcpy(detail_hints, hints, hlen);
    detail_hints[hlen] = 0;
    detail_hints_len = hlen;
    if (is_own(key) && store.own_hints_len) {
        memcpy(detail_hints, store.own_hints, store.own_hints_len);
        detail_hints_len = store.own_hints_len;
    }
    open_view(VIEW_FEED);
}

static void toggle_follow(void)
{
    if (is_own(detail_key))
        return;
    if (rc_is_subscribed(&store, detail_key))
        rc_unsubscribe(&store, detail_key);
    else
        rc_subscribe(&store, detail_key, detail_hints, detail_hints_len);
    dirty_ui = 1;
}

static void follow_article_link(uint16_t aid)
{
    if (aid == 0 || aid > store.link_n) return;
    const rc_link *lk = &store.links[aid - 1];
    if (lk->kind == RC_LINK_BLOB) {
        rc_open_blob_id(&store, lk->id, 0, 1, scroll_y);
        scroll_y = 0;
        page_h = 0;
        active_link = 0;
        dirty_page = 1;
        dirty_ui = 1;
    } else if (lk->kind == RC_LINK_FEED) {
        open_feed(lk->id, (const char *)lk->extra, lk->extra_len);
    } else if (lk->kind == RC_LINK_PROGRAM) {
        rc_hand_program_to_shell(&store, lk->id, lk->extra, lk->extra_len);
        dirty_ui = 1;
    } else if (lk->kind == RC_LINK_REPLY && lk->extra[0] < store.rp_n) {
        /* A reply opens as a link does: this article goes on the back stack. */
        rc_article_ref ref;
        rc_ref_from_record(&ref, store.rp_buf + store.rp_at[lk->extra[0]]);
        rc_open_article(&store, &ref, 1, scroll_y);
        scroll_y = 0;
        page_h = 0;
        active_link = 0;
        dirty_page = 1;
        dirty_ui = 1;
    } else if (lk->kind == RC_LINK_OTHERS) {
        rc_replies_toggle_others(&store);
        dirty_page = 1;
    } else if (lk->kind == RC_LINK_MORE) {
        rc_replies_more(&store);
        dirty_page = 1;
    }
}

/* R in an article, or Reply: the write dialog, as a reply to it. */
static void start_reply(void)
{
    uint8_t n;
    own_name(&n);
    if (!n) {
        start_write();
        return;
    }
    open_modal(MODAL_WRITE);
    write_reply = 1;
    memcpy(write_reply_to, store.cur_art.blob, 32);
    rc_sb sb;
    rc_sb_init(&sb, modal_in.text, sizeof(modal_in.text));
    if (memcmp(store.cur_art.title, "Re: ", 4) != 0)
        rc_sb_s(&sb, "Re: ");
    rc_sb_s(&sb, store.cur_art.title);
    if (sb.len > modal_in.max_len) sb.len = modal_in.max_len;
    modal_in.text[sb.len] = 0;
    modal_in.len = (uint8_t)sb.len;
}

static void open_manual(void)
{
    rc_open_blob_id(&store, manual_index, "Tersenet Manual", 0, 0);
    open_view(VIEW_ARTICLE);
}

static void go_back(void)
{
    if (view == VIEW_ARTICLE) {
        int32_t prev_s = 0;
        if (rc_pop_back(&store, &prev_s)) {
            scroll_y = prev_s;
            page_h = 0;
            active_link = 0;
            dirty_page = 1;
            dirty_ui = 1;
            return;
        }
    }
    open_view(prev_list_view);
}

static void start_search(void)
{
    sel_disc = 0;
    rc_search_start(&store, search_in.text, search_in.len);
    disc_asked = frame_no;
    scroll_y = 0;
    dirty_page = 1;
    dirty_ui = 1;
}

static void submit_modal(void)
{
    if (modal == MODAL_FOLLOW) {
        uint8_t key[32];
        char hints[CONTENT_MAX_HINTS + 1];
        uint32_t hlen = 0;
        if (rc_parse_feed_addr(modal_in.text, modal_in.len, key, hints, &hlen)) {
            rc_subscribe(&store, key, hints, hlen);
            close_modal();
        } else {
            say(1, "That is not a feed address (terse:feed/ and 64 hex digits)");
        }
    } else if (modal == MODAL_ME) {
        if (!rc_valid_name((const uint8_t *)modal_in.text, modal_in.len)) {
            say(1, "A name is 1 to 48 characters, no space at either end");
            return;
        }
        memcpy(me_name, modal_in.text, modal_in.len);
        me_name[modal_in.len] = 0;
        me_name_len = modal_in.len;
        rc_set_profile(&store, modal_in.text, modal_in.len, me_listed);
        uint8_t then_write = write_after_name;
        close_modal();
        write_after_name = then_write;
    } else if (modal == MODAL_WRITE) {
        if (modal_in.len == 0) {
            say(1, "Give the post a title");
            write_focus = 0;
            return;
        }
        if (write_reply)
            rc_publish_reply(&store, modal_in.text, (uint8_t)modal_in.len, body, body_len, write_reply_to);
        else
            rc_publish_article(&store, modal_in.text, (uint8_t)modal_in.len, body, body_len);
        close_modal();
    }
}

/* Opens what anchor `id` of the page shown stands for. */
static void open_anchor(uint16_t id)
{
    if (id == 1001) { open_modal(MODAL_ME); return; }
    if (id == 1002) { start_write(); return; }
    if (id == 1003) { open_view(VIEW_DISCOVER); return; }
    if (id == 1004) { open_manual(); return; }
    if (view == VIEW_HOME && id >= 1 && id <= store.tl_n) {
        sel_tl = id - 1;
        open_entry(store.tl_buf + store.tl_at[sel_tl]);
    } else if (view == VIEW_FOLLOWING && id >= 1 && id <= store.sub_n) {
        sel_feed = id - 1;
        open_feed(store.sub_buf + sel_feed * 36, 0, 0);
    } else if (view == VIEW_FEED && id == 1) {
        toggle_follow();
    } else if ((view == VIEW_DISCOVER || view == VIEW_FEED) && id >= 401 && id < 601 && (id - 401) < store.se_n) {
        sel_disc = id - 401;
        open_entry(store.se_buf + store.se_at[id - 401]);
    } else if (view == VIEW_DISCOVER && id >= 201 && id < 401 && (id - 201) < store.sf_n) {
        sel_disc = (uint16_t)(store.se_n + id - 201);
        open_feed(rc_rec_feed(store.sf_buf + store.sf_at[id - 201]), 0, 0);
    } else if (view == VIEW_DISCOVER && id >= 1 && id < 201 && (id - 1) < store.local_n) {
        open_entry(store.tl_buf + store.tl_at[store.local_hits[id - 1]]);
    } else if (view == VIEW_DISCOVER && id == 901) {
        rc_search_more_feeds(&store);
        dirty_page = 1;
    } else if (view == VIEW_DISCOVER && id == 902) {
        rc_search_more_entries(&store);
        dirty_page = 1;
    } else if (view == VIEW_ARTICLE) {
        follow_article_link(id);
    }
}

/* The keyboard's selection moved: shown, and scrolled into view. */
static void selection_moved(uint16_t anchor)
{
    dirty_page = 1;
    scroll_to = anchor;
}

static void select_step(int8_t d)
{
    if (!kbd_sel && view <= VIEW_FOLLOWING) {
        /* The first arrow shows the selection where it is. */
        kbd_sel = 1;
        dirty_page = 1;
        return;
    }
    if (view == VIEW_HOME && store.tl_n) {
        if (d < 0 && sel_tl > 0) sel_tl--;
        else if (d > 0 && sel_tl + 1 < store.tl_n) sel_tl++;
        else return;
        selection_moved((uint16_t)(sel_tl + 1));
    } else if (view == VIEW_FOLLOWING && store.sub_n) {
        if (d < 0 && sel_feed > 0) sel_feed--;
        else if (d > 0 && sel_feed + 1 < store.sub_n) sel_feed++;
        else return;
        selection_moved((uint16_t)(sel_feed + 1));
    } else if (view == VIEW_DISCOVER && disc_count()) {
        if (d < 0 && sel_disc > 0) sel_disc--;
        else if (d > 0 && sel_disc + 1 < disc_count()) sel_disc++;
        else return;
        selection_moved(sel_disc < store.se_n ? (uint16_t)(401 + sel_disc) : (uint16_t)(201 + sel_disc - store.se_n));
    } else {
        set_scroll(scroll_y + d * 28);
    }
}

static void open_selected(void)
{
    if (view == VIEW_HOME && sel_tl < store.tl_n)
        open_anchor((uint16_t)(sel_tl + 1));
    else if (view == VIEW_FOLLOWING && sel_feed < store.sub_n)
        open_anchor((uint16_t)(sel_feed + 1));
    else if (view == VIEW_DISCOVER && sel_disc < disc_count())
        open_anchor(sel_disc < store.se_n ? (uint16_t)(401 + sel_disc) : (uint16_t)(201 + sel_disc - store.se_n));
    else if (view == VIEW_ARTICLE && active_link)
        follow_article_link(active_link);
    else if (view == VIEW_FEED)
        toggle_follow();
}

/* --- Events --- */

static void pointer_in_dialog(uint16_t px, uint16_t py)
{
    if (modal == MODAL_WRITE) {
        if (sui_in_rect(R_WR_CLOSE, px, py) || sui_in_rect(R_WR_CANCEL, px, py))
            close_modal();
        else if (sui_in_rect(R_WR_OK, px, py))
            submit_modal();
        else if (sui_in_rect(R_WR_TITLE, px, py))
            write_focus = 0;
        else if (sui_in_rect(R_WR_BODY, px, py))
            write_focus = 1;
    } else if (modal == MODAL_ME) {
        if (sui_in_rect(R_ME_CLOSE, px, py) || sui_in_rect(R_ME_CANCEL, px, py))
            close_modal();
        else if (sui_in_rect(R_ME_OK, px, py))
            submit_modal();
        else if (sui_in_rect(R_ME_LIST_H, px, py))
            me_listed ^= 1;
        else if (sui_in_rect(R_ME_DARK_H, px, py))
            toggle_theme();
    } else {
        if (sui_in_rect(R_MOD_CLOSE, px, py) || sui_in_rect(R_MOD_CANCEL, px, py))
            close_modal();
        else if (sui_in_rect(R_MOD_OK, px, py))
            submit_modal();
    }
    dirty_ui = 1;
}

static void pointer_pressed(uint16_t px, uint16_t py)
{
    sui_rect pg = view == VIEW_DISCOVER ? R_PAGE_S : R_PAGE;
    if (view <= VIEW_FOLLOWING && sui_in_rect(R_NAV, px, py)) {
        int8_t tab = sui_segmented_hit(R_NAV, 3, px, py);
        if (tab >= 0) open_view((uint8_t)tab);
    } else if (view > VIEW_FOLLOWING && sui_in_rect(R_BACK, px, py)) {
        go_back();
    } else if (sui_in_rect(R_ME, px, py)) {
        open_modal(MODAL_ME);
    } else if (sui_in_rect(R_WRITE, px, py)) {
        start_write();
    } else if (sui_in_rect(R_HELP, px, py)) {
        open_manual();
    } else if (view == VIEW_DISCOVER && sui_in_rect(R_SRCH_GO, px, py)) {
        start_search();
    } else if (view == VIEW_ARTICLE && sui_in_rect(R_SCRUB, px, py)) {
        dragging_scrub = 1;
    } else if (view == VIEW_ARTICLE && sui_in_rect(R_REPLY, px, py)) {
        start_reply();
    } else if (view == VIEW_FOLLOWING && sui_in_rect(R_ACT, px, py)) {
        open_modal(MODAL_FOLLOW);
    } else if (view == VIEW_FEED && sui_in_rect(R_ACT, px, py)) {
        toggle_follow();
    } else if (sui_in_rect(pg, px, py)) {
        page_press = 1;
        page_moved = 0;
        press_y = py;
        press_scroll = scroll_y;
        press_anchor = 0;
    }
}

static void handle_events(void)
{
    terse_event ev;
    tap_pending = 0;
    while (terse_event_pop(&ev) != EV_NONE) {
        if (ev.type == EV_FEEDS_UPDATED) {
            rc_refresh_all(&store);
        } else if (ev.type == EV_PAGE_LAID_OUT) {
            page_h = EV_PAGE_HEIGHT(ev);
            set_scroll(scroll_y);
            row_asked = 0;
            if (view == VIEW_ARTICLE)
                dirty_ui = 1;
        } else if (ev.type == EV_PAGE_LOCATED || ev.type == EV_PAGE_LOCATED_Y) {
            if (page_place_event(&ev, &place)) {
                for (uint8_t k = 0; k < row_n; k++)
                    if (row_anchor[k] == place.id)
                        row_y[k] = place.y;
                if (place.id == scroll_to && place.y != PAGE_ABSENT) {
                    int32_t top = (int32_t)place.y - 8, bottom = (int32_t)place.y + 2 * place.height + 8;
                    if (top < scroll_y) set_scroll(top);
                    else if (bottom > scroll_y + page_view_h) set_scroll(bottom - page_view_h);
                    scroll_to = 0;
                }
            }
        } else if (ev.type == EV_PAGE_ANCHOR && modal == MODAL_NONE) {
            /* Opened when the press ends, unless it became a drag. */
            if (page_press && !page_moved)
                press_anchor = EV_ANCHOR_ID(ev);
            else if (!page_press && tap_pending) {
                tap_pending = 0;
                open_anchor(EV_ANCHOR_ID(ev));
            }
        } else if (ev.type == EV_WHEEL && modal == MODAL_NONE) {
            set_scroll(scroll_y - EV_WHEEL_Y(ev) * 42);
        } else if (ev.type == EV_POINTER) {
            uint16_t px = EV_POINTER_X(ev), py = EV_POINTER_Y(ev);
            uint8_t b = EV_POINTER_BUTTONS(ev);
            uint8_t pressed = (b & ~prev_buttons) & BUTTON_PRIMARY;
            uint8_t held = b & BUTTON_PRIMARY;
            uint8_t released = (prev_buttons & ~b) & BUTTON_PRIMARY;
            prev_buttons = b;
            if (modal != MODAL_NONE) {
                if (pressed) pointer_in_dialog(px, py);
                continue;
            }
            if (pressed)
                pointer_pressed(px, py);
            if (page_press && held) {
                int32_t dy = (int32_t)py - (int32_t)press_y;
                if (dy > 6 || dy < -6) page_moved = 1;
                if (page_moved) set_scroll(press_scroll - dy);
            }
            if (released) {
                if (page_press && !page_moved && press_anchor)
                    open_anchor(press_anchor);
                else if (page_press && !page_moved) {
                    tap_pending = 1;
                    tap_y = py;
                }
                page_press = 0;
                dragging_scrub = 0;
            }
            if (dragging_scrub && held && view == VIEW_ARTICLE && page_h > page_view_h) {
                uint16_t pm = sui_slider_value_at(R_SCRUB, px);
                set_scroll((int32_t)((uint32_t)(page_h - page_view_h) * pm / 1000));
            }
        } else if (ev.type == EV_TEXT && skip_next_text) {
            skip_next_text = 0;
        } else if (modal == MODAL_WRITE) {
            if (ev.type == EV_KEY_DOWN && ev.a == KEY_ESCAPE) {
                close_modal();
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_TAB) {
                write_focus ^= 1;
                dirty_ui = 1;
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_ENTER) {
                if (ev.b & MOD_CONTROL) {
                    submit_modal();
                } else if (write_focus == 0) {
                    write_focus = 1;
                    dirty_ui = 1;
                } else if (body_len + 1u < sizeof(body)) {
                    body[body_len++] = '\n';
                    body[body_len] = 0;
                    dirty_ui = 1;
                }
            } else if (write_focus == 0) {
                if (sui_input_key(&modal_in, &ev)) dirty_ui = 1;
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_BACKSPACE) {
                if (body_len > 0) {
                    body[--body_len] = 0;
                    dirty_ui = 1;
                }
            } else if (ev.type == EV_TEXT) {
                uint32_t cp = EV_TEXT_CP(ev);
                if (cp >= 32 && cp < 127 && body_len + 1u < sizeof(body)) {
                    body[body_len++] = (char)cp;
                    body[body_len] = 0;
                    dirty_ui = 1;
                }
            }
        } else if (modal != MODAL_NONE) {
            if (ev.type == EV_KEY_DOWN && ev.a == KEY_ESCAPE)
                close_modal();
            else if (ev.type == EV_KEY_DOWN && ev.a == KEY_ENTER)
                submit_modal();
            else if (sui_input_key(&modal_in, &ev))
                dirty_ui = 1;
        } else if (view == VIEW_DISCOVER && (ev.type == EV_TEXT || (ev.type == EV_KEY_DOWN && ev.a == KEY_BACKSPACE))) {
            if (sui_input_key(&search_in, &ev))
                dirty_ui = 1;
        } else if (ev.type == EV_KEY_DOWN) {
            if (ev.a == KEY_ESCAPE) {
                if (view == VIEW_ARTICLE || view == VIEW_FEED) go_back();
                else if (view == VIEW_DISCOVER && (store.query_len || search_in.len)) {
                    sui_input_init(&search_in, 48);
                    start_search();
                } else if (view != VIEW_HOME) open_view(VIEW_HOME);
            } else if (ev.a == KEY_ENTER) {
                if (view == VIEW_DISCOVER && (search_in.len || store.query_len) &&
                    (search_in.len != store.query_len || memcmp(search_in.text, store.query, search_in.len)))
                    start_search();
                else
                    open_selected();
            } else if (ev.a == KEY_UP) {
                select_step(-1);
            } else if (ev.a == KEY_DOWN) {
                select_step(1);
            } else if (ev.a == KEY_PAGE_UP) {
                set_scroll(scroll_y - (int32_t)(page_view_h - 32));
            } else if (ev.a == KEY_PAGE_DOWN || (ev.a == KEY_SPACE && view != VIEW_DISCOVER)) {
                set_scroll(scroll_y + (int32_t)(page_view_h - 32));
            } else if (ev.a == KEY_HOME && view != VIEW_DISCOVER) {
                set_scroll(0);
            } else if (ev.a == KEY_END && view != VIEW_DISCOVER) {
                set_scroll((int32_t)page_h);
            } else if (ev.a == KEY_TAB && view == VIEW_ARTICLE && store.link_n > 0) {
                if (ev.b & MOD_SHIFT)
                    active_link = active_link <= 1 ? store.link_n : active_link - 1;
                else
                    active_link = active_link >= store.link_n ? 1 : active_link + 1;
                dirty_page = 1;
            } else if (view == VIEW_DISCOVER) {
                /* Letters go to the search field. */
            } else if (ev.a == KEY_1) {
                open_view(VIEW_HOME);
            } else if (ev.a == KEY_2) {
                skip_next_text = 1; /* its text would go to the search field */
                open_view(VIEW_DISCOVER);
            } else if (ev.a == KEY_3) {
                open_view(VIEW_FOLLOWING);
            } else if (ev.a == KEY_SLASH) {
                skip_next_text = 1;
                open_view(VIEW_DISCOVER);
            } else if (ev.a == KEY_W || ev.a == KEY_C) {
                skip_next_text = 1;
                start_write();
            } else if (ev.a == KEY_P) {
                skip_next_text = 1;
                open_modal(MODAL_ME);
            } else if (ev.a == KEY_F && view == VIEW_FOLLOWING) {
                skip_next_text = 1;
                open_modal(MODAL_FOLLOW);
            } else if (ev.a == KEY_F && view == VIEW_FEED) {
                toggle_follow();
            } else if (ev.a == KEY_D) {
                toggle_theme();
            } else if (ev.a == KEY_M) {
                open_manual();
            } else if (ev.a == KEY_R && view == VIEW_ARTICLE) {
                skip_next_text = 1;
                start_reply();
            } else if (ev.a == KEY_O && view == VIEW_ARTICLE) {
                rc_replies_toggle_others(&store);
                dirty_page = 1;
            }
        }
    }
    /* A tap beside a row's words: the row it fell in. */
    if (tap_pending && modal == MODAL_NONE && view != VIEW_ARTICLE) {
        uint16_t a = row_at(tap_y, (uint16_t)((view == VIEW_DISCOVER ? R_PAGE_S : R_PAGE).y + 4));
        if (a)
            open_anchor(a);
    }
    tap_pending = 0;
}

/* What finished: the name, then the post the user went on to write; a
 * first post makes sure the user's own feed is in Home. */
static void after_change(void)
{
    uint8_t kind = store.mut_done, ok = store.mut_ok;
    store.mut_done = 0;
    if (kind == 4 && ok) {
        save_me();
        if (write_after_name) {
            write_after_name = 0;
            open_modal(MODAL_WRITE);
        }
        if (view == VIEW_DISCOVER) ask_discover();
    } else if (kind == 4) {
        write_after_name = 0;
    } else if (kind == 6 && ok) {
        check_self_sub = 1;
        if (view == VIEW_DISCOVER) ask_discover();
    }
    dirty_ui = 1;
    dirty_page = 1;
}

/* After a post: the host shows the user's own feed in the timeline only
 * if it is followed (NETWORK 4.4); follow it if the post is not there. */
static void self_sub_check(void)
{
    if (!check_self_sub || store.pend_tl || store.pend_mut || !store.has_id)
        return;
    check_self_sub = 0;
    if (rc_is_subscribed(&store, store.own_key))
        return;
    for (uint16_t i = 0; i < store.tl_n; i++)
        if (is_own(rc_rec_feed(store.tl_buf + store.tl_at[i])))
            return;
    rc_subscribe(&store, store.own_key, 0, 0);
}

void main(void)
{
    vec_style(VEC_STYLE_CLEAN);
    sui_init_palette();
    sui_input_init(&search_in, 48);
    sui_input_init(&modal_in, 120);
    rc_init(&store);
    rc_search_start(&store, "", 0);

    /* Started by the shell with an argument: "TERSE:COMPOSE" opens Write,
     * any other is the blob ID of an article to open. */
    uint8_t arg[32];
    if (terse_argument(arg)) {
        if (!memcmp(arg, "TERSE:COMPOSE", 13)) {
            open_modal(MODAL_WRITE);
        } else {
            rc_open_blob_id(&store, arg, 0, 0, 0);
            open_view(VIEW_ARTICLE);
        }
    }

    for (;;) {
        frame_no++;
        poll_me();
        uint8_t chg = rc_poll(&store);
        if (chg) {
            if ((chg & RC_CHG_ARTICLE) && store.art_state == 4) {
                /* A program or a document went to the shell: back to the list. */
                open_view(prev_list_view);
            } else {
                if (chg & (RC_CHG_TIMELINE | RC_CHG_FEEDS | RC_CHG_ARTICLE | RC_CHG_SEARCH))
                    dirty_page = 1;
                if (chg & (RC_CHG_STATUS | RC_CHG_ARTICLE | RC_CHG_FEEDS))
                    dirty_ui = 1;
            }
            if (sel_tl >= store.tl_n) sel_tl = 0;
            if (sel_disc >= disc_count()) sel_disc = 0;
        }
        if (store.mut_done)
            after_change();
        self_sub_check();
        handle_events();
        if (modal == MODAL_NONE && view != VIEW_ARTICLE)
            locate_rows();

        /* Discover asks again every 10 seconds while it is shown. */
        if (view == VIEW_DISCOVER && modal == MODAL_NONE && frame_no - disc_asked >= 600)
            ask_discover();
        /* A status message goes after 6 seconds. */
        if (memcmp(status_seen, store.status, sizeof(status_seen))) {
            memcpy(status_seen, store.status, sizeof(status_seen));
            status_at = frame_no;
            dirty_ui = 1;
        } else if (store.status[0] && frame_no - status_at > 360 && !store.pend_mut) {
            store.status[0] = 0;
            dirty_ui = 1;
        }
        if (dirty_page) {
            refresh_page();
            dirty_page = 0;
        }
        if (dirty_ui) {
            render_ui();
            dirty_ui = 0;
        }
        terse_wait_frame();
    }
}
