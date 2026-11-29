/* reader_core.c: reusable non-UI Tersenet feed/article/search core. */

#include <stdint.h>
#include "terse.h"
#include "reader_core.h"

/* --- String builder & formatting --- */

void rc_sb_init(rc_sb *sb, char *buf, uint32_t cap)
{
    sb->buf = buf;
    sb->cap = cap;
    sb->len = 0;
    if (cap)
        buf[0] = 0;
}

void rc_sb_s(rc_sb *sb, const char *s)
{
    while (*s && sb->len + 1 < sb->cap)
        sb->buf[sb->len++] = *s++;
    if (sb->cap)
        sb->buf[sb->len] = 0;
}

void rc_sb_bytes(rc_sb *sb, const uint8_t *p, uint32_t n)
{
    while (n-- && sb->len + 1 < sb->cap)
        sb->buf[sb->len++] = (char)*p++;
    if (sb->cap)
        sb->buf[sb->len] = 0;
}

void rc_sb_u32(rc_sb *sb, uint32_t v)
{
    char tmp[12];
    uint8_t k = 0;
    do {
        tmp[k++] = (char)('0' + v % 10);
        v /= 10;
    } while (v);
    while (k && sb->len + 1 < sb->cap)
        sb->buf[sb->len++] = tmp[--k];
    if (sb->cap)
        sb->buf[sb->len] = 0;
}

static void sb_two(rc_sb *sb, uint32_t v)
{
    char s[3] = { (char)('0' + v / 10), (char)('0' + v % 10), 0 };
    rc_sb_s(sb, s);
}

void rc_sb_hex(rc_sb *sb, const uint8_t *b, uint8_t n)
{
    static const char hex[] = "0123456789abcdef";
    for (uint8_t k = 0; k < n && sb->len + 2 < sb->cap; k++) {
        sb->buf[sb->len++] = hex[b[k] >> 4];
        sb->buf[sb->len++] = hex[b[k] & 15];
    }
    if (sb->cap)
        sb->buf[sb->len] = 0;
}

void rc_sb_short_key(rc_sb *sb, const uint8_t *k)
{
    rc_sb_hex(sb, k, 3);
    rc_sb_s(sb, "\xE2\x80\xA6");
    rc_sb_hex(sb, k + 29, 3);
}

void rc_sb_size(rc_sb *sb, uint32_t n)
{
    if (n < 1024) {
        rc_sb_u32(sb, n);
        rc_sb_s(sb, n == 1 ? " B" : " B");
        return;
    }
    uint32_t tenths = (n * 10 + 512) / 1024;
    const char *unit = " KiB";
    if (tenths >= 10240) {
        tenths = (n / 1024 * 10 + 512) / 1024;
        unit = " MiB";
    }
    rc_sb_u32(sb, tenths / 10);
    rc_sb_s(sb, ".");
    rc_sb_u32(sb, tenths % 10);
    rc_sb_s(sb, unit);
}

static const uint8_t month_days[12] = { 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 };

void rc_sb_date(rc_sb *sb, uint32_t t)
{
    uint32_t days = t / 86400, secs = t % 86400, year, month = 0, leap, len;
    year = 1970 + days / 1461 * 4;
    days %= 1461;
    for (;;) {
        leap = (year & 3) == 0;
        if (days < 365 + leap)
            break;
        days -= 365 + leap;
        year++;
    }
    for (;;) {
        len = month_days[month] + (month == 1 && leap);
        if (days < len)
            break;
        days -= len;
        month++;
    }
    rc_sb_u32(sb, year);
    rc_sb_s(sb, "-");
    sb_two(sb, month + 1);
    rc_sb_s(sb, "-");
    sb_two(sb, days + 1);
    rc_sb_s(sb, " ");
    sb_two(sb, secs / 3600);
    rc_sb_s(sb, ":");
    sb_two(sb, secs % 3600 / 60);
}

void rc_sb_clean_line(rc_sb *sb, const uint8_t *p, uint32_t n)
{
    for (uint32_t i = 0; i < n && sb->len + 1 < sb->cap; i++) {
        if (p[i] < 0x20 || p[i] == 0x7F) {
            sb->buf[sb->len++] = ' ';
        } else if (p[i] == 0xE2 && i + 2 < n && p[i + 1] == 0x80 && (p[i + 2] == 0xA8 || p[i + 2] == 0xA9)) {
            sb->buf[sb->len++] = ' ';
            i += 2;
        } else {
            sb->buf[sb->len++] = (char)p[i];
        }
    }
    if (sb->cap)
        sb->buf[sb->len] = 0;
}

uint32_t rc_get32(const uint8_t *p)
{
    return p[0] | (uint32_t)p[1] << 8 | (uint32_t)p[2] << 16 | (uint32_t)p[3] << 24;
}

/* --- Validation & Feed Addresses --- */

static uint8_t is_digit(uint8_t c) { return (uint8_t)(c - '0') < 10; }
static uint8_t is_alnum(uint8_t c) { return is_digit(c) || (uint8_t)((c | 0x20) - 'a') < 26; }
static uint8_t hex_val(uint8_t c)
{
    if (is_digit(c)) return c - '0';
    if ((uint8_t)(c - 'a') < 6) return c - 'a' + 10;
    if ((uint8_t)(c - 'A') < 6) return c - 'A' + 10;
    return 16;
}

uint8_t rc_valid_name(const uint8_t *p, uint32_t n)
{
    if (!n || n > 48)
        return 0;
    if (p[0] == ' ' || p[n - 1] == ' ')
        return 0;
    for (uint32_t i = 0; i < n; i++)
        if (p[i] < 0x20 || p[i] == 0x7F)
            return 0;
    return 1;
}

uint8_t rc_parse_feed_addr(const char *in, uint32_t len, uint8_t key[32], char *hints, uint32_t *hints_len)
{
    /* Strip whitespace */
    while (len && (in[0] == ' ' || in[0] == '\t' || in[0] == '\r' || in[0] == '\n')) { in++; len--; }
    while (len && (in[len - 1] == ' ' || in[len - 1] == '\t' || in[len - 1] == '\r' || in[len - 1] == '\n')) len--;

    /* Optional "terse:feed/" prefix */
    static const char pfx[] = "terse:feed/";
    if (len >= 11 && memcmp(in, pfx, 11) == 0) {
        in += 11;
        len -= 11;
    }
    if (len < 64)
        return 0;
    for (uint8_t i = 0; i < 32; i++) {
        uint8_t hi = hex_val((uint8_t)in[i * 2]);
        uint8_t lo = hex_val((uint8_t)in[i * 2 + 1]);
        if (hi > 15 || lo > 15)
            return 0;
        key[i] = (uint8_t)((hi << 4) | lo);
    }
    in += 64;
    len -= 64;
    *hints_len = 0;
    if (len == 0)
        return 1;
    if (in[0] != '@' || len - 1 == 0 || len - 1 > CONTENT_MAX_HINTS)
        return 0;
    in++;
    len--;
    memcpy(hints, in, len);
    hints[len] = 0;
    *hints_len = len;
    return 1;
}

/* --- Status helper --- */

static void set_status(rc_store *s, uint8_t err, const char *msg)
{
    rc_sb sb;
    rc_sb_init(&sb, s->status, sizeof(s->status));
    rc_sb_s(&sb, msg);
    s->status_err = err;
}

/* --- Indexing helpers --- */

static uint16_t index_tl_records(const uint8_t *buf, uint32_t len, uint16_t *at, uint16_t max)
{
    uint32_t i = 0;
    uint16_t n = 0;
    while (i < len && n < max) {
        uint8_t rl = buf[i];
        if (rl < RC_R_TITLE || i + rl > len)
            break;
        at[n++] = (uint16_t)i;
        i += rl;
    }
    return n;
}

static uint16_t index_name_records(const uint8_t *buf, uint32_t len, uint16_t *at, uint16_t max)
{
    uint32_t i = 0;
    uint16_t n = 0;
    while (i < len && n < max) {
        uint8_t rl = buf[i];
        if (rl < 34 || i + rl > len)
            break;
        at[n++] = (uint16_t)i;
        i += rl;
    }
    return n;
}

/* --- Store lifecycle --- */

void rc_init(rc_store *s)
{
    memset(s, 0, sizeof(*s));
    rc_refresh_all(s);
}

void rc_refresh_all(rc_store *s)
{
    if (!s->pend_tl) {
        if (content_feed(&s->req_tl, CONTENT_TIMELINE, 0, sizeof(s->tl_buf), s->tl_buf)) {
            s->pend_tl = 1;
            s->tl_loading = 1;
        }
    }
    if (!s->pend_sub) {
        if (content_feed(&s->req_sub, CONTENT_SUBSCRIPTIONS, 0, sizeof(s->sub_buf), s->sub_buf)) {
            s->pend_sub = 1;
            s->sub_loading = 1;
        }
    }
    if (!s->pend_nm) {
        if (content_names(&s->req_nm, 0, sizeof(s->nm_buf), s->nm_buf))
            s->pend_nm = 1;
    }
    if (!s->pend_id) {
        if (content_identity_hints(&s->req_id, s->own_hints, CONTENT_MAX_HINTS))
            s->pend_id = 1;
    }
}

/* Case-insensitive ASCII substring match */
static uint8_t contains_ci(const uint8_t *hay, uint32_t hlen, const char *needle, uint8_t nlen)
{
    if (!nlen) return 1;
    if (nlen > hlen) return 0;
    for (uint32_t i = 0; i + nlen <= hlen; i++) {
        uint8_t ok = 1;
        for (uint8_t j = 0; j < nlen; j++) {
            uint8_t a = hay[i + j], b = (uint8_t)needle[j];
            if ((uint8_t)(a - 'A') < 26) a += 32;
            if ((uint8_t)(b - 'A') < 26) b += 32;
            if (a != b) { ok = 0; break; }
        }
        if (ok) return 1;
    }
    return 0;
}

static void run_local_filter(rc_store *s)
{
    s->local_n = 0;
    if (!s->query_len)
        return;
    for (uint16_t i = 0; i < s->tl_n; i++) {
        const uint8_t *r = s->tl_buf + s->tl_at[i];
        uint8_t tlen;
        const uint8_t *title = rc_rec_title(r, &tlen);
        if (contains_ci(title, tlen, s->query, s->query_len))
            s->local_hits[s->local_n++] = i;
    }
}

uint8_t rc_poll(rc_store *s)
{
    uint8_t chg = 0;

    if (s->pend_tl && s->req_tl.status != STATUS_PENDING) {
        s->pend_tl = 0;
        s->tl_loading = 0;
        if (s->req_tl.status == STATUS_DONE) {
            s->tl_n = index_tl_records(s->tl_buf, s->req_tl.length, s->tl_at, RC_MAX_RECORDS);
            s->tl_total = s->req_tl.size;
            if (s->query_len) run_local_filter(s);
            chg |= RC_CHG_TIMELINE;
        }
    }
    if (s->pend_sub && s->req_sub.status != STATUS_PENDING) {
        s->pend_sub = 0;
        s->sub_loading = 0;
        if (s->req_sub.status == STATUS_DONE) {
            s->sub_n = (uint16_t)(s->req_sub.length / 36);
            if (s->sub_n > RC_MAX_SUBS) s->sub_n = RC_MAX_SUBS;
            chg |= RC_CHG_FEEDS;
        }
    }
    if (s->pend_nm && s->req_nm.status != STATUS_PENDING) {
        s->pend_nm = 0;
        if (s->req_nm.status == STATUS_DONE) {
            s->nm_n = index_name_records(s->nm_buf, s->req_nm.length, s->nm_at, RC_MAX_NAMES);
            chg |= RC_CHG_TIMELINE | RC_CHG_FEEDS;
        }
    }
    if (s->pend_id && s->req_id.status != STATUS_PENDING) {
        s->pend_id = 0;
        if (s->req_id.status == STATUS_DONE) {
            s->has_id = 1;
            memcpy(s->own_key, s->req_id.id, 32);
            s->own_hints_len = (uint8_t)(s->req_id.length > CONTENT_MAX_HINTS ? CONTENT_MAX_HINTS : s->req_id.length);
            s->own_hints[s->own_hints_len] = 0;
            chg |= RC_CHG_FEEDS;
        }
    }
    if (s->pend_art && s->req_art.status != STATUS_PENDING) {
        s->pend_art = 0;
        if (s->req_art.status == STATUS_DONE) {
            uint32_t got = s->req_art.length;
            s->art_total_size = s->req_art.size;
            /* Check for TERS / TDOC magic on first chunk */
            if (s->art_len == 0 && got >= 4 &&
                ((memcmp(s->art_buf, "TERS", 4) == 0) || (memcmp(s->art_buf, "TDOC", 4) == 0))) {
                rc_hand_blob_to_shell(s, s->cur_art.blob);
                s->art_state = 4;
                chg |= RC_CHG_ARTICLE | RC_CHG_STATUS;
            } else {
                s->art_len += got;
                uint32_t target = s->art_total_size < RC_ART_CAP ? s->art_total_size : RC_ART_CAP;
                if (s->art_len < target && got > 0) {
                    uint32_t want = target - s->art_len;
                    if (want > 16384u) want = 16384u;
                    if (content_get(&s->req_art, s->cur_art.blob, s->art_len, want, s->art_buf + s->art_len))
                        s->pend_art = 1;
                    else
                        s->art_state = 2;
                } else {
                    s->art_state = 2;
                }
                chg |= RC_CHG_ARTICLE;
            }
        } else {
            s->art_state = 3;
            rc_sb sb;
            rc_sb_init(&sb, s->art_err, sizeof(s->art_err));
            rc_sb_s(&sb, s->req_art.status == STATUS_NOT_FOUND ? "Article not found on your relays." : "Could not load article.");
            chg |= RC_CHG_ARTICLE;
        }
    }
    if (s->pend_rp && s->req_rp.status != STATUS_PENDING) {
        s->pend_rp = 0;
        /* For an article no longer shown: the one shown is asked for next. */
        if (memcmp(s->req_rp.id, s->cur_art.blob, 32)) {
            s->rp_want = 1;
        } else if (s->req_rp.status == STATUS_DONE) {
            uint32_t at = s->rp_used, end = s->rp_used + s->req_rp.length;
            while (at < end && s->rp_n < RC_RP_MAX) {
                s->rp_at[s->rp_n++] = (uint16_t)at;
                at += 1u + s->rp_buf[at];
            }
            s->rp_used = (uint16_t)at;
            s->rp_more = content_replies_has_more(&s->req_rp) && s->rp_n < RC_RP_MAX && RC_RP_CAP - s->rp_used >= 232;
            s->rp_state = 2;
        } else if (s->rp_page) {
            s->rp_more = 0;
            s->rp_state = 2;
        } else {
            s->rp_state = s->req_rp.status == STATUS_REFUSED ? 4 : 3;
        }
        chg |= RC_CHG_ARTICLE;
    }
    if (s->pend_ir && s->req_ir.status != STATUS_PENDING) {
        s->pend_ir = 0;
        if (memcmp(s->req_ir.id, s->cur_art.reply_to, 32))
            s->ir_want = s->cur_art.is_reply;
        else
            s->ir_found = s->req_ir.status == STATUS_DONE && s->req_ir.length > RC_R_TITLE;
        chg |= RC_CHG_ARTICLE;
    }
    rc_replies_issue(s);
    if (s->pend_sf && s->req_sf.status != STATUS_PENDING) {
        s->pend_sf = 0;
        s->sf_loading = 0;
        if (s->req_sf.status == STATUS_DONE) {
            s->sf_n = index_tl_records(s->sf_buf, s->req_sf.length, s->sf_at, RC_MAX_FIND);
            s->sf_has_more = content_find_has_more(&s->req_sf);
        }
        chg |= RC_CHG_SEARCH;
    }
    if (s->pend_se && s->req_se.status != STATUS_PENDING) {
        s->pend_se = 0;
        s->se_loading = 0;
        if (s->req_se.status == STATUS_DONE) {
            s->se_n = index_tl_records(s->se_buf, s->req_se.length, s->se_at, RC_MAX_FIND);
            s->se_has_more = content_find_has_more(&s->req_se);
        }
        chg |= RC_CHG_SEARCH;
    }
    if (s->pend_mut && s->req_mut.status != STATUS_PENDING) {
        s->pend_mut = 0;
        uint8_t st = s->req_mut.status;
        if (st == STATUS_DONE) {
            if (s->mut_kind == 5) {
                /* Put done -> now publish */
                memcpy(s->pub_blob, s->req_mut.id, 32);
                s->mut_kind = 6;
                const char *t = s->pub_title_len ? s->pub_title : "Soft Reader Article";
                uint8_t tl = s->pub_title_len ? s->pub_title_len : 19;
                /* A reply: its reply-to follows the title (SPEC §content.feeds). */
                if (s->pub_is_reply ? content_publish_reply(&s->req_mut, s->pub_blob, s->pub_title, s->pub_title_len)
                                    : content_publish(&s->req_mut, s->pub_blob, t, tl))
                    s->pend_mut = 1;
                return chg;
            }
            const char *ok_msg = "Done";
            if (s->mut_kind == 1) ok_msg = "Subscribed to feed";
            else if (s->mut_kind == 2) ok_msg = "Unsubscribed from feed";
            else if (s->mut_kind == 3) ok_msg = "Nickname updated";
            else if (s->mut_kind == 4) ok_msg = "Public profile published";
            else if (s->mut_kind == 6) ok_msg = s->pub_is_reply ? "Reply published" : "Article published";
            set_status(s, 0, ok_msg);
            rc_refresh_all(s);
        } else if (st == STATUS_REFUSED) {
            set_status(s, 0, "Cancelled");
        } else {
            set_status(s, 1, "Request failed");
        }
        chg |= RC_CHG_STATUS | RC_CHG_FEEDS | RC_CHG_TIMELINE;
    }
    return chg;
}

/* --- Names & subscriptions --- */

const uint8_t *rc_feed_name(const rc_store *s, const uint8_t *key, uint8_t *len, uint8_t *is_nick)
{
    if (is_nick) *is_nick = 0;
    for (uint16_t i = 0; i < s->nm_n; i++) {
        const uint8_t *r = s->nm_buf + s->nm_at[i];
        if (memcmp(r + 2, key, 32) == 0) {
            *len = (uint8_t)(r[0] - 33);
            if (is_nick) *is_nick = r[1] & NAME_NICKNAME;
            return r + 34;
        }
    }
    for (uint16_t i = 0; i < s->sf_n; i++) {
        const uint8_t *r = s->sf_buf + s->sf_at[i];
        if (memcmp(r + RC_R_FEED, key, 32) == 0) {
            *len = r[RC_R_N];
            return r + RC_R_TITLE;
        }
    }
    *len = 0;
    return 0;
}

void rc_sb_feed(rc_sb *sb, const rc_store *s, const uint8_t *key)
{
    uint8_t n = 0, nick = 0;
    const uint8_t *name = rc_feed_name(s, key, &n, &nick);
    if (n) {
        rc_sb_clean_line(sb, name, n);
        rc_sb_s(sb, " (");
        rc_sb_short_key(sb, key);
        rc_sb_s(sb, ")");
    } else {
        rc_sb_short_key(sb, key);
    }
}

uint8_t rc_is_subscribed(const rc_store *s, const uint8_t *key)
{
    for (uint16_t i = 0; i < s->sub_n; i++)
        if (memcmp(s->sub_buf + i * 36, key, 32) == 0)
            return 1;
    return 0;
}

/* --- Article loading & back stack --- */

void rc_ref_from_record(rc_article_ref *ref, const uint8_t *r)
{
    memset(ref, 0, sizeof(*ref));
    memcpy(ref->blob, rc_rec_blob(r), 32);
    memcpy(ref->feed, rc_rec_feed(r), 32);
    ref->seq = rc_rec_seq(r);
    ref->time = rc_rec_time(r);
    ref->size = rc_rec_size(r);
    ref->has_meta = 1;
    memcpy(ref->reply_to, r + RC_R_REPLY, 32);
    for (uint8_t k = 0; k < 32; k++)
        ref->is_reply |= ref->reply_to[k];
    ref->is_reply = ref->is_reply != 0 && r[RC_R_KIND] == ENTRY_ARTICLE;
    uint8_t tlen;
    const uint8_t *tp = rc_rec_title(r, &tlen);
    rc_sb sb;
    rc_sb_init(&sb, ref->title, sizeof(ref->title));
    rc_sb_clean_line(&sb, tp, tlen);
}

/* --- Replies (NETWORK 4.10) --- */

uint8_t rc_followed(const rc_store *s, const uint8_t *key)
{
    return rc_is_subscribed(s, key) || (s->has_id && memcmp(s->own_key, key, 32) == 0);
}

void rc_replies_issue(rc_store *s)
{
    if (s->rp_want && !s->pend_rp) {
        uint8_t h;
        if (s->rp_page) {
            uint32_t room = RC_RP_CAP - s->rp_used;
            s->req_rp.addr = (uint32_t)(s->rp_buf + s->rp_used);
            s->req_rp.length = room < 4096u ? room : 4096u;
            h = (uint8_t)content_submit(&s->req_rp);
        } else {
            h = (uint8_t)content_replies(&s->req_rp, s->cur_art.blob, s->rp_buf, 4096u);
        }
        if (h) {
            s->pend_rp = 1;
            s->rp_want = 0;
        }
    }
    if (s->ir_want && !s->pend_ir && content_article(&s->req_ir, s->cur_art.reply_to, s->ir_buf, sizeof(s->ir_buf))) {
        s->pend_ir = 1;
        s->ir_want = 0;
    }
}

void rc_replies_more(rc_store *s)
{
    if (s->rp_more && !s->pend_rp && !s->rp_want) {
        s->rp_page = 1;
        s->rp_want = 1;
        s->rp_state = 1;
        rc_replies_issue(s);
    }
}

void rc_replies_toggle_others(rc_store *s)
{
    s->rp_others = !s->rp_others;
}

void rc_open_article(rc_store *s, const rc_article_ref *ref, uint8_t push_back, int32_t prev_scroll)
{
    if (push_back && s->art_state != 0) {
        if (s->back_n == RC_BACK_DEPTH) {
            for (uint8_t i = 1; i < RC_BACK_DEPTH; i++)
                s->back[i - 1] = s->back[i];
            s->back_n--;
        }
        s->back[s->back_n] = s->cur_art;
        s->back[s->back_n].scroll = prev_scroll;
        s->back_n++;
    }
    s->cur_art = *ref;
    s->art_len = 0;
    s->art_total_size = ref->size;
    s->link_n = 0;
    s->art_state = 1;
    /* Its replies, and the article it replies to (asked once the
     * requests in hand, if any, are in). */
    s->rp_state = 1;
    s->rp_want = 1;
    s->rp_n = s->rp_more = s->rp_others = s->rp_page = 0;
    s->rp_used = 0;
    s->ir_found = 0;
    s->ir_want = ref->is_reply;
    rc_replies_issue(s);
    if (content_get(&s->req_art, s->cur_art.blob, 0, 16384u, s->art_buf))
        s->pend_art = 1;
    else {
        s->art_state = 3;
        rc_sb sb;
        rc_sb_init(&sb, s->art_err, sizeof(s->art_err));
        rc_sb_s(&sb, "Busy: could not start article fetch.");
    }
}

void rc_open_blob_id(rc_store *s, const uint8_t blob[32], const char *fallback_title, uint8_t push_back, int32_t prev_scroll)
{
    rc_article_ref ref;
    memset(&ref, 0, sizeof(ref));
    memcpy(ref.blob, blob, 32);

    /* Look up metadata in timeline if present */
    for (uint16_t i = 0; i < s->tl_n; i++) {
        const uint8_t *r = s->tl_buf + s->tl_at[i];
        if (memcmp(rc_rec_blob(r), blob, 32) == 0) {
            rc_ref_from_record(&ref, r);
            rc_open_article(s, &ref, push_back, prev_scroll);
            return;
        }
    }
    rc_sb sb;
    rc_sb_init(&sb, ref.title, sizeof(ref.title));
    if (fallback_title && fallback_title[0])
        rc_sb_s(&sb, fallback_title);
    else
        rc_sb_short_key(&sb, blob);
    rc_open_article(s, &ref, push_back, prev_scroll);
}

uint8_t rc_pop_back(rc_store *s, int32_t *out_scroll)
{
    if (!s->back_n)
        return 0;
    rc_article_ref prev = s->back[--s->back_n];
    *out_scroll = prev.scroll;
    rc_open_article(s, &prev, 0, 0);
    return 1;
}

/* --- Shell handoff --- */

uint8_t rc_hand_blob_to_shell(rc_store *s, const uint8_t blob[32])
{
    uint8_t req[33];
    req[0] = OPEN_BLOB;
    memcpy(req + 1, blob, 32);
    if (terse_open(req)) {
        set_status(s, 0, "Asked the shell to open it");
        return 1;
    }
    set_status(s, 1, "This needs the shell");
    return 0;
}

uint8_t rc_hand_program_to_shell(rc_store *s, const uint8_t key[32], const uint8_t *name, uint8_t name_len)
{
    uint8_t req[82];
    if (name_len == 0 || name_len > 48)
        return 0;
    req[0] = OPEN_PROGRAM;
    memcpy(req + 1, key, 32);
    req[33] = name_len;
    memcpy(req + 34, name, name_len);
    if (terse_open(req)) {
        set_status(s, 0, "Asked the shell to open program");
        return 1;
    }
    set_status(s, 1, "This needs the shell");
    return 0;
}

/* --- Search --- */

void rc_search_start(rc_store *s, const char *q, uint8_t qlen)
{
    if (qlen > 48) qlen = 48;
    memcpy(s->query, q, qlen);
    s->query[qlen] = 0;
    s->query_len = qlen;
    s->sf_n = 0; s->sf_has_more = 0;
    s->se_n = 0; s->se_has_more = 0;
    run_local_filter(s);
    if (!qlen)
        return;
    if (!s->pend_sf && content_find(&s->req_sf, FIND_FEEDS, s->query, qlen, s->sf_buf, sizeof(s->sf_buf))) {
        s->pend_sf = 1;
        s->sf_loading = 1;
    }
    if (!s->pend_se && content_find(&s->req_se, FIND_ENTRIES, s->query, qlen, s->se_buf, sizeof(s->se_buf))) {
        s->pend_se = 1;
        s->se_loading = 1;
    }
}

void rc_search_more_feeds(rc_store *s)
{
    if (!s->pend_sf && s->sf_has_more && content_find_more(&s->req_sf, FIND_FEEDS, s->sf_buf, sizeof(s->sf_buf))) {
        s->pend_sf = 1;
        s->sf_loading = 1;
    }
}

void rc_search_more_entries(rc_store *s)
{
    if (!s->pend_se && s->se_has_more && content_find_more(&s->req_se, FIND_ENTRIES, s->se_buf, sizeof(s->se_buf))) {
        s->pend_se = 1;
        s->se_loading = 1;
    }
}

/* --- Mutations --- */

void rc_subscribe(rc_store *s, const uint8_t key[32], const char *hints, uint32_t hints_len)
{
    if (s->pend_mut) { set_status(s, 1, "Another request is pending"); return; }
    s->mut_kind = 1;
    if (content_subscribe(&s->req_mut, key, hints, hints_len))
        s->pend_mut = 1;
    else
        set_status(s, 1, "Invalid feed address or hints");
}

void rc_unsubscribe(rc_store *s, const uint8_t key[32])
{
    if (s->pend_mut) { set_status(s, 1, "Another request is pending"); return; }
    s->mut_kind = 2;
    if (content_follow(&s->req_mut, CONTENT_UNSUBSCRIBE, key))
        s->pend_mut = 1;
    else
        set_status(s, 1, "Could not unsubscribe");
}

void rc_set_nickname(rc_store *s, const uint8_t key[32], const char *nick, uint32_t len)
{
    if (s->pend_mut) { set_status(s, 1, "Another request is pending"); return; }
    if (len > 0 && !rc_valid_name((const uint8_t *)nick, len)) {
        set_status(s, 1, "Invalid nickname");
        return;
    }
    s->mut_kind = 3;
    if (content_set_nickname(&s->req_mut, key, nick, len))
        s->pend_mut = 1;
    else
        set_status(s, 1, "Could not set nickname");
}

void rc_set_profile(rc_store *s, const char *name, uint32_t len, uint8_t listed)
{
    if (s->pend_mut) { set_status(s, 1, "Another request is pending"); return; }
    if (!rc_valid_name((const uint8_t *)name, len)) {
        set_status(s, 1, "Name must be 1-48 chars, no edge spaces");
        return;
    }
    s->mut_kind = 4;
    if (content_set_profile(&s->req_mut, name, len, listed))
        s->pend_mut = 1;
    else
        set_status(s, 1, "Could not publish profile");
}

void rc_publish_test(rc_store *s)
{
    static const char title[] = "Soft Reader Test Article";
    static const char sample[] =
        "This test article was published from Terse's Soft-UI Reader.\n\n"
        "- Clean tactile light theme\n"
        "- Moulded 3D SDF rounded surfaces\n"
        "- Shared `reader_core` engine\n";
    rc_publish_article(s, title, sizeof(title) - 1, sample, sizeof(sample) - 1);
}

void rc_publish_article(rc_store *s, const char *title, uint8_t title_len,
                        const char *body, uint32_t body_len)
{
    if (s->pend_mut) { set_status(s, 1, "Another request is pending"); return; }
    if (title_len == 0) { set_status(s, 1, "Title cannot be empty"); return; }
    if (title_len > 120) title_len = 120;
    memcpy(s->pub_title, title, title_len);
    s->pub_title[title_len] = 0;
    s->pub_title_len = title_len;
    s->pub_is_reply = 0;

    static char md[2048];
    uint32_t n = 0;
    if (body_len == 0 || body[0] != '#') {
        md[n++] = '#'; md[n++] = ' ';
        for (uint8_t i = 0; i < title_len && n + 4 < sizeof(md); i++) md[n++] = title[i];
        md[n++] = '\n'; md[n++] = '\n';
    }
    for (uint32_t i = 0; i < body_len && n + 2 < sizeof(md); i++) md[n++] = body[i];
    if (n == 0 || md[n - 1] != '\n') md[n++] = '\n';

    s->mut_kind = 5;
    if (content_put(&s->req_mut, md, n))
        s->pend_mut = 1;
    else
        set_status(s, 1, "Could not store article");
}

void rc_publish_reply(rc_store *s, const char *title, uint8_t title_len,
                      const char *body, uint32_t body_len, const uint8_t reply_to[32])
{
    rc_publish_article(s, title, title_len, body, body_len);
    if (s->mut_kind == 5 && s->pend_mut) {
        memcpy(s->pub_title + s->pub_title_len, reply_to, 32);
        s->pub_is_reply = 1;
    }
}

/* --- Themeable ARTICLE.md -> Device 7 Page Compiler --- */

static void doc_rgb(const uint8_t c[3]) { doc_colour(c[0], c[1], c[2]); }
static void doc_str(const char *s)
{
    uint32_t n = 0;
    while (s[n]) n++;
    if (n) doc_text(s, n);
}

static uint8_t parse_hex64(const uint8_t *p, uint32_t rem, uint8_t out[32])
{
    if (rem < 64) return 0;
    for (uint8_t i = 0; i < 32; i++) {
        uint8_t a = hex_val(p[i * 2]), b = hex_val(p[i * 2 + 1]);
        if (a > 15 || b > 15) return 0;
        out[i] = (uint8_t)((a << 4) | b);
    }
    if (rem > 64 && is_alnum(p[64])) return 0;
    return 1;
}

/* Try parsing a terse: target starting at p (length rem). Returns bytes consumed, 0 if not a link. */
static uint32_t parse_terse_target(const uint8_t *p, uint32_t rem, rc_link *out)
{
    if (rem < 6 + 64 || memcmp(p, "terse:", 6) != 0)
        return 0;
    if (rem >= 11 + 64 && memcmp(p + 6, "feed/", 5) == 0 && parse_hex64(p + 11, rem - 11, out->id)) {
        out->kind = RC_LINK_FEED;
        out->extra_len = 0;
        uint32_t used = 11 + 64;
        if (used < rem && p[used] == '@') {
            uint32_t h0 = used + 1, k = h0;
            while (k < rem && (is_alnum(p[k]) || p[k] == '.' || p[k] == '-' || p[k] == ':' || p[k] == ',' || p[k] == '[' || p[k] == ']'))
                k++;
            while (k > h0 && (p[k - 1] == '.' || p[k - 1] == ',' || p[k - 1] == ':'))
                k--;
            uint32_t hl = k - h0;
            if (hl > 0 && hl <= sizeof(out->extra)) {
                memcpy(out->extra, p + h0, hl);
                out->extra_len = (uint8_t)hl;
                used = k;
            }
        }
        return used;
    }
    if (rem >= 14 + 64 && memcmp(p + 6, "program/", 8) == 0 && parse_hex64(p + 14, rem - 14, out->id)) {
        uint32_t pos = 14 + 64;
        if (pos < rem && p[pos] == '/') {
            pos++;
            uint32_t k = pos, olen = 0;
            while (k < rem && olen < 48) {
                if (p[k] == '%' && k + 2 < rem && hex_val(p[k + 1]) < 16 && hex_val(p[k + 2]) < 16) {
                    out->extra[olen++] = (uint8_t)((hex_val(p[k + 1]) << 4) | hex_val(p[k + 2]));
                    k += 3;
                } else if (is_alnum(p[k]) || p[k] == '-' || p[k] == '.' || p[k] == '_' || p[k] == '~') {
                    out->extra[olen++] = p[k++];
                } else {
                    break;
                }
            }
            if (olen > 0 && rc_valid_name(out->extra, olen)) {
                out->kind = RC_LINK_PROGRAM;
                out->extra_len = (uint8_t)olen;
                return k;
            }
        }
    }
    if (parse_hex64(p + 6, rem - 6, out->id)) {
        out->kind = RC_LINK_BLOB;
        out->extra_len = 0;
        return 6 + 64;
    }
    return 0;
}

/* Emit inline text with backtick code spans and terse: links */
static void emit_inline(rc_store *s, const uint8_t *p, uint32_t n, const rc_article_theme *th,
                        uint8_t base_face, uint8_t base_flags, uint8_t base_size, const uint8_t base_col[3],
                        uint16_t active_link)
{
    uint32_t i = 0, run = 0;
    while (i < n && !doc_overflow) {
        /* Inline code span: `...` */
        if (p[i] == '`') {
            uint32_t j = i + 1;
            while (j < n && j - i <= 200 && p[j] != '`' && p[j] != '\n')
                j++;
            if (j < n && p[j] == '`' && j > i + 1) {
                if (i > run) doc_text(p + run, i - run);
                doc_font(DOC_MONO, 0);
                doc_size(base_size > 1 ? base_size - 1 : base_size);
                doc_rgb(th->code);
                doc_text(p + i + 1, j - i - 1);
                doc_font(base_face, base_flags);
                doc_size(base_size);
                doc_rgb(base_col);
                i = j + 1;
                run = i;
                continue;
            }
        }
        /* Markdown link: [label](terse:...) */
        if (p[i] == '[') {
            uint32_t close = i + 1;
            while (close < n && p[close] != ']' && p[close] != '\n') close++;
            if (close + 2 < n && p[close] == ']' && p[close + 1] == '(') {
                rc_link lk;
                uint32_t tlen = parse_terse_target(p + close + 2, n - (close + 2), &lk);
                if (tlen && close + 2 + tlen < n && p[close + 2 + tlen] == ')') {
                    if (i > run) doc_text(p + run, i - run);
                    uint16_t aid = 0;
                    if (s->link_n < RC_MAX_LINKS) {
                        s->links[s->link_n++] = lk;
                        aid = s->link_n;
                    }
                    if (aid) doc_anchor(aid);
                    doc_rgb(aid && aid == active_link ? th->link_active : th->link);
                    doc_text(p + i + 1, close - i - 1);
                    if (aid) doc_anchor(0);
                    doc_rgb(base_col);
                    i = close + 2 + tlen + 1;
                    run = i;
                    continue;
                }
            }
        }
        /* Bare terse: link */
        if (p[i] == 't' && i + 70 <= n && memcmp(p + i, "terse:", 6) == 0) {
            rc_link lk;
            uint32_t tlen = parse_terse_target(p + i, n - i, &lk);
            if (tlen) {
                if (i > run) doc_text(p + run, i - run);
                uint16_t aid = 0;
                if (s->link_n < RC_MAX_LINKS) {
                    s->links[s->link_n++] = lk;
                    aid = s->link_n;
                }
                char disp[96];
                rc_sb sb;
                rc_sb_init(&sb, disp, sizeof(disp));
                rc_sb_s(&sb, lk.kind == RC_LINK_FEED ? "terse:feed/" : lk.kind == RC_LINK_PROGRAM ? "terse:program/" : "terse:");
                rc_sb_short_key(&sb, lk.id);
                if (lk.kind == RC_LINK_PROGRAM && lk.extra_len) {
                    rc_sb_s(&sb, "/");
                    rc_sb_bytes(&sb, lk.extra, lk.extra_len);
                }
                if (aid) doc_anchor(aid);
                doc_rgb(aid && aid == active_link ? th->link_active : th->link);
                doc_text(disp, sb.len);
                if (aid) doc_anchor(0);
                doc_rgb(base_col);
                i += tlen;
                run = i;
                continue;
            }
        }
        i++;
    }
    if (i > run && !doc_overflow)
        doc_text(p + run, i - run);
}

/* A link the core adds (kind, extra[0]) around `text`. */
static void core_link(rc_store *s, uint8_t kind, uint8_t index, const char *text, uint32_t n,
                      const rc_article_theme *th, uint16_t active_link, const uint8_t *after)
{
    uint16_t aid = 0;
    if (s->link_n < RC_MAX_LINKS) {
        memset(&s->links[s->link_n], 0, sizeof(rc_link));
        s->links[s->link_n].kind = kind;
        s->links[s->link_n].extra[0] = index;
        aid = ++s->link_n;
    }
    if (aid) doc_anchor(aid);
    doc_rgb(aid && aid == active_link ? th->link_active : th->link);
    doc_text(text, n);
    if (aid) doc_anchor(0);
    doc_rgb(after);
}

/* The replies of followed feeds (mine) or the others': each its title, a
 * link, then its feed and date. */
static void replies_list(rc_store *s, uint8_t mine, const rc_article_theme *th, uint16_t active_link)
{
    for (uint8_t i = 0; i < s->rp_n && !doc_overflow; i++) {
        const uint8_t *r = s->rp_buf + s->rp_at[i];
        if (rc_followed(s, rc_rec_feed(r)) != mine)
            continue;
        char line[200];
        rc_sb sb;
        uint8_t tlen;
        const uint8_t *tp = rc_rec_title(r, &tlen);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_clean_line(&sb, tp, tlen);
        if (!sb.len) rc_sb_s(&sb, "Untitled");
        doc_paragraph(DOC_START, 10, 8, 0);
        doc_font(DOC_SANS, 0);
        doc_size(14);
        core_link(s, RC_LINK_REPLY, i, line, sb.len, th, active_link, th->meta);
        rc_sb_init(&sb, line, sizeof(line));
        rc_sb_s(&sb, "\n");
        rc_sb_feed(&sb, s, rc_rec_feed(r));
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_date(&sb, rc_rec_time(r));
        doc_size(12);
        doc_text(line, sb.len);
    }
}

/* Under the article: "Replies (n)", those of followed feeds, "From others
 * (m)" (shown on request: anyone can reply to anything), "More replies". */
static void replies_section(rc_store *s, const rc_article_theme *th, uint16_t active_link)
{
    uint8_t mine = 0;
    char line[64];
    rc_sb sb;
    for (uint8_t i = 0; i < s->rp_n; i++)
        mine += rc_followed(s, rc_rec_feed(s->rp_buf + s->rp_at[i]));
    doc_paragraph(DOC_START, 0, 18, 0);
    doc_rgb(th->rule);
    doc_rule();
    doc_paragraph(DOC_START, 0, 8, 0);
    doc_font(DOC_SANS, DOC_BOLD);
    doc_size(16);
    doc_rgb(th->heading);
    rc_sb_init(&sb, line, sizeof(line));
    rc_sb_s(&sb, "Replies");
    if (s->rp_n || s->rp_state == 2) {
        rc_sb_s(&sb, " (");
        rc_sb_u32(&sb, s->rp_n);
        rc_sb_s(&sb, s->rp_more ? "+)" : ")");
    }
    doc_text(line, sb.len);
    doc_font(DOC_SANS, 0);
    doc_size(12);
    doc_rgb(th->meta);
    if (!s->rp_n && s->rp_state != 2) {
        doc_paragraph(DOC_START, 0, 6, 0);
        doc_str(s->rp_state == 1   ? "Asking your relays\xE2\x80\xA6"
                                   : "No relay answered (or this host does not ask them).");
    } else {
        if (!mine) {
            doc_paragraph(DOC_START, 0, 6, 0);
            doc_str(s->rp_n ? "None from the feeds you follow." : "None yet.");
        }
        replies_list(s, 1, th, active_link);
        if (s->rp_n > mine) {
            doc_paragraph(DOC_START, 0, 12, 0);
            doc_size(14);
            rc_sb_init(&sb, line, sizeof(line));
            rc_sb_s(&sb, "From others (");
            rc_sb_u32(&sb, s->rp_n - mine);
            rc_sb_s(&sb, ")");
            core_link(s, RC_LINK_OTHERS, 0, line, sb.len, th, active_link, th->meta);
            doc_size(12);
            doc_str(s->rp_others ? "  \xC2\xB7  O hides them" : "  \xC2\xB7  feeds you do not follow: O shows them");
            if (s->rp_others)
                replies_list(s, 0, th, active_link);
        }
        if (s->rp_state == 1 || s->rp_more) {
            doc_paragraph(DOC_START, 0, 10, 0);
            doc_size(12);
            if (s->rp_state == 1)
                doc_str("Asking your relays for more\xE2\x80\xA6");
            else
                core_link(s, RC_LINK_MORE, 0, "More replies", 12, th, active_link, th->meta);
        }
    }
    doc_paragraph(DOC_START, 0, 12, 0);
    doc_size(12);
    doc_str("R: write a reply");
}

uint32_t rc_compile_article(rc_store *s, uint8_t *doc_buf, uint32_t doc_cap,
                            const rc_article_theme *th, uint16_t active_link)
{
    s->link_n = 0;
    doc_begin(doc_buf, doc_cap);

    /* Title */
    doc_paragraph(DOC_START, 0, 6, 0);
    doc_font(DOC_SANS, DOC_BOLD);
    doc_size(24);
    doc_rgb(th->title);
    doc_str(s->cur_art.title[0] ? s->cur_art.title : "Article");

    /* Metadata line */
    if (s->cur_art.has_meta) {
        char meta[192];
        rc_sb sb;
        rc_sb_init(&sb, meta, sizeof(meta));
        rc_sb_feed(&sb, s, s->cur_art.feed);
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_date(&sb, s->cur_art.time);
        rc_sb_s(&sb, "  \xC2\xB7  ");
        rc_sb_size(&sb, s->cur_art.size);
        doc_paragraph(DOC_START, 0, 5, 0);
        doc_font(DOC_SANS, 0);
        doc_size(12);
        doc_rgb(th->meta);
        doc_text(meta, sb.len);
    }

    /* NETWORK 4.10: what it replies to, a link to it. */
    if (s->cur_art.is_reply) {
        char line[200];
        rc_sb sb;
        rc_sb_init(&sb, line, sizeof(line));
        if (s->ir_found && memcmp(s->ir_buf + RC_R_BLOB, s->cur_art.reply_to, 32) == 0) {
            uint8_t tlen;
            const uint8_t *tp = rc_rec_title(s->ir_buf, &tlen);
            rc_sb_s(&sb, "\xE2\x80\x9C");
            rc_sb_clean_line(&sb, tp, tlen);
            rc_sb_s(&sb, "\xE2\x80\x9D by ");
            rc_sb_feed(&sb, s, rc_rec_feed(s->ir_buf));
        } else {
            rc_sb_s(&sb, "terse:");
            rc_sb_short_key(&sb, s->cur_art.reply_to);
        }
        doc_paragraph(DOC_START, 0, 4, 0);
        doc_font(DOC_SANS, 0);
        doc_size(12);
        doc_rgb(th->meta);
        doc_str("In reply to ");
        uint16_t aid = 0;
        if (s->link_n < RC_MAX_LINKS) {
            memset(&s->links[s->link_n], 0, sizeof(rc_link));
            s->links[s->link_n].kind = RC_LINK_BLOB;
            memcpy(s->links[s->link_n].id, s->cur_art.reply_to, 32);
            aid = ++s->link_n;
        }
        if (aid) doc_anchor(aid);
        doc_rgb(aid && aid == active_link ? th->link_active : th->link);
        doc_text(line, sb.len);
        if (aid) doc_anchor(0);
    }

    doc_rgb(th->rule);
    doc_rule();

    if (s->art_state == 1) {
        doc_paragraph(DOC_START, 0, 14, 0);
        doc_font(DOC_SANS, 0);
        doc_size(14);
        doc_rgb(th->meta);
        doc_str("Loading article\xE2\x80\xA6");
        doc_end();
        return doc_length(doc_buf);
    }
    if (s->art_state == 3) {
        doc_paragraph(DOC_START, 0, 14, 0);
        doc_font(DOC_SANS, 0);
        doc_size(14);
        doc_rgb(th->meta);
        doc_str(s->art_err[0] ? s->art_err : "Could not load article.");
        doc_end();
        return doc_length(doc_buf);
    }

    /* Skip UTF-8 BOM if present */
    const uint8_t *a = s->art_buf;
    uint32_t len = s->art_len, pos = 0;
    if (len >= 3 && a[0] == 0xEF && a[1] == 0xBB && a[2] == 0xBF)
        pos = 3;

    uint8_t prev_item = 0;
    while (pos < len && !doc_overflow) {
        /* Skip blank lines */
        while (pos < len && (a[pos] == '\n' || a[pos] == '\r')) pos++;
        if (pos >= len) break;

        /* Find end of current line */
        uint32_t eol = pos;
        while (eol < len && a[eol] != '\n') eol++;
        uint32_t llen = eol - pos;
        if (llen > 0 && a[pos + llen - 1] == '\r') llen--;

        /* Fenced code block ``` */
        if (llen >= 3 && a[pos] == '`' && a[pos + 1] == '`' && a[pos + 2] == '`') {
            pos = eol < len ? eol + 1 : len;
            uint32_t c0 = pos;
            while (pos < len) {
                uint32_t le = pos;
                while (le < len && a[le] != '\n') le++;
                uint32_t ll = le - pos;
                if (ll > 0 && a[pos + ll - 1] == '\r') ll--;
                if (ll >= 3 && a[pos] == '`' && a[pos + 1] == '`' && a[pos + 2] == '`') {
                    uint32_t cend = pos > c0 && a[pos - 1] == '\n' ? pos - 1 : pos;
                    doc_paragraph(DOC_START, 8, 10, DOC_NOWRAP);
                    doc_font(DOC_MONO, 0);
                    doc_size(12);
                    doc_rgb(th->code);
                    if (cend > c0) doc_text(a + c0, cend - c0);
                    pos = le < len ? le + 1 : len;
                    break;
                }
                pos = le < len ? le + 1 : len;
            }
            prev_item = 0;
            continue;
        }

        /* Headings: # and ## */
        if (llen >= 2 && a[pos] == '#' && (a[pos + 1] == ' ' || (a[pos + 1] == '#' && llen >= 3 && a[pos + 2] == ' '))) {
            uint8_t h2 = (a[pos + 1] == '#');
            uint32_t off = h2 ? 3 : 2;
            doc_paragraph(DOC_START, 0, h2 ? 14 : 18, 0);
            doc_font(DOC_SANS, DOC_BOLD);
            doc_size(h2 ? 16 : 20);
            doc_rgb(th->heading);
            emit_inline(s, a + pos + off, llen - off, th, DOC_SANS, DOC_BOLD, h2 ? 16 : 20, th->heading, active_link);
            pos = eol < len ? eol + 1 : len;
            prev_item = 0;
            continue;
        }

        /* Horizontal rule --- */
        if (llen >= 3 && a[pos] == '-' && a[pos + 1] == '-' && a[pos + 2] == '-') {
            doc_rgb(th->rule);
            doc_rule();
            pos = eol < len ? eol + 1 : len;
            prev_item = 0;
            continue;
        }

        /* Bullet list item: "- " or "* " */
        if (llen >= 2 && (a[pos] == '-' || a[pos] == '*') && a[pos + 1] == ' ') {
            doc_paragraph(DOC_START, 10, prev_item ? 4 : 10, 0);
            doc_font(DOC_SANS, 0);
            doc_size(14);
            doc_rgb(th->body);
            doc_str("\xE2\x80\xA2 ");
            emit_inline(s, a + pos + 2, llen - 2, th, DOC_SANS, 0, 14, th->body, active_link);
            pos = eol < len ? eol + 1 : len;
            prev_item = 1;
            continue;
        }

        /* Ordinary paragraph (join consecutive non-blank lines) */
        doc_paragraph(DOC_START, 0, 10, 0);
        doc_font(DOC_SANS, 0);
        doc_size(14);
        doc_rgb(th->body);
        uint8_t first_line = 1;
        while (pos < len && !doc_overflow) {
            uint32_t le = pos;
            while (le < len && a[le] != '\n') le++;
            uint32_t ll = le - pos;
            if (ll > 0 && a[pos + ll - 1] == '\r') ll--;
            if (ll == 0) break;
            if (!first_line && (a[pos] == '#' || (ll >= 2 && (a[pos] == '-' || a[pos] == '*') && a[pos + 1] == ' ') ||
                                (ll >= 3 && a[pos] == '`' && a[pos + 1] == '`' && a[pos + 2] == '`')))
                break;
            if (!first_line) doc_text(" ", 1);
            emit_inline(s, a + pos, ll, th, DOC_SANS, 0, 14, th->body, active_link);
            first_line = 0;
            pos = le < len ? le + 1 : len;
        }
        prev_item = 0;
    }

    replies_section(s, th, active_link);
    doc_end();
    return doc_length(doc_buf);
}
