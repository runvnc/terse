// A browser device driver to copy (DEVICES.md, "Writing a browser
// driver"): the terminal (device 2, SPEC.md §terminal) in one Web Worker
// script of plain JavaScript, no build step. It is native/driver-example's
// terminal.c, the same device and the same steps, on the browser's bus
// instead of a socket, and it draws: its two layers (the cell backgrounds
// at z 10, the characters and cursor at z 40) on OffscreenCanvases, posted
// to the page as ImageBitmaps.
//
//     try.html?driver=driver-example.js
//
// runs the page's machines with it in place of the reference terminal
// driver; their state hashes are the same (crates/terse-web/tests/wasm.rs
// checks the conformance image's). The file has two halves: the device
// (pure SPEC §terminal), then the bus. A new device keeps the second half
// and replaces the first.
"use strict";

// ======================================================= the device =====

const COLS = 80, ROWS = 30, CELLS = COLS * ROWS, GRID = CELLS * 4;
const ERR_BUFFER = 0xFFFFFFFE;
// SPEC §terminal.cells: code points whose East Asian Width is W or F take
// two cells (crates/terse-core/src/wide.rs).
const WIDE = [
  [0x1100, 0x115F], [0x231A, 0x231B], [0x2329, 0x232A], [0x23E9, 0x23EC], [0x23F0, 0x23F0], [0x23F3, 0x23F3], [0x25FD, 0x25FE],
  [0x2614, 0x2615], [0x2630, 0x2637], [0x2648, 0x2653], [0x267F, 0x267F], [0x268A, 0x268F], [0x2693, 0x2693], [0x26A1, 0x26A1],
  [0x26AA, 0x26AB], [0x26BD, 0x26BE], [0x26C4, 0x26C5], [0x26CE, 0x26CE], [0x26D4, 0x26D4], [0x26EA, 0x26EA], [0x26F2, 0x26F3],
  [0x26F5, 0x26F5], [0x26FA, 0x26FA], [0x26FD, 0x26FD], [0x2705, 0x2705], [0x270A, 0x270B], [0x2728, 0x2728], [0x274C, 0x274C],
  [0x274E, 0x274E], [0x2753, 0x2755], [0x2757, 0x2757], [0x2795, 0x2797], [0x27B0, 0x27B0], [0x27BF, 0x27BF], [0x2B1B, 0x2B1C],
  [0x2B50, 0x2B50], [0x2B55, 0x2B55], [0x2E80, 0x2E99], [0x2E9B, 0x2EF3], [0x2F00, 0x2FD5], [0x2FF0, 0x303E], [0x3041, 0x3096],
  [0x3099, 0x30FF], [0x3105, 0x312F], [0x3131, 0x318E], [0x3190, 0x31E5], [0x31EF, 0x321E], [0x3220, 0x3247], [0x3250, 0xA48C],
  [0xA490, 0xA4C6], [0xA960, 0xA97C], [0xAC00, 0xD7A3], [0xF900, 0xFAFF], [0xFE10, 0xFE19], [0xFE30, 0xFE52], [0xFE54, 0xFE66],
  [0xFE68, 0xFE6B], [0xFF01, 0xFF60], [0xFFE0, 0xFFE6],
];
const wide = (c) => WIDE.some(([a, b]) => c >= a && c <= b);

// One machine's terminal: the state STATE.md 1.6 serializes.
class Term {
  constructor() { this.reset(); }
  // SPEC §terminal.reset: spaces in colours 7 on 0, the xterm palette.
  reset() {
    this.grid = new Uint8Array(GRID);
    this.col = 0; this.row = 0; this.fg = 7; this.bg = 0; this.shown = 1; this.wrap = 0;
    this.seq = new Uint8Array(3); this.nseq = 0; this.cp = 0; this.need = 0; this.lo = 0x80; this.hi = 0xBF;
    this.blankRows(0, ROWS);
    const base = [[0, 0, 0], [205, 0, 0], [0, 205, 0], [205, 205, 0], [0, 0, 238], [205, 0, 205], [0, 205, 205], [229, 229, 229],
      [127, 127, 127], [255, 0, 0], [0, 255, 0], [255, 255, 0], [92, 92, 255], [255, 0, 255], [0, 255, 255], [255, 255, 255]];
    const cube = [0, 95, 135, 175, 215, 255];
    this.palette = new Uint8Array(768);
    base.forEach((c, i) => this.palette.set(c, i * 3));
    for (let i = 0; i < 216; i++) this.palette.set([cube[(i / 36) | 0], cube[((i / 6) | 0) % 6], cube[i % 6]], (16 + i) * 3);
    for (let i = 0; i < 24; i++) this.palette.fill(8 + 10 * i, (232 + i) * 3, (233 + i) * 3);
  }
  code(c, r) { const p = 4 * (r * COLS + c); return this.grid[p] | this.grid[p + 1] << 8; }
  setCode(c, r, ch) { const p = 4 * (r * COLS + c); this.grid[p] = ch & 255; this.grid[p + 1] = ch >> 8; }
  putCell(c, r, ch) { this.setCode(c, r, ch); const p = 4 * (r * COLS + c); this.grid[p + 2] = this.fg; this.grid[p + 3] = this.bg; }
  pair(c, r) { return c + 1 < COLS && this.code(c, r) !== 0xFFFF && this.code(c + 1, r) === 0xFFFF; }
  blankRows(from, to) { for (let r = from; r < to; r++) for (let c = 0; c < COLS; c++) this.putCell(c, r, 0x20); }
  clear() { this.blankRows(0, ROWS); this.col = this.row = 0; this.wrap = 0; }
  scrollUp() { this.grid.copyWithin(0, COLS * 4); this.blankRows(ROWS - 1, ROWS); }
  scrollDown() { this.grid.copyWithin(COLS * 4, 0, GRID - COLS * 4); this.blankRows(0, 1); }
  nextRow() { if (this.row === ROWS - 1) this.scrollUp(); else this.row++; }
  // SPEC §terminal.put, steps 1-4: prints one character.
  print(ch) {
    const w = wide(ch) ? 2 : 1;
    if (this.wrap || (w === 2 && this.col === COLS - 1)) {
      if (!this.wrap) {
        if (this.pair(COLS - 2, this.row)) this.setCode(COLS - 2, this.row, 0x20);
        this.putCell(COLS - 1, this.row, 0x20);
      }
      this.wrap = 0; this.col = 0;
      this.nextRow();
    }
    const c = this.col;
    if (c > 0 && this.pair(c - 1, this.row)) this.setCode(c - 1, this.row, 0x20);
    if (this.pair(c + w - 1, this.row)) this.setCode(c + w, this.row, 0x20);
    this.putCell(c, this.row, ch);
    if (w === 2) this.putCell(c + 1, this.row, 0xFFFF);
    if (c + w > COLS - 1) { this.col = COLS - 1; this.wrap = 1; } else this.col = c + w;
  }
  put(cp) {
    switch (cp) {
      case 0x08: if (this.col) this.col--; break;
      case 0x09: this.col = Math.min(COLS - 1, ((this.col / 8) | 0) * 8 + 8); break;
      case 0x0A: this.col = 0; this.nextRow(); break;
      case 0x0C: this.clear(); break;
      case 0x0D: this.col = 0; break;
      default:
        if (cp < 0x20 || cp === 0x7F) return;
        this.print(cp > 0xFFFF || cp === 0xFFFF ? 0xFFFD : cp);
        return;
    }
    this.wrap = 0;
  }
  // SPEC §terminal.put: WHATWG UTF-8, one byte at a time; an unfinished
  // character's bytes are part of the state.
  start(b) {
    this.lo = 0x80; this.hi = 0xBF;
    if (b < 0x80) { this.put(b); return; }
    if (b >= 0xC2 && b <= 0xDF) { this.need = 1; this.cp = b & 0x1F; }
    else if (b >= 0xE0 && b <= 0xEF) { this.need = 2; this.cp = b & 0x0F; if (b === 0xE0) this.lo = 0xA0; if (b === 0xED) this.hi = 0x9F; }
    else if (b >= 0xF0 && b <= 0xF4) { this.need = 3; this.cp = b & 0x07; if (b === 0xF0) this.lo = 0x90; if (b === 0xF4) this.hi = 0x8F; }
    else { this.put(0xFFFD); return; }
    this.seq[0] = b; this.nseq = 1;
  }
  byte(b) {
    if (!this.need) { this.start(b); return; }
    if (b < this.lo || b > this.hi) {
      this.need = 0; this.nseq = 0; this.seq.fill(0);
      this.put(0xFFFD);
      this.start(b);
      return;
    }
    this.lo = 0x80; this.hi = 0xBF;
    this.cp = this.cp << 6 | (b & 0x3F);
    if (--this.need) { this.seq[this.nseq++] = b; return; }
    this.nseq = 0; this.seq.fill(0);
    this.put(this.cp);
  }
  // SPEC §terminal.commands; the charge (150 for a clear or a scroll).
  command(v) {
    switch (v) {
      case 1: this.clear(); return 150;
      case 2: this.scrollUp(); return 150;
      case 3: this.scrollDown(); return 150;
      case 4:
        if (this.col > 0 && this.pair(this.col - 1, this.row)) this.setCode(this.col - 1, this.row, 0x20);
        for (let c = this.col; c < COLS; c++) this.putCell(c, this.row, 0x20);
        return 0;
      case 5: this.shown = 1; return 0;
      case 6: this.shown = 0; return 0;
    }
    return 0;
  }
  // The state section (STATE.md 1.6, after the present flag).
  state() {
    return new Uint8Array([...this.grid, this.col, this.row, this.fg, this.bg, this.shown, this.wrap, ...this.palette, this.nseq, ...this.seq]);
  }
}

// A call (the core has checked the buffer and the checked argument, and
// sent the bytes of the buffer the device reads): [a0, a1 or null, the
// charge on top of the base charge, the bytes written and where].
function call(t, fn, a, data) {
  switch (fn) {
    case 0: for (let i = 0; i < a[1]; i++) t.byte(data[i]); return [a[1], null, 2 * a[1]];
    case 1: return [0, null, t.command(a[0])];
    case 2: t.col = Math.min(a[0], COLS - 1); t.row = Math.min(a[1], ROWS - 1); t.wrap = 0; return [0, null, 0];
    case 3: return [t.col, t.row, 0];
    case 4: if (a[0] < 256) t.fg = a[0]; if (a[1] < 256) t.bg = a[1]; return [0, null, 0];
    case 5: return [t.fg, t.bg, 0];
    case 6: case 7: {
      const n = a[2] * 4, out = new Uint8Array(fn === 6 ? n : 0);
      for (let i = 0; i < n; i++) {
        const at = (a[0] * 4 + i) % GRID;
        if (fn === 6) out[i] = t.grid[at]; else t.grid[at] = data[i];
      }
      return [a[2], null, (n + 3) >> 2, fn === 6 ? [a[1], out] : null];
    }
    case 8: for (let i = 0; i < a[2]; i++) t.palette.set(data.subarray(3 * i, 3 * i + 3), (a[0] + i) % 256 * 3); return [a[2], null, (a[2] * 3 + 3) >> 2];
    case 9: return [COLS, ROWS, 0];
  }
  throw new Error("a function that is not in the call table");
}

// Its two layers drawn for a picture of w x h pixels: cell backgrounds
// (z 10) and characters and cursor (z 40), in the browser's monospace font.
function draw(t, layer, w, h) {
  const c = new OffscreenCanvas(w, h), x = c.getContext("2d");
  const cw = w / COLS, ch = h / ROWS;
  const rgb = (i) => `rgb(${t.palette[i * 3]},${t.palette[i * 3 + 1]},${t.palette[i * 3 + 2]})`;
  const texts = [];
  x.font = `${Math.round(ch * 0.8)}px "DejaVu Sans Mono", Menlo, Consolas, monospace`;
  x.textBaseline = "alphabetic";
  for (let r = 0; r < ROWS; r++) {
    let line = "";
    for (let col = 0; col < COLS; col++) {
      const p = 4 * (r * COLS + col), code = t.grid[p] | t.grid[p + 1] << 8;
      if (layer === 0) {
        const bg = t.grid[p + 3];
        if (t.palette[bg * 3] | t.palette[bg * 3 + 1] | t.palette[bg * 3 + 2]) {
          x.fillStyle = rgb(bg);
          x.fillRect(Math.floor(col * cw), Math.floor(r * ch), Math.ceil(cw), Math.ceil(ch));
        }
      } else if (code !== 0xFFFF) {
        const s = code >= 0x20 && !(code >= 0x7F && code < 0xA0) ? String.fromCharCode(code) : " ";
        line += s;
        if (s !== " ") { x.fillStyle = rgb(t.grid[p + 2]); x.fillText(s, col * cw, r * ch + ch * 0.78); }
      }
    }
    if (line.trim()) texts.push(line.trim());
  }
  if (layer === 1 && t.shown) {
    x.fillStyle = rgb(t.grid[4 * (t.row * COLS + t.col) + 2]);
    x.fillRect(t.col * cw, (t.row + 1) * ch - 2, cw, 2);
  }
  return [c.transferToImageBitmap(), texts];
}

// ========================================================== the bus =====

// The channel (try-bus.js gives the SharedArrayBuffer): Int32 words, then
// the core's packet area and this driver's.
const REQ_SEQ = 0, REQ_LEN = 1, REQ_ACK = 2, REP_SEQ = 4, REP_LEN = 5, BUSY = 8;
const HEAD = 64, AREA = 4 << 20;
let I, req, rep, seen = 0;
const terms = new Map(); // instance -> Term
const asked = new Map(); // instance -> [picture number, width, height]: PRESENTs to draw

// The call table (DEVICES.md 5): one 64-byte entry per function.
function entry(fn, f) {
  const e = new DataView(new ArrayBuffer(64));
  e.setUint8(0, fn); e.setUint8(1, f.flags || 0); e.setUint8(2, f.addr || 0); e.setUint8(3, f.len ?? 0xFF);
  e.setUint32(4, f.scale || 0, true); e.setUint32(12, f.most || 0, true); e.setUint8(16, f.access || 0);
  e.setUint8(17, f.checked ?? 0xFF); e.setUint32(20, f.max || 0, true);
  e.setUint32(24, ERR_BUFFER, true); e.setUint32(28, ERR_BUFFER, true);
  e.setUint8(32, f.rule || 0); e.setUint8(33, f.arg || 0); e.setUint32(36, f.value || 0, true); e.setUint32(40, f.value2 || 0, true);
  e.setUint8(48, f.per4 || 0); e.setUint8(49, f.chargeArg ?? 0xFF); e.setUint16(50, f.perByte || 0, true);
  e.setUint32(52, f.low || 0, true); e.setUint32(56, f.high || 0, true); e.setUint32(60, f.add || 0, true);
  return new Uint8Array(e.buffer);
}
const A1 = 1, DEFER = 2, BUF = 4, READS = 1, WRITES = 2, ROM_OK = 4;
const TABLE = [
  entry(0, { flags: DEFER | BUF, addr: 0, len: 1, scale: 1, most: 4096, access: READS | ROM_OK, rule: 2, arg: 1, perByte: 2 }),
  entry(1, { flags: DEFER, rule: 1, chargeArg: 0, low: 1, high: 3, add: 150 }),
  entry(2, { flags: DEFER, rule: 1 }),
  entry(3, { flags: A1 }),
  entry(4, { flags: DEFER, rule: 1 }),
  entry(5, { flags: A1 }),
  entry(6, { flags: BUF, addr: 1, len: 2, scale: 4, most: GRID, access: WRITES, checked: 0, max: CELLS - 1 }),
  entry(7, { flags: DEFER | BUF, addr: 1, len: 2, scale: 4, most: GRID, access: READS | ROM_OK, checked: 0, max: CELLS - 1, rule: 2, arg: 2, per4: 1 }),
  entry(8, { flags: DEFER | BUF, addr: 1, len: 2, scale: 3, most: 768, access: READS | ROM_OK, checked: 0, max: 255, rule: 2, arg: 2, per4: 1 }),
  entry(9, { flags: A1 | DEFER, rule: 1, value: COLS, value2: ROWS }),
];

// A message: u32 length, the address (instance u32, slot u8, 3 reserved),
// then the body, whose first byte is its type.
function message(instance, slot, type, parts) {
  const body = [type];
  for (const p of parts) body.push(...p);
  const m = new Uint8Array(12 + body.length);
  const dv = new DataView(m.buffer);
  dv.setUint32(0, 8 + body.length, true); dv.setUint32(4, instance, true); m[8] = slot;
  m.set(body, 12);
  return m;
}
const u8 = (v) => [v & 255], u16 = (v) => [v & 255, (v >> 8) & 255], u32 = (v) => [v & 255, (v >>> 8) & 255, (v >>> 16) & 255, (v >>> 24) & 255];
const str = (s) => { const b = new TextEncoder().encode(s); return [...u16(b.length), ...b]; };

function send(m) {
  rep.set(m);
  Atomics.store(I, REP_LEN, m.length);
  Atomics.add(I, REP_SEQ, 1);
  Atomics.notify(I, REP_SEQ);
}

// One message of the core's: its reply, if it has one.
function handle(instance, slot, m) {
  const dv = new DataView(m.buffer, m.byteOffset, m.byteLength);
  const t = terms.get(instance);
  switch (m[0]) {
    case 0x01: { // HELLO: answer for exactly the slots asked, 2 and maybe 10
      const asks = [...m.subarray(9, 9 + m[8])];
      if (!asks.includes(2)) throw new Error("this driver serves slot 2 (and 10)");
      // Slot 2, version 0, two layers (id, z): backgrounds and characters.
      const slots = [2, 0, 2, 0, 10, 1, 40, TABLE.length];
      for (const e of TABLE) slots.push(...e);
      if (asks.includes(10)) slots.push(10, 0, 0, 0);
      // Version 1, the socket, it draws late; its name; no native size.
      send(message(instance, slot, 0x81, [u8(1), u8(0), u8(1), str("terminal (browser example)"), u16(0), u16(0),
        u8(asks.includes(10) ? 2 : 1), slots, u8(0), u8(0), u8(0), str("0.1.0"), str("unknown")]));
      return;
    }
    case 0x03: { // OPEN: a machine starts, its terminal at reset
      let at = 44; at += 2 + dv.getUint16(at, true);
      let version = 0;
      for (let i = 0; i < m[at]; i++) if (m[at + 1 + 2 * i] === 2) version = m[at + 2 + 2 * i];
      if (version !== 0) { send(message(instance, slot, 0x83, [u8(0), u16(0), str("this driver implements terminal version 0")])); return; }
      terms.set(instance, new Term());
      send(message(instance, slot, 0x83, [u8(1), u16(0), str("")]));
      return;
    }
    case 0x04: terms.delete(instance); asked.delete(instance); return; // CLOSE
    case 0x02: t.reset(); send(message(instance, slot, 0x82, [])); return; // RESET
    case 0x10: case 0x11: break;
    case 0x30: send(message(instance, slot, 0xB0, [u8(0), u16(0), u32(0), u32(0), u32(0), u32(0)])); return; // BEGIN: no inputs
    case 0x31: return; // END
    case 0x40: { const s = t.state(); send(message(instance, slot, 0xC0, [u8(0), u16(0), u32(s.length), s])); return; } // STATE
    case 0x42: send(message(instance, slot, 0xC2, [u8(0)])); return; // GET: it publishes nothing
    case 0x43: return; // SET
    case 0x50: { // PRESENT: answered at once, drawn when the worker is idle
      asked.set(instance, [dv.getUint16(2, true), dv.getUint16(4, true), dv.getUint16(6, true)]);
      send(message(instance, slot, 0xD0, [u8(0), u16(dv.getUint16(2, true))]));
      return;
    }
    case 0x60: close(); return; // SHUTDOWN
    default: throw new Error("a message this driver does not handle: " + m[0]);
  }
  if (m[0] === 0x11) { // BATCH: deferred calls, each a CALL message; no replies
    let at = 8;
    for (let i = 0, n = dv.getUint32(4, true); i < n; i++) {
      const l = dv.getUint32(at, true), cm = m.subarray(at + 4, at + 4 + l);
      const cdv = new DataView(cm.buffer, cm.byteOffset, cm.byteLength);
      runCall(cdv.getUint32(0, true), cm[4], cm.subarray(8));
      at += 4 + l;
    }
    return;
  }
  // CALL, answered with RESULT: a0, a1, the charge, the writes.
  const [r0, r1, charge, write] = runCall(instance, slot, m);
  const writes = write ? [u32(1), u32(write[0]), u32(write[1].length), write[1]] : [u32(0)];
  send(message(instance, slot, 0x90, [u8(r1 === null ? 0 : 1), u16(0), u32(r0), u32(r1 || 0), u32(charge), ...writes]));
}

function runCall(instance, slot, m) {
  const dv = new DataView(m.buffer, m.byteOffset, m.byteLength);
  const a = [0, 1, 2, 3, 4, 5].map((i) => dv.getUint32(4 + 4 * i, true));
  return call(terms.get(instance), m[1], a, m.subarray(40, 40 + dv.getUint32(36, true)));
}

// Takes each packet the core writes (one or more messages), answers, and
// draws what PRESENT asked for when the core has nothing more to say.
async function serve() {
  for (;;) {
    let s = Atomics.load(I, REQ_SEQ);
    // While the core runs a frame (word 8 is 1) its next message comes
    // soon: wait for it awake (waking from waitAsync takes a task).
    const until = performance.now() + 30;
    while (s === seen && Atomics.load(I, BUSY) === 1 && performance.now() < until) s = Atomics.load(I, REQ_SEQ);
    if (s === seen) {
      for (const [instance, [number, w, h]] of asked) {
        const t = terms.get(instance);
        if (!t) continue;
        for (const [id, z] of [[0, 10], [1, 40]]) {
          const [bmp, texts] = draw(t, id, w, h);
          self.postMessage({ t: "layer", inst: instance, slot: 2, id, z, number, bmp, texts }, [bmp]);
        }
      }
      asked.clear();
      const w = Atomics.waitAsync(I, REQ_SEQ, seen, 1000);
      if (w.async) await w.value;
      continue;
    }
    seen = s;
    const packet = req.slice(0, Atomics.load(I, REQ_LEN));
    Atomics.store(I, REQ_ACK, s);
    Atomics.notify(I, REQ_ACK);
    const dv = new DataView(packet.buffer);
    for (let at = 0; at < packet.length;) {
      const n = dv.getUint32(at, true);
      handle(dv.getUint32(at + 4, true), packet[at + 8], packet.subarray(at + 12, at + 4 + n));
      at += 4 + n;
    }
  }
}

// The page starts it: the channel, then it says which slots it serves.
self.onmessage = (e) => {
  if (e.data.role !== "driver") return;
  I = new Int32Array(e.data.sab, 0, 16);
  req = new Uint8Array(e.data.sab, HEAD, AREA);
  rep = new Uint8Array(e.data.sab, HEAD + AREA, AREA);
  self.postMessage({ t: "ready", slots: [2, 10], name: "terminal (browser example)" });
  serve().catch((err) => self.postMessage({ t: "error", text: String(err.message || err) }));
};
