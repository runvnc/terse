// The try page's paper looks (try.js loads this when a look is chosen):
// terse-host's paper.rs in the canvas's terms. TersePaper.look is 1 for
// pencil, 2 for engraving.
"use strict";
(() => {
  const P = { look: 0 };
  // ---- The paper looks (terse-host's paper.rs, in the canvas's terms) ----
  // 0 the picture as it is, 1 pencil, 2 engraving. The picture is drawn as
  // light, as always, then inked: brightness becomes the darkness of the
  // ink (inkPaper). Fills are washes (pencil) or hatching (engraving).
  const WASH = 0.45;
  // A hash of integers, 0 to 1 (the same as paper.rs's).
  function phash(x, y, seed) {
    let h = (Math.imul(x, 0x8da6b343) ^ Math.imul(y, 0xd8163841) ^ Math.imul(seed, 0x9e3779b9)) >>> 0;
    h = (h ^ (h >>> 13)) >>> 0;
    h = Math.imul(h, 0x5bd1e995) >>> 0;
    h = (h ^ (h >>> 15)) >>> 0;
    return (h & 0xFFFFFF) / 16777215;
  }
  const brightness = (b, i) => (0.30 * b[i] + 0.55 * b[i + 1] + 0.15 * b[i + 2]) / 255;
  // A fill's colour as light on paper: a wash (pencil), or the light of
  // its hatching's lines (engraving: its hue at full strength).
  function paperFill(b, i) {
    const paperLook = P.look;
    if (paperLook === 1) return `rgba(${Math.round(b[i] * WASH)},${Math.round(b[i + 1] * WASH)},${Math.round(b[i + 2] * WASH)},${(b[i + 3] / 255).toFixed(3)})`;
    const m = Math.max(1, b[i], b[i + 1], b[i + 2]);
    return `rgba(${Math.round(b[i] / m * 255)},${Math.round(b[i + 1] / m * 255)},${Math.round(b[i + 2] / m * 255)},${(b[i + 3] / 255).toFixed(3)})`;
  }
  // Engraved hatching over the current path (ctx's transform maps screen
  // units): paper (black light) under it, then parallel lines in `colour`
  // clipped to it, their spacing following the tone, crossed when dark.
  function hatchPath(ctx, path, b, i, seed, box) {
    const tone = Math.pow(Math.min(1, brightness(b, i) * 1.45), 0.8);
    ctx.save();
    if (path) ctx.clip(path, "nonzero"); else ctx.clip();
    ctx.fillStyle = `rgba(0,0,0,${(b[i + 3] / 255).toFixed(3)})`;
    // Only across the shape's box (screen units), else the whole screen.
    const [x0, y0, x1, y1] = box || [-200, -200, 840, 680];
    ctx.fillRect(x0 - 1, y0 - 1, x1 - x0 + 2, y1 - y0 + 2);
    if (tone >= 0.04) {
      const n = tone < 0.35 ? 1 : tone < 0.7 ? 2 : 3;
      const each = 1 - Math.pow(1 - tone, 1 / n);
      const w = 0.45, spacing = Math.min(4.5, Math.max(w * 1.6, w / each));
      const a0 = (20 + 20 * Math.min(7, Math.floor(phash(seed >>> 0, 0x51, 9) * 8))) * Math.PI / 180;
      ctx.strokeStyle = paperFill(b, i);
      ctx.lineWidth = w;
      ctx.lineCap = "butt";
      ctx.beginPath();
      for (const turn of [0, 70, 35].slice(0, n)) {
        const a = a0 + turn * Math.PI / 180, dx = Math.cos(a), dy = Math.sin(a);
        const mx = (x0 + x1) / 2, my = (y0 + y1) / 2, r = Math.hypot(x1 - x0, y1 - y0) / 2 + 1;
        for (let k = -Math.ceil(r / spacing) * spacing; k <= r; k += spacing) {
          const cx = mx - dy * k, cy = my + dx * k;
          ctx.moveTo(cx - dx * r, cy - dy * r);
          ctx.lineTo(cx + dx * r, cy + dy * r);
        }
      }
      ctx.stroke();
      ctx.lineCap = "round";
    }
    ctx.restore();
  }
  // The paper of a canvas w x h, made once per size: its colour, a faint
  // grain, soft blotches; and the pencil's grain (dark specks lightened).
  let paperCache = null;
  function paperImages(w, h) {
    if (paperCache && paperCache.w === w && paperCache.h === h) return paperCache;
    const mk = () => { const c = document.createElement("canvas"); c.width = w; c.height = h; return c; };
    const paperC = mk(), grainC = mk();
    const pd = paperC.getContext("2d").createImageData(w, h), gd = grainC.getContext("2d").createImageData(w, h);
    const unit = Math.max(1, Math.min(w / 640, h / 480)), big = 45 * unit;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const o = 4 * (y * w + x);
      const bx = Math.floor(x / big), by = Math.floor(y / big), tx = x / big - bx, ty = y / big - by;
      const v = (a, b) => phash(bx + a, by + b, 6);
      const blot = (v(0, 0) * (1 - tx) + v(1, 0) * tx) * (1 - ty) + (v(0, 1) * (1 - tx) + v(1, 1) * tx) * ty;
      const tone = 1 + 0.025 * (phash(x >> 1, y >> 1, 5) - 0.5) + 0.03 * (blot - 0.5);
      pd.data[o] = 236 * tone; pd.data[o + 1] = 228 * tone; pd.data[o + 2] = 206 * tone; pd.data[o + 3] = 255;
      const g = phash(x, y, 7);
      const k = 255 * (0.45 * g * Math.sqrt(g));
      gd.data[o] = k; gd.data[o + 1] = k; gd.data[o + 2] = k; gd.data[o + 3] = 255;
    }
    paperC.getContext("2d").putImageData(pd, 0, 0);
    grainC.getContext("2d").putImageData(gd, 0, 0);
    paperCache = { w, h, paper: paperC, grain: grainC, light: mk() };
    return paperCache;
  }
  // Inks the light on ctx's canvas on paper: the light's brightness (with
  // gain) becomes darkness, its hue a tint of the ink, then the paper's
  // colour and (pencil) its grain.
  // A text's box (canvas pixels) into `sink`: the grain keeps off it.
  P.text = (ctx, sink, text, x, y, w, size) => {
    const m = ctx.getTransform(), mw = ctx.measureText(text).width, tw = w > 0 ? Math.min(w, mw) : mw;
    sink.push([m.a * x + m.e - 1, m.d * (y - size) + m.f - 1, m.a * tw + 2, m.d * size * 1.35 + 2]);
  };
  // `text`: [boxes, dx, dy] of each screen drawn.
  function inkPaper(ctx, text) {
    const paperLook = P.look;
    const c = ctx.canvas, w = c.width, h = c.height, I = paperImages(w, h);
    const l = I.light.getContext("2d");
    l.globalCompositeOperation = "copy";
    l.drawImage(c, 0, 0);
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalCompositeOperation = "lighter";
    ctx.globalAlpha = 0.45;
    ctx.drawImage(I.light, 0, 0);
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = "difference";
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, 0, w, h);
    if (paperLook === 1) {
      // The paper's tooth lets some of the graphite through (not the text's).
      ctx.save();
      ctx.beginPath();
      ctx.rect(0, 0, w, h);
      for (const [boxes, dx, dy] of text) for (const [x, y, rw, rh] of boxes || []) ctx.rect(x + dx, y + dy, rw, rh);
      ctx.clip("evenodd");
      ctx.globalCompositeOperation = "screen";
      ctx.drawImage(I.grain, 0, 0);
      ctx.restore();
    }
    ctx.globalCompositeOperation = "color";
    ctx.globalAlpha = 0.55;
    ctx.drawImage(I.light, 0, 0);
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = "multiply";
    ctx.drawImage(I.paper, 0, 0);
    ctx.restore();
  }

  // A filled shape on paper: a wash (pencil) or hatching (engraving), its
  // direction from `seed`, or for a triangle (its six coordinates) along
  // its longest edge (paper.rs).
  P.fill = (ctx, path, b, i, seed) => {
    if (P.look !== 2) {
      ctx.fillStyle = paperFill(b, i);
      if (path) ctx.fill(path, "nonzero"); else ctx.fill();
      return;
    }
    let box = null;
    if (Array.isArray(seed) && seed.length === 3) {
      const [x, y, r] = seed;
      box = [x - r, y - r, x + r, y + r];
      seed = Math.round(r * 16) ^ 0xD15C;
    } else if (Array.isArray(seed)) {
      const xs = [seed[0], seed[2], seed[4]], ys = [seed[1], seed[3], seed[5]];
      box = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
      const v = [[seed[0], seed[1]], [seed[2], seed[3]], [seed[4], seed[5]]];
      let best = 0, e = 0;
      for (let k = 0; k < 3; k++) { const a = v[k], c = v[(k + 1) % 3], d = (c[0] - a[0]) ** 2 + (c[1] - a[1]) ** 2; if (d > best + 1e-3) { best = d; e = k; } }
      seed = Math.round(Math.atan2(v[(e + 1) % 3][1] - v[e][1], v[(e + 1) % 3][0] - v[e][0]) * 40);
    }
    hatchPath(ctx, path, b, i, seed, box);
  };
  P.ink = inkPaper;
  window.TersePaper = P;
})();
