// Tersenet in the browser (try.html): loads terse-web.wasm (terse-core
// compiled to WebAssembly, crates/terse-web) and the content bundle
// try-content.bin (the built-in shell, the readers and the manual, written
// by `terse manual site`; the other programs come from the relay, NETWORK.md
// 4.4), runs a frame every 1/60 s and draws what the
// machines show on a canvas, for each .terse-demo (The page, at the end).
// ?relay=<url> uses that relay for this visit. Where the page is
// cross-origin isolated, try-bus.js runs the machine on the browser's
// device bus instead (the core and each driver in a Web Worker); ?bus=0
// keeps this single module, ?bus=1 asks for the workers.
// The identity (an Ed25519 key), the profile, the posts and the feeds
// followed are kept in IndexedDB and shown above the machine.
// No dependencies, no build step.
"use strict";

(() => {
  const FRAME_MS = 1000 / 60;
  const FAMILIES = [
    '"DejaVu Sans Mono", Menlo, Consolas, "Liberation Mono", monospace',
    'system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", Arial, sans-serif',
    'Georgia, "Times New Roman", "Noto Serif", serif',
    '"DejaVu Sans Mono", Menlo, Consolas, "Liberation Mono", monospace',
  ];

  // One machine of the page (each .terse-demo has its own module and
  // memory): its run(root, start), and the page's storage.
  const machine = () => {
  let wasm = null, mem = null;
  const bytes = () => new Uint8Array(mem.buffer);
  const enc = new TextEncoder(), dec = new TextDecoder();

  // Copies `data` (bytes) into the module's memory: [ptr, len].
  function put(data) {
    const p = wasm.tw_alloc(data.length);
    bytes().set(data, p);
    return [p, data.length];
  }
  function free([p, n]) { wasm.tw_free(p, n); }

  const DEFAULT_RELAY = "wss://relay.tersenet.org";

  // ---- IndexedDB Persistence (tersenet-v1) -------------------------------
  const IDB_STORES = ["records", "blobs", "meta", "subs", "entries", "nicks"];
  function openDB() {
    return new Promise((resolve) => {
      if (!window.indexedDB) { resolve(null); return; }
      const req = indexedDB.open("tersenet-v1", 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        for (const s of IDB_STORES) if (!db.objectStoreNames.contains(s)) db.createObjectStore(s);
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => resolve(null);
    });
  }
  function idbGetAll(db, store) {
    return new Promise((resolve) => {
      if (!db) { resolve([]); return; }
      const out = [];
      const req = db.transaction(store, "readonly").objectStore(store).openCursor();
      req.onsuccess = () => {
        const c = req.result;
        if (c) { out.push([c.key, c.value]); c.continue(); } else resolve(out);
      };
      req.onerror = () => resolve(out);
    });
  }
  function toHex(u8) {
    let s = "";
    for (let i = 0; i < u8.length; i++) s += u8[i].toString(16).padStart(2, "0");
    return s;
  }
  function fromHex(s) {
    const u8 = new Uint8Array(s.length >> 1);
    for (let i = 0; i < u8.length; i++) u8[i] = parseInt(s.slice(i * 2, i * 2 + 2), 16);
    return u8;
  }
  function applyPersistOps(db, buf) {
    if (!db || !buf.length) return;
    const tx = db.transaction(IDB_STORES, "readwrite");
    const dv = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
    let at = 0;
    const rdBytes = () => { const n = dv.getUint32(at, true); at += 4; const s = buf.slice(at, at + n); at += n; return s; };
    while (at < buf.length) {
      const op = buf[at++];
      if (op === 1) { // PUT_RECORD
        const o = rdBytes(), n = rdBytes(), d = rdBytes();
        tx.objectStore("records").put(d, toHex(o) + ":" + toHex(n));
      } else if (op === 2) { // DEL_RECORD
        const o = rdBytes(), n = rdBytes();
        tx.objectStore("records").delete(toHex(o) + ":" + toHex(n));
      } else if (op === 3) { // PUT_BLOB
        const d = rdBytes();
        tx.objectStore("blobs").put(d, toHex(d.slice(0, 16)) + ":" + d.length + ":" + Date.now());
      } else if (op === 4) { // PUT_IDENTITY
        const seed = buf.slice(at, at + 32); at += 32;
        tx.objectStore("meta").put(seed, "feed_key");
      } else if (op === 5) { // PUT_SUB
        const feed = buf.slice(at, at + 32); at += 32;
        tx.objectStore("subs").put(feed, toHex(feed));
      } else if (op === 6) { // DEL_SUB
        const feed = buf.slice(at, at + 32); at += 32;
        tx.objectStore("subs").delete(toHex(feed));
      } else if (op === 7) { // PUT_ENTRY
        const entry = rdBytes();
        if (entry.length >= 36) {
          const k = toHex(entry.slice(0, 32)) + ":" + new DataView(entry.buffer, entry.byteOffset, entry.byteLength).getUint32(32, true);
          tx.objectStore("entries").put(entry, k);
        }
      } else if (op === 8) { // PUT_NICK
        const feed = buf.slice(at, at + 32); at += 32;
        const name = rdBytes();
        if (name.length) tx.objectStore("nicks").put(name, toHex(feed));
        else tx.objectStore("nicks").delete(toHex(feed));
      } else break;
    }
  }

  async function load(status, withBundle) {
    status("Loading the machine…");
    const env = {
      tw_random(ptr, len) {
        for (let o = 0; o < len; o += 65536) {
          crypto.getRandomValues(new Uint8Array(mem.buffer, ptr + o, Math.min(65536, len - o)));
        }
      },
    };
    const V = "?v=20261204a";
    const [inst, bundle] = await Promise.all([
      (async () => {
        const r = await fetch("terse-web.wasm" + V, { cache: "no-cache" });
        if (!r.ok) throw new Error("terse-web.wasm: " + r.status);
        if (WebAssembly.instantiateStreaming && (r.headers.get("content-type") || "").includes("wasm")) {
          return (await WebAssembly.instantiateStreaming(r, { env })).instance;
        }
        return (await WebAssembly.instantiate(await r.arrayBuffer(), { env })).instance;
      })(),
      (async () => {
        if (!withBundle) return new Uint8Array(0);
        const r = await fetch("try-content.bin" + V, { cache: "no-cache" });
        if (!r.ok) throw new Error("try-content.bin: " + r.status);
        // zlib-compressed by `terse manual site`.
        const s = r.body.pipeThrough(new DecompressionStream("deflate"));
        return new Uint8Array(await new Response(s).arrayBuffer());
      })(),
    ]);
    wasm = inst.exports;
    mem = wasm.memory;
    return bundle;
  }

  // ---- Drawing -----------------------------------------------------------

  const rgba = (b, i) => `rgba(${b[i]},${b[i + 1]},${b[i + 2]},${(b[i + 3] / 255).toFixed(3)})`;

  // Paper looks: try-paper.js.
  let paperLook = 0, textSink = null, paperJs = null;
  const TP = () => window.TersePaper;
  const loadPaper = () => paperJs || (paperJs = new Promise((ok, no) => {
    const el = document.createElement("script"); el.src = "try-paper.js"; el.onload = ok; el.onerror = no; document.head.appendChild(el);
  }));

  // Plays drawing commands ops[at..] on ctx (whose transform maps screen
  // units) up to an end command; returns the index after it.
  function play(ctx, ops, at, phosphor, look = paperLook) {
    const dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
    const f = (i) => dv.getFloat32(i, true);
    let font = null;
    if (look && TP()) TP().look = look;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    const stroke = (w, colour) => {
      if (phosphor) {
        ctx.globalCompositeOperation = "lighter";
        ctx.strokeStyle = colour.replace(/[\d.]+\)$/, (a) => (parseFloat(a) * 0.25).toFixed(3) + ")");
        ctx.lineWidth = w * 2 + 0.67;
        if (!look) ctx.stroke();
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
          // Rectangles on whole pixels, so that cell backgrounds side by side show no seams.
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
        case 0x0D: ctx.beginPath(); ctx.arc(f(at), f(at + 4), f(at + 8), 0, 2 * Math.PI); ctx.fillStyle = rgba(ops, at + 12);
          if (look) TP().fill(ctx, null, ops, at + 12, [f(at), f(at + 4), f(at + 8)]); else ctx.fill(); at += 16; break;
        case 0x0E:
          ctx.beginPath(); ctx.moveTo(f(at), f(at + 4)); ctx.lineTo(f(at + 8), f(at + 12)); ctx.lineTo(f(at + 16), f(at + 20)); ctx.closePath();
          ctx.fillStyle = rgba(ops, at + 24);
          if (look) TP().fill(ctx, null, ops, at + 24, [0, 4, 8, 12, 16, 20].map((k) => f(at + k))); else ctx.fill(); at += 28; break;
        case 0x0F: {
          const x = f(at), y = f(at + 4), w = f(at + 8), size = f(at + 12), fam = ops[at + 16], fl = ops[at + 17];
          const len = ops[at + 22] | (ops[at + 23] << 8);
          const text = dec.decode(ops.subarray(at + 24, at + 24 + len));
          const want = `${fl & 2 ? "italic " : ""}${fl & 1 ? "bold " : ""}${fam === 0 ? size * 1.02 : size}px ${FAMILIES[fam]}`;
          if (want !== font) { ctx.font = want; font = want; }
          ctx.fillStyle = rgba(ops, at + 18);
          if (w > 0 && ctx.measureText(text).width > w) ctx.fillText(text, x, y, w); else ctx.fillText(text, x, y);
          if (textSink) TP().text(ctx, textSink, text, x, y, w, size);
          at += 24 + len; break;
        }
        case 0x10: ctx.save(); ctx.beginPath(); ctx.rect(f(at), f(at + 4), f(at + 8), f(at + 12)); ctx.clip(); at += 16; break;
        case 0x11: ctx.restore(); font = null; break;
        case 0x12: {
          const at0 = at, filled = ops[at], fill = rgba(ops, at + 1), stroked = ops[at + 5], sc = rgba(ops, at + 6), w = f(at + 10);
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
          if (filled && look) TP().fill(ctx, p, ops, at0 + 1, n * 7 + ops[at0 + 1]);
          else if (filled) { ctx.fillStyle = fill; ctx.fill(p, "nonzero"); }
          if (stroked) { ctx.strokeStyle = sc; ctx.lineWidth = w; ctx.stroke(p); }
          break;
        }
        default: throw new Error("terse-web: unknown drawing command " + op);
      }
    }
    return at;
  }

  // Skips drawing commands from `at` to the end command; returns the index after it.
  function skip(ops, at) {
    while (at < ops.length) {
      const op = ops[at++];
      switch (op) {
        case 0x02: return at;
        case 0x0A: at += 20; break;
        case 0x0B: at += 24; break;
        case 0x0C: at += 20; break;
        case 0x0D: at += 16; break;
        case 0x0E: at += 28; break;
        case 0x0F: at += 24 + (ops[at + 22] | (ops[at + 23] << 8)); break;
        case 0x10: at += 16; break;
        case 0x11: break;
        case 0x12: {
          const n = ops[at + 14] | (ops[at + 15] << 8);
          at += 16;
          for (let k = 0; k < n; k++) at += 1 + 8 * [1, 1, 2, 3, 0][ops[at]];
          break;
        }
        default: throw new Error("terse-web: unknown drawing command " + op);
      }
    }
    return at;
  }

  // The texts that drawing commands ops[at..] (to their end command) show,
  // pushed to `out` (the page's machine-readable view, for tests).
  function texts(ops, at, out) {
    while (at < ops.length) {
      const op = ops[at];
      if (op === 0x02) return;
      if (op === 0x0F) {
        const len = ops[at + 23] | (ops[at + 24] << 8);
        out.push(dec.decode(ops.subarray(at + 25, at + 25 + len)));
      }
      const next = skipOne(ops, at);
      if (next <= at) return;
      at = next;
    }
  }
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

  // A surface (ops[at..]) drawn on ctx (whose transform maps screen units,
  // `ppu` pixels a unit) from `img`, a machine's 2D layers: each cell an
  // affine image of its part of the source, a little larger than the cell
  // so that no seam shows between them; seen from behind, a dark plate.
  function surface(ctx, img, ops, at, ppu) {
    const dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
    const f = (i) => dv.getFloat32(i, true);
    const front = ops[at], sx = f(at + 1), sy = f(at + 5), sw = f(at + 9), sh = f(at + 13), m = ops[at + 17], n = ops[at + 18];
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
    // Each cell is the source's part drawn through the affine map that fits
    // its four corners best (a parallelogram, as near the cell as the
    // cells are small), a texel larger on each inner side so that the
    // cells overlap and no seam shows; no clipping.
    const kx = img.width / 640, ky = img.height / 480;
    const S = ctx.getTransform();
    const L = sx * kx, T = sy * ky, R = (sx + sw) * kx, B = (sy + sh) * ky;
    for (let j = 0; j < n; j++) {
      const v0 = (sy + sh * j / n) * ky, v1 = (sy + sh * (j + 1) / n) * ky;
      const t0 = Math.max(T, v0 - 1), t1 = Math.min(B, v1 + 1);
      for (let i = 0; i < m; i++) {
        const x0 = X(i, j), y0 = Y(i, j), x1 = X(i + 1, j), y1 = Y(i + 1, j);
        const x2 = X(i + 1, j + 1), y2 = Y(i + 1, j + 1), x3 = X(i, j + 1), y3 = Y(i, j + 1);
        if (Number.isNaN(x0 + x1 + x2 + x3)) continue;
        const u0 = (sx + sw * i / m) * kx, u1 = (sx + sw * (i + 1) / m) * kx;
        const du = 2 * (u1 - u0), dv = 2 * (v1 - v0);
        const a = (x1 - x0 + x2 - x3) / du, b = (y1 - y0 + y2 - y3) / du;
        const c = (x3 - x0 + x2 - x1) / dv, d = (y3 - y0 + y2 - y1) / dv;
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

  // Whether two byte arrays are the same.
  function same(a, b) {
    if (a.length !== b.length) return false;
    for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
    return true;
  }

  // ---- The page's machine ------------------------------------------------

  // start: { title } ("" the desktop) or { image, name } (a .terse file,
  // checked by tw_start_image, sent nowhere). data-offline: no relay, no key.
  async function run(root, start) {
    const title = start.title || "", offline = "offline" in root.dataset;
    const canvas = root.querySelector("canvas");
    const statusEl = root.querySelector(".status");
    const status = (t) => { statusEl.textContent = t; };
    const bundle = await load(status, !(start.image && offline));
    const wasmError = () => dec.decode(bytes().slice(wasm.tw_error(), wasm.tw_error() + wasm.tw_error_len()));
    {
      const b = put(bundle);
      let ok;
      if (start.image) {
        // ?shell=1: the file as the shell, with the bundle's programs (for trying a shell).
        if (new URLSearchParams(location.search).get("shell") === "1" && wasm.tw_as_shell) wasm.tw_as_shell(1);
        const i = put(start.image), n = put(enc.encode(start.name));
        ok = wasm.tw_start_image(b[0], b[1], i[0], i[1], n[0], n[1]);
        free(i); free(n);
      } else {
        const t = put(enc.encode(title));
        ok = wasm.tw_start(b[0], b[1], t[0], t[1]);
        free(t);
      }
      free(b);
      if (!ok) throw new Error(wasmError());
    }
    // ?repro=1: a reproducible run (STATE.md 6.1) the page's tests drive
    // with root.terseScript (time 0, no random bytes, no frames of its own).
    const reproducible = new URLSearchParams(location.search).get("repro") === "1";
    if (reproducible && wasm.tw_reproducible) wasm.tw_reproducible(1);
    root.terseScript = async (text, nframes, every) => {
      const p = put(enc.encode(text));
      const n = wasm.tw_script(p[0], p[1], nframes, every);
      free(p);
      return dec.decode(bytes().slice(wasm.tw_script_ptr(), wasm.tw_script_ptr() + n));
    };
    root.dataset.bus = "0";
    root.terseMemory = async () => ({ wasm: mem.buffer.byteLength, workers: 0 });
    if (window.TerseBus) for (const el of root.querySelectorAll(".bus-path")) el.textContent = "Path: " + TerseBus.choice().why;
    // The program feed: data-program-feed, else the project's.
    if (root.dataset.programFeed && wasm.tw_set_program_feed) {
      const p = put(fromHex(root.dataset.programFeed)); wasm.tw_set_program_feed(p[0], p[1]); free(p);
    }

    // ---- Hydrate IndexedDB (records, blobs, identity, subs, entries, nicks) -
    // A reproducible run keeps nothing of the browser: no store, no key, no relay.
    const db = reproducible ? null : await openDB();
    let savedRelay = root.dataset.relay || DEFAULT_RELAY;
    const relayParam = new URLSearchParams(location.search).get("relay");
    if (db && wasm.tw_hydrate_record) {
      const meta = new Map(await idbGetAll(db, "meta"));
      if (typeof meta.get("relay_url") === "string") savedRelay = meta.get("relay_url");
      const seed = meta.get("feed_key");
      if (seed instanceof Uint8Array && seed.length === 32) {
        const p = put(seed); wasm.tw_hydrate_identity(p[0], p[1]); free(p);
      }
      for (const [k, val] of await idbGetAll(db, "records")) {
        const sep = String(k).indexOf(":");
        if (sep > 0 && val instanceof Uint8Array) {
          const po = put(fromHex(k.slice(0, sep))), pn = put(fromHex(k.slice(sep + 1))), pd = put(val);
          wasm.tw_hydrate_record(po[0], po[1], pn[0], pn[1], pd[0], pd[1]);
          free(po); free(pn); free(pd);
        }
      }
      for (const [, val] of await idbGetAll(db, "blobs")) {
        if (val instanceof Uint8Array) { const p = put(val); wasm.tw_hydrate_blob(p[0], p[1]); free(p); }
      }
      for (const [, val] of await idbGetAll(db, "subs")) {
        if (val instanceof Uint8Array && val.length === 32) { const p = put(val); wasm.tw_hydrate_sub(p[0], p[1]); free(p); }
      }
      for (const [, val] of await idbGetAll(db, "entries")) {
        if (val instanceof Uint8Array) { const p = put(val); wasm.tw_hydrate_entry(p[0], p[1]); free(p); }
      }
      for (const [k, val] of await idbGetAll(db, "nicks")) {
        if (val instanceof Uint8Array) {
          const pf = put(fromHex(String(k))), pn = put(val);
          wasm.tw_hydrate_nick(pf[0], pf[1], pn[0], pn[1]);
          free(pf); free(pn);
        }
      }
    }
    if (wasm.tw_set_consent_interactive) wasm.tw_set_consent_interactive(reproducible ? 0 : 1);
    let feedKeyHex = "";
    if (wasm.tw_ensure_identity && !offline && !reproducible) {
      const pkPtr = wasm.tw_ensure_identity();
      feedKeyHex = toHex(bytes().slice(pkPtr, pkPtr + 32));
    }

    // ---- WebSocket Relay Connection ----------------------------------------
    let ws = null, wsUrl = relayParam || savedRelay, wsRetryMs = 2000, wsTimer = null;
    const netDot = root.querySelector(".net-dot");
    const netStateEl = root.querySelector(".net-state");
    const relayInput = root.querySelector(".relay-url");
    const feedIdEl = root.querySelector(".feed-id");
    if (relayInput) relayInput.value = wsUrl;
    if (feedIdEl && feedKeyHex) feedIdEl.textContent = "Key: " + feedKeyHex.slice(0, 12) + "…";
    let netLabel = "Offline";
    function setNetUI(state, label) {
      if (netDot) { netDot.classList.toggle("on", state === "on"); netDot.classList.toggle("wait", state === "wait"); }
      if (netStateEl) netStateEl.textContent = label;
      netLabel = label;
      showYou();
    }
    // The identity bar: who you are here, where it is kept, the relay.
    const youText = root.querySelector(".you-text");
    const shortKey = (h) => h.slice(0, 6) + "\u2026" + h.slice(-6);
    let youName = null;
    function showYou() {
      if (!youText) return;
      const host = (wsUrl || "").replace(/^wss?:\/\//, "").replace(/\/.*$/, "");
      const rel = netLabel === "Connected" ? "connected to " + host : netLabel.toLowerCase() + (host ? " (" + host + ")" : "");
      youText.replaceChildren();
      const add = (t, tag) => { const e = document.createElement(tag || "span"); e.textContent = t; youText.appendChild(e); return e; };
      if (youName) { add("You are "); add(youName, "b"); }
      else add("You have no name yet (Your name, in the Reader)");
      if (feedKeyHex) { add(" \u00b7 your feed "); add(shortKey(feedKeyHex), "code").title = feedKeyHex; }
      add(" \u00b7 " + rel);
    }
    function refreshYou() {
      if (!wasm.tw_own_name) return;
      const n = wasm.tw_own_name();
      const name = n ? dec.decode(bytes().slice(wasm.tw_own_ptr(), wasm.tw_own_ptr() + n)) : null;
      if (name !== youName) { youName = name; showYou(); root.dataset.you = name || ""; }
    }
    root.dataset.feed = feedKeyHex;
    const backupBtn = root.querySelector(".backup");
    if (backupBtn) backupBtn.addEventListener("click", () => {
      const n = wasm.tw_seed ? wasm.tw_seed() : 0;
      if (n !== 32) return;
      // The file `terse` keeps a key in: the seed in hexadecimal and a newline.
      const text = toHex(bytes().slice(wasm.tw_own_ptr(), wasm.tw_own_ptr() + 32)) + "\n";
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
      a.download = "tersenet-key-" + feedKeyHex.slice(0, 6) + ".txt";
      document.body.appendChild(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(a.href), 5000);
    });
    const restoreBtn = root.querySelector(".restore"), restoreFile = root.querySelector(".restore-file");
    if (restoreBtn && restoreFile) {
      restoreBtn.addEventListener("click", () => restoreFile.click());
      restoreFile.addEventListener("change", async () => {
        const f = restoreFile.files && restoreFile.files[0];
        if (!f) return;
        const hex = (await f.text()).trim().toLowerCase();
        if (!/^[0-9a-f]{64}$/.test(hex)) { alert("That file does not hold a Tersenet key (64 hexadecimal digits)."); return; }
        if (!confirm("Use this key here? It replaces the key this browser has now: back that one up first if you want to keep it.")) return;
        if (db) await new Promise((ok) => { const tx = db.transaction("meta", "readwrite"); tx.objectStore("meta").put(fromHex(hex), "feed_key"); tx.oncomplete = ok; tx.onerror = ok; });
        location.reload();
      });
    }
    function normalizeRelay(raw) {
      const s = (raw || "").trim();
      if (!s) return "";
      if (/^wss?:\/\//i.test(s)) return s;
      if (/^(localhost|127\.0\.0\.1)(:|\/|$)/i.test(s)) return "ws://" + s;
      return "wss://" + s;
    }
    function connectRelay(url) {
      if (wsTimer) { clearTimeout(wsTimer); wsTimer = null; }
      if (ws) { try { ws.onclose = null; ws.close(); } catch (_) {} ws = null; }
      wsUrl = normalizeRelay(url);
      if (wasm.tw_ws_state) wasm.tw_ws_state(0);
      if (!wsUrl) { setNetUI("off", "Offline"); return; }
      if (location.protocol === "https:" && wsUrl.startsWith("ws://") && !/^ws:\/\/(localhost|127\.0\.0\.1)/.test(wsUrl)) {
        setNetUI("off", "Blocked (use wss:// on HTTPS)");
        return;
      }
      setNetUI("wait", "Connecting…");
      try {
        const sock = new WebSocket(wsUrl);
        sock.binaryType = "arraybuffer";
        ws = sock;
        sock.onopen = () => {
          if (ws !== sock) return;
          wsRetryMs = 2000;
          setNetUI("on", "Connected");
          if (wasm.tw_ws_state) wasm.tw_ws_state(1);
        };
        sock.onmessage = (ev) => {
          if (ws !== sock || !(ev.data instanceof ArrayBuffer) || !wasm.tw_ws_recv) return;
          const p = put(new Uint8Array(ev.data));
          wasm.tw_ws_recv(p[0], p[1]);
          free(p);
        };
        sock.onerror = () => {};
        sock.onclose = () => {
          if (ws !== sock) return;
          ws = null;
          if (wasm.tw_ws_state) wasm.tw_ws_state(0);
          setNetUI("off", "Offline (retrying…)");
          wsTimer = setTimeout(() => connectRelay(wsUrl), wsRetryMs);
          wsRetryMs = Math.min(30000, wsRetryMs * 2);
        };
      } catch (_) {
        setNetUI("off", "Offline");
      }
    }
    connectRelay(offline || reproducible ? "" : wsUrl);

    // Not in the bundle (tw_start gave 2): from the relay first (NETWORK.md 4.4).
    while (wasm.tw_loading && wasm.tw_loading()) {
      if (!wasm.tw_frame(Date.now() / 1000)) throw new Error(wasmError());
      const pn = wasm.tw_persist_take();
      if (pn) applyPersistOps(db, bytes().slice(wasm.tw_persist_ptr(), wasm.tw_persist_ptr() + pn));
      for (let n; ws && ws.readyState === 1 && (n = wasm.tw_ws_poll()) > 0;) ws.send(bytes().slice(wasm.tw_ws_out_ptr(), wasm.tw_ws_out_ptr() + n));
      status(`Getting ${start.name || title} from the relay…`);
      await new Promise((r) => setTimeout(r, 50));
    }

    const netPanel = root.querySelector("details.more");
    const savedEl = root.querySelector(".saved-list");
    async function refreshSavedList() {
      if (!savedEl || !db) return;
      const [recs, blobs, subs, entries] = await Promise.all([
        idbGetAll(db, "records"), idbGetAll(db, "blobs"), idbGetAll(db, "subs"), idbGetAll(db, "entries"),
      ]);
      const lines = [];
      let prof = "";
      for (const [, raw] of entries) {
        if (raw instanceof Uint8Array && raw.length >= 173 && raw[40] === 2 && toHex(raw.slice(0, 32)) === feedKeyHex) {
          prof = dec.decode(raw.slice(109, 109 + raw[108]));
        }
      }
      if (prof) lines.push("Profile: " + prof);
      lines.push(`IndexedDB: ${recs.length} local save(s), ${subs.length} subscription(s), ${entries.length} feed entry/entries, ${blobs.length} cached blob(s)`);
      for (const [k, val] of recs) {
        const sep = String(k).indexOf(":");
        if (sep > 0 && val instanceof Uint8Array) {
          const ob = fromHex(k.slice(0, sep)), nb = fromHex(k.slice(sep + 1));
          if (ob[0] === 4) continue;
          const prog = ob[0] === 3 ? "shared" : (ob[0] === 1 && ob.length > 33) ? dec.decode(ob.slice(33)) : toHex(ob.slice(1, 5));
          lines.push(`  • ${prog} / ${dec.decode(nb)} (${val.length} B)`);
        }
      }
      savedEl.textContent = lines.join("\n");
    }
    if (netPanel) netPanel.addEventListener("toggle", () => { if (netPanel.open) refreshSavedList(); });
    const relayApply = root.querySelector(".relay-apply");
    if (relayApply && relayInput) {
      relayApply.addEventListener("click", () => {
        const u = normalizeRelay(relayInput.value);
        relayInput.value = u;
        if (db) db.transaction("meta", "readwrite").objectStore("meta").put(u, "relay_url");
        wsRetryMs = 2000;
        connectRelay(u);
        canvas.focus();
      });
    }
    const clearBtn = root.querySelector(".clear-idb");
    if (clearBtn) {
      clearBtn.addEventListener("click", () => {
        if (db) db.close();
        if (window.indexedDB) indexedDB.deleteDatabase("tersenet-v1");
        location.reload();
      });
    }

    // ---- Consent Bar -------------------------------------------------------
    const consentEl = root.querySelector(".consent");
    const consentMsg = consentEl && consentEl.querySelector(".msg");
    const allowBtn = consentEl && consentEl.querySelector(".allow");
    const refuseBtn = consentEl && consentEl.querySelector(".refuse");
    let lastConsent = "";
    const consentShown = () => consentEl && consentEl.classList.contains("show");
    const answerConsent = (yes) => { wasm.tw_consent_reply(yes ? 1 : 0); lastConsent = ""; consentEl.classList.remove("show"); canvas.focus(); };
    if (allowBtn) allowBtn.addEventListener("click", () => answerConsent(true));
    if (refuseBtn) refuseBtn.addEventListener("click", () => answerConsent(false));
    root.classList.add("running");
    status("");
    if (!document.activeElement || document.activeElement === document.body || root.contains(document.activeElement)) canvas.focus({ preventScroll: true });
    showYou();

    const ctx = canvas.getContext("2d");
    const screens = new Map(); // key -> {ops, phosphor, persistence, canvas, ctx, dirty}
    const SW = wasm.tw_screen_w ? wasm.tw_screen_w() : 640;
    const SH = wasm.tw_screen_h ? wasm.tw_screen_h() : 480;
    root.dataset.screen = SW + "x" + SH;
    let trails = true;
    let view = { x: 0, y: 0, w: 1, h: 1, s: 1 };

    function layout() {
      const dpr = window.devicePixelRatio || 1;
      const r = canvas.getBoundingClientRect();
      const W = Math.max(1, Math.round(r.width * dpr)), H = Math.max(1, Math.round(r.height * dpr));
      if (canvas.width !== W || canvas.height !== H) { canvas.width = W; canvas.height = H; }
      const s = Math.min(W / SW, H / SH);
      const w = Math.floor(SW * s), h = Math.floor(SH * s);
      view = { x: Math.floor((W - w) / 2), y: Math.floor((H - h) / 2), w, h, s: w / SW, dpr };
    }

    // The canvas of a screen's 2D layers at w x h pixels, drawn again if
    // needed (the afterglow fades it); whether it was.
    function layersImage(sc, w, h, sw, sh) {
      if (!sc.lc) { sc.lc = document.createElement("canvas"); sc.lctx = sc.lc.getContext("2d"); }
      if (sc.lc.width !== w || sc.lc.height !== h) { sc.lc.width = w; sc.lc.height = h; sc.dirty = true; sc.fresh = true; }
      const scLook = paperLook || (TP() ? (sc.hintLook || 0) : 0);
      const fade = sc.phosphor && trails && !scLook && sc.persistence > 0 && !sc.fresh;
      if (!(sc.dirty || fade)) return false;
      const c = sc.lctx;
      c.setTransform(1, 0, 0, 1, 0, 0);
      if (fade) {
        // The afterglow: what was drawn fades (to 2% in persistence/9 frames).
        const k = Math.pow(0.02, 1 / Math.max(1, sc.persistence / 9));
        c.fillStyle = `rgba(0,0,0,${(1 - k).toFixed(3)})`;
      } else c.fillStyle = "#000";
      c.fillRect(0, 0, w, h);
      c.setTransform(w / sw, 0, 0, h / sh, 0, 0);
      c.save();
      c.beginPath(); c.rect(0, 0, sw, sh); c.clip();
      textSink = sc.text = scLook ? [] : null;
      play(c, sc.ops, 0, sc.phosphor, scLook);
      textSink = null;
      c.restore();
      sc.dirty = false; sc.fresh = false; sc.paperDirty = true;
      return true;
    }

    // The canvas of a screen at w x h pixels: its 2D layers, or with
    // Surfaces (SPEC §vector3d.presentation) the glass (the layers, the
    // sources black) and the surfaces from the layers, kept while neither
    // changes, with its 3D lines over them.
    function screenImage(key, w, h) {
      const sc = screens.get(key);
      if (!sc) return null;
      const sw = key === 0 ? SW : 640, sh = key === 0 ? SH : 480;
      w = Math.max(1, Math.round(w)); h = Math.max(1, Math.round(h));
      const scLook = paperLook || (TP() ? (sc.hintLook || 0) : 0);
      let redrawn = layersImage(sc, w, h, sw, sh);
      let raw = sc.lc;
      if (sc.block) {
        const b = sc.block, s = w / sw;
        if (!sc.cc) { sc.cc = document.createElement("canvas"); sc.cctx = sc.cc.getContext("2d"); }
        if (sc.cc.width !== w || sc.cc.height !== h) { sc.cc.width = w; sc.cc.height = h; redrawn = true; sc.gc = null; }
        const glass = (c) => {
          c.setTransform(1, 0, 0, 1, 0, 0);
          c.drawImage(sc.lc, 0, 0);
          c.fillStyle = "#000";
          for (const [x, y, rw, rh] of b.rects) {
            const x0 = Math.round(x * s), y0 = Math.round(y * h / sh);
            c.fillRect(x0, y0, Math.round((x + rw) * s) - x0, Math.round((y + rh) * h / sh) - y0);
          }
          c.setTransform(s, 0, 0, h / sh, 0, 0);
          c.save();
          c.beginPath(); c.rect(0, 0, sw, sh); c.clip();
          c.imageSmoothingQuality = "low";
          for (const at of b.surfaces) surface(c, sc.lc, b.ops, at, s);
          c.restore();
        };
        const changed = redrawn || sc.glassDirty;
        if (changed || sc.blockDirty) {
          const c = sc.cctx;
          if (changed && sc.glassChanged) {
            glass(c);
            sc.gc = null;
          } else {
            if (changed || !sc.gc) {
              if (!sc.gc) { sc.gc = document.createElement("canvas"); sc.gc.width = w; sc.gc.height = h; }
              glass(sc.gc.getContext("2d"));
            }
            c.setTransform(1, 0, 0, 1, 0, 0);
            c.drawImage(sc.gc, 0, 0);
          }
          sc.glassChanged = changed;
          sc.glassDirty = false;
          c.setTransform(s, 0, 0, h / sh, 0, 0);
          c.save();
          c.beginPath(); c.rect(0, 0, sw, sh); c.clip();
          play(c, b.ops, b.lines, sc.phosphor, scLook);
          c.restore();
          sc.blockDirty = false;
          sc.paperDirty = true;
        }
        raw = sc.cc;
      }
      // Per-machine paper look (e.g. Low Bell's look=pencil inside the CDE desktop):
      // ink only this machine's window on paper while leaving the shell & other windows clean.
      if (!paperLook && sc.hintLook > 0 && TP()) {
        if (!sc.pc) { sc.pc = document.createElement("canvas"); sc.pctx = sc.pc.getContext("2d"); }
        if (sc.pc.width !== w || sc.pc.height !== h) { sc.pc.width = w; sc.pc.height = h; sc.paperDirty = true; }
        if (sc.paperDirty) {
          sc.pctx.setTransform(1, 0, 0, 1, 0, 0);
          sc.pctx.globalCompositeOperation = "copy";
          sc.pctx.drawImage(raw, 0, 0);
          sc.pctx.globalCompositeOperation = "source-over";
          TP().look = sc.hintLook;
          TP().ink(sc.pctx, [[sc.text, 0, 0]]);
          sc.paperDirty = false;
        }
        return sc.pc;
      }
      return raw;
    }

    // An image drawn into the triangle (p0, p1, p2) of the main canvas,
    // its (u, v) points (q0, q1, q2) mapped there (an affine piece of a panel).
    function triangle(img, sx, sy, q, p) {
      const [[u0, v0], [u1, v1], [u2, v2]] = q, [[x0, y0], [x1, y1], [x2, y2]] = p;
      const d = (u1 - u0) * (v2 - v0) - (u2 - u0) * (v1 - v0);
      if (Math.abs(d) < 1e-9) return;
      const a = ((x1 - x0) * (v2 - v0) - (x2 - x0) * (v1 - v0)) / d;
      const b = ((y1 - y0) * (v2 - v0) - (y2 - y0) * (v1 - v0)) / d;
      const c = ((x2 - x0) * (u1 - u0) - (x1 - x0) * (u2 - u0)) / d;
      const e = ((y2 - y0) * (u1 - u0) - (y1 - y0) * (u2 - u0)) / d;
      ctx.save();
      ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); ctx.lineTo(x2, y2); ctx.closePath(); ctx.clip();
      ctx.setTransform(a, b, c, e, x0 - a * u0 - c * v0, y0 - b * u0 - e * v0);
      ctx.drawImage(img, sx, sy);
      ctx.restore();
    }

    // What the screens show as text, for tests (scripts/try-browser.mjs).
    root.terseText = () => {
      const out = [];
      for (const sc of screens.values()) texts(sc.ops, 0, out);
      return out.join("\n");
    };

    function draw() {
      const ptr = wasm.tw_draw(), len = wasm.tw_draw_len();
      const ops = bytes().subarray(ptr, ptr + len);
      const dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
      const f = (i) => dv.getFloat32(i, true);
      const u32 = (i) => dv.getUint32(i, true);
      layout();
      const V = view, px = (x) => V.x + x * V.s, py = (y) => V.y + y * V.s;
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.fillStyle = "#000";
      ctx.fillRect(0, 0, canvas.width, canvas.height);
      ctx.imageSmoothingQuality = "high";
      const seen = new Set();
      const text = [];
      let at = 0, shown = null; // shown: the shell's screen (SHOW), for frames
      while (at < ops.length) {
        const op = ops[at++];
        if (op === 0x01) {
          const key = u32(at), flags = ops[at + 4], persistence = ops[at + 5];
          at += 6;
          seen.add(key);
          let sc = screens.get(key);
          if (!sc) { sc = { ops: new Uint8Array(0) }; screens.set(key, sc); }
          sc.phosphor = !!(flags & 2); sc.persistence = persistence;
          const hintLook = (flags >> 2) & 3;
          if (sc.hintLook !== hintLook) {
            sc.hintLook = hintLook;
            sc.dirty = sc.blockDirty = sc.glassDirty = sc.paperDirty = true;
            if (hintLook > 0 && !TP()) {
              loadPaper().then(() => { sc.dirty = sc.blockDirty = sc.glassDirty = sc.paperDirty = true; });
            }
          }
          if (flags & 1) {
            // The 2D layers and the surfaces are drawn again only if they changed.
            const end = skip(ops, at);
            const layers = ops.subarray(at, end);
            if (!same(layers, sc.ops)) { sc.ops = layers.slice(); sc.dirty = true; }
            at = end;
            const was = sc.block;
            sc.block = null;
            if (ops[at] === 0x19) {
              const b = surfacesAt(ops, at + 1);
              const blockOps = ops.slice(at + 1, b.end), off = at + 1;
              sc.block = { ops: blockOps, rects: b.rects, surfaces: b.surfaces.map((x) => x - off), lines: b.lines - off };
              sc.blockDirty = true;
              sc.glassDirty = !was || !same(blockOps.subarray(0, sc.block.lines), was.ops.subarray(0, was.lines));
              at = b.end;
            }
          }
        } else if (op === 0x14) {
          const img = screenImage(u32(at), V.w, V.h);
          at += 4;
          shown = img;
          if (img) ctx.drawImage(img, V.x, V.y);
          if (img) text.push([screens.get(u32(at - 4)).text, V.x, V.y]);
        } else if (op === 0x15) {
          const key = u32(at), x = px(f(at + 4)), y = py(f(at + 8)), w = f(at + 12) * V.s, h = f(at + 16) * V.s;
          at += 20;
          const img = screenImage(key, w, h);
          if (img) ctx.drawImage(img, Math.round(x), Math.round(y), Math.round(w), Math.round(h));
          if (img) text.push([screens.get(key).text, Math.round(x), Math.round(y)]);
        } else if (op === 0x1a) {
          // A frame: the shell's screen again there, over the pictures below.
          const x = px(f(at)), y = py(f(at + 4)), w = f(at + 8) * V.s, h = f(at + 12) * V.s;
          at += 16;
          const img = shown;
          if (img && w > 0 && h > 0) {
            const kx = img.width / V.w, ky = img.height / V.h;
            const dx = Math.round(x), dy = Math.round(y), dw = Math.round(w), dh = Math.round(h);
            ctx.drawImage(img, (dx - V.x) * kx, (dy - V.y) * ky, dw * kx, dh * ky, dx, dy, dw, dh);
          }
        } else if (op === 0x16) {
          const key = u32(at), src = [f(at + 4), f(at + 8), f(at + 12), f(at + 16)];
          const c = [0, 1, 2, 3].map((i) => [px(f(at + 20 + 8 * i)), py(f(at + 24 + 8 * i))]);
          at += 52;
          const xs = c.map((p) => p[0]), ys = c.map((p) => p[1]);
          const bw = Math.max(...xs) - Math.min(...xs), bh = Math.max(...ys) - Math.min(...ys);
          // The picture at about the size the panel shows it, as a 4:3 image.
          const iw = Math.min(2 * V.w, Math.max(64, Math.max(bw, bh * 4 / 3)));
          const img = key ? screenImage(key, iw, iw * 3 / 4) : null;
          if (!img) {
            ctx.beginPath(); ctx.moveTo(...c[0]); for (const p of c.slice(1)) ctx.lineTo(...p); ctx.closePath();
            ctx.fillStyle = "#141418"; ctx.fill();
            continue;
          }
          const k = img.width / 640;
          const q = [[src[0] * k, src[1] * k], [(src[0] + src[2]) * k, src[1] * k], [(src[0] + src[2]) * k, (src[1] + src[3]) * k], [src[0] * k, (src[1] + src[3]) * k]];
          triangle(img, 0, 0, [q[0], q[1], q[3]], [c[0], c[1], c[3]]);
          triangle(img, 0, 0, [q[1], q[2], q[3]], [c[1], c[2], c[3]]);
        } else if (op === 0x18) {
          // One of the shell's own Surfaces among the panels, from its 2D layers.
          const sc = screens.get(u32(at));
          const len = 4 + 19 + 8 * (ops[at + 21] + 1) * (ops[at + 22] + 1);
          if (sc && sc.lc) {
            ctx.save();
            ctx.beginPath(); ctx.rect(V.x, V.y, V.w, V.h); ctx.clip();
            ctx.setTransform(V.s, 0, 0, V.s, V.x, V.y);
            surface(ctx, sc.lc, ops, at + 4, V.s);
            ctx.restore();
          }
          at += len;
        } else if (op === 0x17) {
          ctx.save();
          ctx.beginPath(); ctx.rect(V.x, V.y, V.w, V.h); ctx.clip();
          ctx.setTransform(V.s, 0, 0, V.s, V.x, V.y);
          text.push([textSink = paperLook ? [] : null, 0, 0]);
          at = play(ctx, ops, at, true);
          textSink = null;
          ctx.restore();
        } else throw new Error("terse-web: unknown command " + op);
      }
      for (const k of [...screens.keys()]) if (!seen.has(k)) screens.delete(k);
      if (paperLook && TP()) { TP().look = paperLook; TP().ink(ctx, text); }
    }

    // ---- Web Audio (48 kHz stereo PCM from terse-core device 6) ----------
    let audioCtx = null, nextAudio = 0, soundOn = true;
    function unlockAudio() {
      if (!soundOn) return;
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!audioCtx) {
        try { audioCtx = new AC({ sampleRate: 48000 }); } catch (_) { audioCtx = new AC(); }
      }
      if (audioCtx.state === "suspended") audioCtx.resume().catch(() => {});
    }
    function playAudio() {
      if (!soundOn || !audioCtx || audioCtx.state !== "running" || !wasm.tw_audio_len) return;
      const n = wasm.tw_audio_len();
      if (!n) return;
      const pcm = new Int16Array(wasm.memory.buffer, wasm.tw_audio(), n);
      let loud = false;
      for (let i = 0; i < n; i++) if (pcm[i] !== 0) { loud = true; break; }
      if (!loud) return;
      const frames = n >> 1;
      const buf = audioCtx.createBuffer(2, frames, 48000);
      const l = buf.getChannelData(0), r = buf.getChannelData(1);
      for (let i = 0; i < frames; i++) {
        l[i] = pcm[i * 2] / 32768;
        r[i] = pcm[i * 2 + 1] / 32768;
      }
      const now = audioCtx.currentTime;
      if (nextAudio < now || nextAudio > now + 0.14) nextAudio = now + 0.025;
      const src = audioCtx.createBufferSource();
      src.buffer = buf;
      src.connect(audioCtx.destination);
      src.start(nextAudio);
      nextAudio += frames / 48000;
    }

    // ---- Input -----------------------------------------------------------

    const mods = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
    const withStr = (s, fn) => { const b = put(enc.encode(s)); try { return fn(b[0], b[1]); } finally { free(b); } };
    let pasteKey = null;
    canvas.addEventListener("keydown", (e) => {
      unlockAudio();
      // While the host asks, the keyboard is the host's: Y allows, N or
      // Escape refuses, other keys do nothing (SPEC §content.feeds).
      if (consentShown()) {
        if (e.code === "KeyY") answerConsent(true);
        else if (e.code === "KeyN" || e.code === "Escape") answerConsent(false);
        e.preventDefault();
        return;
      }
      const m = mods(e);
      // Ctrl+V and Shift+Insert paste (SPEC §events): the browser's paste event brings the text.
      const isPaste = (e.code === "KeyV" && e.ctrlKey && !e.altKey && !e.metaKey) || (e.code === "Insert" && e.shiftKey);
      if (isPaste && !e.repeat) { pasteKey = { code: e.code, m }; return; }
      const usage = withStr(e.code, (p, n) => wasm.tw_key(1, p, n, m));
      const chars = [...e.key];
      if (chars.length === 1 && !(e.ctrlKey && !e.altKey) && !e.metaKey) {
        const cp = chars[0].codePointAt(0);
        if (cp >= 0x20 && !(cp >= 0x7f && cp < 0xa0)) wasm.tw_text(cp);
      }
      if (usage || chars.length === 1) e.preventDefault();
    });
    canvas.addEventListener("keyup", (e) => {
      if (consentShown()) { e.preventDefault(); return; }
      if (pasteKey && pasteKey.code === e.code) {
        // No paste event came (nothing to paste): the key alone.
        withStr(e.code, (p, n) => wasm.tw_key(1, p, n, pasteKey.m));
        pasteKey = null;
      }
      withStr(e.code, (p, n) => wasm.tw_key(0, p, n, mods(e)));
      e.preventDefault();
    });
    canvas.addEventListener("paste", (e) => {
      const text = (e.clipboardData && e.clipboardData.getData("text")) || "";
      const k = pasteKey || { code: "KeyV", m: 2 };
      pasteKey = null;
      const c = put(enc.encode(k.code)), t = put(enc.encode(text));
      wasm.tw_paste(c[0], c[1], k.m, t[0], t[1]);
      free(c); free(t);
      e.preventDefault();
    });
    const unitPos = (e) => {
      const r = canvas.getBoundingClientRect(), d = view.dpr;
      const x = ((e.clientX - r.left) * d - view.x) * SW / view.w, y = ((e.clientY - r.top) * d - view.y) * SH / view.h;
      return [Math.max(0, Math.min(SW - 1, Math.floor(x))), Math.max(0, Math.min(SH - 1, Math.floor(y)))];
    };
    const buttons = (b) => (b & 1) | (b & 2) | ((b & 4) ? 4 : 0); // DOM: 1 primary, 2 secondary, 4 middle
    canvas.addEventListener("pointermove", (e) => { const [x, y] = unitPos(e); wasm.tw_pointer(x, y); });
    canvas.addEventListener("pointerdown", (e) => {
      unlockAudio();
      if (!(e.pointerType === "touch" && kbdOn)) canvas.focus();
      canvas.setPointerCapture(e.pointerId);
      const [x, y] = unitPos(e); wasm.tw_pointer(x, y); wasm.tw_buttons(buttons(e.buttons));
      e.preventDefault();
    });
    canvas.addEventListener("pointerup", (e) => { const [x, y] = unitPos(e); wasm.tw_pointer(x, y); wasm.tw_buttons(buttons(e.buttons)); });
    canvas.addEventListener("contextmenu", (e) => e.preventDefault());

    // ---- Mobile soft keyboard: try-kbd.js, loaded at the first Keyboard ---
    const kbdToggle = root.querySelector(".kbd-toggle");
    if (kbdToggle && !matchMedia("(pointer: coarse)").matches) kbdToggle.hidden = true;
    const fullBtn = root.querySelector(".full");
    if (fullBtn) {
      if (!root.requestFullscreen) fullBtn.hidden = true;
      fullBtn.addEventListener("click", () => { root.requestFullscreen().catch(() => {}); canvas.focus(); });
    }
    let setKbd = null, kbdOn = false;
    if (kbdToggle && root.querySelector(".kbd-sink")) kbdToggle.addEventListener("click", async () => {
      unlockAudio();
      if (!setKbd) {
        root.querySelector(".kbd-sink").focus(); // in the tap itself, so a phone shows its keyboard
        await new Promise((ok, no) => { const el = document.createElement("script"); el.src = "try-kbd.js"; el.onload = ok; el.onerror = no; document.head.appendChild(el); });
        setKbd = setKbd || window.TerseKbd.attach({ root, canvas, wasm, withStr, mods, unlockAudio, put, free, enc });
      }
      setKbd(kbdOn = !kbdOn);
    });
    canvas.addEventListener("wheel", (e) => {
      // One step per line, or per terminal row of travel (as terse-host).
      const row = view.h / 30 / view.dpr;
      const k = e.deltaMode === 1 ? 1 : e.deltaMode === 2 ? 30 : 1 / Math.max(1, row);
      wasm.tw_wheel(e.deltaY * k, e.deltaX * k);
      e.preventDefault();
    }, { passive: false });
    const home = root.querySelector(".home");
    if (home) home.addEventListener("click", () => { wasm.tw_home(); canvas.focus(); });
    const lookSel = root.querySelector(".look");
    const setLook = async (v) => {
      if (lookSel) lookSel.value = v;
      if (v) { await loadPaper(); TP().look = v; }
      paperLook = v; wasm.tw_set_paper(v);
      for (const sc of screens.values()) sc.dirty = sc.blockDirty = sc.glassDirty = sc.paperDirty = true;
    };
    const hint = dec.decode(bytes().slice(wasm.tw_hints(), wasm.tw_hints() + wasm.tw_hints_len())).match(/^look=(\w+)/m);
    // ?look=<n> (the worker path hands a paper look over to this module).
    const lookParam = +new URLSearchParams(location.search).get("look") || 0;
    setLook(lookParam || { pencil: 1, engraving: 2 }[hint && hint[1]] || 0);
    if (lookSel) lookSel.addEventListener("change", () => { setLook(+lookSel.value); canvas.focus(); });
    const trailBox = root.querySelector(".trails");
    if (trailBox) trailBox.addEventListener("change", () => { trails = trailBox.checked; canvas.focus(); });
    const fill3dBox = root.querySelector(".fill3d");
    if (fill3dBox && wasm.tw_set_fill3d) {
      wasm.tw_set_fill3d(fill3dBox.checked ? 1 : 0);
      fill3dBox.addEventListener("change", () => { wasm.tw_set_fill3d(fill3dBox.checked ? 1 : 0); canvas.focus(); });
    }
    const parallaxBox = root.querySelector(".parallax");
    if (parallaxBox && wasm.tw_set_parallax) {
      wasm.tw_set_parallax(parallaxBox.checked ? 1 : 0);
      parallaxBox.addEventListener("change", () => { wasm.tw_set_parallax(parallaxBox.checked ? 1 : 0); canvas.focus(); });
    }
    const soundBox = root.querySelector(".sound");
    if (soundBox) {
      soundOn = soundBox.checked; // sound waits for a key or a click (unlockAudio)
      soundBox.addEventListener("change", () => {
        soundOn = soundBox.checked;
        if (soundOn) unlockAudio();
        else if (audioCtx && audioCtx.state === "running") audioCtx.suspend().catch(() => {});
        canvas.focus();
      });
    }

    // ---- The frame loop: one machine frame per 1/60 s, never catching up
    // (SPEC §frames: a host that falls behind lets virtual time lag).
    let next = performance.now(), frames = 0, stopped = false;
    if (wasm.tw_tz_offset) wasm.tw_tz_offset(-new Date().getTimezoneOffset() * 60);
    let stat = { run: 0, draw: 0, n: 0, used: 0 };
    // The page's frame times, for the tests that measure it.
    const stats = root.terseStats = { ends: [], work: [], core: [], late: 0, path: "single" };
    function tick(now) {
      if (now >= next && !stopped && !reproducible) {
        next = Math.max(next + FRAME_MS, now - FRAME_MS);
        const t0 = performance.now();
        const running = wasm.tw_frame(Date.now() / 1000);
        playAudio();
        if (wasm.tw_persist_take) {
          const pn = wasm.tw_persist_take();
          if (pn > 0) {
            applyPersistOps(db, bytes().slice(wasm.tw_persist_ptr(), wasm.tw_persist_ptr() + pn));
            if (netPanel && netPanel.open) setTimeout(refreshSavedList, 60);
          }
        }
        if (ws && ws.readyState === 1 && wasm.tw_ws_poll) {
          let wn;
          while ((wn = wasm.tw_ws_poll()) > 0) {
            ws.send(bytes().slice(wasm.tw_ws_out_ptr(), wasm.tw_ws_out_ptr() + wn));
          }
        }
        if (consentEl && wasm.tw_consent_prompt) {
          const cn = wasm.tw_consent_prompt();
          if (cn > 0) {
            const txt = dec.decode(bytes().slice(wasm.tw_consent_ptr(), wasm.tw_consent_ptr() + cn));
            if (txt !== lastConsent) { lastConsent = txt; consentMsg.textContent = txt; consentEl.classList.add("show"); }
          } else if (lastConsent) {
            lastConsent = ""; consentEl.classList.remove("show");
          }
        }
        const t1 = performance.now();
        draw();
        const t2 = performance.now();
        frames++;
        if (stats.ends.length < 100000) { stats.ends.push(t2); stats.work.push(t2 - t0); stats.core.push(t1 - t0); }
        stat.run += t1 - t0; stat.draw += t2 - t1; stat.n++; stat.used += wasm.tw_used();
        const copied = wasm.tw_take_copied();
        if (copied && navigator.clipboard) navigator.clipboard.writeText(dec.decode(bytes().slice(wasm.tw_copied(), wasm.tw_copied() + copied))).catch(() => {});
        if (stat.n === 60) {
          // The page's measurements, for tests and the curious (not shown).
          root.dataset.units = String(Math.round(stat.used / 60));
          root.dataset.frameMs = (stat.run / 60).toFixed(3);
          root.dataset.drawMs = (stat.draw / 60).toFixed(3);
          stat = { run: 0, draw: 0, n: 0, used: 0 };
        }
        root.dataset.frames = frames;
        if (frames % 30 === 1) refreshYou();
        if (!running) { stopped = true; status("The machine stopped. Reload the page to start again."); }
      }
      requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
  }
    return { run, openDB };
  };

  // ---- The page. Each .terse-demo shows img.shot (scripts/try-shots) until
  // pointed at, clicked, tapped or given a key. An address starts the first
  // at once: #desktop, #<title>, #run=<file>.terse (of this site), #file
  // (the one chosen or dropped, kept in IndexedDB).
  const page = machine();
  const NAMES = { "": "the desktop", "soft-reader": "the Reader", reader: "the Simple reader" };
  async function siteImage(file) {
    if (!/^[\w.-]{1,64}\.terse$/.test(file)) throw new Error(file + ": not a .terse file of this site");
    const r = await fetch(file, { cache: "no-cache" });
    if (!r.ok) throw new Error(file + ": " + r.status);
    return { image: new Uint8Array(await r.arrayBuffer()), name: file };
  }
  async function keptImage() {
    const db = await page.openDB();
    const kept = db && await new Promise((ok) => {
      const q = db.transaction("meta", "readonly").objectStore("meta").get("run_file");
      q.onsuccess = () => ok(q.result); q.onerror = () => ok(null);
    });
    if (!kept || !(kept.image instanceof Uint8Array)) throw new Error("no file chosen");
    return { image: kept.image, name: String(kept.name) };
  }
  async function runFile(f) {
    if (!f) return;
    const db = await page.openDB();
    const image = new Uint8Array(await f.arrayBuffer());
    if (db) await new Promise((ok) => { const tx = db.transaction("meta", "readwrite"); tx.objectStore("meta").put({ image, name: f.name }, "run_file"); tx.oncomplete = ok; tx.onerror = ok; });
    if (location.hash === "#file") location.reload(); else location.hash = "file";
  }
  const hash = decodeURIComponent(location.hash.slice(1));
  document.querySelectorAll(".terse-demo").forEach((root, n) => {
    // An embed gives only what differs: its screen and bar are made here.
    if (!root.querySelector(".screen")) {
      root.insertAdjacentHTML("afterbegin", '<div class="screen"><img class="shot" alt="" loading="lazy">' +
        '<canvas tabindex="0"></canvas><div class="cover"><span class="cover-text"></span></div><div class="consent" role="alertdialog">' +
        '<span class="msg"></span><button type="button" class="allow">Allow (Y)</button><button type="button" class="refuse">No (N)</button></div></div>' +
        '<div class="bar"><span class="status"></span><button type="button" class="full">Full screen</button></div>');
    }
    const shot = root.querySelector("img.shot"), screen = root.querySelector(".screen");
    if (shot && root.dataset.shot) shot.src = root.dataset.shot;
    let spec = root.dataset.src ? { src: root.dataset.src } : { title: root.dataset.start === "desktop" ? "" : "soft-reader" };
    let now = false;
    if (n === 0 && hash) {
      now = true;
      if (hash.startsWith("run=")) spec = { src: hash.slice(4) };
      else if (hash === "file") spec = { kept: true };
      else if (hash === "desktop" || hash === "shell") spec = { title: "" };
      else if (/^[a-z][a-z0-9 -]{0,30}$/i.test(hash)) spec = { title: hash };
      else now = false;
    }
    const name = spec.src || (spec.kept ? "your .terse file" : NAMES[spec.title] ?? spec.title);
    const cover = root.querySelector(".cover-text");
    const canvas = root.querySelector("canvas");
    canvas.setAttribute("aria-label", "Tersenet: " + name);
    cover.textContent = "▶ " + name;
    if (now && spec.title !== "soft-reader") {
      const lede = document.querySelector("main.try article > p");
      if (lede) lede.textContent = "This is " + name + ", running in your browser. The Reader is at try.html.";
      if (shot) shot.removeAttribute("src");
    }
    let started = false;
    const go = () => {
      if (started) return;
      started = true;
      root.classList.add("started");
      cover.textContent = "Loading " + name + "…";
      (async () => {
        const start = spec.src ? await siteImage(spec.src) : spec.kept ? await keptImage() : spec;
        // The browser's device bus where the page can (try-bus.js), else this module.
        if (window.TerseBus && TerseBus.choice().bus) await TerseBus.run(root, start);
        else await machine().run(root, start);
      })().catch((e) => {
        cover.textContent = "Could not start: " + e.message;
        root.querySelector(".status").textContent = "Could not start: " + e.message;
        console.error(e);
      });
    };
    if (now) go();
    root.addEventListener("pointerover", (e) => { if (e.pointerType === "mouse" && screen.contains(e.target)) go(); });
    screen.addEventListener("pointerdown", go);
    canvas.addEventListener("keydown", go);
    // A .terse file of your own: the file picker, or dropped on the screen.
    const pick = root.querySelector(".run-file"), input = root.querySelector(".run-file-input");
    if (pick && input) {
      pick.addEventListener("click", () => input.click());
      input.addEventListener("change", () => runFile(input.files && input.files[0]));
      screen.addEventListener("dragover", (e) => e.preventDefault());
      screen.addEventListener("drop", (e) => { e.preventDefault(); runFile(e.dataTransfer.files[0]); });
    }
  });
  window.addEventListener("hashchange", () => location.reload());
  // Links to another program of the page (data-go): its address, and the page again.
  for (const a of document.querySelectorAll("a[data-go]")) a.addEventListener("click", (e) => { e.preventDefault(); location.hash = a.dataset.go; });
})();
