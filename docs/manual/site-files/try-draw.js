// Drawing commands (crates/terse-web/src/draw.rs) played on a 2D canvas:
// the worker path's drawing (try-bus.js on the page, bus-worker.js in the
// drivers' Web Workers). The same commands try.js plays for the single
// module; this copy leaves out the paper looks (try-paper.js), which the
// worker path does not draw.
"use strict";

(function (G) {
  const FAMILIES = [
    '"DejaVu Sans Mono", Menlo, Consolas, "Liberation Mono", monospace',
    'system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", Arial, sans-serif',
    'Georgia, "Times New Roman", "Noto Serif", serif',
    '"DejaVu Sans Mono", Menlo, Consolas, "Liberation Mono", monospace',
  ];
  const dec = new TextDecoder();
  const rgba = (b, i) => `rgba(${b[i]},${b[i + 1]},${b[i + 2]},${(b[i + 3] / 255).toFixed(3)})`;

  // Plays drawing commands ops[at..] on ctx (whose transform maps screen
  // units) up to an end command; returns the index after it. `phosphor`:
  // lines glow and add up (the phosphor style).
  function play(ctx, ops, at, phosphor) {
    const dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
    const f = (i) => dv.getFloat32(i, true);
    let font = null;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    const stroke = (w, colour) => {
      if (phosphor) {
        ctx.globalCompositeOperation = "lighter";
        ctx.strokeStyle = colour.replace(/[\d.]+\)$/, (a) => (parseFloat(a) * 0.25).toFixed(3) + ")");
        ctx.lineWidth = w * 2 + 0.67;
        ctx.stroke();
        ctx.strokeStyle = colour;
        ctx.lineWidth = w;
        ctx.stroke();
        ctx.globalCompositeOperation = "source-over";
      } else {
        ctx.strokeStyle = colour;
        ctx.lineWidth = w;
        ctx.stroke();
      }
    };
    while (at < ops.length) {
      const op = ops[at++];
      switch (op) {
        case 0x02: return at;
        case 0x0A: {
          ctx.fillStyle = rgba(ops, at + 16);
          const m = ctx.getTransform();
          if (m.b === 0 && m.c === 0) {
            const x0 = Math.round(m.a * f(at) + m.e), y0 = Math.round(m.d * f(at + 4) + m.f);
            const x1 = Math.round(m.a * (f(at) + f(at + 8)) + m.e), y1 = Math.round(m.d * (f(at + 4) + f(at + 12)) + m.f);
            ctx.setTransform(1, 0, 0, 1, 0, 0);
            ctx.fillRect(x0, y0, Math.max(1, x1 - x0), Math.max(1, y1 - y0));
            ctx.setTransform(m);
          } else ctx.fillRect(f(at), f(at + 4), f(at + 8), f(at + 12));
          at += 20; break;
        }
        case 0x0B: ctx.beginPath(); ctx.moveTo(f(at), f(at + 4)); ctx.lineTo(f(at + 8), f(at + 12)); stroke(f(at + 16), rgba(ops, at + 20)); at += 24; break;
        case 0x0C: ctx.beginPath(); ctx.arc(f(at), f(at + 4), f(at + 8), 0, 2 * Math.PI); stroke(f(at + 12), rgba(ops, at + 16)); at += 20; break;
        case 0x0D: ctx.beginPath(); ctx.arc(f(at), f(at + 4), f(at + 8), 0, 2 * Math.PI); ctx.fillStyle = rgba(ops, at + 12); ctx.fill(); at += 16; break;
        case 0x0E:
          ctx.beginPath(); ctx.moveTo(f(at), f(at + 4)); ctx.lineTo(f(at + 8), f(at + 12)); ctx.lineTo(f(at + 16), f(at + 20)); ctx.closePath();
          ctx.fillStyle = rgba(ops, at + 24); ctx.fill(); at += 28; break;
        case 0x0F: {
          const x = f(at), y = f(at + 4), w = f(at + 8), size = f(at + 12), fam = ops[at + 16], fl = ops[at + 17];
          const len = ops[at + 22] | (ops[at + 23] << 8);
          const text = dec.decode(ops.subarray(at + 24, at + 24 + len));
          const want = `${fl & 2 ? "italic " : ""}${fl & 1 ? "bold " : ""}${fam === 0 ? size * 1.02 : size}px ${FAMILIES[fam]}`;
          if (want !== font) { ctx.font = want; font = want; }
          ctx.fillStyle = rgba(ops, at + 18);
          if (w > 0 && ctx.measureText(text).width > w) ctx.fillText(text, x, y, w); else ctx.fillText(text, x, y);
          at += 24 + len; break;
        }
        case 0x10: ctx.save(); ctx.beginPath(); ctx.rect(f(at), f(at + 4), f(at + 8), f(at + 12)); ctx.clip(); at += 16; break;
        case 0x11: ctx.restore(); font = null; break;
        case 0x12: {
          const filled = ops[at], fill = rgba(ops, at + 1), stroked = ops[at + 5], sc = rgba(ops, at + 6), w = f(at + 10);
          const n = ops[at + 14] | (ops[at + 15] << 8);
          at += 16;
          const p = new Path2D();
          for (let k = 0; k < n; k++) {
            const kind = ops[at++];
            if (kind === 0) { p.moveTo(f(at), f(at + 4)); at += 8; }
            else if (kind === 1) { p.lineTo(f(at), f(at + 4)); at += 8; }
            else if (kind === 2) { p.quadraticCurveTo(f(at), f(at + 4), f(at + 8), f(at + 12)); at += 16; }
            else if (kind === 3) { p.bezierCurveTo(f(at), f(at + 4), f(at + 8), f(at + 12), f(at + 16), f(at + 20)); at += 24; }
            else p.closePath();
          }
          if (filled) { ctx.fillStyle = fill; ctx.fill(p, "nonzero"); }
          if (stroked) { ctx.strokeStyle = sc; ctx.lineWidth = w; ctx.stroke(p); }
          break;
        }
        default: throw new Error("terse-web: unknown drawing command " + op);
      }
    }
    return at;
  }

  // The index after one drawing command at ops[at].
  function skipOne(ops, at) {
    const op = ops[at++];
    switch (op) {
      case 0x0A: return at + 20;
      case 0x0B: return at + 24;
      case 0x0C: return at + 20;
      case 0x0D: return at + 16;
      case 0x0E: return at + 28;
      case 0x0F: return at + 24 + (ops[at + 22] | (ops[at + 23] << 8));
      case 0x10: return at + 16;
      case 0x11: return at;
      case 0x12: {
        const n = ops[at + 14] | (ops[at + 15] << 8);
        at += 16;
        for (let k = 0; k < n; k++) at += 1 + 8 * [1, 1, 2, 3, 0][ops[at]];
        return at;
      }
      default: return ops.length;
    }
  }

  // Skips drawing commands from `at` to the end command; the index after it.
  function skip(ops, at) {
    while (at < ops.length) {
      if (ops[at] === 0x02) return at + 1;
      at = skipOne(ops, at);
    }
    return at;
  }

  // The texts that drawing commands ops[at..] (to their end) show.
  function texts(ops, at, out) {
    while (at < ops.length) {
      const op = ops[at];
      if (op === 0x02) return out;
      if (op === 0x0F) {
        const len = ops[at + 23] | (ops[at + 24] << 8);
        out.push(dec.decode(ops.subarray(at + 25, at + 25 + len)));
      }
      const next = skipOne(ops, at);
      if (next <= at) return out;
      at = next;
    }
    return out;
  }

  // The surfaces block (after `19`) at ops[at..]: its sources, where each
  // surface starts, where its lines start, and the index after it.
  function surfacesAt(ops, at) {
    const dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
    const f = (i) => dv.getFloat32(i, true);
    const rects = [], surfaces = [];
    const n = ops[at++];
    for (let i = 0; i < n; i++, at += 16) rects.push([f(at), f(at + 4), f(at + 8), f(at + 12)]);
    const m = ops[at++];
    for (let i = 0; i < m; i++) {
      surfaces.push(at);
      at += 19 + 8 * (ops[at + 17] + 1) * (ops[at + 18] + 1);
    }
    return { rects, surfaces, lines: at, end: skip(ops, at) };
  }

  // A surface (ops[at..]) drawn on ctx (whose transform maps screen units)
  // from `img`, a machine's picture of `sw` × `sh` units: each cell an
  // affine image of its part of the source; from behind, a dark plate.
  function surface(ctx, img, ops, at, sw, sh) {
    const dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
    const f = (i) => dv.getFloat32(i, true);
    const front = ops[at], sx = f(at + 1), sy = f(at + 5), sww = f(at + 9), shh = f(at + 13), m = ops[at + 17], n = ops[at + 18];
    const base = at + 19, row = m + 1;
    const X = (i, j) => f(base + 8 * (j * row + i)), Y = (i, j) => f(base + 8 * (j * row + i) + 4);
    if (!front) {
      ctx.beginPath();
      for (let i = 0; i <= m; i++) ctx.lineTo(X(i, 0), Y(i, 0));
      for (let j = 0; j <= n; j++) ctx.lineTo(X(m, j), Y(m, j));
      for (let i = m; i >= 0; i--) ctx.lineTo(X(i, n), Y(i, n));
      for (let j = n; j >= 0; j--) ctx.lineTo(X(0, j), Y(0, j));
      ctx.closePath();
      ctx.fillStyle = "#141418"; ctx.fill();
      return;
    }
    const kx = img.width / (sw || 640), ky = img.height / (sh || 480);
    const S = ctx.getTransform();
    const L = sx * kx, T = sy * ky, R = (sx + sww) * kx, B = (sy + shh) * ky;
    for (let j = 0; j < n; j++) {
      const v0 = (sy + shh * j / n) * ky, v1 = (sy + shh * (j + 1) / n) * ky;
      const t0 = Math.max(T, v0 - 1), t1 = Math.min(B, v1 + 1);
      for (let i = 0; i < m; i++) {
        const x0 = X(i, j), y0 = Y(i, j), x1 = X(i + 1, j), y1 = Y(i + 1, j);
        const x2 = X(i + 1, j + 1), y2 = Y(i + 1, j + 1), x3 = X(i, j + 1), y3 = Y(i, j + 1);
        if (Number.isNaN(x0 + x1 + x2 + x3)) continue;
        const u0 = (sx + sww * i / m) * kx, u1 = (sx + sww * (i + 1) / m) * kx;
        const du = 2 * (u1 - u0), dv2 = 2 * (v1 - v0);
        const a = (x1 - x0 + x2 - x3) / du, b = (y1 - y0 + y2 - y3) / du;
        const c = (x3 - x0 + x2 - x1) / dv2, d = (y3 - y0 + y2 - y1) / dv2;
        const um = (u0 + u1) / 2, vm = (v0 + v1) / 2;
        const e = (x0 + x1 + x2 + x3) / 4 - a * um - c * vm, g = (y0 + y1 + y2 + y3) / 4 - b * um - d * vm;
        ctx.setTransform(
          S.a * a + S.c * b, S.b * a + S.d * b, S.a * c + S.c * d, S.b * c + S.d * d,
          S.a * e + S.c * g + S.e, S.b * e + S.d * g + S.f);
        const l = Math.max(L, u0 - 1), r = Math.min(R, u1 + 1);
        ctx.drawImage(img, l, t0, r - l, t1 - t0, l, t0, r - l, t1 - t0);
      }
    }
    ctx.setTransform(S);
  }

  G.TerseDraw = { play, skip, skipOne, texts, surfacesAt, surface };
})(typeof self !== "undefined" ? self : window);
