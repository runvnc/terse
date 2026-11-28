/* softui.h: reusable tactile Soft-UI control library for Terse (clean-style
 * Device 2 terminal + Device 3 2D vectors + Device 9 SDF bevelled Surfaces). */

#ifndef SOFTUI_H
#define SOFTUI_H

#include <stdint.h>
#include "terse.h"

#define SUI_U 16 /* sixteenths per screen unit */

/* Standard Soft-UI terminal palette indices */
#define SUI_PAL_BG     0
#define SUI_PAL_INK    1
#define SUI_PAL_LIGHT  2
#define SUI_PAL_MUTED  3
#define SUI_PAL_ACCENT 4
#define SUI_PAL_ERR    5

/* Standard CDE / Motif Unix RGB values */
#define SUI_BG_R    174
#define SUI_BG_G    178
#define SUI_BG_B    184
#define SUI_ACC_R    72
#define SUI_ACC_G   124
#define SUI_ACC_B   158
#define SUI_INK_R    22
#define SUI_INK_G    26
#define SUI_INK_B    32

/* Icon button glyphs */
#define SUI_ICON_BACK    1
#define SUI_ICON_PLUS    2
#define SUI_ICON_HELP    3
#define SUI_ICON_CLOSE   4
#define SUI_ICON_REFRESH 5
#define SUI_ICON_THEME   6

typedef struct {
    uint16_t x, y, w, h;
} sui_rect;

/* Initialize Soft-UI terminal palette (light by default) and clear screen */
void sui_init_palette(void);
/* Switch between light (dark = 0) and dark-slate Soft-UI (dark = 1) */
void sui_set_dark(uint8_t dark);
uint8_t sui_is_dark(void);
void sui_bg_rgb(uint8_t out[3]);

/* Hit test */
uint8_t sui_in_rect(sui_rect r, uint16_t px, uint16_t py);

/* 2D vector primitives */
void sui_fill_pill(int16_t x0, int16_t y0, int16_t x1, int16_t y1, int16_t radius);
void sui_term_clear_rect(sui_rect r, uint8_t bg);
void sui_term_put(uint8_t col, uint8_t row, uint8_t fg, uint8_t bg, const char *s);
void sui_term_center(sui_rect r, uint8_t fg, uint8_t bg, const char *s);

/* Pure-v0 3D bevelled 90-degree CDE box mesh (v3_face4) */
void sui_pill_mesh_3d(sui_rect r, int16_t z_base, int16_t z_top, uint16_t radius,
                      uint8_t bevel, uint8_t cr, uint8_t cg, uint8_t cb);
/* Hollow recessed 90-degree 3D frame + perspective-compensated v3_surface pushed to depth z */
void sui_well_frame_3d(sui_rect r, int16_t z_outer, int16_t z_inner, uint8_t rim);
void sui_page_surface_3d(sui_rect r, int16_t z);
/* 3D vector stroke text locked to depth z (moves with eye/mouse parallax) */
void sui_text_3d(int16_t x, int16_t y, int16_t z, uint8_t cr, uint8_t cg, uint8_t cb, const char *s);
void sui_text_center_3d(sui_rect r, int16_t z, uint8_t cr, uint8_t cg, uint8_t cb, const char *s);

/* --- Segmented Control (2..4 tabs, active accent tab) --- */
void sui_segmented_2d(sui_rect r, uint8_t count, uint8_t active);
void sui_segmented_term(sui_rect r, uint8_t count, const char *const *labels, uint8_t active);
void sui_segmented_3d(sui_rect r, int16_t z, uint8_t count, const char *const *labels, uint8_t active);
int8_t sui_segmented_hit(sui_rect r, uint8_t count, uint16_t px, uint16_t py);

/* --- Button (primary = 1 for accent CTA, 0 for neutral) --- */
void sui_button_2d(sui_rect r, uint8_t primary);
void sui_button_term(sui_rect r, const char *label, uint8_t primary);
void sui_button_3d(sui_rect r, int16_t z, const char *label, uint8_t primary);
void sui_button_3d_on(sui_rect r, int16_t z_base, int16_t z_top, const char *label, uint8_t primary);

/* --- Circular Icon Button --- */
void sui_icon_btn_2d(sui_rect r, uint8_t icon, uint8_t accent);
void sui_icon_btn_3d(sui_rect r, int16_t z, uint8_t icon, uint8_t accent);
void sui_icon_btn_3d_on(sui_rect r, int16_t z_base, int16_t z_top, uint8_t icon, uint8_t accent);

/* --- Recessed Text Input --- */
typedef struct {
    char text[128];
    uint8_t len;
    uint8_t max_len;
} sui_input_state;

void sui_input_init(sui_input_state *st, uint8_t max_len);
/* Handles EV_TEXT / Backspace; returns 1 if text changed */
uint8_t sui_input_key(sui_input_state *st, const terse_event *ev);
void sui_input_2d(sui_rect r, uint8_t focused);
void sui_input_term(sui_rect r, const sui_input_state *st, const char *placeholder, uint8_t focused);
void sui_input_3d(sui_rect r, int16_t z, const sui_input_state *st, const char *placeholder, uint8_t focused);

/* --- Tactile Slider / Reading Scrubber (0..1000 permille) --- */
void sui_slider_2d(sui_rect r, uint16_t permille);
void sui_slider_3d(sui_rect r, int16_t z, uint16_t permille);
uint16_t sui_slider_value_at(sui_rect r, uint16_t px);

/* --- Toggle Switch --- */
void sui_toggle_2d(sui_rect r, uint8_t on);

/* --- Floating Pop-Up Modal Card --- */
void sui_popup_2d(sui_rect r);
void sui_popup_3d(sui_rect r, int16_t z, const char *title);

#endif
