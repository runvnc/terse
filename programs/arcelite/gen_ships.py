#!/usr/bin/env python3
"""Converts Archimedes Elite B5052480.C ship models into compact C tables (ships_data.h)."""
import re, sys, os

SRC = sys.argv[1]
OUT = sys.argv[2]

text = open(SRC, "r", encoding="latin1").read()
# Strip /* ... */ comments
text_nc = re.sub(r"/\*.*?\*/", "", text, flags=re.S)

def parse_array(body):
    rows = []
    for m in re.finditer(r"\{([^{}]+)\}", body):
        vals = [v.strip() for v in m.group(1).split(",") if v.strip()]
        if not vals or "DATUM" in vals[0]:
            continue
        rows.append([int(v) for v in vals])
    return rows

points_map = {}
facets_map = {}

for m in re.finditer(r"static\s+int\s+(\w+)points\s*\[\]\[\]\s*=\s*\{(.*?)\}\s*;", text_nc, re.S):
    points_map[m.group(1)] = parse_array(m.group(2))

for m in re.finditer(r"static\s+int\s+(\w+)facets\s*\[\]\[\]\s*=\s*\{(.*?)\}\s*;", text_nc, re.S):
    facets_map[m.group(1)] = parse_array(m.group(2))

# Keep all models that have both points and facets (plus explosion triangles referencing TRIANGLEpoints)
names = []
for name in points_map:
    if name in facets_map:
        names.append(name)

# Also add explosion triangles if present
for col_tri in ["REDTRIANGLE", "GREENTRIANGLE", "BLUETRIANGLE", "YELLOWTRIANGLE", "GREYTRIANGLE"]:
    if col_tri in facets_map and "TRIANGLE" in points_map:
        points_map[col_tri] = points_map["TRIANGLE"]
        names.append(col_tri)

def vidc_rgb(c):
    t  = c & 3
    r2 = (c >> 2) & 1
    b2 = (c >> 3) & 1
    r3 = (c >> 4) & 1
    g2 = (c >> 5) & 1
    g3 = (c >> 6) & 1
    b3 = (c >> 7) & 1
    r = ((r3 << 3) | (r2 << 2) | t) * 17
    g = ((g3 << 3) | (g2 << 2) | t) * 17
    b = ((b3 << 3) | (b2 << 2) | t) * 17
    return (r, g, b)

all_verts = []
all_tris = []
models = []

for idx, name in enumerate(names):
    pts = points_map[name]
    fcs = facets_map[name]
    if len(pts) > 255:
        pts = pts[:255]
    v_off = len(all_verts)
    for p in pts:
        all_verts.append((p[0], p[1], p[2]))
    t_off = len(all_tris)
    t_cnt = 0
    for f in fcs:
        if len(f) >= 4 and f[0] < len(pts) and f[1] < len(pts) and f[2] < len(pts):
            all_tris.append((f[0], f[1], f[2], f[3] & 0xFF))
            t_cnt += 1
    # Bounding radius (max |coord|)
    rad = 1
    for p in pts:
        m = max(abs(p[0]), abs(p[1]), abs(p[2]))
        if m > rad:
            rad = m
    models.append((name, v_off, len(pts), t_off, t_cnt, rad))

with open(OUT, "w") as out:
    out.write("/* Auto-generated from Acorn Archimedes Elite B5052480.C ship sources. */\n")
    out.write("#ifndef ARCELITE_SHIPS_DATA_H\n#define ARCELITE_SHIPS_DATA_H\n#include <stdint.h>\n\n")
    out.write(f"#define ARC_MODEL_COUNT {len(models)}\n\n")
    for idx, (name, *_) in enumerate(models):
        out.write(f"#define MDL_{name} {idx}\n")
    out.write("\ntypedef struct {\n")
    out.write("    const char *name;\n")
    out.write("    uint16_t v_off, t_off;\n")
    out.write("    uint8_t  v_cnt, t_cnt;\n")
    out.write("    uint16_t radius;\n")
    out.write("} arc_model;\n\n")

    out.write("static const uint8_t vidc_rgb[256][3] = {\n")
    for c in range(256):
        r, g, b = vidc_rgb(c)
        out.write(f"    {{{r:3d},{g:3d},{b:3d}}},")
        if (c & 7) == 7:
            out.write("\n")
    out.write("};\n\n")

    out.write(f"static const int16_t arc_verts[{len(all_verts)}][3] = {{\n")
    for i, (x, y, z) in enumerate(all_verts):
        out.write(f"    {{{x},{y},{z}}},")
        if (i & 7) == 7:
            out.write("\n")
    out.write("\n};\n\n")

    out.write(f"static const uint8_t arc_tris[{len(all_tris)}][4] = {{\n")
    for i, (a, b, c, col) in enumerate(all_tris):
        out.write(f"    {{{a},{b},{c},{col}}},")
        if (i & 7) == 7:
            out.write("\n")
    out.write("\n};\n\n")

    out.write(f"static const arc_model arc_models[{len(models)}] = {{\n")
    for name, vo, vc, to, tc, rad in models:
        out.write(f'    {{"{name}", {vo}, {to}, {vc}, {tc}, {rad}}},\n')
    out.write("};\n\n#endif\n")

print(f"Generated {OUT}: {len(models)} models, {len(all_verts)} verts ({len(all_verts)*6} B), {len(all_tris)} tris ({len(all_tris)*4} B)")
