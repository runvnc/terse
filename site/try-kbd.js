// The try page's mobile soft keyboard (try.js loads this when Keyboard is
// first pressed): a hidden input the phone's keyboard types into, and a bar
// of the keys a phone keyboard lacks. TerseKbd.attach(k) wires it, k being
// try.js's root, canvas, wasm and helpers; it returns setKbd(on).
"use strict";
(() => {
  window.TerseKbd = { attach(k) {
    const { root, canvas, wasm, withStr, mods, unlockAudio, put, free, enc } = k;
    const kbdSink = root.querySelector(".kbd-sink");
    // The bar of special keys, and its look, made here so the page stays small.
    const st = document.createElement("style");
    st.textContent = ".terse-demo .kbd-bar { display: none; gap: .35em; flex-wrap: wrap; margin-top: .4em; }" +
      ".terse-demo .kbd-bar.show { display: flex; }" +
      ".terse-demo .kbd-bar button { padding: .3em .65em; font-size: .85em; touch-action: manipulation; }" +
      ".terse-demo .kbd-toggle.on { border-color: var(--link); background: var(--link); color: #fff; }";
    document.head.appendChild(st);
    const kbdBar = document.createElement("div");
    kbdBar.className = "kbd-bar";
    kbdBar.setAttribute("aria-label", "Special keys");
    for (const [key, label] of [["Escape", "Esc"], ["Tab", "Tab"], ["ArrowLeft", "\u2190"], ["ArrowUp", "\u2191"],
      ["ArrowDown", "\u2193"], ["ArrowRight", "\u2192"], ["Backspace", "Bksp"], ["Enter", "Enter"]]) {
      const b = document.createElement("button");
      b.type = "button"; b.dataset.key = key; b.textContent = label;
      kbdBar.appendChild(b);
    }
    root.querySelector(".bar").after(kbdBar);
    const kbdToggle = root.querySelector(".kbd-toggle");
    const tapKey = (code, m = 0) => {
      withStr(code, (p, n) => wasm.tw_key(1, p, n, m));
      withStr(code, (p, n) => wasm.tw_key(0, p, n, m));
    };
    const charToCode = (ch) => {
      if (ch >= "a" && ch <= "z") return ["Key" + ch.toUpperCase(), 0];
      if (ch >= "A" && ch <= "Z") return ["Key" + ch, 1];
      if (ch >= "0" && ch <= "9") return ["Digit" + ch, 0];
      if (ch === " ") return ["Space", 0];
      return null;
    };
    const sendTypedText = (s) => {
      for (const ch of s) {
        const cp = ch.codePointAt(0);
        if (cp === 10 || cp === 13) { tapKey("Enter"); continue; }
        if (cp >= 0x20 && !(cp >= 0x7f && cp < 0xa0)) {
          const kc = charToCode(ch);
          if (kc) withStr(kc[0], (p, n) => wasm.tw_key(1, p, n, kc[1]));
          wasm.tw_text(cp);
          if (kc) withStr(kc[0], (p, n) => wasm.tw_key(0, p, n, kc[1]));
        }
      }
    };
    let composing = false;
    const resetSink = () => { kbdSink.value = " "; try { kbdSink.setSelectionRange(1, 1); } catch (_) {} };
    const setKbd = (on) => {
      kbdBar.classList.toggle("show", on);
      kbdToggle.classList.toggle("on", on);
      if (on) { resetSink(); kbdSink.focus({ preventScroll: true }); }
      else { kbdSink.blur(); canvas.focus(); }
    };
    const SPECIAL = {
      Enter: "Enter", Backspace: "Backspace", Escape: "Escape", Tab: "Tab",
      ArrowLeft: "ArrowLeft", ArrowRight: "ArrowRight", ArrowUp: "ArrowUp", ArrowDown: "ArrowDown",
      Delete: "Delete", Home: "Home", End: "End",
    };
    kbdSink.addEventListener("keydown", (e) => {
      unlockAudio();
      const sp = SPECIAL[e.key];
      if (sp) { tapKey(sp, mods(e)); e.preventDefault(); resetSink(); }
    });
    kbdSink.addEventListener("compositionstart", () => { composing = true; });
    kbdSink.addEventListener("compositionend", () => {
      composing = false;
      const v = kbdSink.value;
      const txt = v.startsWith(" ") ? v.slice(1) : v;
      if (txt) sendTypedText(txt);
      resetSink();
    });
    kbdSink.addEventListener("input", (e) => {
      if (composing) return;
      unlockAudio();
      if (e.inputType === "deleteContentBackward" || kbdSink.value.length === 0) {
        tapKey("Backspace");
      } else if (e.inputType === "insertLineBreak" || e.inputType === "insertParagraph") {
        tapKey("Enter");
      } else {
        const v = kbdSink.value;
        const txt = v.startsWith(" ") ? v.slice(1) : v;
        if (txt) sendTypedText(txt);
      }
      resetSink();
    });
    kbdSink.addEventListener("paste", (e) => {
      const text = (e.clipboardData && e.clipboardData.getData("text")) || "";
      const c = put(enc.encode("KeyV")), t = put(enc.encode(text));
      wasm.tw_paste(c[0], c[1], 2, t[0], t[1]);
      free(c); free(t);
      e.preventDefault();
      resetSink();
    });
    kbdBar.querySelectorAll("button[data-key]").forEach((b) => {
      b.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        unlockAudio();
        tapKey(b.dataset.key);
      });
    });
    return setKbd;
  } };
})();
