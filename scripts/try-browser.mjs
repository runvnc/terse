#!/usr/bin/env node
// Drives the website's try page (try.html) in a headless Chrome, never a
// window: opens <url>, presses Start (or uses the page's #<program>),
// waits for frames, presses keys, takes screenshots and prints what the
// page measured. Node 22 or later (its WebSocket speaks Chrome's DevTools
// protocol); no packages.
//
//     node scripts/try-browser.mjs <chrome> <url> <out dir> [step ...]
//
// The page starts its machine itself (the Reader, or the program of the
// address's #). Steps: `start` (wait for the first frames), `wait <frames>` (machine frames),
// `press <code>` (a key by KeyboardEvent.code, e.g. ArrowDown, Enter, KeyA),
// `look <0|1|2>` (the page's look: light, pencil, engraving),
// `type <text>`, `shot <name.png>`, `click <x> <y>` (screen units), `home`
// (the page's Home button), `typekeys <text>` (each character as a key
// with its text), `expect-text <text> [<frames>]` (wait, by default up to
// 600 frames, until the screens show text holding <text>), `lacks-text
// <text>`, `allow` (wait for the host's question and press its Allow),
// `print-text` (what the screens show), `print-you` (the identity bar),
// `reload` (the page again, same browser profile), `run-file <path>` (the
// file chosen with "Run a .terse file", as a person would: the page then
// runs it at #file), `hold <code> <frames>` (a key held that long),
// `print-path` (which path the page took: the single module or the
// browser's device bus), `script <file> <frames> <every>` (a scripted run's
// state hashes, on a page opened with ?repro=1: prints `hash <line>`),
// `measure <frames> <label>` (frame times and memory over that many
// frames: prints `measure <label> <json>`). `--profile <dir>` before
// the steps keeps the browser's data there (two runs with one directory
// are one person; two directories, two people).
// Prints `frames <n> frame-ms <machines> draw-ms <drawing>` at the end and
// `error <text>` for any error the page logged; exits 1 on one.

import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync, rmSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const argv = process.argv.slice(2);
let keepProfile = null;
const pi = argv.indexOf("--profile");
if (pi >= 0) { keepProfile = argv[pi + 1]; argv.splice(pi, 2); }
// `--phone` before the steps: a phone's screen (390 x 844, touch).
const phone = argv.indexOf("--phone");
if (phone >= 0) argv.splice(phone, 1);
// `--demo <n>` before the steps: drive the page's n-th machine (.terse-demo,
// from 0: the Reader, the desktop, ArcElite) instead of the first.
let demo = 0;
const di = argv.indexOf("--demo");
if (di >= 0) { demo = Number(argv[di + 1]); argv.splice(di, 2); }
const [chrome, url, out, ...rest] = argv;
if (!chrome || !url || !out) {
  console.error("usage: try-browser.mjs <chrome> <url> <out dir> [step ...]");
  process.exit(2);
}
const profile = keepProfile || mkdtempSync(join(tmpdir(), "terse-try-chrome-"));
const proc = spawn(chrome, [
  "--headless=new", "--no-first-run", "--no-default-browser-check", "--disable-extensions",
  "--disable-background-networking", "--disable-sync", "--mute-audio", "--hide-scrollbars",
  // performance.measureUserAgentSpecificMemory at once (the `measure` step).
  "--enable-blink-features=ForceEagerMeasureMemory", "--enable-precise-memory-info",
  `--user-data-dir=${profile}`, "--remote-debugging-port=0", "--window-size=1100,1000", "about:blank",
], { stdio: ["ignore", "ignore", "pipe"] });
let failed = false;
const done = (code) => {
  try { proc.kill("SIGKILL"); } catch {}
  if (!keepProfile) try { rmSync(profile, { recursive: true, force: true }); } catch {}
  process.exit(code);
};
setTimeout(() => { console.log("error timeout"); done(1); }, Number(process.env.TERSE_TRY_TIMEOUT || 120000));

const portFile = join(profile, "DevToolsActivePort");
try { rmSync(portFile, { force: true }); } catch {}
for (let i = 0; i < 300 && !existsSync(portFile); i++) await new Promise((r) => setTimeout(r, 100));
const port = readFileSync(portFile, "utf8").split("\n")[0];
const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const page = targets.find((t) => t.type === "page");
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0;
const pending = new Map();
ws.addEventListener("message", (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && pending.has(msg.id)) {
    pending.get(msg.id)(msg);
    pending.delete(msg.id);
  } else if (msg.method === "Runtime.exceptionThrown") {
    console.log("error " + JSON.stringify(msg.params.exceptionDetails.exception?.description || msg.params.exceptionDetails.text));
    failed = true;
  } else if (msg.method === "Runtime.consoleAPICalled" && msg.params.type === "error") {
    console.log("error " + msg.params.args.map((a) => a.value ?? a.description).join(" "));
    failed = true;
  }
});
const send = (method, params = {}) => new Promise((resolve, reject) => {
  const n = ++id;
  pending.set(n, (msg) => (msg.error ? reject(new Error(method + ": " + msg.error.message)) : resolve(msg.result)));
  ws.send(JSON.stringify({ id: n, method, params }));
});
const evaluate = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true })).result.value;

await send("Runtime.enable");
await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", phone >= 0
  ? { width: 390, height: 844, deviceScaleFactor: 2, mobile: true }
  : { width: 1100, height: 1000, deviceScaleFactor: 1, mobile: false });
if (phone >= 0) await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
await send("Page.navigate", { url });
for (let i = 0; i < 100 && (await evaluate("document.readyState")) !== "complete"; i++) await new Promise((r) => setTimeout(r, 100));
// TD(): the machine driven, in the page.
const defineTD = () => evaluate(`window.TD = () => document.querySelectorAll(".terse-demo")[${demo}]; 0`);
await defineTD();
await evaluate("TD().scrollIntoView()");
// A machine shows its picture until it is pointed at (or the address asked
// for it): move the mouse over its screen, as a person would.
async function hover() {
  if (await evaluate("TD().classList.contains('started')")) return;
  const r = await evaluate("(() => { const r = TD().querySelector('.screen').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()");
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r[0], y: r[1] });
}

const frames = async () => Number(await evaluate("(window.TD&&TD()||{dataset:{}}).dataset.frames || 0"));
async function waitFrames(n) {
  const until = (await frames()) + n;
  for (let i = 0; i < 600; i++) {
    if ((await frames()) >= until) return;
    await new Promise((r) => setTimeout(r, 50));
  }
  throw new Error(`no ${n} frames`);
}
async function key(code) {
  const keys = {
    Enter: ["Enter", 13, "\r"], Escape: ["Escape", 27], Tab: ["Tab", 9], Space: [" ", 32, " "], Backspace: ["Backspace", 8],
    ArrowDown: ["ArrowDown", 40], ArrowUp: ["ArrowUp", 38], ArrowLeft: ["ArrowLeft", 37], ArrowRight: ["ArrowRight", 39],
    F12: ["F12", 123], PageDown: ["PageDown", 34], PageUp: ["PageUp", 33],
  };
  let [k, vk, text] = keys[code] || [];
  if (!k && code.startsWith("Key")) { k = code.slice(3).toLowerCase(); vk = k.toUpperCase().charCodeAt(0); text = k; }
  if (!k && code.startsWith("Digit")) { k = code.slice(5); vk = k.charCodeAt(0); text = k; }
  await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key: k, code, windowsVirtualKeyCode: vk, text });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, windowsVirtualKeyCode: vk });
}
async function screenPoint(x, y) {
  const r = await evaluate(`(() => { const r = TD().querySelector('canvas').getBoundingClientRect(); return [r.left, r.top, r.width, r.height, TD().dataset.screen || "640x480"]; })()`);
  const [sw, sh] = r[4].split("x").map(Number);
  const s = Math.min(r[2] / sw, r[3] / sh);
  return [r[0] + (r[2] - sw * s) / 2 + (x + 0.5) * s, r[1] + (r[3] - sh * s) / 2 + (y + 0.5) * s];
}

// Frame times (the interval between machine frames shown: p50, p99, max;
// late: those over 1.5 frames) and memory, over `n` frames from now.
async function measure(n) {
  await evaluate("const t = TD().terseStats; t.ends.length = 0; t.work.length = 0; if (t.core) t.core.length = 0; t.late = 0; 0");
  await waitFrames(n);
  return evaluate(`(async () => { try {
    const st = TD().terseStats, e = st.ends, d = [];
    for (let i = 1; i < e.length; i++) d.push(e[i] - e[i - 1]);
    d.sort((a, b) => a - b);
    const q = (p) => d.length ? d[Math.min(d.length - 1, Math.floor(p * d.length))] : 0;
    const work = st.work.reduce((a, b) => a + b, 0) / Math.max(1, st.work.length);
    const core = [...(st.core || [])].sort((a, b) => a - b), cq = (p) => core.length ? +core[Math.min(core.length - 1, Math.floor(p * core.length))].toFixed(2) : 0;
    let ua = null;
    try {
      if (self.crossOriginIsolated && performance.measureUserAgentSpecificMemory) {
        ua = await Promise.race([performance.measureUserAgentSpecificMemory().then((m) => m.bytes), new Promise((r) => setTimeout(() => r(null), 20000))]);
      }
    } catch (_) {}
    const counts = TD().terseCounts ? await TD().terseCounts() : null;
    const wasm = TD().terseMemory ? await TD().terseMemory() : null;
    return JSON.stringify({ path: st.path, frames: e.length, p50: +q(0.5).toFixed(2), p99: +q(0.99).toFixed(2), max: +(d[d.length - 1] || 0).toFixed(2),
      late: d.filter((x) => x > 25).length, skipped: st.late, mainMs: +work.toFixed(3), coreP50: cq(0.5), coreP99: cq(0.99), heap: performance.memory ? performance.memory.usedJSHeapSize : null, ua,
      wasm, counts: counts ? counts.counts : null });
  } catch (e) { return "error " + e; } })()`);
}

try {
  const steps = [...rest];
  while (steps.length) {
    const s = steps.shift();
    if (s === "start" || s === "reload") {
      if (s === "reload") {
        await send("Page.reload");
        await new Promise((r) => setTimeout(r, 500));
        for (let i = 0; i < 100 && (await evaluate("document.readyState")) !== "complete"; i++) await new Promise((r) => setTimeout(r, 100));
        await defineTD();
        await evaluate("TD().scrollIntoView()");
      }
      await hover();
      for (let i = 0; i < 300 && (await frames()) === 0; i++) await new Promise((r) => setTimeout(r, 100));
      if ((await frames()) === 0) throw new Error("no frame after Start: " + (await evaluate("document.querySelector('.status').textContent")));
    } else if (s === "run-file") {
      const path = steps.shift();
      // The file as the picker gives it (a headless shell may not read a
      // path given to DOM.setFileInputFiles): its bytes, a File, the change.
      const b64 = readFileSync(path).toString("base64"), name = path.split(/[\\/]/).pop();
      await evaluate(`(() => { const i = document.querySelector(".run-file-input"), t = new DataTransfer();
        t.items.add(new File([Uint8Array.from(atob("${b64}"), (c) => c.charCodeAt(0))], ${JSON.stringify(name)}));
        i.files = t.files; i.dispatchEvent(new Event("change")); })()`);
      for (let i = 0; i < 100 && !(await evaluate("location.hash === '#file' && document.readyState === 'complete' && !!window.TD")); i++) {
        await new Promise((r) => setTimeout(r, 100));
        try { await defineTD(); } catch {}
      }
      for (let i = 0; i < 300 && (await frames()) === 0; i++) {
        await new Promise((r) => setTimeout(r, 100));
        try { await defineTD(); } catch {}
      }
      if ((await frames()) === 0) throw new Error("the file did not start: " + (await evaluate("TD().querySelector('.status').textContent")));
    } else if (s === "hold") {
      const code = steps.shift(), n = Number(steps.shift());
      const k = code.startsWith("Key") ? code.slice(3).toLowerCase() : code;
      await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: k, code, windowsVirtualKeyCode: k.toUpperCase().charCodeAt(0) });
      await waitFrames(n);
      await send("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, windowsVirtualKeyCode: k.toUpperCase().charCodeAt(0) });
      await waitFrames(2);
    } else if (s === "print-path") {
      console.log("path " + (await evaluate("TD().dataset.bus || ''")) + " " + JSON.stringify(await evaluate("(() => { const e = TD().querySelector('.bus-path'); return e ? e.textContent : (window.TerseBus ? TerseBus.choice().why : '') })()")));
    } else if (s === "script") {
      const text = readFileSync(steps.shift(), "utf8"), n = Number(steps.shift()), every = Number(steps.shift());
      for (let i = 0; i < 300 && !(await evaluate("!!(window.TD && TD().terseScript)")); i++) await new Promise((r) => setTimeout(r, 100));
      const out = await evaluate(`TD().terseScript(${JSON.stringify(text)}, ${n}, ${every})`);
      for (const line of out.trim().split("\n")) console.log("hash " + line);
    } else if (s === "measure") {
      const n = Number(steps.shift()), label = steps.shift();
      console.log("measure " + label + " " + (await measure(n)));
    } else if (s === "home") {
      await evaluate("TD().querySelector('.home').click()");
      await waitFrames(2);
    } else if (s === "wait") await waitFrames(Number(steps.shift()));
    else if (s === "press") { await key(steps.shift()); await waitFrames(2); }
    else if (s === "look") {
      const v = steps.shift();
      const before = await evaluate("location.href");
      await evaluate(`(() => { const s = TD().querySelector(".look"); s.value = "${v}"; s.dispatchEvent(new Event("change")); })()`);
      // The worker path hands a paper look over to the single module (the
      // page again, ?bus=0&look=<n>): wait for it to run there.
      await new Promise((r) => setTimeout(r, 500));
      if ((await evaluate("location.href").catch(() => "")) !== before) {
        for (let i = 0; i < 100 && (await evaluate("document.readyState").catch(() => "")) !== "complete"; i++) await new Promise((r) => setTimeout(r, 100));
        await defineTD();
        for (let i = 0; i < 300 && (await frames()) === 0; i++) await new Promise((r) => setTimeout(r, 100));
      }
      await waitFrames(2);
    }
    else if (s === "type") { for (const c of steps.shift()) { await send("Input.insertText", { text: c }); } await waitFrames(2); }
    else if (s === "click") {
      const [x, y] = await screenPoint(Number(steps.shift()), Number(steps.shift()));
      for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1 });
      await waitFrames(2);
    } else if (s === "typekeys") {
      for (const c of steps.shift()) {
        const code = c === " " ? "Space" : /[a-z]/i.test(c) ? "Key" + c.toUpperCase() : /[0-9]/.test(c) ? "Digit" + c : c === "." ? "Period" : c === "," ? "Comma" : c === "!" ? "Digit1" : "";
        await send("Input.dispatchKeyEvent", { type: "keyDown", key: c, code, text: c, windowsVirtualKeyCode: c.toUpperCase().charCodeAt(0) });
        await send("Input.dispatchKeyEvent", { type: "keyUp", key: c, code, windowsVirtualKeyCode: c.toUpperCase().charCodeAt(0) });
        await waitFrames(1);
      }
      await waitFrames(2);
    } else if (s === "expect-text" || s === "lacks-text") {
      const want = steps.shift();
      const limit = s === "expect-text" && /^\d+$/.test(steps[0] || "") ? Number(steps.shift()) : 600;
      const has = async () => (await evaluate("TD().terseText()")).includes(want);
      if (s === "lacks-text") { if (await has()) throw new Error("the screen shows " + JSON.stringify(want)); }
      else {
        const until = (await frames()) + limit;
        while (!(await has())) {
          if ((await frames()) >= until) throw new Error("the screen never showed " + JSON.stringify(want) + ":\n" + (await evaluate("TD().terseText()")));
          await new Promise((r) => setTimeout(r, 100));
        }
        console.log("saw " + JSON.stringify(want));
      }
    } else if (s === "allow") {
      for (let i = 0; i < 100 && !(await evaluate("TD().querySelector('.consent').classList.contains('show')")); i++) await new Promise((r) => setTimeout(r, 100));
      console.log("asked " + JSON.stringify(await evaluate("TD().querySelector('.consent .msg').textContent")));
      await evaluate("TD().querySelector('.consent .allow').click()");
      await waitFrames(2);
    } else if (s === "print-text") {
      console.log("text " + JSON.stringify(await evaluate("TD().terseText()")));
    } else if (s === "print-you") {
      console.log("you " + (await evaluate("TD().querySelector('.you').textContent")).replace(/\s+/g, " ").trim());
    } else if (s === "shot") {
      const shot = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(out, steps.shift()), Buffer.from(shot.data, "base64"));
    } else throw new Error("unknown step " + s);
  }
  const d = await evaluate("JSON.stringify(TD().dataset)");
  const ds = JSON.parse(d || "{}");
  console.log(`frames ${ds.frames || 0} frame-ms ${ds.frameMs || "-"} draw-ms ${ds.drawMs || "-"}`);
  console.log("status " + (await evaluate("TD().querySelector('.status').textContent")));
} catch (e) {
  console.log("error " + e.message);
  failed = true;
}
done(failed ? 1 : 0);
