/* arcelite.c: Acorn Archimedes Elite port for Terse32 (RV32IMC + Devices 2, 3, 4, 6, 9).
 *
 * Uses the original 80 Acorn Archimedes Elite 3D ship/station models (B5052480.C) with
 * RISC OS VIDC1 256-colour palettes, authentic 8-galaxy procedural universe (universe.c),
 * 3D solid-polygon rendering via Device 9 (--3d-fill --3d-shade), 2D cockpit/radar
 * scanner via Device 3, terminal screens via Device 2, persistent Commander JAMESON saves
 * via Device 4, and SCC audio via Device 6.
 *
 * The 3D maths is Device 9's (version 1, spec/vector3d.md §vector3d.v1): ships turn
 * and fly by Place, Rotate and Frame in a list that is measured, not shown; the cockpit
 * view is a View whose Marks, Bodies, Rays and Nears say where everything is, what the
 * laser hits, what a missile locks on, when the ship docks or scoops. Ship models are
 * kept in the device once and called. The game keeps world positions and orientations
 * and does no matrix or projection arithmetic of its own.
 *
 * Credits: Elite by Ian Bell and David Braben; Archimedes Elite by Warren Burch and
 * Clive Gringras (Hybrid, 1991); ship models from Ian Bell's Elite archive (b5052480).
 * This is an unofficial, free, non-commercial port: nothing here is for sale. */

/* terse build: --ram-pages 16
 * terse build: --device 2:0 --device 3:0 --device 9:1
 * terse build: --optional 4:0 --optional 6:0 */

#include <stdint.h>
#include "terse.h"
#include "universe.h"
#include "ships_data.h"

#define U 16 /* sixteenths per screen unit */
#define W 8  /* sixteenths per unit of the original game's space */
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
    int32_t pos[3];       /* world, sixteenths: x right, y down, z ahead at launch */
    int16_t mat[9];       /* orientation, body to world (Q14 rows) */
    int32_t vel[3];       /* drift per frame (debris) */
    int16_t hull;
    int16_t speed;
    int16_t ttl;          /* >0 for debris/missiles */
    int16_t pitch, roll, yaw; /* this frame's turn, 1/65,536 of a turn */
    uint8_t fire_cd;
    int8_t  target_ent;   /* for missiles */
} entity;

/* Result ids. The cockpit list: entity i at i, then the planet,
 * the sun and the queries. */
enum {
    R_PLANET = MAX_ENTITIES, R_SUN,
    R_LASER, R_LOCK, R_SCOOP, R_MAX
};
/* The flight list: entity i's new axes, new position and where
 * the player (a missile's target) lies from it; the player; the
 * stars. */
enum {
    F_AXES = 0, F_NEXT = 16, F_REL = 32, F_PLAYER = 48,
    F_PLAYER_NEXT, F_STAR, F_MAX = F_STAR + NUM_STARS
};
/* Body masks: what each query looks for. */
enum { M_SHIP = 1, M_STATION = 2, M_CARGO = 4 };

/* Camera space is shown with the player at (320, 160, -420): the original's view. */
#define OX (320 * U)
#define OY (160 * U)
#define OZ (-420 * U)

static const int16_t IDENT[9] = { V3_ONE, 0, 0, 0, V3_ONE, 0, 0, 0, V3_ONE };
static const int32_t ORIGIN[3];

/* --- Global state --- */
static planet_info galaxy[256];
static commander_state cmdr;
static uint16_t mkt_price[NUM_COMMODITIES];
static uint8_t  mkt_qty[NUM_COMMODITIES];

static entity ents[MAX_ENTITIES];
static int16_t stars[NUM_STARS][3]; /* camera space */
static int32_t planet_pos[3];       /* sky: seen turning, never nearer */
static int32_t sun_pos[3];
static int32_t pl_pos[3];
static int16_t pl_mat[9];
static v3_rec  cam[R_MAX];          /* the cockpit list's results */
static v3_rec  fly[F_MAX];          /* the flight list's results */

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
static int32_t  pl_pitch = 0;     /* -165..165 of 65,536 of a turn per frame */
static int32_t  pl_roll  = 0;     /* -216..216 */
static int16_t  pl_fshield = 100;
static int16_t  pl_ashield = 100;
static int16_t  pl_energy  = 256; /* 4 banks of 64 */
static int16_t  pl_ltemp   = 0;   /* 0..100 */
static int16_t  pl_ctemp   = 15;  /* 0..100 */

/* UI selection state */
static uint8_t  sel_idx = 0;
static uint8_t  enc_mdl = MDL_COBRA;
static uint32_t frame_no = 0;
static uint32_t rng_state = 0x12345678u;

/* Toast message */
static char     toast[48];
static uint16_t toast_timer = 0;

/* Held keys */
static uint8_t k_pitch_up, k_pitch_dn, k_roll_l, k_roll_r, k_spd_up, k_spd_dn, k_fire;

#ifdef ARC_MOUSE
/* Mouse flight (arcelite_mouse.c): the laser and the missile lock aim at
 * the pointer; past a ring around the sight the ship turns towards it. */
#define AIM_RING 70   /* screen units: inside it the ship holds its course */
#define AIM_FULL 130  /* further than the ring: full turn rate */
static int16_t m_x = 320, m_y = 160; /* the pointer, screen units, kept in the space view */
static uint8_t m_buttons, m_seen, m_click; /* m_click: a press not yet fired */
static int32_t pl_yaw = 0;           /* -165..165, as pl_pitch */
static uint16_t aim_yaw, aim_pitch;  /* from the reference eye through the pointer */

static uint32_t isqrt32(uint32_t v)
{
    uint32_t r = 0, b = 1u << 30;
    while (b > v) b >>= 2;
    while (b) {
        if (v >= r + b) { v -= r + b; r = (r >> 1) + b; } else r >>= 1;
        b >>= 2;
    }
    return r;
}

/* atan(y / x) in 1/65,536 of a turn, for x > 0 and |y| <= x (within 0.25 degree). */
static int32_t atan_turn(int32_t y, int32_t x)
{
    int32_t t = y * 16384 / x, at = t < 0 ? -t : t;
    return t * (8192 + 2847 * (16384 - at) / 16384) / 16384;
}

/* The pointer as aim and as stick. The aim is the direction from the
 * reference eye (camera space (0, 80, -540) screen units) through the
 * pointer on the glass, so the laser hits what is drawn under it. */
static void mouse_steer(void)
{
    int32_t ex = m_x - 320, ey = m_y - 240;
    int32_t h = (int32_t)isqrt32((uint32_t)(ex * ex + 960 * 960));
    aim_yaw = (uint16_t)atan_turn(ex, 960);
    aim_pitch = (uint16_t)atan_turn(-ey, h);

    int32_t dx = m_x - 320, dy = m_y - 160;
    int32_t d = (int32_t)isqrt32((uint32_t)(dx * dx + dy * dy));
    int32_t ty = 0, tp = 0;
    if (m_seen && d > AIM_RING) {
        int32_t k = (d - AIM_RING) * 165 / AIM_FULL;
        if (k > 165) k = 165;
        ty = dx * k / d;
        tp = -dy * k / d;
    }
    if (ty == 0) pl_yaw = (pl_yaw * 7) / 8;
    else pl_yaw += (ty > pl_yaw) ? (ty - pl_yaw > 24 ? 24 : ty - pl_yaw) : (ty - pl_yaw < -24 ? -24 : ty - pl_yaw);
    if (tp != 0 && !k_pitch_up && !k_pitch_dn)
        pl_pitch += (tp > pl_pitch) ? (tp - pl_pitch > 18 ? 18 : tp - pl_pitch) : (tp - pl_pitch < -18 ? -18 : tp - pl_pitch);
}
#endif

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
static int32_t rnd(int32_t lo, int32_t span) { return lo + (int32_t)(rng() % (uint32_t)span); }

/* A point in the player's frame (sixteenths), in the world. */
static void ahead(int32_t out[3], int32_t x, int32_t y, int32_t z)
{
    for (int k = 0; k < 3; k++)
        out[k] = pl_pos[k] + ((pl_mat[3 * k] * x + pl_mat[3 * k + 1] * y + pl_mat[3 * k + 2] * z) >> 14);
}

static void set_toast(const char *msg)
{
    int i = 0;
    while (msg[i] && i < 47) { toast[i] = msg[i]; i++; }
    toast[i] = 0;
    toast_timer = 150;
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

static int spawn_entity(uint8_t cls, const int32_t pos[3], uint8_t hostile)
{
    for (int i = 0; i < MAX_ENTITIES; i++) {
        if (!ents[i].active) {
            entity *e = &ents[i];
            memset(e, 0, sizeof(*e));
            memset(&cam[i], 0, sizeof(cam[i]));
            e->active = 1;
            e->cls = cls;
            e->mdl_override = 0xFF;
            e->hostile = hostile;
            memcpy(e->pos, pos, sizeof(e->pos));
            memcpy(e->mat, IDENT, sizeof(e->mat));
            e->hull = SHIP_CLASSES[cls].max_hull;
            e->speed = SHIP_CLASSES[cls].max_speed / 2;
            e->target_ent = -1;
            return i;
        }
    }
    return -1;
}

static int spawn_at(uint8_t cls, int32_t x, int32_t y, int32_t z, uint8_t hostile)
{
    int32_t p[3];
    ahead(p, x * W, y * W, z * W);
    return spawn_entity(cls, p, hostile);
}

static void spawn_explosion(const int32_t pos[3])
{
    static const uint8_t dmdls[4] = { MDL_REDTRIANGLE, MDL_YELLOWTRIANGLE, MDL_WHITETRIANGLE, MDL_GREYTRIANGLE };
    for (int k = 0; k < 4; k++) {
        int idx = spawn_entity(22, pos, 0);
        if (idx >= 0) {
            ents[idx].mdl_override = dmdls[k];
            for (int j = 0; j < 3; j++) ents[idx].vel[j] = rnd(-16, 33) * W;
            ents[idx].ttl = 38 + (int16_t)(rng() % 20);
        }
    }
    sfx_explosion();
}

static void new_star(int16_t s[3], int16_t z)
{
    s[0] = (int16_t)(rnd(-700, 1400) * W);
    s[1] = (int16_t)(rnd(-450, 900) * W);
    s[2] = z;
}

/* Where the original's flatter sky projection (x' = 320 + 480 x / z,
 * y' = 160 - 480 y / z, y up) put a planet, as a camera-space point. */
static void sky(int32_t out[3], int32_t x, int32_t y, int32_t z)
{
    out[0] = x * W;
    out[1] = 1280 - y * W - z * 4 / 3;
    out[2] = (2 * z - 1080) * W;
}

static void enter_system_space(uint8_t from_dock)
{
    memset(ents, 0, sizeof(ents));
    memset(cam, 0, sizeof(cam));
    for (int i = 0; i < NUM_STARS; i++) new_star(stars[i], (int16_t)(rnd(120, 1400) * W));
    memset(pl_pos, 0, sizeof(pl_pos));
    memcpy(pl_mat, IDENT, sizeof(pl_mat));
    pl_speed = from_dock ? 18 : 22;
    pl_pitch = 0; pl_roll = 0;
#ifdef ARC_MOUSE
    pl_yaw = 0;
#endif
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
        spawn_at(st_cls, 320, -120, 1650, 0);
        sky(planet_pos, -2400, 400, 6500);
    } else {
        spawn_at(st_cls, 260, -140, 2100, 0);
        sky(planet_pos, -1800, 200, 5200);
    }
    sky(sun_pos, 3600, 1800, 7800);

    /* Spawn local Archimedes ships based on government danger */
    int n_pirates = (p->govtype <= 2) ? 3 : (p->govtype <= 4) ? 2 : 1;
    static const uint8_t pirate_pool[] = { 4, 5, 6, 8, 13, 15 };
    static const uint8_t trader_pool[] = { 2, 7, 10, 12, 14, 17 };
    for (int i = 0; i < n_pirates; i++)
        spawn_at(pirate_pool[rng() % sizeof(pirate_pool)], rnd(-350, 700), rnd(-240, 300), 1100 + i * 320, 1);
    /* Friendly trader + Viper patrol + Asteroid */
    spawn_at(trader_pool[rng() % sizeof(trader_pool)], -240, -90, 1250, 0);
    spawn_at(3, 140, 20, 1050, 0);   /* Viper */
    spawn_at(19, -320, 40, 1450, 0); /* Asteroid */

    screen = SCR_SPACE;
    set_toast(from_dock ? "LAUNCHED FROM STATION" : "HYPERSPACE COMPLETE");
}

static void dock_at_station(void)
{
    docked = 1;
    dock_auto = 0;
    pl_speed = 0; pl_pitch = 0; pl_roll = 0;
#ifdef ARC_MOUSE
    pl_yaw = 0;
#endif
    pl_fshield = 100; pl_ashield = 100; pl_energy = 256; pl_ltemp = 0;
    uni_gen_market(&galaxy[cmdr.planet_idx], (uint8_t)(galaxy[cmdr.planet_idx].fluct ^ (frame_no & 0x3F)), mkt_price, mkt_qty);
    screen = SCR_MARKET;
    sel_idx = 0;
    sfx_beep(660);
    set_toast("DOCKING COMPLETE");
}

static void destroy(int i, int kills, const char *msg)
{
    entity *e = &ents[i];
    uint16_t b = SHIP_CLASSES[e->cls].bounty;
    uint8_t role = SHIP_CLASSES[e->cls].role;
    e->active = 0;
    if (locked_ent == i) locked_ent = -1;
    spawn_explosion(e->pos);
    if (role == ROLE_ASTEROID) {
        spawn_entity(20, e->pos, 0); /* Cargo pod */
    } else if (b > 0) {
        cmdr.credits += b;
        cmdr.kills += (role == ROLE_THARGOID) ? 8 : kills;
        set_toast(msg);
    }
}

/* --- Flight: the display turns and moves everything (a list measured, not shown) --- */

static void fly_world(void)
{
    int16_t step = (int16_t)(((pl_speed + 1) >> 1) * W);
    v3_begin(v3_buf, sizeof(v3_buf));
    /* The player turns about its own axes, flies along its nose */
    v3_push();
    v3_place(pl_pos, pl_mat);
    v3_rotate(V3_AXIS_Z, (uint16_t)pl_roll);
    v3_rotate(V3_AXIS_X, (uint16_t)pl_pitch);
#ifdef ARC_MOUSE
    v3_rotate(V3_AXIS_Y, (uint16_t)pl_yaw);
#endif
    v3_frame(F_PLAYER);
    v3_mark(F_PLAYER_NEXT, 0, 0, step);
    v3_pop();
    /* So does every ship */
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        if (!e->active) continue;
        uint8_t role = SHIP_CLASSES[e->cls].role;
        int16_t go = 0;
        if (role >= ROLE_TRADER && role <= ROLE_THARGOID)
            go = (int16_t)(((e->speed + 1) >> 1) * W);
        v3_push();
        v3_place(e->pos, e->mat);
        v3_rotate(V3_AXIS_X, (uint16_t)e->pitch);
        v3_rotate(V3_AXIS_Z, (uint16_t)e->roll);
        v3_rotate(V3_AXIS_Y, (uint16_t)e->yaw);
        v3_frame(F_AXES + i);
        v3_mark(F_NEXT + i, 0, 0, go);
        v3_pop();
    }
    /* Stars live in camera space: turned against the player and
     * streamed past. */
    v3_push(); v3_translate(0, 0, -step);
#ifdef ARC_MOUSE
    v3_rotate(V3_AXIS_Y, (uint16_t)-pl_yaw);
#endif
    v3_rotate(V3_AXIS_X, (uint16_t)-pl_pitch);
    v3_rotate(V3_AXIS_Z, (uint16_t)-pl_roll);
    for (int k = 0; k < NUM_STARS; k++)
        v3_mark(F_STAR + k, stars[k][0], stars[k][1], stars[k][2]);
    v3_pop();
    /* Where the player lies seen from each hostile ship; where a
     * missile's target lies. */
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        uint8_t role = SHIP_CLASSES[e->cls].role;
        int armed = role >= ROLE_TRADER
                    && role <= ROLE_THARGOID;
        int8_t t = e->target_ent;
        if (e->active && role == ROLE_MISSILE
            && t >= 0 && ents[t].active) {
            v3_view(0, 0, 0, e->pos, IDENT);
            v3_place(ents[t].pos, IDENT);
        } else if (e->active && e->hostile && armed) {
            v3_view(0, 0, 0, e->pos, e->mat);
            v3_place(pl_pos, IDENT);
        } else continue;
        v3_mark(F_REL + i, 0, 0, 0);
    }
    v3_end();
    v3_measure(v3_buf, v3_length(v3_buf), fly, F_MAX);

    memcpy(pl_mat, fly[F_PLAYER].f.m, sizeof(pl_mat));
    memcpy(pl_pos, fly[F_PLAYER_NEXT].p.q, sizeof(pl_pos));
    for (int k = 0; k < NUM_STARS; k++) {
        const int32_t *q = fly[F_STAR + k].p.q;
        if (q[2] < 40 * W) new_star(stars[k], 1450 * W);
        else for (int j = 0; j < 3; j++) stars[k][j] = (int16_t)q[j];
    }
    for (int i = 0; i < MAX_ENTITIES; i++) {
        if (!ents[i].active) continue;
        memcpy(ents[i].mat, fly[F_AXES + i].f.m, sizeof(ents[i].mat));
        memcpy(ents[i].pos, fly[F_NEXT + i].p.q, sizeof(ents[i].pos));
    }
}

/* --- Simulation Step (Space) --- */

static void step_space(void)
{
    /* Controls */
    if (k_pitch_up)      { pl_pitch += 18; if (pl_pitch > 165) pl_pitch = 165; }
    else if (k_pitch_dn) { pl_pitch -= 18; if (pl_pitch < -165) pl_pitch = -165; }
    else                 { pl_pitch = (pl_pitch * 7) / 8; }

    if (k_roll_l)        { pl_roll -= 23; if (pl_roll < -216) pl_roll = -216; }
    else if (k_roll_r)   { pl_roll += 23; if (pl_roll > 216) pl_roll = 216; }
    else                 { pl_roll = (pl_roll * 7) / 8; }

    if (k_spd_up && pl_speed < 40) pl_speed++;
    if (k_spd_dn && pl_speed > 0)  pl_speed--;

    /* Gamepad support */
    terse_pad pad;
    terse_pad_read(0, &pad);
    if (pad.connected) {
        if (pad.lx < -20 || pad.lx > 20) pl_roll = (int32_t)pad.lx * 2;
        if (pad.ly < -20 || pad.ly > 20) pl_pitch = -(int32_t)pad.ly * 4 / 3;
        if (pad.buttons & PAD_A) k_fire = 1;
    }
#ifdef ARC_MOUSE
    mouse_steer();
#endif

    /* The station where the cockpit sees it (its Body record: camera space,
     * y down), and the original's docking boxes around the slot. */
    const int32_t *st = cam[0].p.q;
    int station = ents[0].active && SHIP_CLASSES[ents[0].cls].role == ROLE_STATION && (cam[0].flags & V3_VALID);

    /* Docking computer autopilot: roll and pitch towards the station */
    if (dock_auto) {
        tick_blue_danube();
        if (station) {
            pl_speed = 24;
            /* Twice the nominal 89: the original's flooring Q14 multiplies
             * slid the station across by about as much again each frame,
             * so this docks when the original did (about frame 120). */
            pl_roll  = (st[0] > 40 * W) ? 178 : (st[0] < -40 * W) ? -178 : 0;
            pl_pitch = (st[1] < -40 * W) ? 76 : (st[1] > 40 * W) ? -76 : 0;
#ifdef ARC_MOUSE
            pl_yaw = 0;
#endif
            if (st[2] < 360 * W && iabs32(st[0]) < 240 * W && iabs32(st[1]) < 240 * W) { dock_at_station(); return; }
        } else {
            dock_auto = 0;
        }
    }
    if (station && st[2] > 0 && st[2] < 320 * W && iabs32(st[0]) < 190 * W && iabs32(st[1]) < 190 * W) { dock_at_station(); return; }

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

    /* Firing laser: the cockpit list's ray says what is under the crosshair */
#ifdef ARC_MOUSE
    /* A click fires once even when its release came in the same frame */
    int fire = k_fire || m_click;
    if (laser_flash == 0) m_click = 0;
    if (fire && laser_flash == 0 && pl_ltemp < 92) {
#else
    if (k_fire && laser_flash == 0 && pl_ltemp < 92) {
#endif
        laser_flash = (cmdr.laser_type == 1 || cmdr.laser_type == 3) ? 4 : 7;
        pl_ltemp += (cmdr.laser_type == 3) ? 6 : 8;
        sfx_laser();
        int dmg = (cmdr.laser_type == 3) ? 28 : (cmdr.laser_type == 1) ? 18 : 12;
        if (cam[R_LASER].flags & V3_HIT) {
            entity *e = &ents[cam[R_LASER].other];
            laser_hit_flash = 5;
            if (SHIP_CLASSES[e->cls].role == ROLE_STATION) {
                set_toast("STATION HOSTILE! VIPERS LAUNCHED!");
                cmdr.legal = 60;
                spawn_entity(3, e->pos, 1);
            } else {
                e->hostile = 1;
                e->hull -= dmg;
                if (e->hull <= 0) destroy(cam[R_LASER].other, 2, "RIGHT ON, COMMANDER!");
            }
        }
    }

    /* Fuel scoop collection for cargo pods */
    if ((cam[R_SCOOP].flags & V3_HIT) && cmdr.scoops && ents[cam[R_SCOOP].other].active) {
        if (cmdr_cargo_used(&cmdr) < cmdr.cargo_cap) {
            cmdr.cargo[rng() % 13]++;
            set_toast("CARGO SCOOPED!");
            sfx_beep(880);
        }
        ents[cam[R_SCOOP].other].active = 0;
    }

    /* Each kind turns its own way this frame */
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        switch (SHIP_CLASSES[e->cls].role) {
        case ROLE_STATION:  e->pitch = 0;   e->roll = 48;  e->yaw = 0; break; /* slow spin about the docking axis */
        case ROLE_DEBRIS:   e->pitch = 140; e->roll = 185; e->yaw = 0; break;
        case ROLE_ASTEROID:
        case ROLE_CARGO:    e->pitch = 31;  e->roll = 41;  e->yaw = 0; break;
        case ROLE_MISSILE:  break;
        default: if (!e->hostile) { e->pitch = 9; e->roll = 15; e->yaw = 20; } /* gentle patrol orbit */
        }
    }

    fly_world();

    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        if (!e->active) continue;
        const ship_class *sc = &SHIP_CLASSES[e->cls];
        const v3_rec *rel = &fly[F_REL + i];

        if (sc->role == ROLE_DEBRIS) {
            for (int k = 0; k < 3; k++) e->pos[k] += e->vel[k];
            if (--e->ttl <= 0) e->active = 0;
            continue;
        }

        if (sc->role == ROLE_MISSILE) {
            if (rel->flags & V3_VALID) {
                if (rel->p.dist < 130 * W) {
                    e->active = 0;
                    destroy(e->target_ent, 3, "MISSILE HIT! RIGHT ON!");
                    continue;
                }
                for (int k = 0; k < 3; k++) e->pos[k] += rel->p.q[k] * (42 * W) / (int32_t)rel->p.dist;
            }
            if (--e->ttl <= 0) e->active = 0;
            continue;
        }

        if (e->hostile && (rel->flags & V3_VALID)) {
            /* Turn toward the player when far, peel off when close; deadzone avoids jitter */
            const int32_t *to_p = rel->p.q;
            int32_t d = (int32_t)(rel->p.dist / W);
            int32_t steer = (d < 554) ? -1 : 1;
            e->pitch = (int16_t)((to_p[1] < -60 * W ? 35 : to_p[1] > 60 * W ? -35 : 0) * steer);
            e->yaw   = (int16_t)((to_p[0] > 60 * W ? 35 : to_p[0] < -60 * W ? -35 : 0) * steer);
            e->roll  = 19;

            /* Enemy laser fire */
            if (e->fire_cd > 0) e->fire_cd--;
            else if (d > 452 && d < 1752 && to_p[2] > 0 && iabs32(to_p[0]) < 260 * W) {
                e->fire_cd = 45 + (uint8_t)(rng() % 35);
                damage_flash = 6;
                int dmg = sc->laser * 3;
                int16_t *shield = (cam[i].p.q[2] >= 0) ? &pl_fshield : &pl_ashield;
                if (*shield >= dmg) *shield -= dmg;
                else { pl_energy -= (dmg - *shield) * 2; *shield = 0; }
                sfx_beep(220);
                if (pl_energy <= 0) {
                    set_toast("SHIP DESTROYED - ESCAPE POD TO LAVE");
                    cmdr_init_jameson(&cmdr);
                    uni_gen_galaxy(cmdr.galaxy, galaxy);
                    dock_at_station();
                    return;
                }
            }
        }

        /* Keep ships within radar bounds */
        const int32_t *q = cam[i].p.q;
        if ((cam[i].flags & V3_VALID) && (iabs32(q[0]) > 4200 * W || iabs32(q[1]) > 4200 * W || iabs32(q[2]) > 4200 * W)) {
            ahead(e->pos, rnd(-700, 1400) * W, rnd(-350, 700) * W, rnd(1600, 800) * W);
            cam[i].flags = 0;
        }
    }

    /* Missile lock: the cockpit list's lock ray */
    if (missile_armed && locked_ent < 0 && (cam[R_LOCK].flags & V3_HIT)) {
        locked_ent = (int8_t)cam[R_LOCK].other;
        sfx_beep(1100);
        set_toast("MISSILE LOCKED!");
    }
}

/* --- Ship models: kept in the device once, called by number --- */

static void keep_models(void)
{
    static uint8_t buf[4096];
    for (int k = 0; k < ARC_MODEL_COUNT; k++) {
        const arc_model *m = &arc_models[k];
        int last = -1;
        v3_begin(buf, sizeof(buf));
        v3_width(14);
        for (int i = 0; i < m->t_cnt; i++) {
            const uint8_t *t = arc_tris[m->t_off + i];
            if (t[3] != last) {
                uint8_t cr = vidc_rgb[t[3]][0], cg = vidc_rgb[t[3]][1], cb = vidc_rgb[t[3]][2];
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
                last = t[3];
            }
            int16_t c[3][3];
            for (int j = 0; j < 3; j++) {
                const int16_t *v = arc_verts[m->v_off + t[j]];
                /* the models' y is up */
                c[j][0] = v[0];
                c[j][1] = (int16_t)-v[1];
                c[j][2] = v[2];
            }
            uint8_t edges = 0;
            if (wireframe_mode || phosphor_mode)
                edges = arc_emasks[m->t_off + i];
            v3_facet3(edges, c[0], c[1], c[2]);
        }
        v3_end();
        v3_keep((uint8_t)k, buf, v3_length(buf));
    }
}

/* --- The cockpit view (Device 9), measured as it is shown --- */

static void draw_space_3d(void)
{
    v3_begin(v3_buf, sizeof(v3_buf));
    v3_clip(0, 0, 640, 316); /* the space view, above the console */

    v3_colour(210, 224, 245, 255);
    v3_width(18);
    v3_translate(OX, OY, OZ);
    for (int k = 0; k < NUM_STARS; k++) { v3_move(stars[k][0], stars[k][1], stars[k][2]); v3_point(); }

    /* Planet and sun turn with the view but come no nearer */
    v3_view(OX, OY, OZ, ORIGIN, pl_mat);
    v3_push();
    v3_place(planet_pos, IDENT);
    v3_mark(R_PLANET, 0, 0, 0);
    v3_pop();
    v3_place(sun_pos, IDENT);
    v3_mark(R_SUN, 0, 0, 0);

    /* The cockpit */
    v3_view(OX, OY, OZ, pl_pos, pl_mat);
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        if (!e->active) continue;
        const ship_class *sc = &SHIP_CLASSES[e->cls];
        const arc_model *near = &arc_models[sc->near_mdl];
        /* last frame's depth picks the detail */
        int32_t z = cam[i].p.q[2];
        uint8_t mask = M_SHIP;
        if (sc->role == ROLE_STATION) mask = M_STATION;
        if (sc->role == ROLE_CARGO) mask = M_CARGO | M_SHIP;
        v3_push();
        v3_place(e->pos, e->mat);
        if (sc->role == ROLE_DEBRIS)
            v3_mark((uint8_t)i, 0, 0, 0);
        else
            v3_body((uint8_t)i,
                (uint16_t)(near->radius * sc->scale / 256 * W),
                mask);
        if (!(cam[i].flags & V3_VALID)
            || (z > 200 * W && z < 4200 * W)) {
            uint8_t mdl = sc->near_mdl;
            if (z > 1400 * W) mdl = sc->far_mdl;
            if (e->mdl_override != 0xFF) mdl = e->mdl_override;
            v3_scale((uint16_t)(sc->scale * W));
            v3_call(mdl);
        }
        v3_pop();
    }
    /* From the cockpit: what the laser would hit, what a missile
     * would lock on, what the scoop takes in */
    v3_place(pl_pos, pl_mat);
#ifdef ARC_MOUSE
    v3_push();
    v3_translate(0, 80 * U, -540 * U);
    v3_rotate(V3_AXIS_Y, aim_yaw);
    v3_rotate(V3_AXIS_X, aim_pitch);
    /* From the eye: as far again as it lies behind the box. */
    v3_ray(R_LASER, 2800 * W + 540 * U, 45 * W,
           M_SHIP | M_STATION);
    v3_ray(R_LOCK, 2400 * W + 540 * U, 160 * W, M_SHIP);
    v3_pop();
#else
    v3_ray(R_LASER, 2800 * W, 45 * W, M_SHIP | M_STATION);
    v3_ray(R_LOCK, 2400 * W, 160 * W, M_SHIP);
#endif
    v3_translate(0, 75 * W, 90 * W);
    v3_near(R_SCOOP, 110 * W, M_CARGO);
    v3_end();
    v3_submit_measure(v3_buf, v3_length(v3_buf), cam, R_MAX);
}

/* A model turning in front of the viewer (title, encyclopedia). */
static void show_model(uint8_t mdl, int16_t y, int16_t z, uint16_t scale)
{
    v3_begin(v3_buf, sizeof(v3_buf));
    v3_translate(OX, y, z);
    v3_rotate(V3_AXIS_X, (uint16_t)(frame_no * 38));
    v3_rotate(V3_AXIS_Z, (uint16_t)(frame_no * 54));
    v3_scale(scale);
    v3_call(mdl);
    v3_end();
    v3_submit_list(v3_buf);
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

/* A disc at a marked point, sized by its depth (planet, sun). */
static void sky_disc(const v3_rec *r, int32_t k, int32_t lo, int32_t hi, int32_t margin, uint8_t cr, uint8_t cg, uint8_t cb)
{
    if (!(r->flags & V3_FRONT)) return;
    int32_t sx = r->p.sx / U, sy = r->p.sy / U, sr = k / r->p.depth;
    if (sr < lo) sr = lo; if (sr > hi) sr = hi;
    if (sx > -margin && sx < 640 + margin && sy > -margin && sy < 310) {
        vec_colour(cr, cg, cb, 255);
        vec_move((int16_t)r->p.sx, (int16_t)r->p.sy);
        vec_disc((uint16_t)(sr * U));
    }
}

static void render_space_frame(void)
{
    /* The 3D first: the 2D overlays show what its marks found. */
    draw_space_3d();

    /* --- 2D Cockpit & Space Overlays (Device 3) --- */
    vec_begin(v2_buf, sizeof(v2_buf));

    /* Planet & Sun discs in the upper space viewport (y = 0..318) */
    const planet_info *p = &galaxy[cmdr.planet_idx];
    sky_disc(&cam[R_PLANET], 3225600, 8, 84, 90, (uint8_t)(60 + ((p->economy * 27) & 127)),
             (uint8_t)(95 + ((p->govtype * 23) & 127)), (uint8_t)(130 + ((p->techlev * 19) & 110)));
    sky_disc(&cam[R_SUN], 1996800, 6, 52, 60, 255, 232, 110);

    /* Crosshair in center of space view (320, 160) */
    vec_colour(laser_hit_flash ? 255 : 180, laser_hit_flash ? 80 : 240, laser_hit_flash ? 40 : 180, 255);
    vec_width(18);
#ifdef ARC_MOUSE
    /* The sight at the pointer; a faint ring: outside it the ship turns */
    const int16_t AX = m_x, AY = m_y;
    vec_move((AX - 16) * U, AY * U); vec_line((AX - 6) * U, AY * U);
    vec_move((AX + 6) * U, AY * U); vec_line((AX + 16) * U, AY * U);
    vec_move(AX * U, (AY - 14) * U); vec_line(AX * U, (AY - 6) * U);
    vec_move(AX * U, (AY + 6) * U); vec_line(AX * U, (AY + 14) * U);
    if (missile_armed && (cam[R_LOCK].flags & V3_HIT)) { vec_move(AX * U, AY * U); vec_circle(22 * U); }
    vec_colour(70, 100, 140, 255);
    vec_width(12);
    vec_move(320 * U, 160 * U);
    vec_circle(AIM_RING * U);
    vec_move(318 * U, 160 * U); vec_line(322 * U, 160 * U);
#else
    const int16_t AX = 320, AY = 160;
    vec_move(304 * U, 160 * U); vec_line(314 * U, 160 * U);
    vec_move(326 * U, 160 * U); vec_line(336 * U, 160 * U);
    vec_move(320 * U, 146 * U); vec_line(320 * U, 154 * U);
    vec_move(320 * U, 166 * U); vec_line(320 * U, 174 * U);
#endif

    /* Twin laser beams when firing */
    if (laser_flash > 0) {
        if (cmdr.laser_type == 3)      vec_colour(160, 210, 255, 255);
        else if (cmdr.laser_type == 1) vec_colour(255, 110,  70, 255);
        else                           vec_colour(255, 230,  90, 255);
        vec_width(36);
        vec_move(110 * U, 316 * U); vec_line(AX * U, AY * U);
        vec_move(530 * U, 316 * U); vec_line(AX * U, AY * U);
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

    /* Scanner blips with vertical lollipop stalks, where the cockpit list marked each ship */
    for (int i = 0; i < MAX_ENTITIES; i++) {
        entity *e = &ents[i];
        if (!e->active || SHIP_CLASSES[e->cls].role == ROLE_DEBRIS || !(cam[i].flags & V3_VALID)) continue;
        const int32_t *q = cam[i].p.q;
        int32_t sx = 320 + (q[0] * 104) / (3600 * W);
        int32_t sz = 408 - (q[2] * 42) / (3600 * W);
        int32_t sy = sz + (q[1] * 26) / (3600 * W);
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
    if (ents[0].active && cam[0].p.dist > 0) {
        const int32_t *q = cam[0].p.q;
        int32_t d = (int32_t)cam[0].p.dist;
        int16_t cx = (int16_t)(456 + q[0] * 14 / d);
        int16_t cy = (int16_t)(350 + q[1] * 14 / d);
        if (q[2] >= 0) {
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

    /* Clear terminal so pure vector HUD shines through cleanly */
    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);
}

/* --- Non-Space Screens (Title, Market, Equip, Charts, System Data, Status, Encyclopedia) --- */

static void render_title(void)
{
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
    if (toast_timer > 0) { toast_timer--; vec_text_center(306, 2, 18, 255, 224, 96, toast); }
    vec_end();
    vec_submit_list(v2_buf);

    show_model(MDL_COBRA, 225 * U - 10 * W, 420 * W + OZ, 540 * W);

    term_color(PAL_WHITE, PAL_BLACK);
    term_cmd(TERM_CLEAR);
}

static void render_encyclopedia(void)
{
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

    int32_t scale = (m->radius > 0) ? (56000 / (int32_t)m->radius) : 320;
    if (scale > 900) scale = 900;
    if (scale < 64) scale = 64;
    show_model(enc_mdl, 225 * U, 460 * W + OZ, (uint16_t)(scale * W));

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

    if (key == KEY_W) { wireframe_mode ^= 1; keep_models(); set_toast(wireframe_mode ? "EDGES ON" : "EDGES OFF (FACES NEED HOST FILL)"); return; }
    if (key == KEY_P) {
        phosphor_mode ^= 1;
        apply_display_style();
        keep_models();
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
            int idx = spawn_at(21, 0, 40, 120, 0);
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
            if (!cmdr.docking_comp) { set_toast("NO DOCKING COMPUTER FITTED"); return; }
            dock_auto ^= 1;
            danube_step = 0; danube_tick = 0;
            set_toast(dock_auto ? "DOCKING COMPUTER ENGAGED" : "MANUAL FLIGHT");
        } else if (key == KEY_TAB && cmdr.energy_bomb) {
            /* Every ship in the vicinity but the station goes up */
            cmdr.energy_bomb = 0;
            damage_flash = 8;
            sfx_beep(180);
            for (int i = 0; i < MAX_ENTITIES; i++) {
                uint8_t role = SHIP_CLASSES[ents[i].cls].role;
                if (ents[i].active && role != ROLE_STATION && role != ROLE_DEBRIS) destroy(i, 1, "ENERGY BOMB DETONATED");
            }
            set_toast("ENERGY BOMB DETONATED");
        } else if (key == KEY_ESCAPE && cmdr.escape_pod) {
            /* The pod reaches the station; the cargo and the pod are lost,
             * the record is cleared */
            cmdr.escape_pod = 0;
            for (int k = 0; k < NUM_COMMODITIES; k++) cmdr.cargo[k] = 0;
            cmdr.legal = 0;
            dock_at_station();
            set_toast("ESCAPE POD: SAFE AT THE STATION");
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
    keep_models();

    for (;;) {
        terse_event ev;
        while (terse_event_pop(&ev)) {
            if (ev.type == EV_KEY_DOWN) handle_key(ev.a, 1);
            else if (ev.type == EV_KEY_UP) handle_key(ev.a, 0);
#ifdef ARC_MOUSE
            else if (ev.type == EV_POINTER) {
                uint8_t b = (uint8_t)EV_POINTER_BUTTONS(ev), pressed = (uint8_t)(b & ~m_buttons);
                int16_t y = (int16_t)EV_POINTER_Y(ev);
                m_x = (int16_t)EV_POINTER_X(ev);
                m_y = y < 8 ? 8 : y > 308 ? 308 : y;
                m_seen = 1;
                m_buttons = b;
                if (screen == SCR_SPACE) {
                    k_fire = (b & 1) ? 1 : 0;
                    if (pressed & 1) m_click = 1;
                    /* Secondary: arm a missile, then fire it once locked */
                    if (pressed & 2) handle_key(locked_ent >= 0 ? KEY_M : KEY_T, 1);
                    /* Middle: E.C.M. */
                    if (pressed & 4) handle_key(KEY_E, 1);
                } else if (pressed & 1) {
                    if (screen == SCR_TITLE) handle_key(KEY_SPACE, 1);
                }
            } else if (ev.type == EV_WHEEL && screen == SCR_SPACE) {
                /* Wheel up: faster; down: slower */
                pl_speed -= EV_WHEEL_Y(ev) * 3;
                if (pl_speed < 0) pl_speed = 0;
                if (pl_speed > 40) pl_speed = 40;
            }
#else
            else if (ev.type == EV_POINTER && screen == SCR_SPACE) k_fire = (ev.c & 1) ? 1 : 0;
#endif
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
