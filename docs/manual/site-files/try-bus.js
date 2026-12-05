// The try page's worker path (DEVICES.md, "In the browser"): instead of
// one module with every device compiled in (try.js's own path), the core
// runs in a Web Worker (terse-bus-core.wasm) and each device driver in a
// Web Worker of its own (terse-bus-<name>.wasm, bus-worker.js), speaking
// DEVICES.md's messages over SharedArrayBuffers. The drivers draw their
// layers into OffscreenCanvases on their own schedule and post them here
// as ImageBitmaps; this page stacks each machine's layer canvases in z
// order and lets the browser composite them, positioned and scaled for a
// machine in a tile; the shell's 3D scene (panels) and a machine's own
// Surfaces are put together on a 2D canvas.
//
// It needs cross-origin isolation (SharedArrayBuffer), Atomics.waitAsync
// and OffscreenCanvas; without them try.js runs its single module, as it
// does with ?bus=0. ?bus=1 asks for this path. ?driver=<url> (repeatable)
// runs a driver of your own in place of the reference driver of the
// slots it serves (DEVICES.md, "Writing a browser driver").
"use strict";

(() => {
  const V = "?v=20261205a";
  const FRAME_MS = 1000 / 60;
  const params = new URLSearchParams(location.search);
  const enc = new TextEncoder(), dec = new TextDecoder();
  const HEAD = 64, AREA = 4 << 20;

  // Whether this page can run the worker path, and why not.
  function missing() {
    if (!self.crossOriginIsolated) return "the page is not cross-origin isolated";
    if (typeof SharedArrayBuffer !== "function") return "no SharedArrayBuffer";
    if (typeof Atomics.waitAsync !== "function") return "no Atomics.waitAsync";
    if (typeof OffscreenCanvas !== "function") return "no OffscreenCanvas";
    return null;
  }

  // The path the page takes: { bus, why }.
  function choice() {
    const want = params.get("bus");
    const lacks = missing();
    if (want === "0") return { bus: false, why: "single module (?bus=0" + (params.get("look") ? ": the paper looks are its own)" : ")") };
    if (lacks) return { bus: false, why: "single module: " + lacks + (want === "1" ? " (?bus=1 asked for workers)" : "") };
    return { bus: true, why: "worker bus: the core and each driver in a Web Worker" + (want === "1" ? " (?bus=1)" : "") };
  }

  // The reference drivers, in the order of their lowest slots.
  const REFERENCE = [
    { kind: "terminal", slots: [2, 10] },
    { kind: "vector", slots: [3, 9] },
    { kind: "content", slots: [4] },
    { kind: "sound", slots: [6] },
    { kind: "page", slots: [7] },
  ];

  // A worker for a driver of the page's own (?driver=<url>): the URL's
  // script, from this site or (if it allows it) another.
  async function ownWorker(url) {
    const u = new URL(url, location.href);
    if (u.origin === location.origin) return new Worker(u.href);
    const r = await fetch(u.href, { mode: "cors" });
    if (!r.ok) throw new Error(url + ": " + r.status);
    return new Worker(URL.createObjectURL(new Blob([await r.text()], { type: "text/javascript" })));
  }

  // A message of type `t` from `w`, or the worker's error.
  function waitFor(w, t, onOther) {
    return new Promise((resolve, reject) => {
      const h = (e) => {
        const m = e.data;
        if (m.t === t) { w.removeEventListener("message", h); resolve(m); }
        else if (m.t === "error") { w.removeEventListener("message", h); reject(new Error(m.text)); }
        else if (onOther) onOther(m);
      };
      w.addEventListener("message", h);
      w.addEventListener("error", (e) => reject(new Error(e.message || "a worker failed")), { once: true });
    });
  }

  async function loadBundle(status, needed) {
    if (!needed) return new Uint8Array(0);
    status("Loading the machine…");
    const r = await fetch("try-content.bin" + V, { cache: "no-cache" });
    if (!r.ok) throw new Error("try-content.bin: " + r.status);
    const s = r.body.pipeThrough(new DecompressionStream("deflate"));
    return new Uint8Array(await new Response(s).arrayBuffer());
  }

  // ---- The page's machine on the bus --------------------------------------

  function toSingleNow(look) {
    const q = new URLSearchParams(location.search);
    q.set("bus", "0"); q.set("look", String(look));
    location.replace(location.pathname + "?" + q + location.hash);
  }

  async function run(root, start) {
    const title = start.title || "", offline = "offline" in root.dataset;
    const reproducible = params.get("repro") === "1";
    const canvas = root.querySelector("canvas");
    const screenEl = root.querySelector(".screen");
    const statusEl = root.querySelector(".status");
    const status = (t) => { statusEl.textContent = t; };
    const path = choice();
    root.dataset.bus = "1";
    for (const el of root.querySelectorAll(".bus-path")) el.textContent = "Path: " + path.why;
    const bundle = await loadBundle(status, !(start.image && offline));
    status("Starting the workers…");

    // The drivers: the reference ones, those of ?driver=<url> in their place.
    const workers = [];
    const drivers = [];
    for (const url of params.getAll("driver")) {
      const w = await ownWorker(url);
      const sab = new SharedArrayBuffer(HEAD + 2 * AREA);
      const ready = waitFor(w, "ready");
      w.postMessage({ role: "driver", sab, reproducible });
      const r = await ready;
      drivers.push({ kind: "own", url, slots: r.slots, w, sab, name: r.name || url });
      workers.push(w);
    }
    for (const d of REFERENCE) {
      if (drivers.some((o) => o.slots.some((s) => d.slots.includes(s)))) continue;
      const w = new Worker("bus-worker.js" + V);
      const sab = new SharedArrayBuffer(HEAD + 2 * AREA);
      drivers.push({ kind: d.kind, slots: d.slots, w, sab, name: d.kind });
      workers.push(w);
    }
    drivers.sort((a, b) => Math.min(...a.slots) - Math.min(...b.slots));
    const relayParam = params.get("relay");
    const content = drivers.find((d) => d.kind === "content");
    // Each driver that draws has a painter: a worker that plays its
    // drawing commands on OffscreenCanvases and posts the page the layers.
    const painters = [];
    await Promise.all(drivers.filter((d) => d.kind !== "own").map((d) => {
      const ready = waitFor(d.w, "ready");
      const m = { role: "driver", kind: d.kind, wasm: "terse-bus-" + d.kind + ".wasm" + V, sab: d.sab, reproducible };
      const transfer = [];
      if (["terminal", "vector", "page"].includes(d.kind)) {
        const p = new Worker("bus-worker.js" + V), ch = new MessageChannel();
        p.postMessage({ role: "painter", port: ch.port2 }, [ch.port2]);
        m.painter = ch.port1;
        transfer.push(ch.port1);
        painters.push(p);
        workers.push(p);
      }
      if (d.kind === "content") {
        Object.assign(m, { bundle, image: start.image || null, offline, relay: root.dataset.relay || "wss://relay.tersenet.org", relayParam, programFeed: root.dataset.programFeed || null });
      }
      d.w.postMessage(m, transfer);
      return ready;
    }));
    const core = new Worker("bus-worker.js" + V);
    workers.push(core);
    // ?shell=1: a file as the shell, with the bundle's programs (try.js too).
    const kind = start.image ? (params.get("shell") === "1" ? 3 : 2) : title ? 1 : 0;
    const arg = start.image ? start.image : enc.encode(title);
    const started = waitFor(core, "started", (m) => { if (m.t === "loading") status(`Getting ${start.name || title} from the relay…`); });
    core.postMessage({
      role: "core", wasm: "terse-bus-core.wasm" + V, chans: drivers.map((d) => d.sab), slots: drivers.map((d) => d.slots),
      bundle, kind, arg, reproducible, tz: -new Date().getTimezoneOffset() * 60,
    });
    const info = await started;
    const SW = info.sw, SH = info.sh;
    // A program alone that asks for a paper look (SPEC §image.hints: Low
    // Bell's pencil) runs in the single module, which draws it.
    const paper = info.hints.match(/^look=(pencil|engraving)$/m);
    if (paper && params.get("bus") !== "1") { for (const w of workers) w.terminate(); toSingleNow({ pencil: 1, engraving: 2 }[paper[1]]); return; }
    root.dataset.screen = SW + "x" + SH;
    root.dataset.drivers = drivers.map((d) => d.name).join(",");

    // ---- What the content driver tells the page: who you are, the relay,
    // the consent question, what was saved.
    const youText = root.querySelector(".you-text"), netDot = root.querySelector(".net-dot");
    const netStateEl = root.querySelector(".net-state"), relayInput = root.querySelector(".relay-url"), feedIdEl = root.querySelector(".feed-id");
    let netLabel = "Offline", wsUrl = "", youName = null, feedKeyHex = "";
    const shortKey = (h) => h.slice(0, 6) + "…" + h.slice(-6);
    function showYou() {
      if (!youText) return;
      const host = (wsUrl || "").replace(/^wss?:\/\//, "").replace(/\/.*$/, "");
      const rel = netLabel === "Connected" ? "connected to " + host : netLabel.toLowerCase() + (host ? " (" + host + ")" : "");
      youText.replaceChildren();
      const add = (t, tag) => { const e = document.createElement(tag || "span"); e.textContent = t; youText.appendChild(e); return e; };
      if (youName) { add("You are "); add(youName, "b"); } else add("You have no name yet (Your name, in the Reader)");
      if (feedKeyHex) { add(" · your feed "); add(shortKey(feedKeyHex), "code").title = feedKeyHex; }
      add(" · " + rel);
    }
    const consentEl = root.querySelector(".consent");
    const consentMsg = consentEl && consentEl.querySelector(".msg");
    const consentShown = () => consentEl && consentEl.classList.contains("show");
    const answerConsent = (yes) => { content.w.postMessage({ t: "answer", allow: yes }); consentEl.classList.remove("show"); canvas.focus(); };
    if (consentEl) {
      consentEl.querySelector(".allow").addEventListener("click", () => answerConsent(true));
      consentEl.querySelector(".refuse").addEventListener("click", () => answerConsent(false));
    }
    const netPanel = root.querySelector("details.more");
    let seedWaiter = null;
    if (content) content.w.addEventListener("message", (e) => {
      const m = e.data;
      if (m.t === "you") {
        feedKeyHex = m.feed || feedKeyHex; youName = m.name; root.dataset.feed = feedKeyHex; root.dataset.you = youName || "";
        if (feedIdEl && feedKeyHex) feedIdEl.textContent = "Key: " + feedKeyHex.slice(0, 12) + "…";
        showYou();
      } else if (m.t === "net") {
        netLabel = m.label; wsUrl = m.url;
        if (netDot) { netDot.classList.toggle("on", m.state === "on"); netDot.classList.toggle("wait", m.state === "wait"); }
        if (netStateEl) netStateEl.textContent = m.label;
        if (relayInput && m.url) relayInput.value = m.url;
        showYou();
      } else if (m.t === "consent" && consentEl) {
        if (m.text) { consentMsg.textContent = m.text; consentEl.classList.add("show"); } else consentEl.classList.remove("show");
      } else if (m.t === "seed" && seedWaiter) { seedWaiter(m.hex); seedWaiter = null; }
      else if (m.t === "error") { status("A driver failed: " + m.text); console.error("terse-bus content: " + m.text); }
    });
    if (content) content.w.postMessage({ t: "hello" });
    for (const d of drivers) if (d !== content) d.w.addEventListener("message", (e) => { if (e.data.t === "error") { status(d.name + " failed: " + e.data.text); console.error("terse-bus " + d.name + ": " + e.data.text); } });
    const backupBtn = root.querySelector(".backup");
    if (backupBtn) backupBtn.addEventListener("click", async () => {
      const hex = await new Promise((ok) => { seedWaiter = ok; content.w.postMessage({ t: "seed" }); });
      if (!hex) return;
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([hex + "\n"], { type: "text/plain" }));
      a.download = "tersenet-key-" + feedKeyHex.slice(0, 6) + ".txt";
      document.body.appendChild(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(a.href), 5000);
    });
    const relayApply = root.querySelector(".relay-apply");
    if (relayApply && relayInput) relayApply.addEventListener("click", () => { content.w.postMessage({ t: "relay", url: relayInput.value }); canvas.focus(); });
    const clearBtn = root.querySelector(".clear-idb");
    if (clearBtn) clearBtn.addEventListener("click", () => {
      for (const w of workers) w.terminate();
      if (self.indexedDB) indexedDB.deleteDatabase("tersenet-v1");
      location.reload();
    });
    const lookSel = root.querySelector(".look");
    // The paper looks (try-paper.js) are the single module's: choosing one
    // goes over to it (?bus=0), keeping the look.
    const toSingle = (look) => {
      const q = new URLSearchParams(location.search);
      q.set("bus", "0"); q.set("look", String(look));
      location.replace(location.pathname + "?" + q + location.hash);
    };
    if (lookSel) lookSel.addEventListener("change", () => { if (+lookSel.value) toSingle(+lookSel.value); });

    // ---- The stage: each machine's layer canvases, stacked.
    root.classList.add("running");
    status("");
    if (!document.activeElement || document.activeElement === document.body || root.contains(document.activeElement)) canvas.focus({ preventScroll: true });
    showYou();
    const stage = document.createElement("div");
    stage.className = "bus-stage";
    // After the page's canvas (which keeps the keyboard and the pointer:
    // the stage lets them through), a stacking context of its own under
    // the consent bar.
    stage.style.cssText = "position:absolute;inset:0;overflow:hidden;pointer-events:none;background:#000;z-index:0";
    canvas.after(stage);
    const scene = document.createElement("canvas");
    scene.style.cssText = "position:absolute;left:0;top:0;display:none";
    stage.appendChild(scene);
    const covers = [];
    const machines = new Map(); // key -> machine
    const layerTexts = new Map();
    let view = { x: 0, y: 0, w: 1, h: 1, s: 1, dpr: 1, W: 1, H: 1 };
    function layout() {
      const dpr = window.devicePixelRatio || 1;
      const r = canvas.getBoundingClientRect();
      const W = Math.max(1, Math.round(r.width * dpr)), H = Math.max(1, Math.round(r.height * dpr));
      const s = Math.min(W / SW, H / SH);
      const w = Math.floor(SW * s), h = Math.floor(SH * s);
      view = { x: Math.floor((W - w) / 2), y: Math.floor((H - h) / 2), w, h, s: w / SW, dpr, W, H };
    }
    layout();
    function machineOf(key) {
      let m = machines.get(key);
      if (!m) {
        const div = document.createElement("div");
        div.style.cssText = "position:absolute;background:#000;overflow:hidden;display:none";
        stage.appendChild(div);
        m = { key, div, layers: new Map(), order: [], w: 1, h: 1, sw: 640, sh: 480, block: null, comp: null, img: null, seen: 0, phosphor: false, plate: false, stamp: 1, imgStamp: 0, compStamp: 0 };
        machines.set(key, m);
      }
      return m;
    }
    function layerOf(m, slot, id) {
      const lk = m.key + ":" + slot + ":" + id;
      let c = m.layers.get(lk);
      if (!c) {
        c = document.createElement("canvas");
        c.width = 1; c.height = 1;
        c.style.cssText = "position:absolute;left:0;top:0;width:100%;height:100%";
        m.layers.set(lk, c);
      }
      return c;
    }
    // A layer's picture from its driver.
    let dirty = true;
    function onLayer(e) {
      const l = e.data;
      if (l.t !== "layer") return;
      const m = machineOf(l.inst);
      const c = layerOf(m, l.slot, l.id);
      if (c.width !== l.bmp.width || c.height !== l.bmp.height) { c.width = l.bmp.width; c.height = l.bmp.height; }
      const x = c.getContext("2d");
      x.globalCompositeOperation = "copy";
      x.drawImage(l.bmp, 0, 0);
      l.bmp.close();
      layerTexts.set(l.inst + ":" + l.slot + ":" + l.id, l.texts);
      m.stamp++;
      dirty = true;
    }
    for (const d of drivers) d.w.addEventListener("message", onLayer);
    for (const p of painters) p.addEventListener("message", onLayer);

    // A machine's layers put together on one canvas (for a panel, a frame
    // or its Surfaces): its picture.
    function pictureOf(m) {
      if (m.comp) return m.comp;
      if (!m.img) m.img = document.createElement("canvas");
      const c = m.img;
      // Put together again only when a layer changed.
      if (m.imgStamp === m.stamp && c.width === m.w && c.height === m.h) return c;
      m.imgStamp = m.stamp;
      if (c.width !== m.w || c.height !== m.h) { c.width = m.w; c.height = m.h; }
      const x = c.getContext("2d");
      x.globalCompositeOperation = "source-over";
      x.fillStyle = m.plate ? "#18181c" : "#000";
      x.fillRect(0, 0, c.width, c.height);
      for (const [slot, id] of m.order) { const l = layerOf(m, slot, id); if (l.width > 1) x.drawImage(l, 0, 0, c.width, c.height); }
      return c;
    }
    // A machine with Surfaces of its own: the glass (its layers, the
    // sources black), each surface from its layers, its 3D lines over them.
    function surfaces(m) {
      if (!m.comp) { m.comp = document.createElement("canvas"); m.comp.style.cssText = "position:absolute;left:0;top:0;width:100%;height:100%"; m.div.appendChild(m.comp); }
      if (m.compStamp === m.stamp) return;
      m.compStamp = m.stamp;
      const save = m.comp; m.comp = null;
      const base = pictureOf(m);
      m.comp = save;
      const c = m.comp, b = m.block, w = m.w, h = m.h;
      if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
      const x = c.getContext("2d");
      x.setTransform(1, 0, 0, 1, 0, 0);
      x.globalCompositeOperation = "copy";
      x.drawImage(base, 0, 0);
      x.globalCompositeOperation = "source-over";
      x.fillStyle = "#000";
      const kx = w / m.sw, ky = h / m.sh;
      for (const [rx, ry, rw, rh] of b.rects) {
        const x0 = Math.round(rx * kx), y0 = Math.round(ry * ky);
        x.fillRect(x0, y0, Math.round((rx + rw) * kx) - x0, Math.round((ry + rh) * ky) - y0);
      }
      x.setTransform(kx, 0, 0, ky, 0, 0);
      x.save();
      x.beginPath(); x.rect(0, 0, m.sw, m.sh); x.clip();
      for (const at of b.surfaces) TerseDraw.surface(x, base, b.ops, at, m.sw, m.sh);
      TerseDraw.play(x, b.ops, b.lines, m.phosphor);
      x.restore();
    }
    const css = (v) => v / view.dpr + "px";
    function place(el, x, y, w, h, z) {
      const key = [x, y, w, h, z, view.dpr].join(",");
      if (el.placed === key && el.style.display !== "none") return;
      el.placed = key;
      el.style.display = "";
      el.style.left = css(x); el.style.top = css(y); el.style.width = css(w); el.style.height = css(h);
      el.style.zIndex = z;
    }
    // An image drawn into the triangle (p0, p1, p2) of ctx, its (u, v)
    // points (q0, q1, q2) mapped there (an affine piece of a panel).
    function triangle(ctx, img, q, p) {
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
      ctx.drawImage(img, 0, 0);
      ctx.restore();
    }

    function same(a, b) {
      if (a.length !== b.length) return false;
      for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
      return true;
    }
    // What the core says the page shows (BusHost::compose), put on the stage.
    let composed = null, shownKeys = new Set();
    function render() {
      if (!composed) return;
      layout();
      const ops = composed, dv = new DataView(ops.buffer, ops.byteOffset, ops.byteLength);
      const f = (i) => dv.getFloat32(i, true), u32 = (i) => dv.getUint32(i, true), u16 = (i) => dv.getUint16(i, true);
      const V = view, px = (x) => V.x + x * V.s, py = (y) => V.y + y * V.s;
      let at = 0, z = 1, nCover = 0, sceneCtx = null;
      const placed = new Set(), listed = new Set();
      const sceneOn = () => {
        if (sceneCtx) return sceneCtx;
        if (scene.width !== V.W || scene.height !== V.H) { scene.width = V.W; scene.height = V.H; }
        place(scene, 0, 0, V.W, V.H, z++);
        sceneCtx = scene.getContext("2d");
        sceneCtx.setTransform(1, 0, 0, 1, 0, 0);
        sceneCtx.clearRect(0, 0, V.W, V.H);
        return sceneCtx;
      };
      while (at < ops.length) {
        const op = ops[at++];
        if (op === 0x01) {
          const m = machineOf(u32(at));
          m.plate = (ops[at + 4] & 1) !== 0; m.phosphor = (ops[at + 4] & 2) !== 0;
          m.w = u16(at + 5); m.h = u16(at + 7); m.sw = u16(at + 9); m.sh = u16(at + 11);
          const n = ops[at + 13];
          at += 14;
          m.order = [];
          for (let i = 0; i < n; i++, at += 2) m.order.push([ops[at], ops[at + 1]]);
          listed.add(m.key);
          // Its layer canvases, bottom to top (and its composite over them).
          const want = m.order.map(([s, id]) => layerOf(m, s, id));
          const have = [...m.div.children].filter((c) => c !== m.comp);
          if (want.length !== have.length || want.some((c, i) => c !== have[i])) {
            for (const c of have) c.remove();
            for (const c of want) m.div.insertBefore(c, m.comp);
            m.stamp++;
          }
          const was = m.block;
          m.block = null;
          if (ops[at] === 0x19) {
            const b = TerseDraw.surfacesAt(ops, at + 1);
            const off = at + 1;
            m.block = { ops: ops.slice(off, b.end), rects: b.rects, surfaces: b.surfaces.map((x) => x - off), lines: b.lines - off };
            at = b.end;
          }
          if (!was !== !m.block || (was && !same(was.ops, m.block.ops))) m.stamp++;
          if (m.block) surfaces(m);
          else if (m.comp) { m.comp.remove(); m.comp = null; }
          for (const c of want) c.style.visibility = m.block ? "hidden" : "";
          m.div.style.background = m.plate ? "#18181c" : "#000";
        } else if (op === 0x14) {
          const m = machineOf(u32(at)); at += 4;
          place(m.div, V.x, V.y, V.w, V.h, z++); placed.add(m.key);
        } else if (op === 0x15) {
          const m = machineOf(u32(at)), x = px(f(at + 4)), y = py(f(at + 8)), w = f(at + 12) * V.s, h = f(at + 16) * V.s;
          at += 20;
          place(m.div, Math.round(x), Math.round(y), Math.round(w), Math.round(h), z++); placed.add(m.key);
        } else if (op === 0x1a) {
          // A frame: the shell's screen again there, over the pictures below.
          const x = Math.round(px(f(at))), y = Math.round(py(f(at + 4))), w = Math.round(f(at + 8) * V.s), h = Math.round(f(at + 12) * V.s);
          at += 16;
          const shell = machines.get(0);
          if (!shell || w <= 0 || h <= 0) continue;
          let c = covers[nCover];
          if (!c) { c = document.createElement("canvas"); c.style.cssText = "position:absolute"; stage.appendChild(c); covers.push(c); }
          nCover++;
          const img = pictureOf(shell), kx = img.width / V.w, ky = img.height / V.h;
          const key = [shell.stamp, x, y, w, h, V.x, V.y, V.w, V.h].join(",");
          if (c.key !== key) {
            c.key = key;
            if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
            const cx = c.getContext("2d");
            cx.globalCompositeOperation = "copy";
            cx.drawImage(img, (x - V.x) * kx, (y - V.y) * ky, w * kx, h * ky, 0, 0, w, h);
          }
          place(c, x, y, w, h, z++);
        } else if (op === 0x16) {
          const key = u32(at), src = [f(at + 4), f(at + 8), f(at + 12), f(at + 16)];
          const c = [0, 1, 2, 3].map((i) => [px(f(at + 20 + 8 * i)), py(f(at + 24 + 8 * i))]);
          at += 52;
          const ctx = sceneOn();
          const m = key ? machines.get(key) : null;
          if (!m) {
            ctx.beginPath(); ctx.moveTo(...c[0]); for (const p of c.slice(1)) ctx.lineTo(...p); ctx.closePath();
            ctx.fillStyle = "#141418"; ctx.fill();
            continue;
          }
          const img = pictureOf(m), k = img.width / m.sw;
          const q = [[src[0] * k, src[1] * k], [(src[0] + src[2]) * k, src[1] * k], [(src[0] + src[2]) * k, (src[1] + src[3]) * k], [src[0] * k, (src[1] + src[3]) * k]];
          triangle(ctx, img, [q[0], q[1], q[3]], [c[0], c[1], c[3]]);
          triangle(ctx, img, [q[1], q[2], q[3]], [c[1], c[2], c[3]]);
          shownKeys.add(key);
        } else if (op === 0x18) {
          const len = 4 + 19 + 8 * (ops[at + 21] + 1) * (ops[at + 22] + 1);
          const shell = machines.get(0);
          if (shell) {
            const ctx = sceneOn();
            ctx.save();
            ctx.beginPath(); ctx.rect(V.x, V.y, V.w, V.h); ctx.clip();
            ctx.setTransform(V.s, 0, 0, V.s, V.x, V.y);
            TerseDraw.surface(ctx, pictureOf(shell), ops, at + 4, SW, SH);
            ctx.restore();
          }
          at += len;
        } else if (op === 0x17) {
          const ctx = sceneOn();
          ctx.save();
          ctx.beginPath(); ctx.rect(V.x, V.y, V.w, V.h); ctx.clip();
          ctx.setTransform(V.s, 0, 0, V.s, V.x, V.y);
          at = TerseDraw.play(ctx, ops, at, true);
          ctx.restore();
        } else throw new Error("terse-bus: unknown command " + op);
      }
      if (!sceneCtx) scene.style.display = "none";
      for (let i = nCover; i < covers.length; i++) covers[i].style.display = "none";
      for (const [key, m] of machines) {
        if (!placed.has(key)) m.div.style.display = "none";
        if (!listed.has(key)) { m.seen++; if (m.seen > 120) { m.div.remove(); machines.delete(key); } } else m.seen = 0;
      }
      shownKeys = new Set([...placed, ...shownKeys].filter((k) => listed.has(k)));
    }

    // What the screens show as text, for tests (scripts/try-browser.mjs).
    root.terseText = () => {
      const out = [];
      for (const key of shownKeys) {
        const m = machines.get(key);
        if (!m) continue;
        for (const [s, id] of m.order) for (const t of layerTexts.get(key + ":" + s + ":" + id) || []) out.push(t);
      }
      return out.join("\n");
    };

    // ---- Sound (48 kHz stereo from the sound driver, mixed by the core).
    let audioCtx = null, nextAudio = 0, soundOn = true;
    function unlockAudio() {
      if (!soundOn) return;
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!audioCtx) { try { audioCtx = new AC({ sampleRate: 48000 }); } catch (_) { audioCtx = new AC(); } }
      if (audioCtx.state === "suspended") audioCtx.resume().catch(() => {});
    }
    function playAudio(pcm) {
      if (!pcm || !soundOn || !audioCtx || audioCtx.state !== "running") return;
      if (!pcm.some((v) => v !== 0)) return;
      const frames = pcm.length >> 1;
      const buf = audioCtx.createBuffer(2, frames, 48000);
      const l = buf.getChannelData(0), r = buf.getChannelData(1);
      for (let i = 0; i < frames; i++) { l[i] = pcm[i * 2] / 32768; r[i] = pcm[i * 2 + 1] / 32768; }
      const now = audioCtx.currentTime;
      if (nextAudio < now || nextAudio > now + 0.14) nextAudio = now + 0.025;
      const src = audioCtx.createBufferSource();
      src.buffer = buf; src.connect(audioCtx.destination); src.start(nextAudio);
      nextAudio += frames / 48000;
    }

    // ---- Input: gathered here, sent with the next frame.
    let inq = [], kbdOn = false;
    const mods = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
    const takes = (code) => /^(Key|Digit|Arrow|Numpad|F\d)/.test(code) || ["Enter", "Tab", "Space", "Backspace", "Escape", "Delete", "Insert", "Home", "End", "PageUp", "PageDown", "Minus", "Equal", "BracketLeft", "BracketRight", "Backslash", "Semicolon", "Quote", "Backquote", "Comma", "Period", "Slash", "ShiftLeft", "ShiftRight", "ControlLeft", "ControlRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight", "CapsLock"].includes(code);
    let pasteKey = null;
    canvas.addEventListener("keydown", (e) => {
      unlockAudio();
      if (consentShown()) {
        if (e.code === "KeyY") answerConsent(true);
        else if (e.code === "KeyN" || e.code === "Escape") answerConsent(false);
        e.preventDefault();
        return;
      }
      const m = mods(e);
      const isPaste = (e.code === "KeyV" && e.ctrlKey && !e.altKey && !e.metaKey) || (e.code === "Insert" && e.shiftKey);
      if (isPaste && !e.repeat) { pasteKey = { code: e.code, m }; return; }
      inq.push(["key", 1, e.code, m]);
      const chars = [...e.key];
      if (chars.length === 1 && !(e.ctrlKey && !e.altKey) && !e.metaKey) {
        const cp = chars[0].codePointAt(0);
        if (cp >= 0x20 && !(cp >= 0x7f && cp < 0xa0)) inq.push(["text", cp]);
      }
      if (takes(e.code) || chars.length === 1) e.preventDefault();
    });
    canvas.addEventListener("keyup", (e) => {
      if (consentShown()) { e.preventDefault(); return; }
      if (pasteKey && pasteKey.code === e.code) { inq.push(["key", 1, e.code, pasteKey.m]); pasteKey = null; }
      inq.push(["key", 0, e.code, mods(e)]);
      e.preventDefault();
    });
    canvas.addEventListener("paste", (e) => {
      const text = (e.clipboardData && e.clipboardData.getData("text")) || "";
      const k = pasteKey || { code: "KeyV", m: 2 };
      pasteKey = null;
      inq.push(["paste", k.code, k.m, text]);
      e.preventDefault();
    });
    const unitPos = (e) => {
      const r = canvas.getBoundingClientRect(), d = view.dpr;
      const x = ((e.clientX - r.left) * d - view.x) * SW / view.w, y = ((e.clientY - r.top) * d - view.y) * SH / view.h;
      return [Math.max(0, Math.min(SW - 1, Math.floor(x))), Math.max(0, Math.min(SH - 1, Math.floor(y)))];
    };
    const buttons = (b) => (b & 1) | (b & 2) | ((b & 4) ? 4 : 0);
    canvas.addEventListener("pointermove", (e) => { inq.push(["pointer", ...unitPos(e)]); });
    canvas.addEventListener("pointerdown", (e) => {
      unlockAudio();
      if (!(e.pointerType === "touch" && kbdOn)) canvas.focus();
      canvas.setPointerCapture(e.pointerId);
      inq.push(["pointer", ...unitPos(e)], ["buttons", buttons(e.buttons)]);
      e.preventDefault();
    });
    canvas.addEventListener("pointerup", (e) => { inq.push(["pointer", ...unitPos(e)], ["buttons", buttons(e.buttons)]); });
    canvas.addEventListener("contextmenu", (e) => e.preventDefault());
    canvas.addEventListener("wheel", (e) => {
      const row = view.h / 30 / view.dpr;
      const k = e.deltaMode === 1 ? 1 : e.deltaMode === 2 ? 30 : 1 / Math.max(1, row);
      inq.push(["wheel", e.deltaY * k, e.deltaX * k]);
      e.preventDefault();
    }, { passive: false });
    const fullBtn = root.querySelector(".full");
    if (fullBtn) {
      if (!root.requestFullscreen) fullBtn.hidden = true;
      fullBtn.addEventListener("click", () => { root.requestFullscreen().catch(() => {}); canvas.focus(); });
    }
    // The phone keyboard (try-kbd.js), given the input as functions of the
    // single module's names that queue it for the core.
    const kbdToggle = root.querySelector(".kbd-toggle");
    if (kbdToggle && !matchMedia("(pointer: coarse)").matches) kbdToggle.hidden = true;
    const shim = {
      tw_key: (down, code, _n, m) => inq.push(["key", down, code, m]),
      tw_text: (cp) => inq.push(["text", cp]),
      tw_paste: (code, _cn, m, text) => inq.push(["paste", dec.decode(code), m, dec.decode(text)]),
    };
    const kbdApi = { root, canvas, wasm: shim, withStr: (s, fn) => fn(s, s.length), mods, unlockAudio, put: (b) => [b, b.length], free: () => {}, enc };
    let setKbd = null;
    if (kbdToggle && root.querySelector(".kbd-sink")) kbdToggle.addEventListener("click", async () => {
      unlockAudio();
      if (!setKbd) {
        root.querySelector(".kbd-sink").focus();
        await new Promise((ok, no) => { const el = document.createElement("script"); el.src = "try-kbd.js"; el.onload = ok; el.onerror = no; document.head.appendChild(el); });
        setKbd = setKbd || window.TerseKbd.attach(kbdApi);
      }
      setKbd(kbdOn = !kbdOn);
    });
    const home = root.querySelector(".home");
    if (home) home.addEventListener("click", () => { inq.push(["home"]); canvas.focus(); });
    const trailBox = root.querySelector(".trails"), fill3dBox = root.querySelector(".fill3d");
    const sendLook = () => inq.push(["look", !fill3dBox || fill3dBox.checked ? 1 : 0, !trailBox || trailBox.checked ? 1 : 0]);
    for (const b of [trailBox, fill3dBox]) if (b) b.addEventListener("change", () => { sendLook(); canvas.focus(); });
    sendLook();
    const parallaxBox = root.querySelector(".parallax");
    if (parallaxBox) {
      inq.push(["parallax", parallaxBox.checked ? 1 : 0]);
      parallaxBox.addEventListener("change", () => { inq.push(["parallax", parallaxBox.checked ? 1 : 0]); canvas.focus(); });
    }
    const soundBox = root.querySelector(".sound");
    if (soundBox) {
      soundOn = soundBox.checked;
      soundBox.addEventListener("change", () => {
        soundOn = soundBox.checked;
        if (soundOn) unlockAudio(); else if (audioCtx && audioCtx.state === "running") audioCtx.suspend().catch(() => {});
        canvas.focus();
      });
    }

    // ---- The frame loop: the core runs a frame when the page asks, one
    // per 1/60 s, never catching up; while it is still busy the frame is
    // late (it is skipped, SPEC §frames).
    let next = performance.now(), busy = false, frames = 0, stopped = false;
    const stats = root.terseStats = { ends: [], work: [], core: [], late: 0, path: "bus" };
    let stat = { frame: 0, compose: 0, n: 0, used: 0 };
    core.addEventListener("message", (e) => {
      const m = e.data;
      if (m.t === "framed") {
        busy = false;
        const t0 = performance.now();
        if (m.ops && !(composed && same(composed, m.ops))) { composed = m.ops; dirty = true; }
        playAudio(m.audio);
        if (m.copied && navigator.clipboard) navigator.clipboard.writeText(m.copied).catch(() => {});
        frames++;
        stat.frame += m.frameMs || 0; stat.compose += m.composeMs || 0; stat.used += m.used || 0; stat.n++;
        if (stat.n === 60) {
          root.dataset.units = String(Math.round(stat.used / 60));
          root.dataset.frameMs = (stat.frame / 60).toFixed(3);
          root.dataset.drawMs = (stat.compose / 60).toFixed(3);
          stat = { frame: 0, compose: 0, n: 0, used: 0 };
        }
        root.dataset.frames = frames;
        if (dirty) { render(); dirty = false; }
        const t1 = performance.now();
        if (stats.ends.length < 100000) { stats.ends.push(t1); stats.work.push(t1 - t0); stats.core.push((m.frameMs || 0) + (m.composeMs || 0)); }
        if (!m.running) { stopped = true; status(m.error ? "The machine stopped: " + m.error : "The machine stopped. Reload the page to start again."); }
      } else if (m.t === "error") { stopped = true; status("The core failed: " + m.text); console.error("terse-bus core: " + m.text); }
    });
    function tick(now) {
      if (!stopped && !reproducible && now >= next) {
        if (busy) stats.late++;
        else {
          next = Math.max(next + FRAME_MS, now - FRAME_MS);
          busy = true;
          layout();
          core.postMessage({ t: "frame", time: Date.now() / 1000, scale: view.s, input: inq, sound: soundOn && !!audioCtx });
          inq = [];
        }
      }
      if (dirty) { render(); dirty = false; }
      requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
    window.addEventListener("resize", () => { dirty = true; });

    // For tests: a scripted run's state hashes (STATE.md 6.2; ?repro=1),
    // what the core counted of its drivers, and the workers' memory.
    root.terseScript = (text, nframes, every) => new Promise((ok) => {
      const h = (e) => { if (e.data.t === "script") { core.removeEventListener("message", h); ok(e.data.out); } };
      core.addEventListener("message", h);
      core.postMessage({ t: "script", text, frames: nframes, every });
    });
    // The WebAssembly memory of every worker, and the channels'.
    root.terseMemory = async () => {
      const ask = (w) => new Promise((ok) => {
        const h = (e) => { if (e.data.t === "memory") { w.removeEventListener("message", h); ok(e.data.bytes); } };
        w.addEventListener("message", h);
        w.postMessage({ t: "memory" });
        setTimeout(() => ok(0), 2000);
      });
      const each = await Promise.all(workers.map(ask));
      return { wasm: each.reduce((a, b) => a + b, 0), workers: workers.length, each, sabs: drivers.length * (HEAD + 2 * AREA) };
    };
    root.terseCounts = () => new Promise((ok) => {
      const h = (e) => { if (e.data.t === "counts") { core.removeEventListener("message", h); ok({ counts: e.data.out, memory: e.data.memory, sabs: drivers.length * (HEAD + 2 * AREA) }); } };
      core.addEventListener("message", h);
      core.postMessage({ t: "counts" });
    });
  }

  self.TerseBus = { choice, run, missing };
})();
