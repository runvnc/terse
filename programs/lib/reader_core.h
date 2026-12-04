/* reader_core.h: reusable non-UI Tersenet feed/article/search core for Terse
 * readers (RV32IMC, devices 4 & 7).
 *
 * Separates all Tersenet content-device protocol handling, timeline/feed/name
 * storage, feed-address parsing, search (local + relay), and themeable
 * ARTICLE.md -> Device 7 Page compilation from the UI layer. */

#ifndef READER_CORE_H
#define READER_CORE_H

#include <stdint.h>
#include "terse.h"

/* Timeline record offsets (SPEC §content.feeds, NETWORK 4.2). */
#define RC_R_FLAGS  1
#define RC_R_FEED   2
#define RC_R_SEQ   34
#define RC_R_TIME  38
#define RC_R_KIND  42
#define RC_R_SIZE  43
#define RC_R_BLOB  46
#define RC_R_REPLY 78
#define RC_R_N    110
#define RC_R_TITLE 111

#define RC_TL_BUF_LEN   16384u
#define RC_MAX_RECORDS  148
#define RC_SUB_BUF_LEN   8192u
#define RC_MAX_SUBS     227 /* 8192 / 36 */
#define RC_NAME_BUF_LEN  8192u
#define RC_MAX_NAMES    240
#define RC_FIND_BUF_LEN  8192u
#define RC_MAX_FIND      64
#define RC_ART_CAP      49152u
#define RC_DOC_CAP      65536u
#define RC_MAX_LINKS    256
#define RC_BACK_DEPTH    8

/* Link kinds parsed from ARTICLE.md */
#define RC_LINK_BLOB    1
#define RC_LINK_FEED    2
#define RC_LINK_PROGRAM 3
/* Links the core adds under an article (NETWORK 4.10): a reply (extra[0]:
 * its index in rp_at), show or hide the replies of feeds not followed,
 * ask for more replies. The article a reply answers is an RC_LINK_BLOB. */
#define RC_LINK_REPLY   4
#define RC_LINK_OTHERS  5
#define RC_LINK_MORE    6

/* Replies (NETWORK 4.10): their records' room, and how many are kept. */
#define RC_RP_CAP 8192u
#define RC_RP_MAX 32

typedef struct {
    uint8_t kind;
    uint8_t id[32];      /* blob ID or feed key */
    uint8_t extra_len;   /* hints length (feed) or decoded name length (program) */
    uint8_t extra[64];
} rc_link;

/* Theme colours for ARTICLE.md -> Page compilation */
typedef struct {
    uint8_t title[3];
    uint8_t heading[3];
    uint8_t body[3];
    uint8_t meta[3];
    uint8_t code[3];
    uint8_t link[3];
    uint8_t link_active[3];
    uint8_t rule[3];
    uint8_t badge[3];
} rc_article_theme;

/* String builder buffer */
typedef struct {
    char *buf;
    uint32_t cap;
    uint32_t len;
} rc_sb;

void rc_sb_init(rc_sb *sb, char *buf, uint32_t cap);
void rc_sb_s(rc_sb *sb, const char *s);
void rc_sb_bytes(rc_sb *sb, const uint8_t *p, uint32_t n);
void rc_sb_u32(rc_sb *sb, uint32_t v);
void rc_sb_hex(rc_sb *sb, const uint8_t *b, uint8_t n);
void rc_sb_short_key(rc_sb *sb, const uint8_t *k);
void rc_sb_date(rc_sb *sb, uint32_t unix_t);
void rc_sb_size(rc_sb *sb, uint32_t bytes);
void rc_sb_clean_line(rc_sb *sb, const uint8_t *p, uint32_t n);

/* Validation & feed address parsing (NETWORK 4.6, 4.9) */
uint8_t rc_valid_name(const uint8_t *p, uint32_t n);
/* Parses `[terse:feed/]<64 hex>[@hints]` (ignoring surrounding whitespace).
 * Returns 1 on success, filling `key[32]`, `hints` (up to CONTENT_MAX_HINTS), `*hints_len`. */
uint8_t rc_parse_feed_addr(const char *in, uint32_t len, uint8_t key[32], char *hints, uint32_t *hints_len);

/* Record field helpers */
uint32_t rc_get32(const uint8_t *p);
static inline uint32_t rc_rec_size(const uint8_t *r) { return get24(r + RC_R_SIZE); }
static inline uint32_t rc_rec_time(const uint8_t *r) { return rc_get32(r + RC_R_TIME); }
static inline uint32_t rc_rec_seq(const uint8_t *r)  { return rc_get32(r + RC_R_SEQ); }
static inline uint8_t  rc_rec_kind(const uint8_t *r) { return r[RC_R_KIND]; }
static inline uint8_t  rc_rec_local(const uint8_t *r) { return r[RC_R_FLAGS] & TIMELINE_LOCAL; }
static inline const uint8_t *rc_rec_feed(const uint8_t *r) { return r + RC_R_FEED; }
static inline const uint8_t *rc_rec_blob(const uint8_t *r) { return r + RC_R_BLOB; }
static inline const uint8_t *rc_rec_title(const uint8_t *r, uint8_t *len) { *len = r[RC_R_N]; return r + RC_R_TITLE; }

/* Back-stack entry for article navigation */
typedef struct {
    uint8_t blob[32];
    uint8_t feed[32];
    uint32_t seq, time, size;
    char title[124];
    uint8_t has_meta;
    int32_t scroll;
    /* The article it replies to (NETWORK 4.10), if is_reply. */
    uint8_t reply_to[32];
    uint8_t is_reply;
} rc_article_ref;

/* An article reference from a timeline (or search, or replies) record. */
void rc_ref_from_record(rc_article_ref *ref, const uint8_t *rec);

/* Change notification flags returned by rc_poll() */
#define RC_CHG_TIMELINE  0x01
#define RC_CHG_FEEDS     0x02
#define RC_CHG_ARTICLE   0x04
#define RC_CHG_SEARCH    0x08
#define RC_CHG_STATUS    0x10

/* Core store & async request state */
typedef struct {
    /* Timeline */
    uint8_t tl_buf[RC_TL_BUF_LEN];
    uint16_t tl_at[RC_MAX_RECORDS];
    uint16_t tl_n;
    uint32_t tl_total;
    uint8_t tl_loading;

    /* Subscriptions (36-byte records: key[32] + seq[4]) */
    uint8_t sub_buf[RC_SUB_BUF_LEN];
    uint16_t sub_n;
    uint8_t sub_loading;

    /* Names (op 09h) */
    uint8_t nm_buf[RC_NAME_BUF_LEN];
    uint16_t nm_at[RC_MAX_NAMES];
    uint16_t nm_n;

    /* Own identity */
    uint8_t has_id;
    uint8_t own_key[32];
    char own_hints[CONTENT_MAX_HINTS + 1];
    uint8_t own_hints_len;

    /* Current article */
    rc_article_ref cur_art;
    uint8_t art_buf[RC_ART_CAP];
    uint32_t art_len;
    uint32_t art_total_size;
    uint8_t art_state; /* 0=idle, 1=loading, 2=ready, 3=error, 4=handed_to_shell */
    char art_err[64];

    /* Extracted links of current article */
    rc_link links[RC_MAX_LINKS];
    uint16_t link_n;

    /* Back stack */
    rc_article_ref back[RC_BACK_DEPTH];
    uint8_t back_n;

    /* Search state (relay feeds + relay entries + local title filter) */
    char query[52];
    uint8_t query_len;
    uint8_t sf_buf[RC_FIND_BUF_LEN];
    uint16_t sf_at[RC_MAX_FIND];
    uint16_t sf_n;
    uint8_t sf_has_more;
    uint8_t sf_loading;

    uint8_t se_buf[RC_FIND_BUF_LEN];
    uint16_t se_at[RC_MAX_FIND];
    uint16_t se_n;
    uint8_t se_has_more;
    uint8_t se_loading;
    /* How the last find of each scope ended: 0 done (or none yet), 1 no
     * relay answered, 2 refused (NETWORK 4.7). */
    uint8_t sf_err, se_err;

    /* Local matches in timeline buffer (indices into tl_at) */
    uint16_t local_hits[RC_MAX_RECORDS];
    uint16_t local_n;

    /* Replies to the current article (op 17h): state (0 none, 1 asking,
     * 2 done, 3 no relay answered, 4 refused), the records, whether the
     * relays have more, whether the replies of feeds not followed are
     * shown; the entry of the article it replies to (op 18h). */
    uint8_t rp_state, rp_n, rp_more, rp_others, rp_page, rp_want;
    uint8_t rp_buf[RC_RP_CAP];
    uint16_t rp_at[RC_RP_MAX];
    uint16_t rp_used;
    uint8_t ir_found, ir_want;
    uint8_t ir_buf[232];

    /* Status message */
    char status[96];
    uint8_t status_err;

    /* Pending content requests */
    content_req req_tl, req_sub, req_nm, req_id, req_art, req_sf, req_se, req_mut, req_rp, req_ir;
    uint8_t pend_tl, pend_sub, pend_nm, pend_id, pend_art, pend_sf, pend_se, pend_mut, pend_rp, pend_ir;
    uint8_t mut_kind; /* 1=sub, 2=unsub, 4=profile, 5=put_pub, 6=pub */
    /* The last change that finished: its mut_kind (0: none since the UI
     * took it) and whether it succeeded; the UI clears mut_done. */
    uint8_t mut_done, mut_ok;
    uint8_t pub_blob[32];
    char    pub_title[121 + 32]; /* the title, then a reply's reply-to */
    uint8_t pub_title_len;
    uint8_t pub_is_reply;
} rc_store;

void rc_init(rc_store *s);
void rc_refresh_all(rc_store *s);
uint8_t rc_poll(rc_store *s);

/* Feed name lookup & formatting: the feed's declared name (its profile in
 * force, from the names or the people found), never a nickname. */
const uint8_t *rc_feed_name(const rc_store *s, const uint8_t *key, uint8_t *len, uint8_t *is_nick);
void rc_sb_feed(rc_sb *sb, const rc_store *s, const uint8_t *key);
uint8_t rc_is_subscribed(const rc_store *s, const uint8_t *key);

/* Article loading & back stack */
void rc_open_article(rc_store *s, const rc_article_ref *ref, uint8_t push_back, int32_t prev_scroll);
void rc_open_blob_id(rc_store *s, const uint8_t blob[32], const char *fallback_title, uint8_t push_back, int32_t prev_scroll);
uint8_t rc_pop_back(rc_store *s, int32_t *out_scroll);

/* Shell handoff */
uint8_t rc_hand_blob_to_shell(rc_store *s, const uint8_t blob[32]);
uint8_t rc_hand_program_to_shell(rc_store *s, const uint8_t key[32], const uint8_t *name, uint8_t name_len);

/* Search. An empty query asks the relays for everything (NETWORK 4.7):
 * the newest posts and the people with listed feeds. rc_search_refresh
 * asks again for the first pages of the same query, keeping the results
 * shown until the new ones arrive. */
void rc_search_start(rc_store *s, const char *q, uint8_t qlen);
void rc_search_refresh(rc_store *s);
void rc_search_more_feeds(rc_store *s);
void rc_search_more_entries(rc_store *s);

/* Mutations */
void rc_subscribe(rc_store *s, const uint8_t key[32], const char *hints, uint32_t hints_len);
void rc_unsubscribe(rc_store *s, const uint8_t key[32]);
void rc_set_profile(rc_store *s, const char *name, uint32_t len, uint8_t listed);
void rc_publish_article(rc_store *s, const char *title, uint8_t title_len,
                        const char *body, uint32_t body_len);
/* The same, in reply to the article whose blob ID is `reply_to` (NETWORK
 * 4.10): the host asks the user, saying what it replies to. */
void rc_publish_reply(rc_store *s, const char *title, uint8_t title_len,
                      const char *body, uint32_t body_len, const uint8_t reply_to[32]);

/* Replies under the current article (NETWORK 4.10): the next page, and the
 * replies of feeds not followed shown or hidden. Whether a feed is one
 * the user follows or their own. */
void rc_replies_more(rc_store *s);
void rc_replies_toggle_others(rc_store *s);
uint8_t rc_followed(const rc_store *s, const uint8_t *key);
/* Asks for the replies when a request slot is free (call every frame). */
void rc_replies_issue(rc_store *s);

/* Themeable ARTICLE.md -> Device 7 Page document compiler. A reply has "In
 * reply to" and the answered article (a link) under its details; the
 * article is followed by its replies: those of followed feeds, then
 * "From others (n)" (a link that shows or hides the rest), "More replies".
 * Builds into `doc_buf` (capacity `doc_cap`), populating `s->links` / `s->link_n`.
 * `active_link` is 1-based anchor index to highlight (0 = none).
 * Returns compiled document byte length. */
uint32_t rc_compile_article(rc_store *s, uint8_t *doc_buf, uint32_t doc_cap,
                            const rc_article_theme *theme, uint16_t active_link);

#endif
