// Starts the browser client (#327). Trunk writes the tag that loads this file
// in place of `<link data-trunk rel="rust">` (`Trunk.toml`, `pattern_script`),
// with the hashed names of the wasm-bindgen module and the wasm on it. It is a
// file and not trunk's inline loader so that the page carries no inline
// script at all, and `scripts/server/play.caddy`'s Content-Security-Policy can
// say `script-src 'self'` (docs/client.md §"Serving it at /play/").

// Sound waits for the player (#296). A browser lets a page make sound only
// after someone has pressed, tapped or typed on it: an AudioContext made
// before that starts suspended, and cpal makes its one at startup and asks it
// to resume only then, so without this nothing the client plays is ever heard
// in a browser. This keeps every context the page makes and resumes it on
// each press until it runs. It must run before the wasm is loaded, so the
// context cpal makes is one of these.
(() => {
  const Made = window.AudioContext || window.webkitAudioContext;
  if (!Made) return;
  const made = [];
  window.AudioContext = class extends Made {
    constructor(...args) {
      super(...args);
      made.push(this);
    }
  };
  const wake = () => {
    for (const context of made) {
      if (context.state === "suspended") context.resume();
    }
  };
  for (const press of ["pointerdown", "keydown", "touchend"]) {
    window.addEventListener(press, wake, { capture: true, passive: true });
  }
})();

// Why this browser cannot draw the table, or null when it can. The client
// renders through WebGPU only (bevy's `webgpu` feature); without an adapter
// wgpu finds nothing to draw with and the page stays black, so it is asked
// here first, before twenty megabytes are fetched for nothing.
async function missingWebGpu() {
  if (!("gpu" in navigator)) {
    // `navigator.gpu` exists only in a secure context: https, or localhost.
    return window.isSecureContext ? "browser" : "insecure";
  }
  try {
    return (await navigator.gpu.requestAdapter()) ? null : "adapter";
  } catch {
    return "adapter";
  }
}

const WORDS = {
  en: {
    title: "Baylee needs WebGPU",
    browser:
      "This browser does not offer WebGPU, which Baylee draws the table with.",
    insecure:
      "WebGPU is offered only to pages served over https (or from localhost).",
    adapter:
      "This browser offers WebGPU but found no graphics adapter it may use; it may be switched off, or the graphics driver not supported.",
    which: "Try a current browser with hardware acceleration enabled.",
    startup: "Baylee could not start",
    load: "The game could not load. Check your connection and try again.",
    render: "Rendering stopped. Reload the page to restart the game client.",
    retry: "Reload",
  },
  de: {
    title: "Baylee braucht WebGPU",
    browser:
      "Dieser Browser bietet kein WebGPU an, womit Baylee den Tisch zeichnet.",
    insecure:
      "WebGPU gibt es nur für Seiten, die über https (oder von localhost) kommen.",
    adapter:
      "Dieser Browser bietet WebGPU an, fand aber keinen Grafikadapter, den er nutzen darf; es kann abgeschaltet sein, oder der Grafiktreiber wird nicht unterstützt.",
    which: "Verwende einen aktuellen Browser mit aktivierter Hardwarebeschleunigung.",
    startup: "Baylee konnte nicht starten",
    load: "Das Spiel konnte nicht geladen werden. Prüfe deine Verbindung und versuche es erneut.",
    render: "Die Grafikausgabe wurde gestoppt. Lade die Seite neu, um den Client zu starten.",
    retry: "Neu laden",
  },
};

// The page's answer when the table cannot be drawn: text, never a blank
// canvas. Built from elements and `textContent`, styled by `page.css`.
function explain(reason) {
  if (document.getElementById("baylee-unsupported")) return;
  const words = (navigator.language || "en").toLowerCase().startsWith("de")
    ? WORDS.de
    : WORDS.en;
  const box = document.createElement("main");
  box.id = "baylee-unsupported";
  const title = document.createElement("h1");
  const supported = reason === "load" || reason === "render";
  title.textContent = reason === "render" ? "Baylee" : supported ? words.startup : words.title;
  box.append(title);
  for (const line of supported ? [words[reason]] : [words[reason], words.which]) {
    const p = document.createElement("p");
    p.textContent = line;
    box.append(p);
  }
  const retry = document.createElement("button");
  retry.textContent = words.retry;
  retry.addEventListener("click", () => location.reload());
  box.append(retry);
  box.setAttribute("role", "alert");
  document.body.append(box);
  retry.focus();
}

const tag = document.querySelector("script[data-wasm]");
const reason = await missingWebGpu();
if (reason) {
  explain(reason);
} else {
  window.addEventListener("baylee-render-failed", () => explain("render"), { once: true });
  try {
    const bindings = await import(tag.dataset.js);
    const wasm = await bindings.default({ module_or_path: tag.dataset.wasm });
    window.wasmBindings = bindings;
    dispatchEvent(new CustomEvent("TrunkApplicationStarted", { detail: { wasm } }));
  } catch (error) {
    // winit can transfer ownership to the browser event loop by throwing.
    // Never echo arbitrary exception text or the seat URL into the page.
    if (!String(error).includes("Using exceptions for control flow, don't mind me.")) {
      explain("load");
    }
  }
}
