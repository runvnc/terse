/* universe.h: Authentic 8-galaxy Elite procedural universe, market, equipment, and commander state. */
#ifndef ARCELITE_UNIVERSE_H
#define ARCELITE_UNIVERSE_H

#include <stdint.h>

#define NUM_COMMODITIES 17
#define NUM_EQUIP       12

typedef struct {
    uint16_t w0, w1, w2;
} gal_seed;

typedef struct {
    uint8_t  x, y;
    uint8_t  economy;     /* 0..7 */
    uint8_t  govtype;     /* 0..7 */
    uint8_t  techlev;     /* 0..14 */
    uint8_t  population;  /* tenths of billions */
    uint16_t productivity;
    uint16_t radius;
    uint8_t  fluct;
    char     name[12];
} planet_info;

typedef struct {
    const char *name;
    uint16_t base_price;
    int8_t   gradient;
    uint8_t  base_quant;
    uint8_t  mask_byte;
    uint8_t  unit; /* 0=t, 1=kg, 2=g */
} commodity_def;

typedef struct {
    const char *name;
    uint16_t price; /* tenths of credits */
    uint8_t  min_tech;
} equip_def;

typedef struct {
    uint32_t magic;       /* 0x454C4954 "ELIT" */
    char     name[16];
    uint8_t  galaxy;      /* 0..7 */
    uint8_t  planet_idx;  /* 0..255 (Lave = 7 in Gal 0) */
    uint8_t  target_idx;  /* hyperspace destination */
    uint8_t  fuel;        /* tenths of LY, max 70 */
    uint32_t credits;     /* tenths of credits */
    uint16_t kills;       /* combat score */
    uint8_t  legal;       /* 0=Clean, 1..49=Offender, 50+=Fugitive */
    uint8_t  missiles;    /* 0..4 */
    uint8_t  cargo_cap;   /* 20 or 35 */
    uint8_t  cargo[NUM_COMMODITIES];
    uint8_t  laser_type;  /* 0=Pulse, 1=Beam, 2=Mining, 3=Military */
    uint8_t  ecm;
    uint8_t  scoops;
    uint8_t  escape_pod;
    uint8_t  energy_bomb;
    uint8_t  energy_unit;
    uint8_t  docking_comp;
    uint8_t  gal_hyper;
} commander_state;

extern const commodity_def COMMODITIES[NUM_COMMODITIES];
extern const equip_def     EQUIPMENT[NUM_EQUIP];
extern const char *const   ECON_NAMES[8];
extern const char *const   GOV_NAMES[8];

/* Generate all 256 systems for galaxy g (0..7) into `out` */
void uni_gen_galaxy(uint8_t g, planet_info out[256]);

/* Distance in tenths of light-years between two systems */
uint16_t uni_distance(const planet_info *a, const planet_info *b);

/* Compute market prices (tenths of Cr) & quantities for planet p */
void uni_gen_market(const planet_info *p, uint8_t fluct_seed,
                    uint16_t prices[NUM_COMMODITIES], uint8_t qty[NUM_COMMODITIES]);

/* Current total cargo in tonnes (only unit==0 commodities count toward hold) */
uint16_t cmdr_cargo_used(const commander_state *c);

/* Combat rating string from kills */
const char *cmdr_rating(uint16_t kills);

/* Initialize default Commander JAMESON at Lave (Galaxy 1) */
void cmdr_init_jameson(commander_state *c);

/* Save/Load Commander via Terse Device 4 named records (optional) */
int cmdr_save_record(const commander_state *c);
int cmdr_load_record(commander_state *c);

#endif
