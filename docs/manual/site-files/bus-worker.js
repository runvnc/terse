// A Web Worker of the browser's device bus (DEVICES.md, "In the browser"):
// the core (terse-bus-core.wasm: the machines, the budget, the frame loop,
// the System and Machines devices, the event queue) or one driver
// (terse-bus-<name>.wasm, or a driver module from any URL). The core and
// each driver speak DEVICES.md's messages over a SharedArrayBuffer of
// their own: the core writes a packet and waits with Atomics.wait (a
// worker may), the driver answers; a driver draws its layers into
// OffscreenCanvases afterwards and posts them to the page as ImageBitmaps.
// A driver's drawing commands are played by a worker of their own, its
// painter (role "painter"), so that a driver answers the core while its
// last picture is being drawn, as a native driver draws on a thread of
// its own. The page (try-bus.js) starts these workers and wires them.
"use strict";

importScripts("try-draw.js");

// ---- The channel: one SharedArrayBuffer between the core and a driver.
// Words (Int32): the core's packet's sequence and length, the driver's
// acknowledgement that it took it; the driver's packet's sequence and
// length; 1 while the core runs a frame (a driver then waits for its next
// message spinning, not asleep: a frame's messages come in a burst, and
// a worker woken from Atomics.waitAsync answers a task later). Then the
// core's packet area and the driver's.
const REQ_SEQ = 0, REQ_LEN = 1, REQ_ACK = 2, REP_SEQ = 4, REP_LEN = 5, BUSY = 8;
const HEAD = 64, AREA = 4 << 20;
function channel(sab) {
  return { I: new Int32Array(sab, 0, 16), req: new Uint8Array(sab, HEAD, AREA), rep: new Uint8Array(sab, HEAD + AREA, AREA), seen: 0, got: null };
}
// How long the core spins before it sleeps on the word (ms), and the
// longest a driver spins while the core is in a frame.
const SPIN_MS = 0.25, BUSY_SPIN_MS = 30;
const WAIT_MS = 10000;

let wasm = null, mem = null;
const bytes = () => new Uint8Array(mem.buffer);
const enc = new TextEncoder(), dec = new TextDecoder();
function put(data) {
  const p = wasm.tw_alloc(data.length);
  bytes().set(data, p);
  return [p, data.length];
}
function free([p, n]) { wasm.tw_free(p, n); }
const outBytes = (n) => bytes().slice(wasm.twd_out ? wasm.twd_out() : wasm.twc_out(), (wasm.twd_out ? wasm.twd_out() : wasm.twc_out()) + n);

const env = {
  tw_random(ptr, len) {
    for (let o = 0; o < len; o += 65536) crypto.getRandomValues(new Uint8Array(mem.buffer, ptr + o, Math.min(65536, len - o)));
  },
};

async function instantiate(url, imports) {
  const r = await fetch(url, { cache: "no-cache" });
  if (!r.ok) throw new Error(url + ": " + r.status);
  const inst = (WebAssembly.instantiateStreaming && (r.headers.get("content-type") || "").includes("wasm"))
    ? (await WebAssembly.instantiateStreaming(r, imports)).instance
    : (await WebAssembly.instantiate(await r.arrayBuffer(), imports)).instance;
  wasm = inst.exports;
  mem = wasm.memory;
}

self.onmessage = (e) => {
  const m = e.data;
  if (m.role === "core") core(m).catch(fail);
  else if (m.role === "driver") driver(m).catch(fail);
  else if (m.role === "painter") m.port.onmessage = (e) => paint(new Uint8Array(e.data));
  else if (handlers[m.t]) handlers[m.t](m);
};
const handlers = {
  // The module's memory, for the page's measurements.
  memory: () => self.postMessage({ t: "memory", bytes: mem ? mem.buffer.byteLength : 0 }),
};
function fail(err) {
  self.postMessage({ t: "error", text: String(err && err.message || err) });
}

// ---- The core ----------------------------------------------------------

async function core(m) {
  const chans = m.chans.map(channel);
  const imports = {
    env,
    bus: {
      core_send(d, ptr, len) {
        const c = chans[d];
        // The driver must have taken the last packet (one that needed no reply).
        const until = performance.now() + WAIT_MS;
        for (let a; (a = Atomics.load(c.I, REQ_ACK)) !== Atomics.load(c.I, REQ_SEQ);) {
          if (performance.now() > until) throw new Error("a driver does not take its messages");
          Atomics.wait(c.I, REQ_ACK, a, 5);
        }
        if (len > AREA) throw new Error("a message of " + len + " bytes");
        c.req.set(new Uint8Array(mem.buffer, ptr, len));
        Atomics.store(c.I, REQ_LEN, len);
        Atomics.add(c.I, REQ_SEQ, 1);
        Atomics.notify(c.I, REQ_SEQ);
      },
      core_recv(d) {
        const c = chans[d];
        let s = Atomics.load(c.I, REP_SEQ);
        if (s === c.seen) {
          const spin = performance.now() + SPIN_MS;
          while ((s = Atomics.load(c.I, REP_SEQ)) === c.seen && performance.now() < spin);
          const until = performance.now() + WAIT_MS;
          while ((s = Atomics.load(c.I, REP_SEQ)) === c.seen) {
            if (performance.now() > until) return 0;
            Atomics.wait(c.I, REP_SEQ, c.seen, 100);
          }
        }
        c.seen = s;
        const n = Atomics.load(c.I, REP_LEN);
        c.got = c.rep.slice(0, n);
        return n;
      },
      core_take(d, ptr) {
        bytes().set(chans[d].got, ptr);
      },
    },
  };
  await instantiate(m.wasm, imports);
  const err = () => { const n = wasm.twc_error(); return dec.decode(outBytes(n)); };
  // HELLO to every driver (DEVICES.md 1.1): which slots each is asked for.
  const spec = [m.slots.length];
  for (const s of m.slots) spec.push(s.length, ...s);
  { const p = put(Uint8Array.from(spec)); const ok = wasm.twc_connect(p[0], p[1]); free(p); if (!ok) throw new Error(err()); }
  if (m.tz) wasm.tw_tz_offset(m.tz);
  let ok;
  { const b = put(m.bundle), a = put(m.arg); ok = wasm.twc_start(b[0], b[1], m.kind, a[0], a[1], m.reproducible ? 1 : 0); free(b); free(a); }
  while (ok === 2) {
    self.postMessage({ t: "loading" });
    await new Promise((r) => setTimeout(r, 100));
    ok = wasm.twc_poll();
  }
  if (!ok) throw new Error(err());
  const hints = dec.decode(outBytes(wasm.twc_hints()));
  self.postMessage({ t: "started", sw: wasm.tw_screen_w(), sh: wasm.tw_screen_h(), hints });

  const withStr = (s, fn) => { const b = put(enc.encode(s)); try { return fn(b[0], b[1]); } finally { free(b); } };
  const input = {
    key: (down, code, mods) => withStr(code, (p, n) => wasm.tw_key(down, p, n, mods)),
    text: (cp) => wasm.tw_text(cp),
    paste: (code, mods, text) => { const c = put(enc.encode(code)), t = put(enc.encode(text)); wasm.tw_paste(c[0], c[1], mods, t[0], t[1]); free(c); free(t); },
    pointer: (x, y) => wasm.tw_pointer(x, y),
    buttons: (b) => wasm.tw_buttons(b),
    wheel: (v, h) => wasm.tw_wheel(v, h),
    home: () => wasm.tw_home(),
    parallax: (on) => wasm.tw_set_parallax(on),
    look: (fill, trails) => wasm.twc_look(fill, trails),
  };
  let running = true;
  const busy = (on) => { for (const c of chans) Atomics.store(c.I, BUSY, on); };
  handlers.frame = (f) => {
    for (const [name, ...args] of f.input) input[name](...args);
    if (!running) { self.postMessage({ t: "framed", running: false }); return; }
    busy(1);
    const t0 = performance.now();
    running = !!wasm.twc_frame(f.time);
    const t1 = performance.now();
    const n = wasm.twc_compose(f.scale);
    busy(0);
    const ops = outBytes(n);
    const t2 = performance.now();
    const an = wasm.tw_audio_len();
    const audio = an && f.sound ? new Int16Array(mem.buffer, wasm.tw_audio(), an).slice() : null;
    const cn = wasm.twc_copied();
    const copied = cn ? dec.decode(outBytes(cn)) : null;
    const error = running ? null : err();
    self.postMessage({ t: "framed", running, ops, used: wasm.tw_used(), frameMs: t1 - t0, composeMs: t2 - t1, audio, copied, error }, [ops.buffer]);
  };
  handlers.script = (s) => {
    const p = put(enc.encode(s.text));
    const n = wasm.twc_script(p[0], p[1], s.frames, s.every);
    free(p);
    self.postMessage({ t: "script", out: dec.decode(outBytes(n)) });
  };
  handlers.counts = () => {
    const n = wasm.twc_counts();
    self.postMessage({ t: "counts", out: dec.decode(outBytes(n)), memory: mem.buffer.byteLength });
  };
  handlers.stop = () => wasm.twc_shutdown();
}

// ---- A driver ----------------------------------------------------------

let painter = null;
async function driver(m) {
  const c = channel(m.sab);
  let draws = false, kind = m.kind;
  painter = m.painter || null;
  const imports = {
    env,
    bus: {
      drv_send(ptr, len) {
        c.rep.set(new Uint8Array(mem.buffer, ptr, len));
        Atomics.store(c.I, REP_LEN, len);
        Atomics.add(c.I, REP_SEQ, 1);
        Atomics.notify(c.I, REP_SEQ);
      },
      // DATA after a READ: the core answers at once.
      drv_recv() {
        let s;
        while ((s = Atomics.load(c.I, REQ_SEQ)) === c.seen) Atomics.wait(c.I, REQ_SEQ, c.seen, 1000);
        c.seen = s;
        const n = Atomics.load(c.I, REQ_LEN);
        c.got = c.req.slice(0, n);
        Atomics.store(c.I, REQ_ACK, s);
        Atomics.notify(c.I, REQ_ACK);
        return n;
      },
      drv_take(ptr) { bytes().set(c.got, ptr); },
    },
  };
  await instantiate(m.wasm, imports);
  draws = !!wasm.twd_draws;
  const content = kind === "content" ? await contentStart(m) : null;
  self.postMessage({ t: "ready" });
  // The loop: take each packet the core writes; spin a little, then sleep
  // on the word without blocking the worker (its WebSocket, its drawing).
  let stop = false;
  const step = () => {
    let s = Atomics.load(c.I, REQ_SEQ);
    if (s === c.seen) return false;
    c.seen = s;
    const n = Atomics.load(c.I, REQ_LEN);
    const p = wasm.tw_alloc(n);
    bytes().set(c.req.subarray(0, n), p);
    Atomics.store(c.I, REQ_ACK, s);
    Atomics.notify(c.I, REQ_ACK);
    if (content) content.before();
    const r = wasm.twd_packet(p, n);
    wasm.tw_free(p, n);
    if (r === 1) stop = true;
    if (r === 2) throw new Error(kind + ": " + dec.decode(outBytes(wasm.twd_error())));
    if (content) content.after();
    return true;
  };
  const asked = () => Atomics.load(c.I, REQ_SEQ) !== c.seen;
  for (;;) {
    while (step()) if (stop) return;
    // While the core runs a frame its next message comes soon.
    const spin = performance.now() + BUSY_SPIN_MS;
    while (!asked() && Atomics.load(c.I, BUSY) === 1 && performance.now() < spin);
    if (asked()) continue;
    // The frame is over: draw what PRESENT asked for (DEVICES.md 7, late
    // pictures), then sleep until the next message.
    if (draws) drawPending();
    if (asked()) continue;
    const w = Atomics.waitAsync(c.I, REQ_SEQ, c.seen, 1000);
    if (w.async) await w.value;
  }
}

// The layers drawn since the last call (bus::Pictures::take): to the
// painter (or played here, without one).
function drawPending() {
  const n = wasm.twd_draws();
  if (n <= 4) return;
  const b = outBytes(n);
  if (painter) painter.postMessage(b.buffer, [b.buffer]);
  else paint(b);
}

// Drawing commands for layers, played on each layer's OffscreenCanvas and
// posted to the page as ImageBitmaps.
const canvases = new Map();
// A painter slower than its driver draws only each layer's newest
// picture: what came while it drew waits here, the older dropped.
const waiting = new Map();
let scheduled = false;
function paint(b) {
  const dv = new DataView(b.buffer, b.byteOffset, b.byteLength);
  let at = 4;
  for (let i = dv.getUint32(0, true); i > 0; i--) {
    const len = dv.getUint32(at + 35, true);
    const r = { inst: dv.getUint32(at, true), slot: b[at + 4], id: b[at + 5], z: b[at + 6], flags: b[at + 7], persistence: b[at + 8],
      number: dv.getUint16(at + 9, true), w: dv.getUint16(at + 11, true), h: dv.getUint16(at + 13, true),
      sx: dv.getFloat32(at + 15, true), sy: dv.getFloat32(at + 19, true), sw: dv.getFloat32(at + 23, true), sh: dv.getFloat32(at + 27, true),
      uw: dv.getUint16(at + 31, true), uh: dv.getUint16(at + 33, true), ops: b.slice(at + 39, at + 39 + len) };
    at += 39 + len;
    waiting.set(r.inst + ":" + r.slot + ":" + r.id, r);
  }
  if (!scheduled) { scheduled = true; setTimeout(paintWaiting, 0); }
}
function paintWaiting() {
  scheduled = false;
  const all = [...waiting.values()];
  waiting.clear();
  for (const r of all) paintOne(r);
}
function paintOne({ inst, slot, id, z, flags, persistence, number, w, h, sx, sy, sw, sh, uw, uh, ops }) {
  {
    const key = inst + ":" + slot + ":" + id;
    let cv = canvases.get(key);
    const fade = (flags & 2) !== 0;
    if (!cv || cv.c.width !== w || cv.c.height !== h) {
      cv = { c: new OffscreenCanvas(w, h), o: fade ? new OffscreenCanvas(w, h) : null };
      cv.x = cv.c.getContext("2d");
      canvases.set(key, cv);
    } else if (fade && !cv.o) cv.o = new OffscreenCanvas(w, h);
    const ctx = cv.x;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    if (fade) {
      // The afterglow: what was drawn fades (to 2% in persistence/9 frames).
      const k = Math.pow(0.02, 1 / Math.max(1, persistence / 9));
      ctx.globalCompositeOperation = "destination-out";
      ctx.fillStyle = `rgba(0,0,0,${(1 - k).toFixed(3)})`;
      ctx.fillRect(0, 0, w, h);
      ctx.globalCompositeOperation = "source-over";
    } else ctx.clearRect(0, 0, w, h);
    ctx.setTransform(sw / uw, 0, 0, sh / uh, sx, sy);
    ctx.save();
    ctx.beginPath(); ctx.rect(0, 0, uw, uh); ctx.clip();
    TerseDraw.play(ctx, ops, 0, (flags & 1) !== 0);
    ctx.restore();
    let bmp;
    if (fade) {
      const o = cv.o.getContext("2d");
      o.globalCompositeOperation = "copy";
      o.drawImage(cv.c, 0, 0);
      bmp = cv.o.transferToImageBitmap();
    } else bmp = cv.c.transferToImageBitmap();
    const texts = TerseDraw.texts(ops, 0, []);
    self.postMessage({ t: "layer", inst, slot, id, z, number, bmp, texts }, [bmp]);
  }
  for (const k of [...canvases.keys()]) if (canvases.size > 256) canvases.delete(k);
}

// ---- The content driver's page side: its store kept in IndexedDB, the
// relay over a WebSocket, the consent questions for the page to show.

const IDB_STORES = ["records", "blobs", "meta", "subs", "entries", "nicks"];
function openDB() {
  return new Promise((resolve) => {
    if (!self.indexedDB) { resolve(null); return; }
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
    req.onsuccess = () => { const c = req.result; if (c) { out.push([c.key, c.value]); c.continue(); } else resolve(out); };
    req.onerror = () => resolve(out);
  });
}
function toHex(u8) { let s = ""; for (let i = 0; i < u8.length; i++) s += u8[i].toString(16).padStart(2, "0"); return s; }
function fromHex(s) { const u8 = new Uint8Array(s.length >> 1); for (let i = 0; i < u8.length; i++) u8[i] = parseInt(s.slice(i * 2, i * 2 + 2), 16); return u8; }
// The same operations try.js applies (crates/terse-web/src/net.rs writes them).
function applyPersistOps(db, buf) {
  if (!db || !buf.length) return;
  const tx = db.transaction(IDB_STORES, "readwrite");
  const dv = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  let at = 0;
  const rdBytes = () => { const n = dv.getUint32(at, true); at += 4; const s = buf.slice(at, at + n); at += n; return s; };
  while (at < buf.length) {
    const op = buf[at++];
    if (op === 1) { const o = rdBytes(), n = rdBytes(), d = rdBytes(); tx.objectStore("records").put(d, toHex(o) + ":" + toHex(n)); }
    else if (op === 2) { const o = rdBytes(), n = rdBytes(); tx.objectStore("records").delete(toHex(o) + ":" + toHex(n)); }
    else if (op === 3) { const d = rdBytes(); tx.objectStore("blobs").put(d, toHex(d.slice(0, 16)) + ":" + d.length + ":" + Date.now()); }
    else if (op === 4) { const seed = buf.slice(at, at + 32); at += 32; tx.objectStore("meta").put(seed, "feed_key"); }
    else if (op === 5) { const feed = buf.slice(at, at + 32); at += 32; tx.objectStore("subs").put(feed, toHex(feed)); }
    else if (op === 6) { const feed = buf.slice(at, at + 32); at += 32; tx.objectStore("subs").delete(toHex(feed)); }
    else if (op === 7) {
      const entry = rdBytes();
      if (entry.length >= 36) tx.objectStore("entries").put(entry, toHex(entry.slice(0, 32)) + ":" + new DataView(entry.buffer, entry.byteOffset, entry.byteLength).getUint32(32, true));
    } else if (op === 8) {
      const feed = buf.slice(at, at + 32); at += 32;
      const name = rdBytes();
      if (name.length) tx.objectStore("nicks").put(name, toHex(feed)); else tx.objectStore("nicks").delete(toHex(feed));
    } else break;
  }
}

async function contentStart(m) {
  const reproducible = !!m.reproducible;
  { const b = put(m.bundle); wasm.twd_bundle(b[0], b[1]); free(b); }
  if (m.image) { const p = put(m.image); wasm.twd_put_image(p[0], p[1]); free(p); }
  if (m.programFeed) { const p = put(fromHex(m.programFeed)); wasm.tw_set_program_feed(p[0], p[1]); free(p); }
  const db = m.offline || reproducible ? null : await openDB();
  let savedRelay = m.relay;
  if (db) {
    const meta = new Map(await idbGetAll(db, "meta"));
    if (typeof meta.get("relay_url") === "string" && !m.relayParam) savedRelay = meta.get("relay_url");
    const seed = meta.get("feed_key");
    if (seed instanceof Uint8Array && seed.length === 32) { const p = put(seed); wasm.tw_hydrate_identity(p[0], p[1]); free(p); }
    for (const [k, val] of await idbGetAll(db, "records")) {
      const sep = String(k).indexOf(":");
      if (sep > 0 && val instanceof Uint8Array) {
        const po = put(fromHex(k.slice(0, sep))), pn = put(fromHex(k.slice(sep + 1))), pd = put(val);
        wasm.tw_hydrate_record(po[0], po[1], pn[0], pn[1], pd[0], pd[1]);
        free(po); free(pn); free(pd);
      }
    }
    for (const [, val] of await idbGetAll(db, "blobs")) if (val instanceof Uint8Array) { const p = put(val); wasm.tw_hydrate_blob(p[0], p[1]); free(p); }
    for (const [, val] of await idbGetAll(db, "subs")) if (val instanceof Uint8Array && val.length === 32) { const p = put(val); wasm.tw_hydrate_sub(p[0], p[1]); free(p); }
    for (const [, val] of await idbGetAll(db, "entries")) if (val instanceof Uint8Array) { const p = put(val); wasm.tw_hydrate_entry(p[0], p[1]); free(p); }
    for (const [k, val] of await idbGetAll(db, "nicks")) {
      if (val instanceof Uint8Array) { const pf = put(fromHex(String(k))), pn = put(val); wasm.tw_hydrate_nick(pf[0], pf[1], pn[0], pn[1]); free(pf); free(pn); }
    }
  }
  wasm.tw_set_consent_interactive(reproducible ? 0 : 1);
  let feed = "";
  if (!m.offline && !reproducible) { const p = wasm.tw_ensure_identity(); feed = toHex(bytes().slice(p, p + 32)); }

  // The relay.
  let ws = null, wsUrl = "", wsRetry = 2000, wsTimer = null;
  let net = (state, label) => self.postMessage({ t: "net", state, label, url: wsUrl });
  function normalizeRelay(raw) {
    const s = (raw || "").trim();
    if (!s) return "";
    if (/^wss?:\/\//i.test(s)) return s;
    if (/^(localhost|127\.0\.0\.1)(:|\/|$)/i.test(s)) return "ws://" + s;
    return "wss://" + s;
  }
  function connect(url) {
    if (wsTimer) { clearTimeout(wsTimer); wsTimer = null; }
    if (ws) { try { ws.onclose = null; ws.close(); } catch (_) {} ws = null; }
    wsUrl = normalizeRelay(url);
    wasm.tw_ws_state(0);
    if (!wsUrl) { net("off", "Offline"); return; }
    if (self.location.protocol === "https:" && wsUrl.startsWith("ws://") && !/^ws:\/\/(localhost|127\.0\.0\.1)/.test(wsUrl)) { net("off", "Blocked (use wss:// on HTTPS)"); return; }
    net("wait", "Connecting…");
    try {
      const sock = new WebSocket(wsUrl);
      sock.binaryType = "arraybuffer";
      ws = sock;
      sock.onopen = () => { if (ws !== sock) return; wsRetry = 2000; net("on", "Connected"); wasm.tw_ws_state(1); flush(); };
      sock.onmessage = (ev) => {
        if (ws !== sock || !(ev.data instanceof ArrayBuffer)) return;
        const p = put(new Uint8Array(ev.data)); wasm.tw_ws_recv(p[0], p[1]); free(p);
        flush();
      };
      sock.onerror = () => {};
      sock.onclose = () => {
        if (ws !== sock) return;
        ws = null; wasm.tw_ws_state(0); net("off", "Offline (retrying…)");
        wsTimer = setTimeout(() => connect(wsUrl), wsRetry);
        wsRetry = Math.min(30000, wsRetry * 2);
      };
    } catch (_) { net("off", "Offline"); }
  }
  // What the store has for the page: messages to the relay, IndexedDB's
  // writes, the consent question, the own name.
  let lastConsent = "", lastName = null, lastNameAt = 0;
  function flush() {
    for (let n; ws && ws.readyState === 1 && (n = wasm.tw_ws_poll()) > 0;) ws.send(bytes().slice(wasm.tw_ws_out_ptr(), wasm.tw_ws_out_ptr() + n));
    const pn = wasm.tw_persist_take();
    if (pn > 0) { applyPersistOps(db, bytes().slice(wasm.tw_persist_ptr(), wasm.tw_persist_ptr() + pn)); self.postMessage({ t: "saved" }); }
    const cn = wasm.tw_consent_prompt();
    const txt = cn ? dec.decode(bytes().slice(wasm.tw_consent_ptr(), wasm.tw_consent_ptr() + cn)) : "";
    if (txt !== lastConsent) { lastConsent = txt; self.postMessage({ t: "consent", text: txt }); }
    const now = performance.now();
    if (now - lastNameAt > 500) {
      lastNameAt = now;
      const n = wasm.tw_own_name();
      const name = n ? dec.decode(bytes().slice(wasm.tw_own_ptr(), wasm.tw_own_ptr() + n)) : null;
      if (name !== lastName) { lastName = name; self.postMessage({ t: "you", feed, name }); }
    }
  }
  handlers.relay = (r) => {
    if (db) db.transaction("meta", "readwrite").objectStore("meta").put(normalizeRelay(r.url), "relay_url");
    wsRetry = 2000;
    connect(r.url);
  };
  handlers.answer = (a) => { wasm.tw_consent_reply(a.allow ? 1 : 0); lastConsent = ""; flush(); };
  handlers.seed = () => {
    const n = wasm.tw_seed();
    self.postMessage({ t: "seed", hex: n === 32 ? toHex(bytes().slice(wasm.tw_own_ptr(), wasm.tw_own_ptr() + 32)) : "" });
  };
  let lastNet = { t: "net", state: "off", label: "Offline", url: "" };
  const netPost = (state, label) => { lastNet = { t: "net", state, label, url: wsUrl }; self.postMessage(lastNet); };
  net = netPost;
  // The page asks once it listens: who you are, the relay, the question.
  handlers.hello = () => {
    self.postMessage({ t: "you", feed, name: lastName });
    self.postMessage(lastNet);
    self.postMessage({ t: "consent", text: lastConsent });
  };
  connect(m.offline || reproducible ? "" : (m.relayParam || savedRelay));
  setInterval(flush, 100);
  return {
    before() { wasm.twd_set_time(reproducible ? 0 : Date.now() / 1000); },
    after: flush,
  };
}
