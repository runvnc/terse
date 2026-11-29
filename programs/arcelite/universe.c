/* universe.c: Authentic Elite 8-galaxy procedural generator, market, equipment, and saves. */
#include <stdint.h>
#include "terse.h"
#include "universe.h"

static const char DIGRAMS[] =
    "..LEXEGEZACEBISOUSESARMAINDIREA.ERATENBERALAVETIEDORQUANTEISRION";

const char *const ECON_NAMES[8] = {
    "Rich Industrial", "Average Industrial", "Poor Industrial", "Mainly Industrial",
    "Mainly Agricultural", "Rich Agricultural", "Average Agricultural", "Poor Agricultural"
};

const char *const GOV_NAMES[8] = {
    "Anarchy", "Feudal", "Multi-Government", "Dictatorship",
    "Communist", "Confederacy", "Democracy", "Corporate State"
};

const commodity_def COMMODITIES[NUM_COMMODITIES] = {
    { "Food",         19, -2,  6, 0x01, 0 },
    { "Textiles",     20, -1, 10, 0x03, 0 },
    { "Radioactives", 65, -3,  2, 0x07, 0 },
    { "Slaves",       40, -5, 226, 0x1F, 0 },
    { "Liquor/Wines", 83, -5, 251, 0x0F, 0 },
    { "Luxuries",    196,  8, 54, 0x03, 0 },
    { "Narcotics",   235, 29,  8, 0x78, 0 },
    { "Computers",   154, 14, 56, 0x03, 0 },
    { "Machinery",   117,  6, 40, 0x07, 0 },
    { "Alloys",       78,  1, 17, 0x1F, 0 },
    { "Firearms",    124, 13, 29, 0x07, 0 },
    { "Furs",        176, -9, 220, 0x3F, 0 },
    { "Minerals",     32, -1, 53, 0x03, 0 },
    { "Gold",         97, -1, 66, 0x07, 1 },
    { "Platinum",    171, -2, 55, 0x1F, 1 },
    { "Gem-Stones",   45, -1, 250, 0x0F, 2 },
    { "Alien Items",  53, 15, 192, 0x07, 0 },
};

const equip_def EQUIPMENT[NUM_EQUIP] = {
    { "Fuel (Fill Tank)",     20,  0 },
    { "Missile",             300,  0 },
    { "Large Cargo Bay",    4000,  0 },
    { "E.C.M. System",      6000,  1 },
    { "Beam Laser",        10000,  3 },
    { "Fuel Scoops",        5250,  4 },
    { "Escape Pod",        10000,  5 },
    { "Energy Bomb",        9000,  6 },
    { "Extra Energy Unit", 15000,  7 },
    { "Docking Computers", 15000,  8 },
    { "Galactic Hyperdrv", 50000,  9 },
    { "Military Laser",    60000, 10 },
};

static void tweak_seed(gal_seed *s)
{
    uint16_t tmp = (uint16_t)(s->w0 + s->w1 + s->w2);
    s->w0 = s->w1;
    s->w1 = s->w2;
    s->w2 = tmp;
}

static uint16_t twist_word(uint16_t x)
{
    uint8_t hi = (uint8_t)(x >> 8), lo = (uint8_t)(x & 0xFF);
    hi = (uint8_t)((hi << 1) | (hi >> 7));
    lo = (uint8_t)((lo << 1) | (lo >> 7));
    return (uint16_t)((hi << 8) | lo);
}

static void make_planet(gal_seed *s, planet_info *p)
{
    uint8_t longname = (uint8_t)(s->w0 & 0x40);
    p->x = (uint8_t)(s->w1 >> 8);
    p->y = (uint8_t)(s->w0 >> 8);
    p->govtype = (uint8_t)((s->w1 >> 3) & 7);
    p->economy = (uint8_t)((s->w0 >> 8) & 7);
    if (p->govtype <= 1) p->economy |= 2;
    p->techlev = (uint8_t)(((s->w1 >> 8) & 3) + (p->economy ^ 7));
    p->techlev += (uint8_t)(p->govtype >> 1);
    if (p->govtype & 1) p->techlev++;
    p->population = (uint8_t)(4 * p->techlev + p->economy + p->govtype + 1);
    p->productivity = (uint16_t)(((p->economy ^ 7) + 3) * (p->govtype + 4) * p->population * 8);
    p->radius = (uint16_t)(256 * (((s->w2 >> 8) & 15) + 11) + p->x);
    p->fluct = (uint8_t)(s->w2 & 0xFF);

    uint8_t pairs[4];
    for (int i = 0; i < 4; i++) {
        pairs[i] = (uint8_t)(2 * ((s->w2 >> 8) & 31));
        tweak_seed(s);
    }
    int n = 0;
    int count = longname ? 4 : 3;
    for (int i = 0; i < count; i++) {
        char c1 = DIGRAMS[pairs[i]];
        char c2 = DIGRAMS[pairs[i] + 1];
        if (c1 != '.' && n < 10) p->name[n++] = c1;
        if (c2 != '.' && n < 10) p->name[n++] = c2;
    }
    p->name[n] = 0;
    /* Lowercase after first char for clean display */
    for (int i = 1; i < n; i++) {
        if (p->name[i] >= 'A' && p->name[i] <= 'Z')
            p->name[i] = (char)(p->name[i] + 32);
    }
}

void uni_gen_galaxy(uint8_t g, planet_info out[256])
{
    gal_seed s = { 0x5A4A, 0x0248, 0xB753 };
    for (uint8_t k = 0; k < (g & 7); k++) {
        s.w0 = twist_word(s.w0);
        s.w1 = twist_word(s.w1);
        s.w2 = twist_word(s.w2);
    }
    for (int i = 0; i < 256; i++)
        make_planet(&s, &out[i]);
}

static uint32_t isqrt32(uint32_t n)
{
    uint32_t x = 0, bit = 1u << 30;
    while (bit > n) bit >>= 2;
    while (bit != 0) {
        if (n >= x + bit) {
            n -= x + bit;
            x = (x >> 1) + bit;
        } else {
            x >>= 1;
        }
        bit >>= 2;
    }
    return x;
}

uint16_t uni_distance(const planet_info *a, const planet_info *b)
{
    int32_t dx = (int32_t)a->x - (int32_t)b->x;
    int32_t dy = ((int32_t)a->y - (int32_t)b->y) / 2;
    uint32_t d = isqrt32((uint32_t)(dx * dx + dy * dy));
    return (uint16_t)(d * 4); /* tenths of LY */
}

void uni_gen_market(const planet_info *p, uint8_t fluct_seed,
                    uint16_t prices[NUM_COMMODITIES], uint8_t qty[NUM_COMMODITIES])
{
    for (int i = 0; i < NUM_COMMODITIES; i++) {
        const commodity_def *c = &COMMODITIES[i];
        int32_t prod = (int32_t)p->economy * c->gradient;
        int32_t changing = (int32_t)(fluct_seed & c->mask_byte);
        int32_t q = (int32_t)c->base_quant + changing - prod;
        if (q < 0) q = 0;
        q &= 0x3F;
        int32_t pr = (int32_t)c->base_price + changing + prod;
        if (pr < 4) pr = 4;
        prices[i] = (uint16_t)((pr & 0xFF) * 4); /* tenths of credits */
        qty[i] = (uint8_t)q;
    }
    /* Alien items only rarely stocked */
    qty[16] = 0;
}

uint16_t cmdr_cargo_used(const commander_state *c)
{
    uint16_t t = 0;
    for (int i = 0; i < NUM_COMMODITIES; i++) {
        if (COMMODITIES[i].unit == 0) t += c->cargo[i];
    }
    return t;
}

const char *cmdr_rating(uint16_t kills)
{
    if (kills >= 6400) return "E L I T E";
    if (kills >= 2560) return "Deadly";
    if (kills >= 512)  return "Dangerous";
    if (kills >= 128)  return "Competent";
    if (kills >= 64)   return "Above Average";
    if (kills >= 32)   return "Average";
    if (kills >= 16)   return "Poor";
    if (kills >= 8)    return "Mostly Harmless";
    return "Harmless";
}

void cmdr_init_jameson(commander_state *c)
{
    memset(c, 0, sizeof(*c));
    c->magic = 0x454C4954u;
    memcpy(c->name, "JAMESON", 8);
    c->galaxy = 0;
    c->planet_idx = 7; /* Lave */
    c->target_idx = 7;
    c->fuel = 70;      /* 7.0 LY */
    c->credits = 1000; /* 100.0 Cr */
    c->missiles = 3;
    c->cargo_cap = 20;
    c->laser_type = 0; /* Pulse laser */
}

static content_req rec_req;

int cmdr_save_record(const commander_state *c)
{
    if (!terse_has_device(4)) return 0;
    uint32_t h = record_save(&rec_req, "arcelite.cmdr", c, sizeof(*c));
    if (!h || h == TERSE_ERR_UNKNOWN) return 0;
    for (int i = 0; i < 60 && rec_req.status == STATUS_PENDING; i++)
        terse_wait_frame();
    return rec_req.status == STATUS_DONE;
}

int cmdr_load_record(commander_state *c)
{
    if (!terse_has_device(4)) return 0;
    commander_state tmp;
    uint32_t h = record_load(&rec_req, "arcelite.cmdr", 0, sizeof(tmp), &tmp);
    if (!h || h == TERSE_ERR_UNKNOWN) return 0;
    for (int i = 0; i < 60 && rec_req.status == STATUS_PENDING; i++)
        terse_wait_frame();
    if (rec_req.status == STATUS_DONE && tmp.magic == 0x454C4954u) {
        *c = tmp;
        return 1;
    }
    return 0;
}
