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
// here first, before downloading the game.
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

// This page also needs to work when the client and Fluent cannot load.
const WORDS = {
  "en": {
    loading: "Loading Baylee…",
    title: "Baylee needs WebGPU",
    browser: "This browser doesn’t support WebGPU.",
    insecure: "Open the page over HTTPS or on localhost.",
    adapter: "No compatible graphics adapter was found.",
    which: "Use a current browser with hardware acceleration enabled.",
    startup: "Baylee could not start",
    load: "Check your connection and try again.",
    render: "Rendering stopped. Reload the page to restart the client.",
    retry: "Reload",
  },
  "de": {
    loading: "Baylee wird geladen …",
    title: "Baylee braucht WebGPU",
    browser: "Dieser Browser unterstützt WebGPU nicht.",
    insecure: "Öffne die Seite über HTTPS oder auf localhost.",
    adapter: "Kein geeigneter Grafikadapter gefunden.",
    which: "Verwende einen aktuellen Browser mit aktivierter Hardwarebeschleunigung.",
    startup: "Baylee konnte nicht starten",
    load: "Prüfe deine Verbindung und versuche es erneut.",
    render: "Die Grafikausgabe wurde gestoppt. Lade die Seite neu, um den Client zu starten.",
    retry: "Neu laden",
  },
  "fr": {
    loading: "Chargement de Baylee…",
    title: "Baylee nécessite WebGPU",
    browser: "Ce navigateur ne prend pas en charge WebGPU.",
    insecure: "Ouvrez la page en HTTPS ou sur localhost.",
    adapter: "Aucune carte graphique compatible détectée.",
    which: "Utilisez un navigateur récent et activez l’accélération matérielle.",
    startup: "Impossible de démarrer Baylee",
    load: "Vérifiez votre connexion et réessayez.",
    render: "Le rendu s’est arrêté. Rechargez la page pour relancer le client.",
    retry: "Recharger",
  },
  "es": {
    loading: "Cargando Baylee…",
    title: "Baylee necesita WebGPU",
    browser: "Este navegador no admite WebGPU.",
    insecure: "Abre la página con HTTPS o en localhost.",
    adapter: "No se encontró un adaptador gráfico compatible.",
    which: "Usa un navegador actualizado con la aceleración de hardware activada.",
    startup: "No se pudo iniciar Baylee",
    load: "Comprueba la conexión e inténtalo de nuevo.",
    render: "Se detuvo el renderizado. Recarga la página para reiniciar el cliente.",
    retry: "Recargar",
  },
  "it": {
    loading: "Caricamento di Baylee…",
    title: "Baylee richiede WebGPU",
    browser: "Questo browser non supporta WebGPU.",
    insecure: "Apri la pagina tramite HTTPS o su localhost.",
    adapter: "Nessuna scheda grafica compatibile trovata.",
    which: "Usa un browser aggiornato con l’accelerazione hardware attiva.",
    startup: "Impossibile avviare Baylee",
    load: "Controlla la connessione e riprova.",
    render: "Il rendering si è interrotto. Ricarica la pagina per riavviare il client.",
    retry: "Ricarica",
  },
  "pt-BR": {
    loading: "Carregando Baylee…",
    title: "Baylee requer WebGPU",
    browser: "Este navegador não oferece suporte a WebGPU.",
    insecure: "Abra a página via HTTPS ou em localhost.",
    adapter: "Nenhum adaptador gráfico compatível encontrado.",
    which: "Use um navegador atualizado com a aceleração de hardware ativada.",
    startup: "Não foi possível iniciar Baylee",
    load: "Verifique sua conexão e tente de novo.",
    render: "A renderização parou. Recarregue a página para reiniciar o cliente.",
    retry: "Recarregar",
  },
  "ru": {
    loading: "Загрузка Baylee…",
    title: "Для Baylee нужен WebGPU",
    browser: "Этот браузер не поддерживает WebGPU.",
    insecure: "Откройте страницу по HTTPS или на localhost.",
    adapter: "Подходящий графический адаптер не найден.",
    which: "Обновите браузер и включите аппаратное ускорение.",
    startup: "Не удалось запустить Baylee",
    load: "Проверьте подключение и повторите попытку.",
    render: "Отрисовка остановлена. Обновите страницу для перезапуска клиента.",
    retry: "Обновить страницу",
  },
  "ja": {
    loading: "Baylee を読み込み中…",
    title: "Baylee には WebGPU が必要です",
    browser: "このブラウザーは WebGPU に対応していません。",
    insecure: "HTTPS または localhost で開いてください。",
    adapter: "対応するグラフィックアダプターが見つかりません。",
    which: "最新のブラウザーでハードウェアアクセラレーションを有効にしてください。",
    startup: "Baylee を起動できません",
    load: "接続を確認して、もう一度お試しください。",
    render: "描画が停止しました。ページを再読み込みして再起動してください。",
    retry: "再読み込み",
  },
  "ko": {
    loading: "Baylee 불러오는 중…",
    title: "Baylee에는 WebGPU가 필요합니다",
    browser: "이 브라우저는 WebGPU를 지원하지 않습니다.",
    insecure: "HTTPS 또는 localhost로 페이지를 여세요.",
    adapter: "호환되는 그래픽 어댑터를 찾을 수 없습니다.",
    which: "최신 브라우저에서 하드웨어 가속을 켜세요.",
    startup: "Baylee를 시작할 수 없습니다",
    load: "연결을 확인하고 다시 시도하세요.",
    render: "렌더링이 중단되었습니다. 페이지를 새로고침해 클라이언트를 다시 시작하세요.",
    retry: "새로고침",
  },
  "zh-Hans": {
    loading: "正在加载 Baylee…",
    title: "Baylee 需要 WebGPU",
    browser: "此浏览器不支持 WebGPU。",
    insecure: "请使用 HTTPS 或 localhost 打开页面。",
    adapter: "未找到兼容的图形适配器。",
    which: "请使用新版浏览器并启用硬件加速。",
    startup: "无法启动 Baylee",
    load: "请检查网络连接后重试。",
    render: "渲染已停止。请刷新页面以重启客户端。",
    retry: "刷新",
  },
  "zh-Hant": {
    loading: "正在載入 Baylee…",
    title: "Baylee 需要 WebGPU",
    browser: "此瀏覽器不支援 WebGPU。",
    insecure: "請使用 HTTPS 或 localhost 開啟頁面。",
    adapter: "找不到相容的顯示卡。",
    which: "請使用最新版瀏覽器並啟用硬體加速。",
    startup: "無法啟動 Baylee",
    load: "請檢查網路連線後再試。",
    render: "畫面算繪已停止。請重新載入頁面以重新啟動用戶端。",
    retry: "重新載入",
  },
};
function browserLanguage() {
  for (const tag of navigator.languages || [navigator.language]) {
    const [base, region] = tag.toLowerCase().split(/[-_]/);
    if (base === "pt") return "pt-BR";
    if (base === "zh") return ["tw", "mo", "hk", "hant"].includes(region) ? "zh-Hant" : "zh-Hans";
    if (Object.hasOwn(WORDS, base)) return base;
  }
  return "en";
}

document.documentElement.lang = browserLanguage();
const words = WORDS[document.documentElement.lang];
const loading = document.createElement("div");
loading.id = "baylee-loading";
loading.setAttribute("role", "status");
loading.textContent = words.loading;
document.body.append(loading);

function explain(reason) {
  loading.remove();
  if (document.getElementById("baylee-unsupported")) return;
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
  // Bevy starts asynchronously. A trap in a later startup frame falls
  // outside the import's try/catch. Only handle wasm traps here, never
  // unrelated script errors or the mechanism winit uses to yield.
  const trapped = event => {
    if ((event.error ?? event.reason) instanceof WebAssembly.RuntimeError) explain("load");
  };
  window.addEventListener("error", trapped);
  window.addEventListener("unhandledrejection", trapped);
  window.addEventListener("baylee-ready", () => {
    window.removeEventListener("error", trapped);
    window.removeEventListener("unhandledrejection", trapped);
    loading.remove();
  }, { once: true });
  window.addEventListener("baylee-render-failed", () => explain("render"), { once: true });
  try {
    const bindings = await import(tag.dataset.js);
    // The Trunk hook keeps the digest on this tag. An older page may
    // still reference this boot.js while carrying it on a preload.
    const url = new URL(tag.dataset.wasm, document.baseURI);
    const integrity = tag.dataset.integrity ??
      [...document.querySelectorAll('link[rel="preload"][as="fetch"]')]
        .find(link => link.href === url.href)?.integrity;
    if (!/^sha384-[A-Za-z0-9+/]{64}$/.test(integrity)) throw new Error("Missing wasm integrity");
    const request = new Request(url, { integrity, mode: "same-origin" });
    const wasm = await bindings.default({ module_or_path: request });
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
