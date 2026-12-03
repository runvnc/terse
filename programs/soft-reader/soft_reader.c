/* soft_reader.c: modern Soft-UI Tersenet feed & article reader.
 *
 * Built on the reusable `reader_core` (Tersenet feeds, timeline, search,
 * ARTICLE.md compiler) and `softui` (SDF rounded/bevelled 3D Surfaces +
 * clean tactile controls) libraries.
 *
 * Views: Timeline, Feeds, Search, Article, Feed Detail.
 * Modals: Subscribe to Feed, Set Nickname, Public Profile (with listed toggle),
 * Compose Article (also a reply: R in an article opens it with that article
 * as the one replied to; NETWORK 4.10). Under an article, its replies
 * (reader_core): those of followed feeds, "From others" shown with O. */

#include <stdint.h>
#include "terse.h"
#include "reader_core.h"
#include "softui.h"
#include "manual_id.h"

#define KEY_1 0x1E
#define KEY_2 0x1F
#define KEY_3 0x20
#define KEY_C 0x06
#define KEY_D 0x07
#define KEY_M 0x10
#define KEY_N 0x11
#define KEY_O 0x12
#define KEY_P 0x13
#define KEY_R 0x15
#define KEY_S 0x16
#define KEY_T 0x17
#define KEY_U 0x18
#define KEY_SLASH 0x38

enum { VIEW_TIMELINE = 0, VIEW_FEEDS = 1, VIEW_SEARCH = 2, VIEW_ARTICLE = 3, VIEW_FEED = 4 };
enum { MODAL_NONE = 0, MODAL_SUBSCRIBE = 1, MODAL_NICKNAME = 2, MODAL_PROFILE = 3, MODAL_COMPOSE = 4 };

/* Layout rectangles (aligned to 8x16 cells) */
static const sui_rect R_NAV     = {  16,   0, 288,  48 };
static const sui_rect R_BACK    = { 316,   0,  88,  48 };
static const sui_rect R_BTN_THM = { 442,   6,  36,  36 };
static const sui_rect R_BTN_ADD = { 488,   6,  36,  36 };
static const sui_rect R_BTN_REF = { 534,   6,  36,  36 };
static const sui_rect R_BTN_HLP = { 580,   6,  36,  36 };

static const sui_rect R_SRCH_IN = {  24,  52, 480,  48 };
static const sui_rect R_SRCH_GO = { 516,  52,  96,  48 };

static const sui_rect R_SCRUB   = {  24, 432, 488,  48 };
static const sui_rect R_ACT_1   = {  24, 432, 136,  48 };
static const sui_rect R_ACT_2   = { 172, 432, 112,  48 };
static const sui_rect R_ACT_3   = { 296, 432, 136,  48 };

/* Floating Pop-Up Modal geometry */
static const sui_rect R_MODAL      = { 112, 112, 416, 224 };
static const sui_rect R_MOD_CLOSE  = { 484, 128,  28,  28 };
static const sui_rect R_MOD_INPUT  = { 144, 176, 352,  48 };
static const sui_rect R_MOD_TOGGLE = { 436, 236,  52,  24 };
static const sui_rect R_MOD_CANCEL = { 264, 272, 104,  48 };
static const sui_rect R_MOD_OK     = { 380, 272, 120,  48 };

/* Floating Compose Article Modal geometry */
static const sui_rect R_CMP_MODAL  = {  64,  64, 512, 344 };
static const sui_rect R_CMP_CLOSE  = { 532,  80,  28,  28 };
static const sui_rect R_CMP_TITLE  = {  96, 128, 448,  44 };
static const sui_rect R_CMP_BODY   = {  96, 184, 448, 152 };
static const sui_rect R_CMP_CANCEL = { 312, 348, 108,  44 };
static const sui_rect R_CMP_OK     = { 432, 348, 112,  44 };

static const char *const nav_labels[3] = { "Timeline", "Feeds", "Search" };

/* CDE / Motif Unix Light & Dark Article Themes */
static const rc_article_theme light_theme = {
    .title       = {  20,  24,  30 },
    .heading     = {  28,  34,  42 },
    .body        = {  34,  40,  48 },
    .meta        = {  72,  78,  88 },
    .code        = {  42,  78, 110 },
    .link        = {  40,  94, 134 },
    .link_active = { 176,  86,  24 },
    .rule        = { 132, 136, 144 },
    .badge       = {  72, 124, 158 },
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
    .badge       = {  76, 136, 178 },
};

static const rc_article_theme *cur_theme(void) { return sui_is_dark() ? &dark_theme : &light_theme; }

/* Static buffers */
static rc_store store;
static uint8_t doc_buf[RC_DOC_CAP];
static uint8_t v2_list[12288];
static uint8_t v3_list[16384];

/* UI state */
static uint8_t view = VIEW_TIMELINE;
static uint8_t prev_list_view = VIEW_TIMELINE;
static uint8_t modal = MODAL_NONE;
static uint8_t modal_listed = 1; /* toggle for Profile modal */
static sui_input_state search_in;
static sui_input_state modal_in;
static char compose_body[1024];
static uint16_t compose_body_len = 0;
static uint8_t compose_focus = 0; /* 0 = Title, 1 = Body */
/* The compose modal writes a reply to this article (NETWORK 4.10). */
static uint8_t compose_reply = 0;
static uint8_t compose_reply_to[32];

static uint16_t sel_tl = 0;
static uint16_t sel_feed = 0;
static uint16_t active_link = 0;

/* Feed Detail state */
static uint8_t detail_key[32];
static char detail_hints[68];
static uint8_t detail_hints_len = 0;

/* Page scroll state */
static int32_t scroll_y = 0;
static uint32_t page_h = 0;
static uint16_t page_view_h = 370;
static uint8_t dragging_scrub = 0;
static uint8_t prev_buttons = 0;

static uint8_t dirty_ui = 1;
static uint8_t dirty_page = 1;
static uint8_t skip_next_text = 0;

static void toggle_theme(void)
{
    sui_set_dark(!sui_is_dark());
    dirty_ui = 1;
    dirty_page = 1;
}

/* --- Page Helpers --- */

static void doc_str(const char *s)
{
    uint32_t n = 0;
    while (s[n]) n++;
    if (n) doc_text(s, n);
}

static void doc_c(const uint8_t c[3]) { doc_colour(c[0], c[1], c[2]); }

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

static void open_view(uint8_t v)
{
    if (v == VIEW_TIMELINE || v == VIEW_FEEDS || v == VIEW_SEARCH)
        prev_list_view = v;
    view = v;
    scroll_y = 0;
    page_h = 0;
    active_link = 0;
    dirty_page = 1;
    dirty_ui = 1;
}

static void open_modal(uint8_t m)
{
    modal = m;
    sui_input_init(&modal_in, (m == MODAL_SUBSCRIBE || m == MODAL_COMPOSE) ? 100 : 48);
    if (m == MODAL_PROFILE)
        modal_listed = 1;
    if (m == MODAL_COMPOSE) {
        compose_body[0] = 0;
        compose_body_len = 0;
        compose_focus = 0;
        compose_reply = 0;
    }
    dirty_ui = 1;
    dirty_page = 1;
}

static void close_modal(void)
{
    uint8_t was = modal;
    modal = MODAL_NONE;
    sui_term_clear_rect(was == MODAL_COMPOSE ? R_CMP_MODAL : R_MODAL, SUI_PAL_BG);
    dirty_ui = 1;
    dirty_page = 1;
}

/* --- Page Document Builders (Light Soft-UI Theme) --- */

static void build_timeline_page(void)
{
    const rc_article_theme *th = cur_theme();
    doc_begin(doc_buf, sizeof(doc_buf));
    if (store.tl_loading && store.tl_n == 0) {
        doc_paragraph(DOC_START, 0, 20, 0);
        doc_font(DOC_SANS, 0); doc_size(14); doc_c(th->meta);
        doc_str("Loading timeline\xE2\x80\xA6");
        doc_end();
        page_submit_doc(doc_buf);
        return;
    }
    if (store.tl_n == 0) {
        doc_paragraph(DOC_START, 0, 24, 0);
        doc_font(DOC_SANS, DOC_BOLD); doc_size(18); doc_c(th->title);
        doc_str("Your timeline is empty");
        doc_paragraph(DOC_START, 0, 10, 0);
        doc_font(DOC_SANS, 0); doc_size(14); doc_c(th->meta);
        doc_str("Click + to subscribe to a feed, click ? to open the Tersenet manual, or click Publish Test below.");
        doc_end();
        page_submit_doc(doc_buf);
        return;
    }

    char line[220];
    for (uint16_t i = 0; i < store.tl_n && !doc_overflow; i++) {
        const uint8_t *r = store.tl_buf + store.tl_at[i];
        uint8_t tlen;
        const uint8_t *tp = rc_rec_title(r, &tlen);
        uint8_t is_doc = (rc_rec_kind(r) == ENTRY_DOCUMENT);
        uint8_t is_sel = (i == sel_tl);

        doc_paragraph(DOC_START, 4, i == 0 ? 6 : 12, DOC_NOWRAP | DOC_ELLIPSIS);
        doc_anchor((uint16_t)(i + 1));
        doc_font(DOC_SANS, is_sel ? DOC_BOLD : 0);
        doc_size(16);
        doc_c(is_sel ? th->link : th->title);

        rc_sb sb;
        rc_sb_init(&sb, line, sizeof(line));
        if (is_doc) rc_sb_s(&sb, "\xE2\x97\x86 ");
        if (tlen)   rc_sb_clean_line(&sb, tp, tlen);
        else        rc_sb_short_key(&sb, rc_rec_blob(r));
        doc_text(line, sb.len);

        doc_text("\n", 1);
        doc_font(DOC_SANS, 0);
        doc_size(12);
        doc_c(th->meta);
        rc_sb_init(&sb, line, sizeof(line));
        if (is_doc) rc_sb_s(&sb, "Document  \xC2\xB7  ");
        rc_sb_feed(&sb, &store, rc_rec_feed(r));
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_date(&sb, rc_rec_time(r));
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_size(&sb, rc_rec_size(r));
        doc_text(line, sb.len);
        doc_anchor(0);
    }
    doc_end();
    page_submit_doc(doc_buf);
}

static void build_feeds_page(void)
{
    const rc_article_theme *th = cur_theme();
    doc_begin(doc_buf, sizeof(doc_buf));
    if (store.sub_n == 0) {
        doc_paragraph(DOC_START, 0, 24, 0);
        doc_font(DOC_SANS, DOC_BOLD); doc_size(18); doc_c(th->title);
        doc_str("No subscribed feeds yet");
        doc_paragraph(DOC_START, 0, 10, 0);
        doc_font(DOC_SANS, 0); doc_size(14); doc_c(th->meta);
        doc_str("Click + in the top bar to subscribe using a feed key or terse:feed/ address.");
        doc_end();
        page_submit_doc(doc_buf);
        return;
    }

    char line[200];
    for (uint16_t i = 0; i < store.sub_n && !doc_overflow; i++) {
        const uint8_t *key = store.sub_buf + i * 36;
        uint32_t seq = rc_get32(key + 32);
        uint8_t is_sel = (i == sel_feed);
        uint8_t is_own = (store.has_id && memcmp(key, store.own_key, 32) == 0);

        doc_paragraph(DOC_START, 4, i == 0 ? 6 : 12, DOC_NOWRAP | DOC_ELLIPSIS);
        doc_anchor((uint16_t)(i + 1));
        doc_font(DOC_SANS, is_sel ? DOC_BOLD : 0);
        doc_size(16);
        doc_c(is_sel ? th->link : th->title);

        rc_sb sb;
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_feed(&sb, &store, key);
        if (is_own) rc_sb_s(&sb, "  [you]");
        doc_text(line, sb.len);

        doc_text("\n", 1);
        doc_font(DOC_SANS, 0);
        doc_size(12);
        doc_c(th->meta);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_s(&sb, "Latest entry #");
        rc_sb_u32(&sb, seq);
        rc_sb_s(&sb, "  \xC2\xB7  Click to select, Enter to inspect");
        doc_text(line, sb.len);
        doc_anchor(0);
    }
    doc_end();
    page_submit_doc(doc_buf);
}

/* Search anchor encoding:
 *   1..200:   local hit index (id - 1)
 *   201..400: relay feed index (id - 201)
 *   401..600: relay entry index (id - 401)
 *   901:      More feeds
 *   902:      More entries */
static void build_search_page(void)
{
    const rc_article_theme *th = cur_theme();
    doc_begin(doc_buf, sizeof(doc_buf));
    if (store.query_len == 0) {
        doc_paragraph(DOC_START, 0, 18, 0);
        doc_font(DOC_SANS, 0); doc_size(14); doc_c(th->meta);
        doc_str("Type a query above and press Enter (or click Go) to search local articles and your relays.");
        doc_end();
        page_submit_doc(doc_buf);
        return;
    }

    char line[220];

    /* Section 1: Local timeline title matches */
    doc_paragraph(DOC_START, 0, 8, 0);
    doc_font(DOC_SANS, DOC_BOLD); doc_size(13); doc_c(th->badge);
    rc_sb sb;
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_s(&sb, "IN YOUR TIMELINE (");
    rc_sb_u32(&sb, store.local_n);
    rc_sb_s(&sb, ")");
    doc_text(line, sb.len);

    if (store.local_n == 0) {
        doc_paragraph(DOC_START, 4, 6, 0);
        doc_font(DOC_SANS, 0); doc_size(13); doc_c(th->meta);
        doc_str("No matching titles in timeline.");
    }
    for (uint16_t i = 0; i < store.local_n && i < 150 && !doc_overflow; i++) {
        const uint8_t *r = store.tl_buf + store.tl_at[store.local_hits[i]];
        uint8_t tlen; const uint8_t *tp = rc_rec_title(r, &tlen);
        doc_paragraph(DOC_START, 4, 8, DOC_NOWRAP | DOC_ELLIPSIS);
        doc_anchor((uint16_t)(1 + i));
        doc_font(DOC_SANS, 0); doc_size(15); doc_c(th->title);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_clean_line(&sb, tp, tlen);
        doc_text(line, sb.len);
        doc_text("\n", 1);
        doc_size(12); doc_c(th->meta);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_feed(&sb, &store, rc_rec_feed(r));
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_date(&sb, rc_rec_time(r));
        doc_text(line, sb.len);
        doc_anchor(0);
    }

    /* Section 2: Relay Feeds */
    doc_paragraph(DOC_START, 0, 16, 0);
    doc_font(DOC_SANS, DOC_BOLD); doc_size(13); doc_colour(76, 134, 204);
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_s(&sb, store.sf_loading ? "FEEDS ON RELAYS (searching\xE2\x80\xA6)" : "FEEDS ON RELAYS (");
    if (!store.sf_loading) { rc_sb_u32(&sb, store.sf_n); rc_sb_s(&sb, ")"); }
    doc_text(line, sb.len);

    for (uint16_t i = 0; i < store.sf_n && i < 150 && !doc_overflow; i++) {
        const uint8_t *r = store.sf_buf + store.sf_at[i];
        uint8_t tlen; const uint8_t *tp = rc_rec_title(r, &tlen);
        doc_paragraph(DOC_START, 4, 8, DOC_NOWRAP | DOC_ELLIPSIS);
        doc_anchor((uint16_t)(201 + i));
        doc_font(DOC_SANS, 0); doc_size(15); doc_colour(42, 48, 58);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_clean_line(&sb, tp, tlen);
        doc_text(line, sb.len);
        doc_text("\n", 1);
        doc_size(12); doc_colour(112, 120, 134);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_short_key(&sb, rc_rec_feed(r));
        if (rc_is_subscribed(&store, rc_rec_feed(r))) rc_sb_s(&sb, "  \xC2\xB7  Subscribed");
        doc_text(line, sb.len);
        doc_anchor(0);
    }
    if (store.sf_has_more) {
        doc_paragraph(DOC_START, 4, 8, 0);
        doc_anchor(901);
        doc_font(DOC_SANS, DOC_BOLD); doc_size(13); doc_colour(58, 116, 186);
        doc_str("Load more feeds\xE2\x80\xA6");
        doc_anchor(0);
    }

    /* Section 3: Relay Articles */
    doc_paragraph(DOC_START, 0, 16, 0);
    doc_font(DOC_SANS, DOC_BOLD); doc_size(13); doc_colour(76, 134, 204);
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_s(&sb, store.se_loading ? "ARTICLES ON RELAYS (searching\xE2\x80\xA6)" : "ARTICLES ON RELAYS (");
    if (!store.se_loading) { rc_sb_u32(&sb, store.se_n); rc_sb_s(&sb, ")"); }
    doc_text(line, sb.len);

    for (uint16_t i = 0; i < store.se_n && i < 150 && !doc_overflow; i++) {
        const uint8_t *r = store.se_buf + store.se_at[i];
        uint8_t tlen; const uint8_t *tp = rc_rec_title(r, &tlen);
        doc_paragraph(DOC_START, 4, 8, DOC_NOWRAP | DOC_ELLIPSIS);
        doc_anchor((uint16_t)(401 + i));
        doc_font(DOC_SANS, 0); doc_size(15); doc_colour(42, 48, 58);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_clean_line(&sb, tp, tlen);
        doc_text(line, sb.len);
        doc_text("\n", 1);
        doc_size(12); doc_colour(112, 120, 134);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_feed(&sb, &store, rc_rec_feed(r));
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_date(&sb, rc_rec_time(r));
        doc_text(line, sb.len);
        doc_anchor(0);
    }
    if (store.se_has_more) {
        doc_paragraph(DOC_START, 4, 8, 0);
        doc_anchor(902);
        doc_font(DOC_SANS, DOC_BOLD); doc_size(13); doc_colour(58, 116, 186);
        doc_str("Load more articles\xE2\x80\xA6");
        doc_anchor(0);
    }

    doc_end();
    page_submit_doc(doc_buf);
}

static void build_feed_detail_page(void)
{
    char line[200];
    rc_sb sb;
    doc_begin(doc_buf, sizeof(doc_buf));

    doc_paragraph(DOC_START, 0, 8, 0);
    doc_font(DOC_SANS, DOC_BOLD); doc_size(22); doc_colour(34, 40, 50);
    rc_sb_init(&sb, line, sizeof(line));
    uint8_t nlen = 0, nick = 0;
    const uint8_t *nm = rc_feed_name(&store, detail_key, &nlen, &nick);
    if (nlen) rc_sb_clean_line(&sb, nm, nlen);
    else      rc_sb_short_key(&sb, detail_key);
    doc_text(line, sb.len);

    doc_paragraph(DOC_START, 0, 8, 0);
    doc_font(DOC_MONO, 0); doc_size(12); doc_colour(112, 120, 134);
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_s(&sb, "terse:feed/");
    rc_sb_hex(&sb, detail_key, 32);
    doc_text(line, sb.len);

    doc_paragraph(DOC_START, 0, 10, 0);
    doc_font(DOC_SANS, 0); doc_size(14); doc_colour(52, 58, 68);
    doc_str(rc_is_subscribed(&store, detail_key) ? "Status: Subscribed" : "Status: Not subscribed");

    if (detail_hints_len) {
        doc_paragraph(DOC_START, 0, 8, 0);
        doc_font(DOC_SANS, 0); doc_size(13); doc_colour(112, 120, 134);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_s(&sb, "Relay hints: ");
        rc_sb_bytes(&sb, (const uint8_t *)detail_hints, detail_hints_len);
        doc_text(line, sb.len);
    }

    doc_colour(188, 194, 204);
    doc_rule();

    /* Action anchors on the feed page */
    doc_paragraph(DOC_START, 0, 12, 0);
    doc_anchor(1);
    doc_font(DOC_SANS, DOC_BOLD); doc_size(14); doc_colour(58, 116, 186);
    doc_str(rc_is_subscribed(&store, detail_key) ? "[ Unsubscribe from this feed ]" : "[ Subscribe to this feed ]");
    doc_anchor(0);

    doc_end();
    page_submit_doc(doc_buf);
}

static void refresh_page(void)
{
    if (modal != MODAL_NONE) {
        /* Keep page clean behind floating modal */
        page_region(0, 0, 0, 0);
        return;
    }

    if (sui_is_dark())
        page_background(34, 38, 46, 255);
    else
        page_background(192, 196, 202, 255);
    if (view == VIEW_SEARCH) {
        page_view_h = 260;
        page_region(68, 114, 504, page_view_h);
    } else {
        page_view_h = 276;
        page_region(68, 70, 504, page_view_h);
    }

    if (view == VIEW_TIMELINE)
        build_timeline_page();
    else if (view == VIEW_FEEDS)
        build_feeds_page();
    else if (view == VIEW_SEARCH)
        build_search_page();
    else if (view == VIEW_FEED)
        build_feed_detail_page();
    else if (view == VIEW_ARTICLE) {
        rc_compile_article(&store, doc_buf, sizeof(doc_buf), cur_theme(), active_link);
        page_submit_doc(doc_buf);
    }
    page_scroll(scroll_y);
}

/* --- Soft-UI Chrome Rendering (Terminal + 2D Vectors + 3D SDF Surfaces) --- */

static uint16_t current_scroll_permille(void)
{
    if (page_h <= page_view_h)
        return 1000;
    int32_t max_s = (int32_t)(page_h - page_view_h);
    if (max_s <= 0) return 1000;
    int32_t p = scroll_y * 1000 / max_s;
    if (p < 0) p = 0;
    if (p > 1000) p = 1000;
    return (uint16_t)p;
}

static void render_ui(void)
{
    /* Clear top & bottom chrome terminal rows (and modal area) */
    sui_rect top_bar = { 0, 0, 640, 48 };
    sui_rect sub_bar = { 0, 48, 640, 64 };
    sui_rect bot_bar = { 0, 432, 640, 48 };
    sui_term_clear_rect(top_bar, SUI_PAL_BG);
    sui_term_clear_rect(sub_bar, SUI_PAL_BG);
    sui_term_clear_rect(bot_bar, SUI_PAL_BG);
    if (modal != MODAL_NONE)
        sui_term_clear_rect(R_MODAL, SUI_PAL_BG);

    /* --- 2D Vectors (Device 3) --- */
    vec_begin(v2_list, sizeof(v2_list));

    /* Top Nav Segmented Bar */
    uint8_t active_tab = (view <= VIEW_SEARCH) ? view : prev_list_view;
    sui_segmented_2d(R_NAV, 3, active_tab);

    /* Back button (in Article or Feed Detail) */
    if (view == VIEW_ARTICLE || view == VIEW_FEED)
        sui_button_2d(R_BACK, 0);

    /* Top-right icon buttons: Theme (Light/Dark), +, Refresh, ? (Manual) */
    sui_icon_btn_2d(R_BTN_THM, SUI_ICON_THEME, 0);
    sui_icon_btn_2d(R_BTN_ADD, SUI_ICON_PLUS, 1);
    sui_icon_btn_2d(R_BTN_REF, SUI_ICON_REFRESH, 0);
    sui_icon_btn_2d(R_BTN_HLP, SUI_ICON_HELP, 0);

    /* Contextual Search bar */
    if (view == VIEW_SEARCH && modal == MODAL_NONE) {
        sui_input_2d(R_SRCH_IN, 1);
        sui_button_2d(R_SRCH_GO, 1);
    }

    /* Bottom Footer Bar */
    if (modal == MODAL_NONE) {
        if (view == VIEW_ARTICLE) {
            uint16_t pm = current_scroll_permille();
            sui_slider_2d(R_SCRUB, pm);
            char pct[16];
            rc_sb sb;
            rc_sb_init(&sb, pct, sizeof(pct));
            rc_sb_u32(&sb, pm / 10);
            rc_sb_s(&sb, "%");
            sui_term_put(67, 28, SUI_PAL_MUTED, SUI_PAL_BG, pct);
        } else if (view == VIEW_FEEDS) {
            sui_button_2d(R_ACT_1, 0);
            sui_button_2d(R_ACT_2, 0);
            sui_button_2d(R_ACT_3, 0);
        } else if (view == VIEW_TIMELINE) {
            sui_button_2d(R_ACT_1, 0);
        }
        /* Status toast on the bottom-right */
        if (store.status[0] && view != VIEW_ARTICLE) {
            uint8_t col = (view == VIEW_FEEDS) ? 56 : 22;
            sui_term_put(col, 28, store.status_err ? SUI_PAL_ERR : SUI_PAL_MUTED, SUI_PAL_BG, store.status);
        }
    }

    const char *mtitle = modal == MODAL_SUBSCRIBE ? "Subscribe to Feed"
                       : modal == MODAL_NICKNAME  ? "Set Feed Nickname"
                       : modal == MODAL_COMPOSE   ? (compose_reply ? "Write a Reply" : "Compose Article")
                       :                            "Public Profile";
    const char *mhint  = modal == MODAL_SUBSCRIBE ? "terse:feed/<key>[@relay]"
                       : modal == MODAL_NICKNAME  ? "Nickname (empty to clear)"
                       : modal == MODAL_COMPOSE   ? "Article title..."
                       :                            "Your public display name";
    const char *mok    = modal == MODAL_SUBSCRIBE ? "Subscribe"
                       : modal == MODAL_NICKNAME  ? "Save"
                       :                            "Publish";

    /* Floating Pop-Up Modal */
    if (modal == MODAL_COMPOSE) {
        sui_popup_2d(R_CMP_MODAL);
        sui_input_2d(R_CMP_TITLE, compose_focus == 0);
        sui_input_2d(R_CMP_BODY, compose_focus == 1);
        sui_button_2d(R_CMP_CANCEL, 0);
        sui_button_2d(R_CMP_OK, 1);

        /* Render multi-line body text inside R_CMP_BODY (cols 13..66, rows 12..20) */
        const uint8_t col0 = 13, max_cols = 53, row0 = 12, max_rows = 8;
        if (compose_body_len == 0) {
            sui_term_put(col0, row0, SUI_PAL_MUTED, SUI_PAL_BG,
                compose_focus == 1 ? "_ (Write your article in Markdown...)" : "Tab or click here to write body...");
        } else {
            uint8_t row = 0, col = 0;
            char line[60];
            uint8_t lpos = 0;
            for (uint16_t i = 0; i <= compose_body_len && row < max_rows; i++) {
                char c = (i < compose_body_len) ? compose_body[i] : 0;
                if (c == '\n' || c == 0 || col >= max_cols) {
                    if (c == 0 && compose_focus == 1 && lpos < max_cols) line[lpos++] = '_';
                    line[lpos] = 0;
                    sui_term_put(col0, (uint8_t)(row0 + row), SUI_PAL_INK, SUI_PAL_BG, line);
                    row++; col = 0; lpos = 0;
                    if (c != '\n' && c != 0 && row < max_rows) {
                        line[lpos++] = c; col = 1;
                    }
                } else {
                    line[lpos++] = c;
                    col++;
                }
            }
        }
        sui_term_put(12, 22, SUI_PAL_MUTED, SUI_PAL_BG, "Tab: Field  Enter: Newline");
    } else if (modal != MODAL_NONE) {
        sui_popup_2d(R_MODAL);
        sui_input_2d(R_MOD_INPUT, 1);
        if (modal == MODAL_PROFILE)
            sui_toggle_2d(R_MOD_TOGGLE, modal_listed);
        sui_button_2d(R_MOD_CANCEL, 0);
        sui_button_2d(R_MOD_OK, 1);
    }

    vec_end();
    vec_submit_list(v2_list);

    /* --- 3D Bevelled CDE Controls + Recessed Reader Pane (Device 9) --- */
    v3_begin(v3_list, sizeof(v3_list));

    /* Recessed Reader Content Panel pushed back to z = +80 (fits within v0 0.5-screen 3D ink cap) */
    if (modal == MODAL_NONE) {
        sui_rect pg = (view == VIEW_SEARCH)
            ? (sui_rect){ 64, 110, 512, 268 }
            : (sui_rect){ 64,  66, 512, 284 };
        sui_page_surface_3d(pg, 80);
        sui_well_frame_3d(pg, 0, 80, 6);
    }

    /* Top Segmented Navigation Bar (raised track + elevated accent tab + locked 3D labels) */
    sui_segmented_3d(R_NAV, -10, 3, nav_labels, active_tab);

    /* Top-right Square 3D Icon Buttons */
    sui_icon_btn_3d(R_BTN_THM, -10, SUI_ICON_THEME, 0);
    sui_icon_btn_3d(R_BTN_ADD, -12, SUI_ICON_PLUS, 1);
    sui_icon_btn_3d(R_BTN_REF, -10, SUI_ICON_REFRESH, 0);
    sui_icon_btn_3d(R_BTN_HLP, -10, SUI_ICON_HELP, 0);

    if (modal == MODAL_COMPOSE) {
        sui_popup_3d(R_CMP_MODAL, -16, mtitle);
        sui_icon_btn_3d_on(R_CMP_CLOSE, -20, -25, SUI_ICON_CLOSE, 0);
        sui_input_3d(R_CMP_TITLE, -24, &modal_in, mhint, compose_focus == 0);
        sui_button_3d_on(R_CMP_CANCEL, -16, -24, "Cancel", 0);
        sui_button_3d_on(R_CMP_OK, -16, -24, mok, 1);
    } else if (modal != MODAL_NONE) {
        /* Floating CDE Dialog Window + titlebar + recessed input + Cancel/OK */
        sui_popup_3d(R_MODAL, -16, mtitle);
        sui_icon_btn_3d_on(R_MOD_CLOSE, -20, -25, SUI_ICON_CLOSE, 0);
        sui_input_3d(R_MOD_INPUT, -24, &modal_in, mhint, 1);
        if (modal == MODAL_PROFILE)
            sui_text_3d(148, 244, -17, sui_is_dark() ? 140 : 72, sui_is_dark() ? 150 : 78, sui_is_dark() ? 166 : 88, "Discoverable in relay search");
        sui_button_3d_on(R_MOD_CANCEL, -16, -24, "Cancel", 0);
        sui_button_3d_on(R_MOD_OK, -16, -24, mok, 1);
    } else if (view == VIEW_SEARCH) {
        sui_input_3d(R_SRCH_IN, 0, &search_in, "Search articles and feeds...", 1);
        sui_button_3d(R_SRCH_GO, -12, "Go", 1);
    } else if (view == VIEW_ARTICLE) {
        sui_button_3d(R_BACK, -10, "< Back", 0);
        sui_slider_3d(R_SCRUB, -12, current_scroll_permille());
    } else if (view == VIEW_FEED) {
        sui_button_3d(R_BACK, -10, "< Back", 0);
    } else if (view == VIEW_FEEDS) {
        sui_button_3d(R_ACT_1, -10, "Nickname", 0);
        sui_button_3d(R_ACT_2, -10, "Profile", 0);
        sui_button_3d(R_ACT_3, -10, "Unsubscribe", 0);
    } else if (view == VIEW_TIMELINE) {
        sui_button_3d(R_ACT_1, -10, "Compose", 0);
    }

    v3_end();
    v3_submit_list(v3_list);
}

/* --- Actions --- */

static void open_timeline_entry(uint16_t idx)
{
    if (idx >= store.tl_n) return;
    const uint8_t *r = store.tl_buf + store.tl_at[idx];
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

static void open_feed_detail(const uint8_t key[32], const char *hints, uint8_t hlen)
{
    memcpy(detail_key, key, 32);
    if (hlen > sizeof(detail_hints) - 1) hlen = sizeof(detail_hints) - 1;
    if (hlen && hints) memcpy(detail_hints, hints, hlen);
    detail_hints[hlen] = 0;
    detail_hints_len = hlen;
    open_view(VIEW_FEED);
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
        open_feed_detail(lk->id, (const char *)lk->extra, lk->extra_len);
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

/* R in an article: the compose modal, as a reply to it ("Re: " and its
 * title to start with). */
static void write_reply(void)
{
    open_modal(MODAL_COMPOSE);
    compose_reply = 1;
    memcpy(compose_reply_to, store.cur_art.blob, 32);
    rc_sb sb;
    rc_sb_init(&sb, modal_in.text, sizeof(modal_in.text));
    if (memcmp(store.cur_art.title, "Re: ", 4) != 0)
        rc_sb_s(&sb, "Re: ");
    rc_sb_s(&sb, store.cur_art.title);
    if (sb.len > modal_in.max_len) sb.len = modal_in.max_len;
    modal_in.text[sb.len] = 0;
    modal_in.len = (uint8_t)sb.len;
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

static void submit_modal(void)
{
    if (modal == MODAL_SUBSCRIBE) {
        uint8_t key[32];
        char hints[CONTENT_MAX_HINTS + 1];
        uint32_t hlen = 0;
        if (rc_parse_feed_addr(modal_in.text, modal_in.len, key, hints, &hlen)) {
            rc_subscribe(&store, key, hints, hlen);
            close_modal();
        } else {
            rc_sb sb;
            rc_sb_init(&sb, store.status, sizeof(store.status));
            rc_sb_s(&sb, "Invalid feed key");
            store.status_err = 1;
            close_modal();
        }
    } else if (modal == MODAL_NICKNAME) {
        if (sel_feed < store.sub_n)
            rc_set_nickname(&store, store.sub_buf + sel_feed * 36, modal_in.text, modal_in.len);
        close_modal();
    } else if (modal == MODAL_PROFILE) {
        rc_set_profile(&store, modal_in.text, modal_in.len, modal_listed);
        close_modal();
    } else if (modal == MODAL_COMPOSE) {
        if (compose_reply)
            rc_publish_reply(&store, modal_in.text, (uint8_t)modal_in.len, compose_body, compose_body_len, compose_reply_to);
        else
            rc_publish_article(&store, modal_in.text, (uint8_t)modal_in.len, compose_body, compose_body_len);
        close_modal();
    }
}

/* --- Event Handling --- */

static void handle_events(void)
{
    terse_event ev;
    while (terse_event_pop(&ev) != EV_NONE) {
        if (ev.type == EV_FEEDS_UPDATED) {
            rc_refresh_all(&store);
        } else if (ev.type == EV_PAGE_LAID_OUT) {
            page_h = EV_PAGE_HEIGHT(ev);
            set_scroll(scroll_y);
            if (view == VIEW_ARTICLE)
                dirty_ui = 1;
        } else if (ev.type == EV_PAGE_ANCHOR && modal == MODAL_NONE) {
            uint16_t id = EV_ANCHOR_ID(ev);
            if (view == VIEW_TIMELINE && id >= 1 && id <= store.tl_n) {
                sel_tl = id - 1;
                open_timeline_entry(sel_tl);
            } else if (view == VIEW_FEEDS && id >= 1 && id <= store.sub_n) {
                sel_feed = id - 1;
                open_feed_detail(store.sub_buf + sel_feed * 36, 0, 0);
            } else if (view == VIEW_FEED && id == 1) {
                if (rc_is_subscribed(&store, detail_key))
                    rc_unsubscribe(&store, detail_key);
                else
                    rc_subscribe(&store, detail_key, detail_hints, detail_hints_len);
                dirty_ui = 1;
            } else if (view == VIEW_ARTICLE) {
                follow_article_link(id);
            } else if (view == VIEW_SEARCH) {
                if (id >= 1 && id < 201 && (id - 1) < store.local_n) {
                    open_timeline_entry(store.local_hits[id - 1]);
                } else if (id >= 201 && id < 401 && (id - 201) < store.sf_n) {
                    const uint8_t *r = store.sf_buf + store.sf_at[id - 201];
                    open_feed_detail(rc_rec_feed(r), 0, 0);
                } else if (id >= 401 && id < 601 && (id - 401) < store.se_n) {
                    const uint8_t *r = store.se_buf + store.se_at[id - 401];
                    if (rc_rec_kind(r) == ENTRY_DOCUMENT) {
                        rc_hand_blob_to_shell(&store, rc_rec_blob(r));
                        dirty_ui = 1;
                    } else {
                        rc_open_blob_id(&store, rc_rec_blob(r), 0, 0, 0);
                        open_view(VIEW_ARTICLE);
                    }
                } else if (id == 901) {
                    rc_search_more_feeds(&store);
                    dirty_page = 1;
                } else if (id == 902) {
                    rc_search_more_entries(&store);
                    dirty_page = 1;
                }
            }
        } else if (ev.type == EV_WHEEL && modal == MODAL_NONE) {
            set_scroll(scroll_y + EV_WHEEL_Y(ev) * 42);
        } else if (ev.type == EV_POINTER) {
            uint16_t px = EV_POINTER_X(ev), py = EV_POINTER_Y(ev);
            uint8_t b = EV_POINTER_BUTTONS(ev);
            uint8_t pressed = (b & ~prev_buttons) & BUTTON_PRIMARY;
            uint8_t held = b & BUTTON_PRIMARY;
            prev_buttons = b;

            if (!held) dragging_slider_off: dragging_scrub = 0;

            if (modal == MODAL_COMPOSE) {
                if (pressed) {
                    if (sui_in_rect(R_CMP_CLOSE, px, py) || sui_in_rect(R_CMP_CANCEL, px, py))
                        close_modal();
                    else if (sui_in_rect(R_CMP_OK, px, py))
                        submit_modal();
                    else if (sui_in_rect(R_CMP_TITLE, px, py)) {
                        compose_focus = 0; dirty_ui = 1;
                    } else if (sui_in_rect(R_CMP_BODY, px, py)) {
                        compose_focus = 1; dirty_ui = 1;
                    }
                }
                continue;
            }
            if (modal != MODAL_NONE) {
                if (pressed) {
                    if (sui_in_rect(R_MOD_CLOSE, px, py) || sui_in_rect(R_MOD_CANCEL, px, py))
                        close_modal();
                    else if (sui_in_rect(R_MOD_OK, px, py))
                        submit_modal();
                    else if (modal == MODAL_PROFILE && sui_in_rect(R_MOD_TOGGLE, px, py)) {
                        modal_listed ^= 1;
                        dirty_ui = 1;
                    }
                }
                continue;
            }

            if (pressed) {
                int8_t tab = sui_segmented_hit(R_NAV, 3, px, py);
                if (tab >= 0) {
                    open_view((uint8_t)tab);
                } else if ((view == VIEW_ARTICLE || view == VIEW_FEED) && sui_in_rect(R_BACK, px, py)) {
                    go_back();
                } else if (sui_in_rect(R_BTN_THM, px, py)) {
                    toggle_theme();
                } else if (sui_in_rect(R_BTN_ADD, px, py)) {
                    open_modal(MODAL_SUBSCRIBE);
                } else if (sui_in_rect(R_BTN_REF, px, py)) {
                    rc_refresh_all(&store);
                    dirty_ui = 1;
                } else if (sui_in_rect(R_BTN_HLP, px, py)) {
                    rc_open_blob_id(&store, manual_index, "Tersenet Manual", 0, 0);
                    open_view(VIEW_ARTICLE);
                } else if (view == VIEW_SEARCH && sui_in_rect(R_SRCH_GO, px, py)) {
                    rc_search_start(&store, search_in.text, search_in.len);
                    dirty_page = 1;
                } else if (view == VIEW_ARTICLE && sui_in_rect(R_SCRUB, px, py)) {
                    dragging_scrub = 1;
                } else if (view == VIEW_TIMELINE && sui_in_rect(R_ACT_1, px, py)) {
                    open_modal(MODAL_COMPOSE);
                } else if (view == VIEW_FEEDS) {
                    if (sui_in_rect(R_ACT_1, px, py)) {
                        if (store.sub_n > 0) open_modal(MODAL_NICKNAME);
                        else {
                            rc_sb sb; rc_sb_init(&sb, store.status, sizeof(store.status));
                            rc_sb_s(&sb, "Subscribe to a feed first");
                            store.status_err = 1; dirty_ui = 1;
                        }
                    } else if (sui_in_rect(R_ACT_2, px, py))
                        open_modal(MODAL_PROFILE);
                    else if (sui_in_rect(R_ACT_3, px, py) && sel_feed < store.sub_n) {
                        rc_unsubscribe(&store, store.sub_buf + sel_feed * 36);
                        dirty_ui = 1;
                    }
                }
            }
            if (dragging_scrub && held && view == VIEW_ARTICLE && page_h > page_view_h) {
                uint16_t pm = sui_slider_value_at(R_SCRUB, px);
                set_scroll((int32_t)((uint32_t)(page_h - page_view_h) * pm / 1000));
            }
            (void)0;
            if (0) goto dragging_slider_off;
        } else if (modal == MODAL_COMPOSE) {
            if (ev.type == EV_TEXT && skip_next_text) {
                skip_next_text = 0;
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_ESCAPE) {
                close_modal();
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_TAB) {
                compose_focus ^= 1;
                dirty_ui = 1;
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_ENTER) {
                if (compose_focus == 0) {
                    compose_focus = 1;
                    dirty_ui = 1;
                } else if (ev.b & 2) {
                    submit_modal();
                } else if (compose_body_len + 1 < sizeof(compose_body)) {
                    compose_body[compose_body_len++] = '\n';
                    compose_body[compose_body_len] = 0;
                    dirty_ui = 1;
                }
            } else if (compose_focus == 0) {
                if (sui_input_key(&modal_in, &ev)) dirty_ui = 1;
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_BACKSPACE) {
                if (compose_body_len > 0) {
                    compose_body[--compose_body_len] = 0;
                    dirty_ui = 1;
                }
            } else if (ev.type == EV_TEXT) {
                uint32_t cp = ev.a;
                if (cp >= 32 && cp < 127 && compose_body_len + 1 < sizeof(compose_body)) {
                    compose_body[compose_body_len++] = (char)cp;
                    compose_body[compose_body_len] = 0;
                    dirty_ui = 1;
                }
            }
        } else if (modal != MODAL_NONE) {
            if (ev.type == EV_TEXT && skip_next_text) {
                skip_next_text = 0;
            } else if (ev.type == EV_KEY_DOWN && ev.a == KEY_ESCAPE)
                close_modal();
            else if (ev.type == EV_KEY_DOWN && ev.a == KEY_ENTER)
                submit_modal();
            else if (sui_input_key(&modal_in, &ev))
                dirty_ui = 1;
        } else if (view == VIEW_SEARCH && (ev.type == EV_TEXT || (ev.type == EV_KEY_DOWN && ev.a == KEY_BACKSPACE))) {
            if (ev.type == EV_TEXT && skip_next_text) {
                skip_next_text = 0;
            } else if (sui_input_key(&search_in, &ev))
                dirty_ui = 1;
        } else if (ev.type == EV_KEY_DOWN) {
            if (ev.a == KEY_ESCAPE) {
                if (view == VIEW_ARTICLE || view == VIEW_FEED) go_back();
                else if (view != VIEW_TIMELINE) open_view(VIEW_TIMELINE);
            } else if (ev.a == KEY_ENTER) {
                if (view == VIEW_SEARCH) {
                    rc_search_start(&store, search_in.text, search_in.len);
                    dirty_page = 1;
                } else if (view == VIEW_TIMELINE) {
                    open_timeline_entry(sel_tl);
                } else if (view == VIEW_FEEDS && sel_feed < store.sub_n) {
                    open_feed_detail(store.sub_buf + sel_feed * 36, 0, 0);
                } else if (view == VIEW_ARTICLE && active_link) {
                    follow_article_link(active_link);
                }
            } else if (view == VIEW_SEARCH) {
                /* In Search view, only navigation keys act as shortcuts; letters go to search input. */
                if (ev.a == KEY_UP) set_scroll(scroll_y - 28);
                else if (ev.a == KEY_DOWN) set_scroll(scroll_y + 28);
                else if (ev.a == KEY_PAGE_UP) set_scroll(scroll_y - (int32_t)(page_view_h - 32));
                else if (ev.a == KEY_PAGE_DOWN) set_scroll(scroll_y + (int32_t)(page_view_h - 32));
            } else if (ev.a == KEY_1) {
                open_view(VIEW_TIMELINE);
            } else if (ev.a == KEY_2) {
                open_view(VIEW_FEEDS);
            } else if (ev.a == KEY_3 || ev.a == KEY_SLASH) {
                skip_next_text = 1;
                open_view(VIEW_SEARCH);
            } else if (ev.a == KEY_S) {
                skip_next_text = 1;
                open_modal(MODAL_SUBSCRIBE);
            } else if (ev.a == KEY_D) {
                toggle_theme();
            } else if (ev.a == KEY_M) {
                rc_open_blob_id(&store, manual_index, "Tersenet Manual", 0, 0);
                open_view(VIEW_ARTICLE);
            } else if (ev.a == KEY_P && view != VIEW_ARTICLE) {
                skip_next_text = 1;
                open_modal(MODAL_PROFILE);
            } else if (ev.a == KEY_N && view == VIEW_FEEDS && store.sub_n > 0) {
                skip_next_text = 1;
                open_modal(MODAL_NICKNAME);
            } else if (ev.a == KEY_U && view == VIEW_FEEDS && sel_feed < store.sub_n) {
                rc_unsubscribe(&store, store.sub_buf + sel_feed * 36);
                dirty_ui = 1;
            } else if (ev.a == KEY_C && view != VIEW_ARTICLE) {
                skip_next_text = 1;
                open_modal(MODAL_COMPOSE);
            } else if (ev.a == KEY_R && view == VIEW_ARTICLE) {
                skip_next_text = 1;
                write_reply();
            } else if (ev.a == KEY_O && view == VIEW_ARTICLE) {
                rc_replies_toggle_others(&store);
                dirty_page = 1;
            } else if (ev.a == KEY_T && view != VIEW_ARTICLE) {
                rc_publish_test(&store);
                dirty_ui = 1;
            } else if (ev.a == KEY_UP) {
                if (view == VIEW_TIMELINE && sel_tl > 0) { sel_tl--; dirty_page = 1; }
                else if (view == VIEW_FEEDS && sel_feed > 0) { sel_feed--; dirty_page = 1; }
                else set_scroll(scroll_y - 28);
            } else if (ev.a == KEY_DOWN) {
                if (view == VIEW_TIMELINE && sel_tl + 1 < store.tl_n) { sel_tl++; dirty_page = 1; }
                else if (view == VIEW_FEEDS && sel_feed + 1 < store.sub_n) { sel_feed++; dirty_page = 1; }
                else set_scroll(scroll_y + 28);
            } else if (ev.a == KEY_PAGE_UP) {
                set_scroll(scroll_y - (int32_t)(page_view_h - 32));
            } else if (ev.a == KEY_PAGE_DOWN || ev.a == KEY_SPACE) {
                set_scroll(scroll_y + (int32_t)(page_view_h - 32));
            } else if (ev.a == KEY_HOME) {
                set_scroll(0);
            } else if (ev.a == KEY_END) {
                set_scroll((int32_t)page_h);
            } else if (ev.a == KEY_TAB && view == VIEW_ARTICLE && store.link_n > 0) {
                if (ev.b & MOD_SHIFT)
                    active_link = active_link <= 1 ? store.link_n : active_link - 1;
                else
                    active_link = active_link >= store.link_n ? 1 : active_link + 1;
                dirty_page = 1;
            }
        }
    }
}

void main(void)
{
    vec_style(VEC_STYLE_CLEAN);
    sui_init_palette();
    sui_input_init(&search_in, 48);
    sui_input_init(&modal_in, 120);
    rc_init(&store);

    /* If started by the shell with an argument: "TERSE:COMPOSE" opens Compose,
     * otherwise open the given blob ID as an article. */
    uint8_t arg[32];
    if (terse_argument(arg)) {
        if (!memcmp(arg, "TERSE:COMPOSE", 13)) {
            open_modal(MODAL_COMPOSE);
        } else {
            rc_open_blob_id(&store, arg, 0, 0, 0);
            open_view(VIEW_ARTICLE);
        }
    }

    for (;;) {
        handle_events();
        uint8_t chg = rc_poll(&store);
        if (chg) {
            if ((chg & RC_CHG_ARTICLE) && store.art_state == 4) {
                /* Handed TERS/TDOC blob to shell -> return to list */
                open_view(prev_list_view);
            } else {
                if (chg & (RC_CHG_TIMELINE | RC_CHG_FEEDS | RC_CHG_ARTICLE | RC_CHG_SEARCH))
                    dirty_page = 1;
                if (chg & (RC_CHG_STATUS | RC_CHG_ARTICLE))
                    dirty_ui = 1;
            }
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
