/* arcelite.c: Acorn Archimedes Elite port for Terse32 (RV32IMC + Devices 2, 3, 4, 6, 9).
 *
 * Uses the original 80 Acorn Archimedes Elite 3D ship/station models (B5052480.C) with
 * RISC OS VIDC1 256-colour palettes, RV32IMC assembly 3D math kernel (math3d.S),
 * authentic 8-galaxy procedural universe (universe.c), 3D solid-polygon rendering via
 * Device 9 (--3d-fill --3d-shade), 2D cockpit/radar scanner via Device 3, terminal screens
 * via Device 2, persistent Commander JAMESON saves via Device 4, and SCC audio via Device 6.
 *
 * Credits: Elite by Ian Bell and David Braben; Archimedes Elite by Warren Burch and
 * Clive Gringras (Hybrid, 1991); ship models from Ian Bell's Elite archive (b5052480).
 * This is an unofficial, free, non-commercial port: nothing here is for sale. */

/* terse build: --ram-pages 16
 * terse build: --device 2:0 --device 3:0 --device 9:0
 * terse build: --optional 4:0 --optional 6:0 */

#include <stdint.h>
#include "terse.h"
#include "math3d.h"
#include "universe.h"
#include "ships_data.h"

#define U 16 /* sixteenths per screen unit */

/* Standard USB HID keyboard usages (SPEC §events) */
#define KEY_A     0x04
#define KEY_B     0x05
#define KEY_C     0x06
#define KEY_E     0x08
#define KEY_G     0x0A
#define KEY_H     0x0B
#define KEY_L     0x0F
#define KEY_M     0x10
#define KEY_S     0x16
#define KEY_T     0x17
#define KEY_U     0x18
#define KEY_V     0x19
#define KEY_W     0x1A
#define KEY_P     0x13
#define KEY_X     0x1B
#define KEY_Z     0x1D
#define KEY_1     0x1E
#define KEY_2     0x1F
#define KEY_3     0x20
#define KEY_4     0x21
#define KEY_5     0x22
#define KEY_6     0x23
#define KEY_7     0x24
#define KEY_8     0x25
#define KEY_COMMA 0x36
#define KEY_DOT   0x37
#define KEY_SLASH 0x38
#define KEY_F1    0x3A
#define KEY_F2    0x3B
#define KEY_F3    0x3C
#define KEY_F4    0x3D
#define KEY_F5    0x3E
#define KEY_F6    0x3F
#define KEY_F7    0x40
#define KEY_F8    0x41

static void snd_end(void) { if (snd_ptr < snd_limit) *snd_ptr++ = SND_OP_END; }

/* --- Views --- */
enum {
    SCR_TITLE = 0,
    SCR_SPACE,
    SCR_MARKET,
    SCR_EQUIP,
    SCR_LOCAL_CHART,
    SCR_GAL_CHART,
    SCR_SYSTEM_DATA,
    SCR_STATUS,
    SCR_ENCYCLOPEDIA,
};

/* --- Terminal palette (classic Archimedes Elite colours) --- */
enum {
    PAL_BLACK = 0,
    PAL_WHITE = 1,
    PAL_YELLOW = 2,
    PAL_CYAN = 3,
    PAL_GREEN = 4,
    PAL_RED = 5,
    PAL_ORANGE = 6,
    PAL_GREY = 7,
    PAL_BLUE = 8,
};

/* --- Ship classes (authentic Archimedes Elite roster) --- */
enum {
    ROLE_STATION = 0,
    ROLE_TRADER,
    ROLE_PIRATE,
    ROLE_POLICE,
    ROLE_HUNTER,
    ROLE_THARGOID,
    ROLE_ASTEROID,
    ROLE_CARGO,
    ROLE_MISSILE,
    ROLE_DEBRIS,
};

typedef struct {
    const char *name;
    uint8_t  near_mdl;
    uint8_t  far_mdl;
    uint8_t  role;
    uint8_t  max_hull;
    uint8_t  max_speed;
    uint8_t  laser;
    uint16_t bounty;  /* tenths of credits */
    uint16_t scale;   /* 256 = 1.0 */
} ship_class;

static const ship_class SHIP_CLASSES[] = {
    { "Coriolis",    MDL_CORIOLIS,     MDL_CORIOLIS,     ROLE_STATION,  255,  0, 0,    0,  72 },
    { "Dodo Station",MDL_DODO,         MDL_DODO,         ROLE_STATION,  255,  0, 0,    0,  72 },
    { "Cobra Mk III",MDL_COBRA,        MDL_FARCOBRA,     ROLE_TRADER,    90, 28, 3,  175, 160 },
    { "Viper",       MDL_VIPER,        MDL_FARVIPER,     ROLE_POLICE,    80, 32, 4,    0, 160 },
    { "Sidewinder",  MDL_SIDEWINDER,   MDL_FARSIDEWINDER,ROLE_PIRATE,    45, 30, 2,   50, 160 },
    { "Mamba",       MDL_MAMBA,        MDL_FARMAMBA,     ROLE_PIRATE,    60, 30, 3,  150, 160 },
    { "Krait",       MDL_KRAIT,        MDL_KRAIT,        ROLE_PIRATE,    55, 28, 3,  100, 160 },
    { "Adder",       MDL_ADDER,        MDL_ADDER,        ROLE_TRADER,    50, 24, 2,   40, 160 },
    { "Gecko",       MDL_GECKO,        MDL_FARGECKO,     ROLE_PIRATE,    55, 30, 2,   90, 160 },
    { "Asp Mk II",   MDL_ASP,          MDL_FARASP,       ROLE_HUNTER,   110, 34, 5,  250, 160 },
    { "Python",      MDL_PYTHON,       MDL_FARPYTHON,    ROLE_TRADER,   130, 20, 4,  200, 140 },
    { "Fer-de-Lance",MDL_FERDELANCE,   MDL_FERDELANCE,   ROLE_HUNTER,   120, 32, 5,  220, 160 },
    { "Bushmaster",  MDL_BUSHMASTER,   MDL_BUSHMASTER,   ROLE_TRADER,    85, 26, 3,  120, 160 },
    { "Caiman",      MDL_CAIMAN,       MDL_FARCAIMAN,    ROLE_PIRATE,    70, 29, 3,  130, 160 },
    { "Hognose",     MDL_HOGNOSE,      MDL_HOGNOSE,      ROLE_TRADER,    75, 24, 2,  110, 160 },
    { "Moccasin",    MDL_MOCCASIN,     MDL_FARMOCCASIN,  ROLE_PIRATE,    80, 31, 4,  180, 160 },
    { "Urutu",       MDL_URUTU,        MDL_FARURUTU,     ROLE_HUNTER,    95, 33, 4,  210, 160 },
    { "Racer",       MDL_RACER,        MDL_FARRACER,     ROLE_TRADER,    40, 38, 1,   60, 160 },
    { "Thargoid",    MDL_THARGOID,     MDL_THARGOID,     ROLE_THARGOID, 160, 30, 6,  500, 150 },
    { "Asteroid",    MDL_ASTEROID,     MDL_FARASTEROID,  ROLE_ASTEROID,  40,  4, 0,   25, 160 },
    { "Cargo Pod",   MDL_CANNISTER,    MDL_FARCANNISTER, ROLE_CARGO,     15,  4, 0,    0, 160 },
    { "Missile",     MDL_MISSILE,      MDL_MISSILE,      ROLE_MISSILE,   10, 44, 0,    0, 160 },
    { "Debris",      MDL_REDTRIANGLE,  MDL_REDTRIANGLE,  ROLE_DEBRIS,    10, 12, 0,    0, 180 },
};
#define NUM_SHIP_CLASSES ((int)(sizeof(SHIP_CLASSES) / sizeof(SHIP_CLASSES[0])))

#define MAX_ENTITIES 12
#define NUM_STARS    36

typedef struct {
    uint8_t active;
    uint8_t cls;
    uint8_t mdl_override; /* for coloured debris */
    uint8_t hostile;
    int32_t pos[3];       /* world space relative to player (x right, y up, z forward) */
    int32_t mat[9];       /* orientation basis (Q14) */
    int32_t vel[3];       /* velocity (used for debris / asteroids) */
    int16_t hull;
    int16_t speed;
    int16_t ttl;          /* >0 for debris/missiles */
    uint8_t fire_cd;
    int8_t  target_ent;   /* for missiles */
} entity;

/* --- Global state --- */
static planet_info galaxy[256];
static commander_state cmdr;
static uint16_t mkt_price[NUM_COMMODITIES];
static uint8_t  mkt_qty[NUM_COMMODITIES];

static entity ents[MAX_ENTITIES];
static int32_t stars[NUM_STARS][3];
static int32_t planet_pos[3];
static int32_t sun_pos[3];

static uint8_t  screen = SCR_TITLE;
static uint8_t  docked = 1;
/* Edges on by default: faces draw nothing on their own (SPEC §vector3d: the
 * fill is a host's option, terse-host --3d-fill, on in the web page), so a
 * host without it still shows every ship. W turns them off (faces alone). */
static uint8_t  wireframe_mode = 1; /* W key toggles the edges */
static uint8_t  phosphor_mode  = 0; /* P key toggles glowing hidden-line vector phosphor mode */

static void apply_display_style(void)
{
    if (phosphor_mode) {
        vec_style(VEC_STYLE_PHOSPHOR);
        vec_persistence(74);
        v3_style(VEC_STYLE_PHOSPHOR);
        v3_persistence(80);
    } else {
        vec_style(VEC_STYLE_CLEAN);
        vec_persistence(0);
        v3_style(VEC_STYLE_CLEAN);
        v3_persistence(0);
    }
}
static uint8_t  dock_auto = 0;      /* C key activates docking computer */
static uint8_t  ecm_timer = 0;
static uint8_t  laser_flash = 0;
static uint8_t  laser_hit_flash = 0;
static uint8_t  damage_flash = 0;
static int8_t   locked_ent = -1;
static uint8_t  missile_armed = 0;

/* Player flight state */
static int32_t  pl_speed = 0;     /* 0..40 */
static int32_t  pl_pitch = 0;     /* -280..280 Q14/frame */
static int32_t  pl_roll  = 0;     /* -360..360 Q14/frame */
static int16_t  pl_fshield = 100;
static int16_t  pl_ashield = 100;
static int16_t  pl_energy  = 256; /* 4 banks of 64 */
static int16_t  pl_ltemp   = 0;   /* 0..100 */
static int16_t  pl_ctemp   = 15;  /* 0..100 */

/* UI selection state */
static uint8_t  sel_idx = 0;
static uint8_t  enc_mdl = MDL_COBRA;
static int32_t  enc_mat[9];
static uint8_t  chart_cursor_x = 0, chart_cursor_y = 0;
static uint32_t frame_no = 0;
static uint32_t rng_state = 0x12345678u;

/* Toast message */
static char     toast[48];
static uint16_t toast_timer = 0;

/* Held keys */
static uint8_t k_pitch_up, k_pitch_dn, k_roll_l, k_roll_r, k_spd_up, k_spd_dn, k_fire;

/* Display & sound lists */
static uint8_t v2_buf[32768];
static uint8_t v3_buf[16384];
static uint8_t snd_buf[512];
static uint8_t has_sound = 0;

/* Blue Danube waltz sequence (MIDI-ish Hz table for Device 6 SCC) */
static const uint16_t DANUBE_HZ[] = {
    294, 294, 370, 440, 440,   0, 587, 587,   0, 494, 494,   0,
    294, 294, 370, 440, 440,   0, 587, 587,   0, 494, 494,   0,
    330, 330, 392, 494, 494,   0, 659, 659,   0, 554, 554,   0,
    330, 330, 392, 494, 494,   0, 587, 587,   0, 440, 440,   0,
};
static uint16_t danube_step = 0;
static uint8_t  danube_tick = 0;
static uint8_t  sfx_laser_t = 0;
static uint8_t  sfx_expl_t  = 0;
static uint16_t sfx_laser_hz = 1500;

/* --- Helpers --- */

static uint32_t rng(void)
{
    uint32_t x = rng_state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    rng_state = x;
    return x;
}

static int32_t iabs32(int32_t x) { return x < 0 ? -x : x; }

static uint32_t isqrt32(uint32_t n)
{
    uint32_t x = 0, bit = 1u << 30;
    while (bit > n) bit >>= 2;
    while (bit != 0) {
        if (n >= x + bit) { n -= x + bit; x = (x >> 1) + bit; }
        else x >>= 1;
        bit >>= 2;
    }
    return x;
}

static void mat_ident(int32_t m[9])
{
    memset(m, 0, 36);
    m[0] = Q14_ONE; m[4] = Q14_ONE; m[8] = Q14_ONE;
}

static void vec_norm_q14(int32_t v[3])
{
    uint32_t l2 = (uint32_t)(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    int32_t l = (int32_t)isqrt32(l2);
    if (l < 1) { v[0] = 0; v[1] = 0; v[2] = Q14_ONE; return; }
    int32_t inv = (1 << 24) / l; /* Q10 reciprocal */
    v[0] = (v[0] * inv) >> 10;
    v[1] = (v[1] * inv) >> 10;
    v[2] = (v[2] * inv) >> 10;
}

static void mat_tidy(int32_t m[9])
{
    /* Orthonormalize rows: fwd = norm(fwd), right = norm(up x fwd), up = fwd x right */
    vec_norm_q14(&m[6]);
    m3_cross(&m[3], &m[6], &m[0]);
    vec_norm_q14(&m[0]);
    m3_cross(&m[6], &m[0], &m[3]);
}

static void set_toast(const char *msg)
{
    int i = 0;
    while (msg[i] && i < 47) { toast[i] = msg[i]; i++; }
    toast[i] = 0;
    toast_timer = 150;
}

static void put_at(uint8_t col, uint8_t row, uint8_t fg, uint8_t bg, const char *s)
{
    term_goto(col, row);
    term_color(fg, bg);
    term_puts(s);
}

static void fmt_u32(char *out, uint32_t v)
{
    char tmp[16];
    int n = 0;
    if (v == 0) tmp[n++] = '0';
    else while (v) { tmp[n++] = (char)('0' + (v % 10)); v /= 10; }
    for (int i = 0; i < n; i++) out[i] = tmp[n - 1 - i];
    out[n] = 0;
}

static void fmt_tenths(char *out, uint32_t tenths)
{
    fmt_u32(out, tenths / 10);
    int n = 0; while (out[n]) n++;
    out[n++] = '.';
    out[n++] = (char)('0' + (tenths % 10));
    out[n] = 0;
}

/* --- Device 6 SCC Audio --- */

static void sound_init(void)
{
    has_sound = (uint8_t)terse_has_device(6);
    if (!has_sound) return;
    /* Load 3 crisp retro waveforms: 0=saw/laser, 1=triangle/waltz, 2=pulse/lead */
    int8_t w0[64], w1[64], w2[64];
    for (int i = 0; i < 64; i++) {
        w0[i] = (int8_t)((i * 4) - 128);
        w1[i] = (int8_t)(i < 32 ? (i * 8 - 128) : (127 - (i - 32) * 8));
        w2[i] = (int8_t)(i < 20 ? 96 : -96);
    }
    snd_load_wave(0, w0);
    snd_load_wave(1, w1);
    snd_load_wave(2, w2);
}

static void sfx_laser(void)
{
    if (!has_sound) return;
    sfx_laser_t = 7;
    sfx_laser_hz = (cmdr.laser_type == 3) ? 1850 : (cmdr.laser_type == 1) ? 1550 : 1350;
    snd_begin(snd_buf, sizeof(snd_buf));
    /* Voice 0: punchy downward-sweeping laser pulse */
    snd_voice(0);
    snd_wave(0);
    snd_frequency((uint32_t)sfx_laser_hz * 89478u);
    snd_volume(165);
    snd_pan(210, 210);
    snd_envelope(0, 4200, 15, 5000);
    snd_key_on();
    /* Voice 4: crisp high-frequency transient bite */
    snd_voice(4);
    snd_noise();
    snd_frequency(SND_HZ(2600));
    snd_volume(115);
    snd_pan(200, 200);
    snd_envelope(0, 14000, 0, 14000);
    snd_key_on();
    snd_end();
    snd_submit_list(snd_buf);
}

static void sfx_explosion(void)
{
    if (!has_sound) return;
    sfx_expl_t = 18;
    snd_begin(snd_buf, sizeof(snd_buf));
    /* Voice 1: wide noise roar */
    snd_voice(1);
    snd_noise();
    snd_frequency(SND_HZ(620));
    snd_volume(195);
    snd_pan(230, 230);
    snd_envelope(0, 1100, 0, 1100);
    snd_key_on();
    /* Voice 5: deep sub-bass punch */
    snd_voice(5);
    snd_wave(2);
    snd_frequency(SND_HZ(160));
    snd_volume(170);
    snd_pan(220, 220);
    snd_envelope(0, 1600, 0, 1600);
    snd_key_on();
    snd_end();
    snd_submit_list(snd_buf);
}

static void tick_sfx(void)
{
    if (!has_sound) return;
    if (sfx_laser_t == 0 && sfx_expl_t == 0) return;
    snd_begin(snd_buf, sizeof(snd_buf));
    if (sfx_laser_t > 0) {
        sfx_laser_t--;
        sfx_laser_hz = (uint16_t)((uint32_t)sfx_laser_hz * 72 / 100);
        if (sfx_laser_hz < 180) sfx_laser_hz = 180;
        snd_voice(0);
        snd_frequency((uint32_t)sfx_laser_hz * 89478u);
        if (sfx_laser_t == 0) snd_key_off();
    }
    if (sfx_expl_t > 0) {
        sfx_expl_t--;
        uint32_t nhz = 140 + (uint32_t)sfx_expl_t * 26;
        uint32_t bhz = 42 + (uint32_t)sfx_expl_t * 6;
        snd_voice(1);
        snd_frequency(nhz * 89478u);
        snd_voice(5);
        snd_frequency(bhz * 89478u);
        if (sfx_expl_t == 0) {
            snd_voice(1); snd_key_off();
            snd_voice(5); snd_key_off();
        }
    }
    snd_end();
    snd_submit_list(snd_buf);
}

static void sfx_beep(uint32_t hz)
{
    if (!has_sound) return;
    snd_begin(snd_buf, sizeof(snd_buf));
    snd_voice(2);
    snd_wave(2);
    snd_frequency((uint32_t)(hz * 89478u));
    snd_volume(90);
    snd_pan(200, 200);
    snd_envelope(0, 8000, 0, 8000);
    snd_key_on();
    snd_end();
    snd_submit_list(snd_buf);
}

static void tick_blue_danube(void)
{
    if (!has_sound || !dock_auto) return;
    if (danube_tick > 0) { danube_tick--; return; }
    danube_tick = 14;
    uint16_t hz = DANUBE_HZ[danube_step % (sizeof(DANUBE_HZ) / sizeof(DANUBE_HZ[0]))];
    danube_step++;
    snd_begin(snd_buf, sizeof(snd_buf));
    snd_voice(3);
    snd_wave(1);
    if (hz > 0) {
        snd_frequency((uint32_t)hz * 89478u);
        snd_volume(95);
        snd_pan(200, 200);
        snd_envelope(1200, 2500, 40, 3500);
        snd_key_on();
    } else {
        snd_key_off();
    }
    snd_end();
    snd_submit_list(snd_buf);
}

/* --- Universe & Entities --- */

static int spawn_entity(uint8_t cls, int32_t x, int32_t y, int32_t z, uint8_t hostile)
{
    for (int i = 0; i < MAX_ENTITIES; i++) {
        if (!ents[i].active) {
            entity *e = &ents[i];
            memset(e, 0, sizeof(*e));
            e->active = 1;
            e->cls = cls;
            e->mdl_override = 0xFF;
            e->hostile = hostile;
            e->pos[0] = x; e->pos[1] = y; e->pos[2] = z;
            mat_ident(e->mat);
            e->hull = SHIP_CLASSES[cls].max_hull;
            e->speed = SHIP_CLASSES[cls].max_speed / 2;
            e->target_ent = -1;
            return i;
        }
    }
    return -1;
}

static void spawn_explosion(const int32_t pos[3])
{
    static const uint8_t dmdls[4] = { MDL_REDTRIANGLE, MDL_YELLOWTRIANGLE, MDL_WHITETRIANGLE, MDL_GREYTRIANGLE };
    for (int k = 0; k < 4; k++) {
        int idx = spawn_entity(22, pos[0], pos[1], pos[2], 0);
        if (idx >= 0) {
            ents[idx].mdl_override = dmdls[k];
            ents[idx].vel[0] = (int32_t)(rng() % 33) - 16;
            ents[idx].vel[1] = (int32_t)(rng() % 33) - 16;
            ents[idx].vel[2] = (int32_t)(rng() % 33) - 16;
            ents[idx].ttl = 38 + (int16_t)(rng() % 20);
        }
    }
    sfx_explosion();
}

static void init_stars(void)
{
    for (int i = 0; i < NUM_STARS; i++) {
        stars[i][0] = (int32_t)(rng() % 1400) - 700;
        stars[i][1] = (int32_t)(rng() % 900) - 450;
        stars[i][2] = 120 + (int32_t)(rng() % 1400);
    }
}

static void enter_system_space(uint8_t from_dock)
{
    memset(ents, 0, sizeof(ents));
    init_stars();
    pl_speed = from_dock ? 18 : 22;
    pl_pitch = 0; pl_roll = 0;
    pl_fshield = 100; pl_ashield = 100; pl_energy = 256;
    pl_ltemp = 0; pl_ctemp = 15;
    docked = 0;
    dock_auto = 0;
    locked_ent = -1;
    missile_armed = 0;

    const planet_info *p = &galaxy[cmdr.planet_idx];
    /* Station: Dodo on high-tech worlds, Coriolis otherwise */
    uint8_t st_cls = (p->techlev >= 10) ? 1 : 0;
    if (from_dock) {
        /* Launch right out of the station, with station ahead-right so player sees it cleanly */
        spawn_entity(st_cls, 320, 120, 1650, 0);
        planet_pos[0] = -2400; planet_pos[1] = 400; planet_pos[2] = 6500;
    } else {
        /* Arrived from hyperspace */
        spawn_entity(st_cls, 260, 140, 2100, 0);
        planet_pos[0] = -1800; planet_pos[1] = 200; planet_pos[2] = 5200;
    }
    sun_pos[0] = 3600; sun_pos[1] = 1800; sun_pos[2] = 7800;

    /* Spawn local Archimedes ships based on government danger */
    int n_pirates = (p->govtype <= 2) ? 3 : (p->govtype <= 4) ? 2 : 1;
    static const uint8_t pirate_pool[] = { 4, 5, 6, 8, 13, 15 };
    static const uint8_t trader_pool[] = { 2, 7, 10, 12, 14, 17 };
    for (int i = 0; i < n_pirates; i++) {
        uint8_t c = pirate_pool[rng() % (sizeof(pirate_pool))];
        spawn_entity(c, (int32_t)(rng() % 700) - 350, (int32_t)(rng() % 300) - 60, 1100 + i * 320, 1);
    }
    /* Friendly trader + Viper patrol + Asteroid */
    spawn_entity(trader_pool[rng() % sizeof(trader_pool)], -240, 90, 1250, 0);
    spawn_entity(3, 140, -20, 1050, 0); /* Viper */
    spawn_entity(19, -320, -40, 1450, 0); /* Asteroid */

    screen = SCR_SPACE;
    set_toast(from_dock ? "LAUNCHED FROM STATION" : "HYPERSPACE COMPLETE");
}

static void dock_at_station(void)
{
    docked = 1;
    dock_auto = 0;
    pl_speed = 0; pl_pitch = 0; pl_roll = 0;
    pl_fshield = 100; pl_ashield = 100; pl_energy = 256; pl_ltemp = 0;
    uni_gen_market(&galaxy[cmdr.planet_idx], (uint8_t)(galaxy[cmdr.planet_idx].fluct ^ (frame_no & 0x3F)), mkt_price, mkt_qty);
    screen = SCR_MARKET;
    sel_idx = 0;
    sfx_beep(660);
    set_toast("DOCKING COMPLETE");
}

/* --- Simulation Step (Space) --- */

static void step_space(void)
{
    /* Controls */
    if (k_pitch_up)      { pl_pitch += 28; if (pl_pitch > 260) pl_pitch = 260; }
    else if (k_pitch_dn) { pl_pitch -= 28; if (pl_pitch < -260) pl_pitch = -260; }
    else                 { pl_pitch = (pl_pitch * 7) / 8; }

    if (k_roll_l)        { pl_roll -= 36; if (pl_roll < -340) pl_roll = -340; }
    else if (k_roll_r)   { pl_roll += 36; if (pl_roll > 340) pl_roll = 340; }
    else                 { pl_roll = (pl_roll * 7) / 8; }

    if (k_spd_up && pl_speed < 40) pl_speed++;
    if (k_spd_dn && pl_speed > 0)  pl_speed--;

    /* Gamepad support */
    terse_pad pad;
    terse_pad_read(0, &pad);
    if (pad.connected) {
        if (pad.lx < -20 || pad.lx > 20) pl_roll = (int32_t)pad.lx * 3;
        if (pad.ly < -20 || pad.ly > 20) pl_pitch = -(int32_t)pad.ly * 2;
        if (pad.buttons & PAD_A) k_fire = 1;
    }

    /* Docking computer autopilot */
    if (dock_auto) {
        tick_blue_danube();
        if (ents[0].active && SHIP_CLASSES[ents[0].cls].role == ROLE_STATION) {
            entity *st = &ents[0];
            pl_speed = 24;
            /* Steer smoothly toward station */
            pl_roll  = (st->pos[0] > 40) ? 140 : (st->pos[0] < -40) ? -140 : 0;
            pl_pitch = (st->pos[1] > 40) ? 120 : (st->pos[1] < -40) ? -120 : 0;
            if (st->pos[2] < 360 && iabs32(st->pos[0]) < 240 && iabs32(st->pos[1]) < 240) {
                dock_at_station();
                return;
            }
        } else {
            dock_auto = 0;
        }
    }

    /* Build inverse player rotation step (rotate world opposite to player pitch/roll) */
    int32_t inv_m[9];
    mat_ident(inv_m);
    m3_rot_step(inv_m, -pl_pitch, -pl_roll);

    /* Move & rotate stars (tuned to real Archimedes Elite ~25 fps pacing at 60 fps) */
    int32_t move_step = (pl_speed + 1) >> 1;
    for (int i = 0; i < NUM_STARS; i++) {
        int32_t tmp[3];
        m3_vec_mul(inv_m, stars[i], tmp);
        tmp[2] -= move_step;
        if (tmp[2] < 40) {
            tmp[0] = (int32_t)(rng() % 1400) - 700;
            tmp[1] = (int32_t)(rng() % 900) - 450;
            tmp[2] = 1450;
        }
        stars[i][0] = tmp[0]; stars[i][1] = tmp[1]; stars[i][2] = tmp[2];
    }

    /* Rotate planet & sun */
    {
        int32_t t[3];
        m3_vec_mul(inv_m, planet_pos, t);
        planet_pos[0] = t[0]; planet_pos[1] = t[1]; planet_pos[2] = t[2];
        m3_vec_mul(inv_m, sun_pos, t);
        sun_pos[0] = t[0]; sun_pos[1] = t[1]; sun_pos[2] = t[2];
    }

    /* Cool laser & recharge shields/energy */
    if (pl_ltemp > 0 && (frame_no & 1) == 0) pl_ltemp--;
    if (laser_flash > 0) laser_flash--;
    if (laser_hit_flash > 0) laser_hit_flash--;
    if (damage_flash > 0) damage_flash--;
    if (ecm_timer > 0) ecm_timer--;

    if ((frame_no & 3) == 0) {
        int recharge = cmdr.energy_unit ? 3 : 1;
        if (pl_energy < 256) { pl_energy += recharge; if (pl_energy > 256) pl_energy = 256; }
        if (pl_fshield < 100 && pl_energy > 40) { pl_fshield++; pl_energy--; }
        if (pl_ashield < 100 && pl_energy > 40) { pl_ashield++; pl_energy--; }
    }

    /* Firing laser */
    if (k_fire && laser_flash == 0 && pl_ltemp < 92) {
        laser_flash = (cmdr.laser_type == 1 || cmdr.laser_type == 3) ? 4 : 7;
        pl_ltemp += (cmdr.laser_type == 3) ? 6 : 8;
        sfx_laser();

        int dmg = (cmdr.laser_type == 3) ? 28 : (cmdr.laser_type == 1) ? 18 : 12;
        /* Ray hit check against entities near center crosshair */
        for (int i = 0; i < MAX_ENTITIES; i++) {
            entity *e = &ents[i];
            if (!e->active || SHIP_CLASSES[e->cls].role == ROLE_DEBRIS) continue;
            if (e->pos[2] < 80 || e->pos[2] > 2800) continue;
            int32_t hit_r = (int32_t)arc_models[SHIP_CLASSES[e->cls].near_mdl].radius * SHIP_CLASSES[e->cls].scale / 256 + 45;
            if (iabs32(e->pos[0]) < hit_r && iabs32(e->pos[1]) < hit_r) {
                laser_hit_flash = 5;
                if (SHIP_CLASSES[e->cls].role == ROLE_STATION) {
                    set_toast("STATION HOSTILE! VIPERS LAUNCHED!");
                    cmdr.legal = 60;
                    spawn_entity(3, e->pos[0] - 120, e->pos[1], e->pos[2] - 200, 1);
                    break;
                }
                e->hostile = 1;
                e->hull -= dmg;
                if (e->hull <= 0) {
                    int32_t dpos[3] = { e->pos[0], e->pos[1], e->pos[2] };
                    uint16_t b = SHIP_CLASSES[e->cls].bounty;
                    uint8_t role = SHIP_CLASSES[e->cls].role;
                    e->active = 0;
                    if (locked_ent == i) locked_ent = -1;
                    spawn_explosion(dpos);
                    if (role == ROLE_ASTEROID) {
                        spawn_entity(20, dpos[0], dpos[1], dpos[2], 0); /* Cargo pod */
                    } else if (b > 0) {
                        cmdr.credits += b;
                        cmdr.kills += (role == ROLE_THARGOID) ? 8 : 2;
                        set_toast("RIGHT ON, COMMANDER!");
                    }
                }
                break;
            }
        }
    }

    /* Update entities */
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        if (!e->active) continue;
        const ship_class *sc = &SHIP_CLASSES[e->cls];

        /* Apply inverse player rotation to entity position and orientation */
        int32_t np[3];
        m3_vec_mul(inv_m, e->pos, np);
        e->pos[0] = np[0]; e->pos[1] = np[1]; e->pos[2] = np[2] - move_step;

        /* Rotate entity basis rows by inv_m */
        for (int r = 0; r < 3; r++) {
            int32_t nr[3];
            m3_vec_mul(inv_m, &e->mat[r * 3], nr);
            e->mat[r * 3] = nr[0]; e->mat[r * 3 + 1] = nr[1]; e->mat[r * 3 + 2] = nr[2];
        }

        if (sc->role == ROLE_STATION) {
            /* Classic Coriolis / Dodo slow spin about its docking axis */
            m3_rot_step(e->mat, 0, 75);
            mat_tidy(e->mat);
            /* Manual docking check */
            if (e->pos[2] > 0 && e->pos[2] < 320 && iabs32(e->pos[0]) < 190 && iabs32(e->pos[1]) < 190) {
                dock_at_station();
                return;
            }
            continue;
        }

        if (sc->role == ROLE_DEBRIS) {
            e->pos[0] += e->vel[0]; e->pos[1] += e->vel[1]; e->pos[2] += e->vel[2];
            m3_rot_step(e->mat, 220, 290);
            mat_tidy(e->mat);
            if (--e->ttl <= 0) e->active = 0;
            continue;
        }

        if (sc->role == ROLE_ASTEROID || sc->role == ROLE_CARGO) {
            m3_rot_step(e->mat, 48, 64);
            mat_tidy(e->mat);
            /* Fuel scoop collection for cargo pods */
            if (sc->role == ROLE_CARGO && cmdr.scoops && e->pos[2] > 0 && e->pos[2] < 180
                && iabs32(e->pos[0]) < 130 && e->pos[1] < 0 && e->pos[1] > -150) {
                if (cmdr_cargo_used(&cmdr) < cmdr.cargo_cap) {
                    uint8_t item = (uint8_t)(rng() % 13);
                    cmdr.cargo[item]++;
                    set_toast("CARGO SCOOPED!");
                    sfx_beep(880);
                }
                e->active = 0;
            }
            continue;
        }

        if (sc->role == ROLE_MISSILE) {
            if (e->target_ent >= 0 && ents[e->target_ent].active) {
                entity *tgt = &ents[e->target_ent];
                int32_t dx = tgt->pos[0] - e->pos[0];
                int32_t dy = tgt->pos[1] - e->pos[1];
                int32_t dz = tgt->pos[2] - e->pos[2];
                int32_t d = (int32_t)isqrt32((uint32_t)(dx*dx + dy*dy + dz*dz));
                if (d < 130) {
                    int32_t dpos[3] = { tgt->pos[0], tgt->pos[1], tgt->pos[2] };
                    uint16_t b = SHIP_CLASSES[tgt->cls].bounty;
                    tgt->active = 0;
                    e->active = 0;
                    if (locked_ent == e->target_ent) locked_ent = -1;
                    spawn_explosion(dpos);
                    cmdr.credits += b;
                    cmdr.kills += 3;
                    set_toast("MISSILE HIT! RIGHT ON!");
                    continue;
                }
                if (d > 1) {
                    e->pos[0] += dx * 42 / d;
                    e->pos[1] += dy * 42 / d;
                    e->pos[2] += dz * 42 / d;
                }
            }
            if (--e->ttl <= 0) e->active = 0;
            continue;
        }

        /* Ship AI: move along own forward vector & steer (Archimedes Elite pacing) */
        int32_t es = (e->speed + 1) >> 1;
        e->pos[0] += (e->mat[6] * es) >> 14;
        e->pos[1] += (e->mat[7] * es) >> 14;
        e->pos[2] += (e->mat[8] * es) >> 14;

        if (e->hostile) {
            /* Turn toward player (at origin) when far, peel off when close; deadzone avoids jitter */
            int32_t dist2 = (e->pos[0] >> 4) * (e->pos[0] >> 4) + (e->pos[1] >> 4) * (e->pos[1] >> 4) + (e->pos[2] >> 4) * (e->pos[2] >> 4);
            int32_t to_p[3] = { -e->pos[0], -e->pos[1], -e->pos[2] };
            int32_t local_to_p[3];
            m3_vec_mul(e->mat, to_p, local_to_p);
            int32_t steer = (dist2 < 1200) ? -1 : 1;
            int32_t dp = (local_to_p[1] > 60 ? 55 : local_to_p[1] < -60 ? -55 : 0) * steer;
            int32_t dy = (local_to_p[0] > 60 ? 55 : local_to_p[0] < -60 ? -55 : 0) * steer;
            m3_rot_step(e->mat, dp, 30);
            m3_yaw_step(e->mat, dy);

            /* Enemy laser fire */
            if (e->fire_cd > 0) e->fire_cd--;
            else if (dist2 > 800 && dist2 < 12000 && local_to_p[2] > 0 && iabs32(local_to_p[0]) < 260) {
                e->fire_cd = 45 + (uint8_t)(rng() % 35);
                damage_flash = 6;
                int dmg = sc->laser * 3;
                if (e->pos[2] >= 0) {
                    if (pl_fshield >= dmg) pl_fshield -= dmg;
                    else { pl_energy -= (dmg - pl_fshield) * 2; pl_fshield = 0; }
                } else {
                    if (pl_ashield >= dmg) pl_ashield -= dmg;
                    else { pl_energy -= (dmg - pl_ashield) * 2; pl_ashield = 0; }
                }
                sfx_beep(220);
                if (pl_energy <= 0) {
                    set_toast("SHIP DESTROYED - ESCAPE POD TO LAVE");
                    cmdr_init_jameson(&cmdr);
                    uni_gen_galaxy(cmdr.galaxy, galaxy);
                    dock_at_station();
                    return;
                }
            }
        } else {
            /* Gentle patrol orbit */
            m3_yaw_step(e->mat, 32);
            m3_rot_step(e->mat, 14, 24);
        }

        mat_tidy(e->mat);

        /* Keep ships within radar bounds */
        if (iabs32(e->pos[0]) > 4200 || iabs32(e->pos[1]) > 4200 || iabs32(e->pos[2]) > 4200) {
            e->pos[0] = (int32_t)(rng() % 1400) - 700;
            e->pos[1] = (int32_t)(rng() % 700) - 350;
            e->pos[2] = 1600 + (int32_t)(rng() % 800);
        }
    }

    /* Missile lock check when armed */
    if (missile_armed && locked_ent < 0) {
        for (int i = 0; i < MAX_ENTITIES; i++) {
            entity *e = &ents[i];
            if (!e->active || SHIP_CLASSES[e->cls].role == ROLE_STATION || SHIP_CLASSES[e->cls].role == ROLE_DEBRIS) continue;
            if (e->pos[2] > 180 && e->pos[2] < 2400 && iabs32(e->pos[0]) < 160 && iabs32(e->pos[1]) < 160) {
                locked_ent = (int8_t)i;
                sfx_beep(1100);
                set_toast("MISSILE LOCKED!");
                break;
            }
        }
    }
}

/* --- 3D Ship Model Emitter (Device 9: v3_colour + v3_face3) --- */

static int16_t clamp16(int32_t v)
{
    if (v > 32700) return 32700;
    if (v < -32700) return -32700;
    return (int16_t)v;
}

static void emit_model_3d(uint8_t mdl_idx, const int32_t mat[9], const int32_t pos[3],
                          int32_t scale256, int32_t view_cy, int32_t max_y, uint16_t *faces_left)
{
    if (mdl_idx >= ARC_MODEL_COUNT || *faces_left == 0) return;
    const arc_model *m = &arc_models[mdl_idx];
    if (pos[2] < 200 || pos[2] > 4200) return;

    int16_t tv[96][3];
    uint8_t vc = m->v_cnt;
    if (vc > 96) vc = 96;

    for (uint8_t i = 0; i < vc; i++) {
        /* Preserve 5 extra fractional bits before Q14 rotation, then project directly
         * into 1/16 screen units (U=16) so vertices glide smoothly without 1px jitter. */
        int32_t lv[3] = {
            ((int32_t)arc_verts[m->v_off + i][0] * scale256) >> 3,
            ((int32_t)arc_verts[m->v_off + i][1] * scale256) >> 3,
            ((int32_t)arc_verts[m->v_off + i][2] * scale256) >> 3,
        };
        int32_t wv[3];
        m3_vec_mul(mat, lv, wv);
        int32_t tx = (320 * U) + pos[0] * (U / 2) + (wv[0] >> 2);
        int32_t ty = (view_cy * U) - pos[1] * (U / 2) - (wv[1] >> 2);
        int32_t tz = (pos[2] * (U / 2)) + (wv[2] >> 2) - (420 * U);
        if (ty > max_y * U) ty = max_y * U;
        tv[i][0] = clamp16(tx);
        tv[i][1] = clamp16(ty);
        tv[i][2] = clamp16(tz);
    }

    uint8_t last_col = 0xFF;
    for (uint8_t i = 0; i < m->t_cnt && *faces_left > 0; i++) {
        uint8_t a = arc_tris[m->t_off + i][0];
        uint8_t b = arc_tris[m->t_off + i][1];
        uint8_t c = arc_tris[m->t_off + i][2];
        uint8_t col = arc_tris[m->t_off + i][3];
        if (a >= vc || b >= vc || c >= vc) continue;

        if (tv[a][2] < -13000 || tv[b][2] < -13000 || tv[c][2] < -13000) continue;
        if (tv[a][1] >= max_y * U && tv[b][1] >= max_y * U && tv[c][1] >= max_y * U) continue;

        /* Backface culling using B5052480.C anticlockwise winding (scaled by >>4 to prevent 32-bit overflow) */
        int32_t e1x = (tv[b][0] - tv[a][0]) >> 4, e1y = (tv[b][1] - tv[a][1]) >> 4, e1z = (tv[b][2] - tv[a][2]) >> 4;
        int32_t e2x = (tv[c][0] - tv[a][0]) >> 4, e2y = (tv[c][1] - tv[a][1]) >> 4, e2z = (tv[c][2] - tv[a][2]) >> 4;
        int32_t nx = (e1y * e2z - e1z * e2y) >> 4;
        int32_t ny = (e1z * e2x - e1x * e2z) >> 4;
        int32_t nz = (e1x * e2y - e1y * e2x) >> 4;
        int32_t ex = ((320 * U) - tv[a][0]) >> 4;
        int32_t ey = ((240 * U) - tv[a][1]) >> 4;
        int32_t ez = ((-960 * U) - tv[a][2]) >> 4;
        if (nx * ex + ny * ey + nz * ez <= 0) continue;

        if (col != last_col) {
            uint8_t cr = vidc_rgb[col][0], cg = vidc_rgb[col][1], cb = vidc_rgb[col][2];
            if (phosphor_mode) {
                /* Gentle lift only for very dark hull tones to match reef's crisp glow */
                if (cr < 70 && cg < 70 && cb < 70) { cr += 55; cg += 65; cb += 75; }
                else {
                    cr = (uint8_t)(cr > 230 ? 255 : cr + 25);
                    cg = (uint8_t)(cg > 230 ? 255 : cg + 25);
                    cb = (uint8_t)(cb > 230 ? 255 : cb + 25);
                }
            }
            v3_colour(cr, cg, cb, 255);
            last_col = col;
        }
        v3_face3(tv[a], tv[b], tv[c]);
        (*faces_left)--;

        if (wireframe_mode || phosphor_mode) {
            uint8_t em = arc_emasks[m->t_off + i];
            v3_width(14);
            if (em & 1) { v3_move(tv[a][0], tv[a][1], tv[a][2]); v3_line(tv[b][0], tv[b][1], tv[b][2]); }
            if (em & 2) { v3_move(tv[b][0], tv[b][1], tv[b][2]); v3_line(tv[c][0], tv[c][1], tv[c][2]); }
            if (em & 4) { v3_move(tv[c][0], tv[c][1], tv[c][2]); v3_line(tv[a][0], tv[a][1], tv[a][2]); }
        }
    }
}

/* --- 5x7 Vector Stroke Font (Device 3) --- */

static const char *arc_glyph_strokes(char ch)
{
    if (ch >= 'a' && ch <= 'z') ch = (char)(ch - 'a' + 'A');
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
    case ':': return "22222525";
    case '.': return "2526";
    case ',': return "2516";
    case '/': return "0640";
    case '-': return "1333";
    case '+': return "21250343";
    case '(': return "301212141436";
    case ')': return "103232343416";
    case '[': return "301010161636";
    case ']': return "103030363616";
    case '>': return "11333315";
    case '<': return "31131335";
    case '!': return "20242626";
    case '_': return "0646";
    default:  return 0;
    }
}

static void vec_text(int16_t x, int16_t y, int16_t sc, uint16_t w,
                     uint8_t r, uint8_t g, uint8_t b, const char *s)
{
    vec_colour(r, g, b, 255);
    vec_width(w);
    int16_t adv = (int16_t)(sc * 6);
    int16_t cx = x * U;
    int16_t cy = y * U;
    while (*s) {
        const char *gl = arc_glyph_strokes(*s);
        if (gl) {
            int16_t px = -32768, py = -32768;
            while (gl[0] && gl[1] && gl[2] && gl[3]) {
                int16_t x0 = (int16_t)(cx + (gl[0] - '0') * sc * U / 2);
                int16_t y0 = (int16_t)(cy + (gl[1] - '0') * sc * U / 2);
                int16_t x1 = (int16_t)(cx + (gl[2] - '0') * sc * U / 2);
                int16_t y1 = (int16_t)(cy + (gl[3] - '0') * sc * U / 2);
                if (x0 != px || y0 != py) vec_move(x0, y0);
                vec_line(x1, y1);
                px = x1; py = y1;
                gl += 4;
            }
        }
        cx = (int16_t)(cx + adv * U / 2);
        s++;
    }
}

static void vec_text_center(int16_t y, int16_t sc, uint16_t w,
                            uint8_t r, uint8_t g, uint8_t b, const char *s)
{
    int len = 0;
    while (s[len]) len++;
    if (len == 0) return;
    int16_t total_w = (int16_t)(((len * 6 - 2) * sc) / 2);
    vec_text((int16_t)(320 - total_w / 2), y, sc, w, r, g, b, s);
}

/* --- Cockpit Dashboard (Device 3 2D Vector) --- */

static void draw_bar(int16_t x, int16_t y, int16_t w, int16_t h, int32_t val, int32_t max_val,
                     uint8_t r, uint8_t g, uint8_t b)
{
    if (val < 0) val = 0;
    if (val > max_val) val = max_val;
    int16_t fw = (int16_t)((int32_t)w * val / (max_val > 0 ? max_val : 1));
    vec_colour(48, 56, 72, 255);
    vec_move(x * U, y * U); vec_rect((x + w) * U, (y + h) * U);
    if (fw > 0) {
        vec_colour(r, g, b, 255);
        vec_move(x * U, y * U); vec_rect((x + fw) * U, (y + h) * U);
    }
}

static void render_space_frame(void)
{
    /* --- 2D Cockpit & Space Overlays (Device 3) --- */
    vec_begin(v2_buf, sizeof(v2_buf));

    /* Project Planet & Sun discs into upper space viewport (y = 0..318) */
    if (planet_pos[2] > 300) {
        int32_t sx = 320 + (planet_pos[0] * 480) / planet_pos[2];
        int32_t sy = 160 - (planet_pos[1] * 480) / planet_pos[2];
        int32_t sr = (420 * 480) / planet_pos[2];
        if (sr < 8) sr = 8; if (sr > 84) sr = 84;
        if (sx > -90 && sx < 730 && sy > -90 && sy < 310) {
            const planet_info *p = &galaxy[cmdr.planet_idx];
            uint8_t pr = (uint8_t)(60 + ((p->economy * 27) & 127));
            uint8_t pg = (uint8_t)(95 + ((p->govtype * 23) & 127));
            uint8_t pb = (uint8_t)(130 + ((p->techlev * 19) & 110));
            vec_colour(pr, pg, pb, 255);
            vec_move((int16_t)(sx * U), (int16_t)(sy * U));
            vec_disc((uint16_t)(sr * U));
        }
    }
    if (sun_pos[2] > 300) {
        int32_t sx = 320 + (sun_pos[0] * 480) / sun_pos[2];
        int32_t sy = 160 - (sun_pos[1] * 480) / sun_pos[2];
        int32_t sr = (260 * 480) / sun_pos[2];
        if (sr < 6) sr = 6; if (sr > 52) sr = 52;
        if (sx > -60 && sx < 700 && sy > -60 && sy < 310) {
            vec_colour(255, 232, 110, 255);
            vec_move((int16_t)(sx * U), (int16_t)(sy * U));
            vec_disc((uint16_t)(sr * U));
        }
    }

    /* Crosshair in center of space view (320, 160) */
    vec_colour(laser_hit_flash ? 255 : 180, laser_hit_flash ? 80 : 240, laser_hit_flash ? 40 : 180, 255);
    vec_width(18);
    vec_move(304 * U, 160 * U); vec_line(314 * U, 160 * U);
    vec_move(326 * U, 160 * U); vec_line(336 * U, 160 * U);
    vec_move(320 * U, 146 * U); vec_line(320 * U, 154 * U);
    vec_move(320 * U, 166 * U); vec_line(320 * U, 174 * U);

    /* Twin laser beams when firing */
    if (laser_flash > 0) {
        if (cmdr.laser_type == 3)      vec_colour(160, 210, 255, 255);
        else if (cmdr.laser_type == 1) vec_colour(255, 110,  70, 255);
        else                           vec_colour(255, 230,  90, 255);
        vec_width(36);
        vec_move(110 * U, 316 * U); vec_line(320 * U, 160 * U);
        vec_move(530 * U, 316 * U); vec_line(320 * U, 160 * U);
    }

    /* Damage flash border */
    if (damage_flash > 0) {
        vec_colour(255, 50, 40, 255);
        vec_width(48);
        vec_move(4 * U, 4 * U); vec_line(636 * U, 4 * U);
        vec_line(636 * U, 316 * U); vec_line(4 * U, 316 * U); vec_line(4 * U, 4 * U);
    }

    /* --- Cockpit Console Panel (y = 320..480) --- */
    if (!phosphor_mode) {
        vec_colour(18, 22, 34, 255);
        vec_move(0, 320 * U); vec_rect(640 * U, 480 * U);
    }
    vec_colour(96, 128, 176, 255);
    vec_width(24);
    vec_move(0, 320 * U); vec_line(640 * U, 320 * U);

    /* Left Instrument Bars: FS, AS, FU, CT, LT */
    draw_bar(44, 336, 92, 9, pl_fshield, 100, 72, 210, 120);
    draw_bar(44, 352, 92, 9, pl_ashield, 100, 72, 210, 120);
    draw_bar(44, 368, 92, 9, cmdr.fuel,   70, 235, 195,  60);
    draw_bar(44, 384, 92, 9, pl_ctemp,   100, 235, 120,  50);
    draw_bar(44, 400, 92, 9, pl_ltemp,   100, 235,  70,  60);

    /* 4 Missile Pips */
    for (int m = 0; m < 4; m++) {
        int16_t mx = (int16_t)(44 + m * 22);
        if (m < cmdr.missiles) {
            if (m == cmdr.missiles - 1 && locked_ent >= 0) vec_colour(255, 50, 50, 255);
            else if (m == cmdr.missiles - 1 && missile_armed) vec_colour(255, 220, 40, 255);
            else vec_colour(60, 220, 90, 255);
        } else {
            vec_colour(36, 42, 54, 255);
        }
        vec_move(mx * U, 422 * U); vec_rect((mx + 14) * U, 434 * U);
    }

    /* Right Instrument Bars: SP, RL, PT, E1..E4 */
    draw_bar(504, 336, 96, 9, pl_speed, 40, 235, 195, 60);
    draw_bar(504, 352, 96, 9, pl_roll + 340, 680, 90, 180, 240);
    draw_bar(504, 368, 96, 9, pl_pitch + 260, 520, 90, 180, 240);
    for (int b = 0; b < 4; b++) {
        int32_t bv = pl_energy - b * 64;
        if (bv < 0) bv = 0; if (bv > 64) bv = 64;
        uint8_t er = (b == 0 && bv < 32) ? 245 : 70;
        uint8_t eg = (b == 0 && bv < 32) ? 65  : 215;
        draw_bar(504, (int16_t)(388 + b * 14), 96, 9, bv, 64, er, eg, 110);
    }

    /* --- Center 3D Radar Scanner (cx = 320, cy = 408, rx = 112, ry = 46) --- */
    if (!phosphor_mode) {
        vec_colour(10, 26, 20, 255);
        vec_move(208 * U, 360 * U); vec_rect(432 * U, 456 * U);
    }
    vec_colour(50, 155, 95, 255);
    vec_width(18);
    /* Scanner ellipse outline (16-seg) + crosshairs */
    vec_move(208 * U, 408 * U); vec_line(432 * U, 408 * U);
    vec_move(320 * U, 360 * U); vec_line(320 * U, 456 * U);
    vec_move(268 * U, 360 * U); vec_line(320 * U, 408 * U);
    vec_move(372 * U, 360 * U); vec_line(320 * U, 408 * U);
    vec_move(208 * U, 360 * U); vec_line(432 * U, 360 * U);
    vec_line(432 * U, 456 * U); vec_line(208 * U, 456 * U); vec_line(208 * U, 360 * U);

    /* Scanner blips with vertical lollipop stalks */
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        if (!e->active || SHIP_CLASSES[e->cls].role == ROLE_DEBRIS) continue;
        int32_t sx = 320 + (e->pos[0] * 104) / 3600;
        int32_t sz = 408 - (e->pos[2] * 42) / 3600;
        int32_t sy = sz - (e->pos[1] * 26) / 3600;
        if (sx < 212) sx = 212; if (sx > 428) sx = 428;
        if (sz < 364) sz = 364; if (sz > 452) sz = 452;
        if (sy < 356) sy = 356; if (sy > 456) sy = 456;

        uint8_t role = SHIP_CLASSES[e->cls].role;
        if (e->hostile)               vec_colour(255,  70,  60, 255);
        else if (role == ROLE_STATION)vec_colour( 80, 255, 120, 255);
        else if (role == ROLE_MISSILE)vec_colour(255, 240,  60, 255);
        else if (role == ROLE_CARGO)  vec_colour( 90, 235, 255, 255);
        else                          vec_colour(220, 225, 110, 255);

        vec_width(16);
        vec_move((int16_t)(sx * U), (int16_t)(sz * U));
        vec_line((int16_t)(sx * U), (int16_t)(sy * U));
        vec_move((int16_t)((sx - 3) * U), (int16_t)((sy - 2) * U));
        vec_rect((int16_t)((sx + 3) * U), (int16_t)((sy + 2) * U));
    }

    /* Compass (cx = 456, cy = 350, r = 18) pointing toward Station (ents[0]) */
    vec_colour(70, 165, 220, 255);
    vec_width(18);
    vec_move(456 * U, 350 * U); vec_circle(18 * U);
    if (ents[0].active) {
        int32_t dx = ents[0].pos[0], dy = ents[0].pos[1], dz = ents[0].pos[2];
        int32_t d = (int32_t)isqrt32((uint32_t)(dx*dx + dy*dy + dz*dz));
        if (d < 1) d = 1;
        int16_t cx = (int16_t)(456 + dx * 14 / d);
        int16_t cy = (int16_t)(350 - dy * 14 / d);
        if (dz >= 0) {
            vec_colour(80, 255, 120, 255);
            vec_move(cx * U, cy * U); vec_disc(3 * U);
        } else {
            vec_colour(255, 90, 70, 255);
            vec_move(cx * U, cy * U); vec_circle(3 * U);
        }
    }

    /* --- Vector Stroke HUD Labels (Device 3) --- */
    vec_text(10, 8, 3, 18, 255, 224, 96, "ARCELITE");
    vec_text(104, 8, 3, 18, 100, 232, 245, galaxy[cmdr.planet_idx].name);
    char cr[24]; fmt_tenths(cr, cmdr.credits);
    int crl = 0; while (cr[crl]) crl++;
    cr[crl++] = ' '; cr[crl++] = 'C'; cr[crl++] = 'R'; cr[crl] = 0;
    vec_text(216, 8, 3, 18, 95, 235, 130, cr);
    vec_text(334, 9, 2, 16, 145, 162, 186, "1-8:VIEWS  C:DOCK  H:JUMP  P:GLOW  W:WIRE");

    if (toast_timer > 0) {
        toast_timer--;
        vec_text_center(286, 3, 18, 255, 224, 96, toast);
    }

    /* Left cockpit gauge labels */
    vec_text(16, 336, 3, 18, 100, 232, 245, "FS");
    vec_text(16, 352, 3, 18, 100, 232, 245, "AS");
    vec_text(16, 368, 3, 18, 255, 224,  96, "FU");
    vec_text(16, 384, 3, 18, 240, 140,  70, "CT");
    vec_text(16, 400, 3, 18, 245,  85,  75, "LT");
    vec_text(16, 423, 3, 18, 150, 165, 188, "MS");

    /* Right cockpit gauge labels */
    vec_text(476, 336, 3, 18, 255, 224,  96, "SP");
    vec_text(476, 352, 3, 18, 100, 232, 245, "RL");
    vec_text(476, 368, 3, 18, 100, 232, 245, "PT");
    vec_text(476, 388, 3, 18,  95, 235, 130, "E1");
    vec_text(476, 402, 3, 18,  95, 235, 130, "E2");
    vec_text(476, 416, 3, 18,  95, 235, 130, "E3");
    vec_text(476, 430, 3, 18,  95, 235, 130, "E4");

    /* Condition & bottom control bar */
    uint8_t any_hostile = 0;
    for (int i = 0; i < MAX_ENTITIES; i++) if (ents[i].active && ents[i].hostile) any_hostile = 1;
    if (any_hostile) vec_text(16, 450, 3, 18, 255, 75, 65, "COND: RED");
    else             vec_text(16, 450, 3, 18, 85, 235, 120, "COND: GREEN");

    if (dock_auto)       vec_text_center(465, 2, 16, 100, 232, 245, "DOCKING COMPUTER ACTIVE");
    else if (ecm_timer)  vec_text_center(465, 2, 16, 255, 224,  96, "E.C.M. ACTIVE");
    else                 vec_text_center(465, 2, 16, 145, 162, 186, "S/X:PITCH  ,/.:ROLL  SPC:SPD  A:FIRE  T/M:MSL");

    vec_end();
    vec_submit_list(v2_buf);

    /* --- 3D Space View (Device 9: stars + solid Archimedes ships) --- */
    v3_begin(v3_buf, sizeof(v3_buf));

    /* 3D Stars */
    v3_colour(210, 224, 245, 255);
    v3_width(18);
    for (int i = 0; i < NUM_STARS; i++) {
        int32_t sx = (320 + stars[i][0] / 2) * U;
        int32_t sy = (160 - stars[i][1] / 2) * U;
        int32_t sz = (stars[i][2] / 2 - 420) * U;
        if (sz > -14000 && sy < 314 * U) {
            v3_move(clamp16(sx), clamp16(sy), clamp16(sz));
            v3_point();
        }
    }

    /* Sort active entities far-to-near and emit solid 3D Archimedes triangles */
    int order[MAX_ENTITIES], n_act = 0;
    for (int i = 0; i < MAX_ENTITIES; i++) if (ents[i].active) order[n_act++] = i;
    for (int i = 0; i < n_act; i++) {
        for (int j = i + 1; j < n_act; j++) {
            if (ents[order[j]].pos[2] > ents[order[i]].pos[2]) {
                int tmp = order[i]; order[i] = order[j]; order[j] = tmp;
            }
        }
    }

    uint16_t faces_left = 248; /* keep under v0 FACE_CAP = 256 */
    for (int i = 0; i < n_act; i++) {
        entity *e = &ents[order[i]];
        const ship_class *sc = &SHIP_CLASSES[e->cls];
        uint8_t mdl = (e->mdl_override != 0xFF) ? e->mdl_override
                    : (e->pos[2] > 1400) ? sc->far_mdl : sc->near_mdl;
        emit_model_3d(mdl, e->mat, e->pos, sc->scale, 160, 316, &faces_left);
    }

    v3_end();
    v3_submit_list(v3_buf);

    /* Clear terminal so pure vector HUD shines through cleanly */
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);
}

/* --- Non-Space Screens (Title, Market, Equip, Charts, System Data, Status, Encyclopedia) --- */

static void render_title(void)
{
    m3_rot_step(enc_mat, 60, 85);
    mat_tidy(enc_mat);

    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(64, 110, 175, 255);
    vec_width(24);
    vec_move(24 * U, 24 * U); vec_line(616 * U, 24 * U);
    vec_line(616 * U, 456 * U); vec_line(24 * U, 456 * U); vec_line(24 * U, 24 * U);

    vec_text_center(48, 6, 26, 255, 224, 96, "ARCHIMEDES ELITE");
    vec_text_center(86, 3, 18, 100, 232, 245, "TERSE32 RV32IMC PORT - 80 SOLID 3D MODELS");
    /* Credits: the game and the models are theirs; this port is free and unofficial. */
    vec_text_center(110, 2, 14, 225, 235, 245, "ELITE BY IAN BELL AND DAVID BRABEN");
    vec_text_center(124, 2, 14, 225, 235, 245, "ARCHIMEDES ELITE BY WARREN BURCH AND CLIVE GRINGRAS (HYBRID, 1991)");
    vec_text_center(138, 2, 14, 225, 235, 245, "SHIP MODELS FROM IAN BELLS ELITE ARCHIVE (B5052480)");
    vec_text_center(334, 2, 14, 255, 160, 96, "UNOFFICIAL FAN PORT - FREE AND NON-COMMERCIAL - NOT FOR SALE");
    vec_text_center(360, 3, 18,  95, 235, 130, "SPACE / ENTER : LAUNCH FROM LAVE");
    vec_text_center(386, 3, 18, 225, 235, 245, "8 : SHIP ENCYCLOPEDIA (ALL 80 MODELS)");
    vec_text_center(410, 3, 18, 100, 232, 245, "P : TOGGLE PHOSPHOR VECTOR / SOLID 3D");
    vec_text_center(434, 2, 16, 145, 162, 186, "L : LOAD SAVED COMMANDER JAMESON");
    vec_end();
    vec_submit_list(v2_buf);

    v3_begin(v3_buf, sizeof(v3_buf));
    int32_t pos[3] = { 0, 10, 420 };
    uint16_t fl = 240;
    emit_model_3d(MDL_COBRA, enc_mat, pos, 540, 225, 440, &fl);
    v3_end();
    v3_submit_list(v3_buf);

    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);
}

static void render_encyclopedia(void)
{
    m3_rot_step(enc_mat, 55, 78);
    mat_tidy(enc_mat);

    const arc_model *m = &arc_models[enc_mdl];
    char buf[32];

    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(54, 96, 152, 255);
    vec_width(20);
    vec_move(20 * U, 48 * U); vec_line(620 * U, 48 * U);
    vec_move(20 * U, 432 * U); vec_line(620 * U, 432 * U);

    vec_text_center(18, 4, 20, 255, 224, 96, "ARCHIMEDES ELITE SHIP ENCYCLOPEDIA");
    vec_text(32, 392, 3, 18, 100, 232, 245, "MODEL:");
    vec_text(104, 392, 3, 18, 240, 245, 255, m->name);
    vec_text(340, 392, 3, 18, 150, 165, 188, "VERTS:");
    fmt_u32(buf, m->v_cnt); vec_text(412, 392, 3, 18, 95, 235, 130, buf);
    vec_text(480, 392, 3, 18, 150, 165, 188, "TRIS:");
    fmt_u32(buf, m->t_cnt); vec_text(542, 392, 3, 18, 95, 235, 130, buf);
    vec_text_center(448, 2, 16, 145, 162, 186, "LEFT/RIGHT: BROWSE 80   P: PHOSPHOR   W: WIRE   1: LAUNCH   ESC: BACK");
    vec_end();
    vec_submit_list(v2_buf);

    v3_begin(v3_buf, sizeof(v3_buf));
    int32_t scale = (m->radius > 0) ? (56000 / (int32_t)m->radius) : 320;
    if (scale > 900) scale = 900;
    if (scale < 64) scale = 64;
    int32_t pos[3] = { 0, 0, 460 };
    uint16_t fl = 248;
    emit_model_3d(enc_mdl, enc_mat, pos, scale, 225, 385, &fl);
    v3_end();
    v3_submit_list(v3_buf);

    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);
}

static void draw_nav_footer(void)
{
    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(20 * U, 440 * U); vec_line(620 * U, 440 * U);
    vec_text_center(452, 2, 16, 100, 232, 245,
        "1:LAUNCH  2:MARKET  3:EQUIP  4:LOCAL  5:GALAXY  6:DATA  7:STATUS  8:SHIPS");
}

static void render_market(void)
{
    v3_clear();
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);

    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(20 * U, 40 * U); vec_line(620 * U, 40 * U);

    vec_text(20, 14, 3, 18, 255, 224, 96, "MARKET -");
    vec_text(104, 14, 3, 18, 100, 232, 245, galaxy[cmdr.planet_idx].name);
    if (docked) vec_text(216, 14, 2, 16, 95, 235, 130, "[DOCKED]");
    else        vec_text(216, 14, 2, 16, 255, 85, 75, "[IN SPACE]");

    char buf[24];
    vec_text(348, 14, 2, 16, 150, 165, 188, "CASH:");
    fmt_tenths(buf, cmdr.credits); vec_text(384, 14, 2, 16, 95, 235, 130, buf);
    vec_text(476, 14, 2, 16, 150, 165, 188, "HOLD:");
    fmt_u32(buf, cmdr_cargo_used(&cmdr)); vec_text(512, 14, 2, 16, 240, 245, 255, buf);
    vec_text(534, 14, 2, 16, 150, 165, 188, "/");
    fmt_u32(buf, cmdr.cargo_cap); vec_text(544, 14, 2, 16, 150, 165, 188, buf);

    vec_text(32, 50, 2, 16, 100, 232, 245, "PRODUCT            UNIT     PRICE      STOCK     HOLD");
    for (int i = 0; i < NUM_COMMODITIES; i++) {
        int16_t y = (int16_t)(72 + i * 19);
        uint8_t sel = (i == sel_idx);
        uint8_t r = sel ? 255 : 220, g = sel ? 224 : 230, b = sel ? 96 : 242;
        if (sel) vec_text(16, y, 2, 18, 255, 224, 96, ">");
        vec_text(32, y, 2, 16, r, g, b, COMMODITIES[i].name);
        vec_text(152, y, 2, 16, 145, 162, 186, COMMODITIES[i].unit == 0 ? "T" : COMMODITIES[i].unit == 1 ? "KG" : "G");
        fmt_tenths(buf, mkt_price[i]); vec_text(212, y, 2, 16, r, g, b, buf);
        fmt_u32(buf, mkt_qty[i]);      vec_text(296, y, 2, 16, 95, 235, 130, buf);
        fmt_u32(buf, cmdr.cargo[i]);   vec_text(364, y, 2, 16, cmdr.cargo[i] ? 100 : 120, cmdr.cargo[i] ? 232 : 132, cmdr.cargo[i] ? 245 : 150, buf);
    }

    if (toast_timer > 0) { toast_timer--; vec_text_center(404, 2, 18, 255, 224, 96, toast); }
    vec_text_center(422, 2, 16, 145, 162, 186, "UP/DOWN: SELECT   RIGHT/B: BUY 1   LEFT/S: SELL 1");
    draw_nav_footer();
    vec_end();
    vec_submit_list(v2_buf);
}

static void render_equip(void)
{
    v3_clear();
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);

    const planet_info *p = &galaxy[cmdr.planet_idx];
    char buf[24];

    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(20 * U, 40 * U); vec_line(620 * U, 40 * U);

    vec_text(20, 14, 3, 18, 255, 224, 96, "EQUIP SHIP -");
    vec_text(142, 14, 3, 18, 100, 232, 245, p->name);
    vec_text(280, 14, 2, 16, 150, 165, 188, "TECH:");
    fmt_u32(buf, p->techlev + 1); vec_text(318, 14, 2, 16, 240, 245, 255, buf);
    vec_text(404, 14, 2, 16, 150, 165, 188, "CASH:");
    fmt_tenths(buf, cmdr.credits); vec_text(442, 14, 2, 16, 95, 235, 130, buf);

    for (int i = 0; i < NUM_EQUIP; i++) {
        int16_t y = (int16_t)(60 + i * 24);
        uint8_t avail = (p->techlev >= EQUIPMENT[i].min_tech);
        uint8_t sel = (i == sel_idx);
        uint8_t r = sel ? 255 : (avail ? 225 : 115);
        uint8_t g = sel ? 224 : (avail ? 235 : 125);
        uint8_t b = sel ?  96 : (avail ? 245 : 145);
        if (sel) vec_text(16, y, 3, 18, 255, 224, 96, ">");
        vec_text(36, y, 2, 16, r, g, b, EQUIPMENT[i].name);
        fmt_tenths(buf, EQUIPMENT[i].price);
        vec_text(260, y, 2, 16, r, g, b, buf);
        vec_text(334, y, 2, 16, 145, 162, 186, "CR");
        if (!avail) vec_text(376, y, 2, 16, 240, 85, 75, "TECH+");
    }

    if (toast_timer > 0) { toast_timer--; vec_text_center(404, 2, 18, 255, 224, 96, toast); }
    vec_text_center(422, 2, 16, 145, 162, 186, "UP/DOWN: SELECT   ENTER/B: PURCHASE (MUST BE DOCKED)");
    draw_nav_footer();
    vec_end();
    vec_submit_list(v2_buf);
}

static void render_local_chart(void)
{
    v3_clear();
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);

    const planet_info *cur = &galaxy[cmdr.planet_idx];
    const planet_info *tgt = &galaxy[cmdr.target_idx];

    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(20 * U, 40 * U); vec_line(620 * U, 40 * U);
    vec_text(20, 14, 3, 18, 255, 224, 96, "SHORT RANGE CHART -");
    vec_text(206, 14, 3, 18, 100, 232, 245, cur->name);

    /* Fuel range circle (7.0 LY = 70 tenths -> radius ~140px) */
    vec_colour(60, 160, 95, 255);
    vec_width(18);
    vec_move(320 * U, 220 * U);
    vec_circle((uint16_t)(cmdr.fuel * 2 * U));

    /* Crosshair on current system */
    vec_colour(220, 220, 90, 255);
    vec_move(312 * U, 220 * U); vec_line(328 * U, 220 * U);
    vec_move(320 * U, 212 * U); vec_line(320 * U, 228 * U);

    /* Plot nearby stars + vector labels */
    for (int i = 0; i < 256; i++) {
        int32_t dx = ((int32_t)galaxy[i].x - (int32_t)cur->x) * 8;
        int32_t dy = ((int32_t)galaxy[i].y - (int32_t)cur->y) * 4;
        int32_t sx = 320 + dx, sy = 220 + dy;
        if (sx < 30 || sx > 600 || sy < 52 || sy > 376) continue;
        if (i == cmdr.target_idx) vec_colour(255, 230, 60, 255);
        else if (uni_distance(cur, &galaxy[i]) <= cmdr.fuel) vec_colour(100, 210, 255, 255);
        else vec_colour(110, 120, 140, 255);
        vec_move((int16_t)(sx * U), (int16_t)(sy * U));
        vec_disc((i == cmdr.target_idx ? 5 : 3) * U);
        if (sx < 548) {
            if (i == cmdr.target_idx)
                vec_text((int16_t)(sx + 7), (int16_t)(sy - 4), 2, 16, 255, 230, 80, galaxy[i].name);
            else
                vec_text((int16_t)(sx + 6), (int16_t)(sy - 4), 2, 14, 195, 210, 230, galaxy[i].name);
        }
    }

    char buf[24];
    vec_text(32, 396, 3, 18, 100, 232, 245, "TARGET:");
    vec_text(106, 396, 3, 18, 255, 230, 80, tgt->name);
    vec_text(224, 396, 3, 18, 150, 165, 188, "DIST:");
    fmt_tenths(buf, uni_distance(cur, tgt)); vec_text(280, 396, 3, 18, 240, 245, 255, buf);
    vec_text(334, 396, 3, 18, 150, 165, 188, "LY   FUEL:");
    fmt_tenths(buf, cmdr.fuel); vec_text(440, 396, 3, 18, 95, 235, 130, buf);
    vec_text(494, 396, 3, 18, 150, 165, 188, "LY");
    vec_text_center(422, 2, 16, 145, 162, 186, "LEFT/RIGHT: CYCLE TARGET   H: HYPERSPACE (WHEN IN SPACE)");
    draw_nav_footer();
    vec_end();
    vec_submit_list(v2_buf);
}

static void render_gal_chart(void)
{
    v3_clear();
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);

    char buf[16];
    vec_begin(v2_buf, sizeof(v2_buf));
    vec_text(20, 14, 3, 18, 255, 224, 96, "GALACTIC CHART - GALAXY");
    fmt_u32(buf, cmdr.galaxy + 1); vec_text(244, 14, 3, 18, 100, 232, 245, buf);

    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(64 * U, 64 * U); vec_line(576 * U, 64 * U);
    vec_line(576 * U, 360 * U); vec_line(64 * U, 360 * U); vec_line(64 * U, 64 * U);

    for (int i = 0; i < 256; i++) {
        int16_t sx = (int16_t)(64 + galaxy[i].x * 2);
        int16_t sy = (int16_t)(64 + galaxy[i].y);
        if (i == cmdr.planet_idx) vec_colour(80, 255, 110, 255);
        else if (i == cmdr.target_idx) vec_colour(255, 230, 60, 255);
        else vec_colour(180, 195, 220, 255);
        vec_move(sx * U, sy * U);
        vec_disc((i == cmdr.planet_idx || i == cmdr.target_idx ? 4 : 2) * U);
    }

    vec_text(40, 396, 3, 18, 95, 235, 130, "CURRENT:");
    vec_text(124, 396, 3, 18, 240, 245, 255, galaxy[cmdr.planet_idx].name);
    vec_text(280, 396, 3, 18, 255, 230, 80, "SELECTED:");
    vec_text(374, 396, 3, 18, 240, 245, 255, galaxy[cmdr.target_idx].name);
    draw_nav_footer();
    vec_end();
    vec_submit_list(v2_buf);
}

static void render_system_data(void)
{
    v3_clear();
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);

    const planet_info *p = &galaxy[cmdr.target_idx];
    const planet_info *cur = &galaxy[cmdr.planet_idx];
    char buf[24];

    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(20 * U, 44 * U); vec_line(620 * U, 44 * U);

    vec_text(20, 14, 4, 20, 255, 224, 96, "DATA ON");
    vec_text(118, 14, 4, 20, 100, 232, 245, p->name);

    vec_text(48, 84,  3, 18, 150, 165, 188, "DISTANCE:");
    fmt_tenths(buf, uni_distance(cur, p)); vec_text(230, 84, 3, 18, 240, 245, 255, buf);
    vec_text(294, 84, 3, 18, 150, 165, 188, "LIGHT YEARS");

    vec_text(48, 122, 3, 18, 150, 165, 188, "ECONOMY:");
    vec_text(230, 122, 3, 18, 240, 245, 255, ECON_NAMES[p->economy & 7]);

    vec_text(48, 160, 3, 18, 150, 165, 188, "GOVERNMENT:");
    vec_text(230, 160, 3, 18, 240, 245, 255, GOV_NAMES[p->govtype & 7]);

    vec_text(48, 198, 3, 18, 150, 165, 188, "TECH LEVEL:");
    fmt_u32(buf, p->techlev + 1); vec_text(230, 198, 3, 18, 240, 245, 255, buf);

    vec_text(48, 236, 3, 18, 150, 165, 188, "POPULATION:");
    fmt_tenths(buf, p->population); vec_text(230, 236, 3, 18, 240, 245, 255, buf);
    vec_text(294, 236, 3, 18, 150, 165, 188, "BILLION");

    vec_text(48, 274, 3, 18, 150, 165, 188, "PRODUCTIVITY:");
    fmt_u32(buf, p->productivity); vec_text(230, 274, 3, 18, 240, 245, 255, buf);
    vec_text(310, 274, 3, 18, 150, 165, 188, "M CR");

    vec_text(48, 312, 3, 18, 150, 165, 188, "AVERAGE RADIUS:");
    fmt_u32(buf, p->radius); vec_text(230, 312, 3, 18, 240, 245, 255, buf);
    vec_text(310, 312, 3, 18, 150, 165, 188, "KM");

    draw_nav_footer();
    vec_end();
    vec_submit_list(v2_buf);
}

static void render_status(void)
{
    v3_clear();
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);

    char buf[24];
    vec_begin(v2_buf, sizeof(v2_buf));
    vec_colour(54, 96, 152, 255);
    vec_width(18);
    vec_move(20 * U, 44 * U); vec_line(620 * U, 44 * U);

    vec_text(20, 14, 4, 20, 255, 224, 96, "COMMANDER");
    vec_text(146, 14, 4, 20, 100, 232, 245, cmdr.name);

    vec_text(36, 68,  3, 18, 150, 165, 188, "PRESENT SYSTEM:");
    vec_text(218, 68, 3, 18, 240, 245, 255, galaxy[cmdr.planet_idx].name);
    vec_text(36, 92,  3, 18, 150, 165, 188, "HYPERSPACE SYSTEM:");
    vec_text(218, 92, 3, 18, 255, 230, 80, galaxy[cmdr.target_idx].name);
    vec_text(36, 116, 3, 18, 150, 165, 188, "CONDITION:");
    vec_text(218, 116, 3, 18, docked ? 95 : 100, docked ? 235 : 232, docked ? 130 : 245, docked ? "DOCKED" : "IN SPACE");
    vec_text(36, 140, 3, 18, 150, 165, 188, "FUEL:");
    fmt_tenths(buf, cmdr.fuel); vec_text(218, 140, 3, 18, 95, 235, 130, buf);
    vec_text(274, 140, 3, 18, 150, 165, 188, "LIGHT YEARS");
    vec_text(36, 164, 3, 18, 150, 165, 188, "CASH:");
    fmt_tenths(buf, cmdr.credits); vec_text(218, 164, 3, 18, 95, 235, 130, buf);
    vec_text(302, 164, 3, 18, 150, 165, 188, "CR");
    vec_text(36, 188, 3, 18, 150, 165, 188, "LEGAL STATUS:");
    if (cmdr.legal == 0) vec_text(218, 188, 3, 18, 95, 235, 130, "CLEAN");
    else                 vec_text(218, 188, 3, 18, 255, 85, 75, cmdr.legal < 50 ? "OFFENDER" : "FUGITIVE");
    vec_text(36, 212, 3, 18, 150, 165, 188, "RATING:");
    vec_text(218, 212, 3, 18, 255, 224, 96, cmdr_rating(cmdr.kills));

    vec_text(36, 250, 3, 18, 100, 232, 245, "EQUIPMENT:");
    int16_t ey = 274;
    vec_text(52, ey, 2, 16, 240, 245, 255,
        cmdr.laser_type == 3 ? "MILITARY LASER" : cmdr.laser_type == 1 ? "BEAM LASER" : "PULSE LASER");
    ey += 18;
    if (cmdr.ecm)          { vec_text(52, ey, 2, 16, 240, 245, 255, "E.C.M. SYSTEM"); ey += 18; }
    if (cmdr.scoops)       { vec_text(52, ey, 2, 16, 240, 245, 255, "FUEL SCOOPS"); ey += 18; }
    if (cmdr.escape_pod)   { vec_text(52, ey, 2, 16, 240, 245, 255, "ESCAPE POD"); ey += 18; }
    if (cmdr.energy_bomb)  { vec_text(52, ey, 2, 16, 240, 245, 255, "ENERGY BOMB"); ey += 18; }
    if (cmdr.energy_unit)  { vec_text(52, ey, 2, 16, 240, 245, 255, "EXTRA ENERGY UNIT"); ey += 18; }
    if (cmdr.docking_comp) { vec_text(52, ey, 2, 16, 240, 245, 255, "DOCKING COMPUTERS"); ey += 18; }
    if (cmdr.gal_hyper)    { vec_text(52, ey, 2, 16, 240, 245, 255, "GALACTIC HYPERDRIVE"); }

    if (toast_timer > 0) { toast_timer--; vec_text_center(404, 2, 18, 255, 224, 96, toast); }
    vec_text_center(422, 2, 16, 145, 162, 186, "S: SAVE COMMANDER (DEVICE 4)   L: LOAD COMMANDER");
    draw_nav_footer();
    vec_end();
    vec_submit_list(v2_buf);
}

/* --- Input Handling --- */

static void cycle_target_system(int dir)
{
    const planet_info *cur = &galaxy[cmdr.planet_idx];
    for (int step = 1; step <= 256; step++) {
        int idx = (cmdr.target_idx + dir * step + 256) & 255;
        if (uni_distance(cur, &galaxy[idx]) <= 70) {
            cmdr.target_idx = (uint8_t)idx;
            return;
        }
    }
}

static void buy_equipment(uint8_t idx)
{
    if (!docked) { set_toast("MUST BE DOCKED TO EQUIP"); return; }
    const planet_info *p = &galaxy[cmdr.planet_idx];
    if (p->techlev < EQUIPMENT[idx].min_tech) { set_toast("TECH LEVEL TOO LOW"); return; }
    uint32_t price = EQUIPMENT[idx].price;
    if (idx == 0) {
        uint32_t need = (uint32_t)(70 - cmdr.fuel);
        if (need == 0) { set_toast("FUEL TANK FULL"); return; }
        price = need * 2;
    }
    if (cmdr.credits < price) { set_toast("INSUFFICIENT CREDITS"); return; }
    switch (idx) {
    case 0: cmdr.fuel = 70; break;
    case 1: if (cmdr.missiles >= 4) { set_toast("MISSILE RACK FULL"); return; } cmdr.missiles++; break;
    case 2: if (cmdr.cargo_cap >= 35) return; cmdr.cargo_cap = 35; break;
    case 3: if (cmdr.ecm) return; cmdr.ecm = 1; break;
    case 4: cmdr.laser_type = 1; break;
    case 5: if (cmdr.scoops) return; cmdr.scoops = 1; break;
    case 6: if (cmdr.escape_pod) return; cmdr.escape_pod = 1; break;
    case 7: if (cmdr.energy_bomb) return; cmdr.energy_bomb = 1; break;
    case 8: if (cmdr.energy_unit) return; cmdr.energy_unit = 1; break;
    case 9: if (cmdr.docking_comp) return; cmdr.docking_comp = 1; break;
    case 10: if (cmdr.gal_hyper) return; cmdr.gal_hyper = 1; break;
    case 11: cmdr.laser_type = 3; break;
    }
    cmdr.credits -= price;
    sfx_beep(880);
    set_toast("EQUIPMENT FITTED");
}

static void handle_key(uint16_t key, uint8_t down)
{
    /* Continuous flight controls */
    if (key == KEY_S || key == KEY_UP)    k_pitch_up = down;
    if (key == KEY_X || key == KEY_DOWN)  k_pitch_dn = down;
    if (key == KEY_COMMA || key == KEY_LEFT)  k_roll_l = down;
    if (key == KEY_DOT   || key == KEY_RIGHT) k_roll_r = down;
    if (key == KEY_SPACE) k_spd_up = down;
    if (key == KEY_SLASH || key == KEY_Z) k_spd_dn = down;
    if (key == KEY_A || key == KEY_ENTER) k_fire = down;

    if (!down) return;

    if (key == KEY_W) { wireframe_mode ^= 1; set_toast(wireframe_mode ? "EDGES ON" : "EDGES OFF (FACES NEED HOST FILL)"); return; }
    if (key == KEY_P) {
        phosphor_mode ^= 1;
        apply_display_style();
        set_toast(phosphor_mode ? "PHOSPHOR VECTOR MODE" : "SOLID 3D MODE");
        return;
    }

    /* Title screen */
    if (screen == SCR_TITLE) {
        if (key == KEY_SPACE || key == KEY_ENTER || key == KEY_1) { enter_system_space(1); return; }
        if (key == KEY_8 || key == KEY_V) { screen = SCR_ENCYCLOPEDIA; return; }
        if (key == KEY_L) {
            if (cmdr_load_record(&cmdr)) {
                uni_gen_galaxy(cmdr.galaxy, galaxy);
                dock_at_station();
                set_toast("COMMANDER LOADED");
            } else {
                set_toast("NO SAVED COMMANDER");
            }
            return;
        }
        return;
    }

    /* Global view switching (1..8 or F1..F8) */
    if (key == KEY_1 || key == KEY_F1) {
        if (docked) enter_system_space(1);
        else screen = SCR_SPACE;
        return;
    }
    if (key == KEY_2 || key == KEY_F2) { screen = SCR_MARKET; sel_idx = 0; return; }
    if (key == KEY_3 || key == KEY_F3) { screen = SCR_EQUIP;  sel_idx = 0; return; }
    if (key == KEY_4 || key == KEY_F4) { screen = SCR_LOCAL_CHART; return; }
    if (key == KEY_5 || key == KEY_F5) { screen = SCR_GAL_CHART;   return; }
    if (key == KEY_6 || key == KEY_F6) { screen = SCR_SYSTEM_DATA; return; }
    if (key == KEY_7 || key == KEY_F7) { screen = SCR_STATUS;      return; }
    if (key == KEY_8 || key == KEY_F8) { screen = SCR_ENCYCLOPEDIA; return; }

    /* Screen-specific keys */
    if (screen == SCR_SPACE) {
        if (key == KEY_T && cmdr.missiles > 0) {
            missile_armed = 1; locked_ent = -1;
            set_toast("MISSILE ARMED - AIM AT TARGET");
            sfx_beep(620);
        } else if (key == KEY_U) {
            missile_armed = 0; locked_ent = -1;
            set_toast("MISSILE UNARMED");
        } else if (key == KEY_M && locked_ent >= 0 && cmdr.missiles > 0) {
            int idx = spawn_entity(21, 0, -40, 120, 0);
            if (idx >= 0) {
                ents[idx].target_ent = locked_ent;
                ents[idx].ttl = 180;
                cmdr.missiles--;
                missile_armed = 0;
                set_toast("MISSILE FIRED!");
                sfx_beep(960);
            }
        } else if (key == KEY_E && cmdr.ecm) {
            ecm_timer = 45;
            for (int i = 0; i < MAX_ENTITIES; i++)
                if (ents[i].active && SHIP_CLASSES[ents[i].cls].role == ROLE_MISSILE) ents[i].active = 0;
            sfx_beep(1400);
            set_toast("E.C.M. ACTIVATED");
        } else if (key == KEY_C) {
            dock_auto ^= 1;
            danube_step = 0; danube_tick = 0;
            set_toast(dock_auto ? "DOCKING COMPUTER ENGAGED" : "MANUAL FLIGHT");
        } else if (key == KEY_H) {
            uint16_t d = uni_distance(&galaxy[cmdr.planet_idx], &galaxy[cmdr.target_idx]);
            if (cmdr.target_idx == cmdr.planet_idx) { set_toast("SELECT DESTINATION ON CHART (4)"); }
            else if (d > cmdr.fuel) { set_toast("OUT OF FUEL RANGE"); }
            else {
                cmdr.fuel -= (uint8_t)d;
                cmdr.planet_idx = cmdr.target_idx;
                sfx_beep(520);
                enter_system_space(0);
            }
        } else if (key == KEY_G && cmdr.gal_hyper) {
            cmdr.gal_hyper = 0;
            cmdr.galaxy = (uint8_t)((cmdr.galaxy + 1) & 7);
            uni_gen_galaxy(cmdr.galaxy, galaxy);
            cmdr.planet_idx = 7; cmdr.target_idx = 7;
            enter_system_space(0);
            set_toast("GALACTIC HYPERSPACE!");
        }
    } else if (screen == SCR_MARKET) {
        if (key == KEY_UP && sel_idx > 0) sel_idx--;
        if (key == KEY_DOWN && sel_idx < NUM_COMMODITIES - 1) sel_idx++;
        if ((key == KEY_RIGHT || key == KEY_B) && docked) {
            if (mkt_qty[sel_idx] == 0) set_toast("OUT OF STOCK");
            else if (cmdr.credits < mkt_price[sel_idx]) set_toast("INSUFFICIENT CREDITS");
            else if (COMMODITIES[sel_idx].unit == 0 && cmdr_cargo_used(&cmdr) >= cmdr.cargo_cap) set_toast("CARGO HOLD FULL");
            else {
                cmdr.credits -= mkt_price[sel_idx];
                cmdr.cargo[sel_idx]++;
                mkt_qty[sel_idx]--;
                sfx_beep(760);
            }
        }
        if ((key == KEY_LEFT || key == KEY_S) && docked) {
            if (cmdr.cargo[sel_idx] > 0) {
                cmdr.cargo[sel_idx]--;
                cmdr.credits += mkt_price[sel_idx];
                mkt_qty[sel_idx]++;
                sfx_beep(600);
            }
        }
    } else if (screen == SCR_EQUIP) {
        if (key == KEY_UP && sel_idx > 0) sel_idx--;
        if (key == KEY_DOWN && sel_idx < NUM_EQUIP - 1) sel_idx++;
        if (key == KEY_ENTER || key == KEY_B) buy_equipment(sel_idx);
    } else if (screen == SCR_LOCAL_CHART || screen == SCR_GAL_CHART) {
        if (key == KEY_RIGHT || key == KEY_DOWN) cycle_target_system(1);
        if (key == KEY_LEFT  || key == KEY_UP)   cycle_target_system(-1);
        if (key == KEY_H && !docked) {
            screen = SCR_SPACE;
            handle_key(KEY_H, 1);
        }
    } else if (screen == SCR_STATUS) {
        if (key == KEY_S) set_toast(cmdr_save_record(&cmdr) ? "COMMANDER SAVED" : "SAVE UNAVAILABLE");
        if (key == KEY_L) {
            if (cmdr_load_record(&cmdr)) {
                uni_gen_galaxy(cmdr.galaxy, galaxy);
                set_toast("COMMANDER LOADED");
            } else set_toast("NO SAVED COMMANDER");
        }
    } else if (screen == SCR_ENCYCLOPEDIA) {
        if (key == KEY_RIGHT || key == KEY_SPACE) enc_mdl = (uint8_t)((enc_mdl + 1) % ARC_MODEL_COUNT);
        if (key == KEY_LEFT) enc_mdl = (uint8_t)((enc_mdl + ARC_MODEL_COUNT - 1) % ARC_MODEL_COUNT);
        if (key == KEY_ESCAPE) screen = docked ? SCR_TITLE : SCR_SPACE;
    }
}

void main(void)
{
    static const uint8_t pal[9][3] = {
        {   0,   0,   0 }, /* 0: black */
        { 236, 240, 248 }, /* 1: white */
        { 255, 224,  70 }, /* 2: yellow */
        {  90, 215, 250 }, /* 3: cyan */
        {  80, 230, 120 }, /* 4: green */
        { 245,  76,  70 }, /* 5: red */
        { 245, 150,  60 }, /* 6: orange */
        { 130, 142, 162 }, /* 7: grey */
        {  70, 120, 200 }, /* 8: blue */
    };
    term_palette_set(0, pal, 9);
    term_cmd(TERM_CURSOR_OFF);
    vec_style(VEC_STYLE_CLEAN);
    sound_init();

    cmdr_init_jameson(&cmdr);
    uni_gen_galaxy(cmdr.galaxy, galaxy);
    uni_gen_market(&galaxy[cmdr.planet_idx], galaxy[cmdr.planet_idx].fluct, mkt_price, mkt_qty);
    mat_ident(enc_mat);

    for (;;) {
        terse_event ev;
        while (terse_event_pop(&ev)) {
            if (ev.type == EV_KEY_DOWN) handle_key(ev.a, 1);
            else if (ev.type == EV_KEY_UP) handle_key(ev.a, 0);
            else if (ev.type == EV_POINTER && screen == SCR_SPACE) k_fire = (ev.c & 1) ? 1 : 0;
        }

        frame_no++;
        tick_sfx();
        switch (screen) {
        case SCR_TITLE:        render_title(); break;
        case SCR_SPACE:        step_space(); render_space_frame(); break;
        case SCR_MARKET:       render_market(); break;
        case SCR_EQUIP:        render_equip(); break;
        case SCR_LOCAL_CHART:  render_local_chart(); break;
        case SCR_GAL_CHART:    render_gal_chart(); break;
        case SCR_SYSTEM_DATA:  render_system_data(); break;
        case SCR_STATUS:       render_status(); break;
        case SCR_ENCYCLOPEDIA: render_encyclopedia(); break;
        }

        terse_wait_frame();
    }
}
