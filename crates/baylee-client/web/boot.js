// Starts the browser client (#327). Trunk writes the tag that loads this file
// in place of `<link data-trunk rel="rust">` (`Trunk.toml`, `pattern_script`),
// with the hashed names of the wasm-bindgen module and the wasm on it. It is a
// file and not trunk's inline loader so that the page carries no inline
// script at all, and `scripts/server/play.caddy`'s Content-Security-Policy can
// say `script-src 'self'` (docs/client/browser.md §"Serving it at /play/").
import { speakPlainWgsl } from "./wgsl.js";

speakPlainWgsl();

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

// winit keeps every key the canvas hears from the browser. These stay the
// browser's: loading the page again, its full screen, its address bar and its
// tools. None of them means anything to the game. Cmd or Ctrl with +, - and 0
// does, the text size.
const command = event => (event.ctrlKey || event.metaKey) && !event.altKey;
const browsersOwn = event => ["F5", "F11", "F12"].includes(event.key) ||
  (command(event) && ["r", "l"].includes(event.key.toLowerCase()));
for (const way of ["keydown", "keyup"]) {
  window.addEventListener(way, event => {
    if (browsersOwn(event)) event.stopImmediatePropagation();
  }, true);
}

// A Mac's browser reports no key as let go while Cmd is held. The client would
// take S for held after Cmd+S and miss the next one, so letting go of Cmd lets
// go of them.
const heldWithCmd = new Map();
window.addEventListener("keydown", event => {
  if (event.metaKey && event.key !== "Meta") heldWithCmd.set(event.code, event);
}, true);
window.addEventListener("keyup", event => {
  heldWithCmd.delete(event.code);
  if (event.key !== "Meta") return;
  for (const key of heldWithCmd.values()) {
    key.target.dispatchEvent(new KeyboardEvent("keyup", key));
  }
  heldWithCmd.clear();
}, true);

// Pasting without a question. The client reads the clipboard when it hears Ctrl
// or Cmd+V, and a browser asks the player before it lets a page read. What it
// hands over with a paste of its own needs no question, so the key goes to the
// browser first and to the client once the text is there, or a moment later
// where no paste comes.
(() => {
  const clipboard = navigator.clipboard;
  if (!clipboard?.readText) return;
  const read = clipboard.readText.bind(clipboard);
  let key = null;
  let pasted = null;
  clipboard.readText = () => {
    const text = pasted;
    pasted = null;
    return text === null ? read() : Promise.resolve(text);
  };
  // The client's own field took the paste, and asks for it as for any other.
  window.addEventListener("baylee:paste", event => {
    pasted = event.detail;
    // A field that takes no paste leaves it for nobody.
    setTimeout(() => { if (pasted === event.detail) pasted = null; }, 500);
  });
  const hand = () => {
    const held = key;
    key = null;
    if (!held) return;
    held.target.dispatchEvent(new KeyboardEvent("keydown", held));
    held.target.dispatchEvent(new KeyboardEvent("keyup", held));
  };
  const onCanvas = event => event.target instanceof HTMLCanvasElement;
  window.addEventListener("keydown", event => {
    if (!event.isTrusted || !command(event) || event.code !== "KeyV" || !onCanvas(event)) return;
    event.stopImmediatePropagation();
    key = event;
    setTimeout(hand, 100);
  }, true);
  // Safari asks this first where the focus is in no field.
  window.addEventListener("beforepaste", event => { if (key) event.preventDefault(); });
  window.addEventListener("paste", event => {
    if (!key) return;
    pasted = event.clipboardData?.getData("text/plain") || null;
    event.preventDefault();
    hand();
  });
})();

// Baylee's own page, and no other, holds the account itself, in a worker
// (docs/central-login.md). A page that a gateway serves signs in at that
// gateway. The same files are live's page and staging's: which of the two it is,
// only the address says, and the game and the worker read it there as well.
const OWN_PAGES = ["https://play.baylee.app", "https://play-staging.home.baylee.app"];
const ownPage = OWN_PAGES.includes(location.origin);

// Baylee's own page is served with a policy that lets no string become a script
// (`require-trusted-types-for`, scripts/server/play-app.caddy). The two exceptions
// are its workers, by the names this page's own tag gives: the account's and the clock's.
window.trustedTypes?.createPolicy("default", {
  createScriptURL: address =>
    [tag.dataset.account, tag.dataset.clock].includes(address) ? address : null,
});

// Nothing in the address is kept, before anything else runs: not a code, and
// nothing a link brought. A developer's page keeps its query (`?gateway=`).
const brought = location.hash;
// A `baylee:` link that opened Baylee's own page (`#baylee://invite/…`) waits
// in this tab, across a sign-in on the website, until the game has followed it
// (`lobby/central/page.rs`). The game reads it as strictly as the desktop does.
const linked = ownPage && brought.startsWith("#baylee:");
if (linked) {
  try { sessionStorage.setItem("baylee.link", brought.slice(1, 513)); } catch { /* no storage: the link is lost */ }
}
(() => {
  const local = ["localhost", "127.0.0.1", "[::1]"].includes(location.hostname);
  if (brought || (location.search && !local)) {
    history.replaceState(null, "", location.pathname + (local ? location.search : ""));
  }
})();

// The way back from baylee.app to a gateway's page
// (docs/history/2026-12-30-proposals/browser-sign-in.md): the code is traded
// for the gateway's session, which is a cookie no script can read. The client
// asks for its bearer once it runs. Here and not in the client, because
// a code is good for a minute and the first download may take longer.
//
// A code counts only beside the state and the verifier this very tab put away
// when its player left (baylee_client_core::webpage), and those count once. A
// page opened from the history, or by somebody's link, has neither: such a code
// signs nobody in here, and is spent.
const PENDING = "baylee:sign-in";
const cameBack = (() => {
  if (ownPage) return null;
  const given = new URLSearchParams(brought.slice(1));
  const code = given.get("code");
  if (!code) return null;
  return redeem(code, given.get("state")).catch(() => "later");
})();

// The gateway asks baylee.app about a few codes a second. One that came at a
// full moment is told so (429), was not used, and is good for its minute.
async function toTheGateway(code, verifier, credentials) {
  let answer;
  for (const wait of [0, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4]) {
    if (wait) await new Promise(resolve => setTimeout(resolve, wait * 1000));
    answer = await fetch(new URL("/auth/browser/login", location.origin), {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ code, verifier }),
      credentials,
      cache: "no-store",
      redirect: "error",
      referrerPolicy: "no-referrer",
    });
    if (answer.status !== 429) break;
  }
  return answer;
}

// A code is gone with the first question that names it, whatever verifier comes
// beside it. So one this tab did not ask for goes to the gateway beside a
// verifier of nobody's, and without this browser's cookie. The gateway counts it
// as a bad code of this address, which is accepted: two of them in ten minutes
// cost the address its place at the front of a full second, and nothing else.
function spend(code) {
  const nobodys = Array.from(crypto.getRandomValues(new Uint8Array(32)), byte => byte.toString(16).padStart(2, "0")).join("");
  toTheGateway(code, nobodys, "omit").catch(() => {});
}

async function redeem(code, state) {
  let kept = null;
  try {
    const put = sessionStorage.getItem(PENDING);
    sessionStorage.removeItem(PENDING);
    kept = JSON.parse(put);
  } catch {
    // Storage is shut or held something else: there is no sign-in to finish.
  }
  const hex = /^[0-9a-f]{64}$/;
  if (!hex.test(code)) return "stale";
  if (!kept || state !== kept.state || Date.now() - kept.at > 600000) {
    spend(code);
    return "stale";
  }
  const answer = await toTheGateway(code, kept.verifier, "same-origin");
  if (answer.status === 204) {
    sessionStorage.setItem(PENDING + ":in", "1");
    return "in";
  }
  if (answer.status === 401 || answer.status === 400) return "stale";
  // An account the gateway turned away: its own words, which the client reads.
  if (answer.status === 403) return (await answer.text()) || "{}";
  return "later";
}

// One tab plays at a time: two would share one session and one table, and each
// would take both away from the other. The lock is the browser's and goes with
// the tab. Told to play here, a tab asks the one that plays to stop; that one
// loads its page again, finds the lock taken and says so. One that does not
// answer loses the lock.
const holdsTheTable = await (async () => {
  if (!navigator.locks) return true;
  const NAME = "baylee-play";
  const told = new BroadcastChannel(NAME);
  const take = options => new Promise(resolve => {
    let held = false;
    navigator.locks.request(NAME, options, lock => {
      held = Boolean(lock);
      resolve(held);
      return held ? new Promise(() => {}) : undefined;
    }).catch(() => held ? location.reload() : resolve(false));
  });
  const asked = sessionStorage.getItem(NAME);
  sessionStorage.removeItem(NAME);
  let mine;
  if (asked) {
    told.postMessage("stop");
    mine = await take({ signal: AbortSignal.timeout(3000) }) || await take({ steal: true });
  } else {
    // The page this very tab showed a moment ago lets go only once the browser
    // has cleared it away, which for a page of this size takes its time.
    mine = await take({ ifAvailable: true }) || await take({ signal: AbortSignal.timeout(2500) });
  }
  told.onmessage = () => { if (mine) location.reload(); };
  return mine;
})().catch(() => true);
// A page taken out of the browser's back cache has lost its lock and its
// sockets: it starts over.
addEventListener("pageshow", event => { if (event.persisted) location.reload(); });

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
    first: "The first visit downloads % MB. After that it starts at once.",
    title: "Baylee needs WebGPU",
    browser: "This browser doesn’t support WebGPU.",
    insecure: "Open the page over HTTPS or on localhost.",
    adapter: "No compatible graphics adapter was found.",
    which: "Use a current browser with hardware acceleration enabled.",
    startup: "Baylee could not start",
    load: "Check your connection and try again.",
    render: "Rendering stopped. Reload the page to restart the client.",
    retry: "Reload",
    elsewhere: "Baylee is open in another tab",
    onetab: "Only one tab can play at a time.",
    here: "Play here",
    heavy: "Baylee needs a lot of memory",
    memory: "If this page reloads by itself, this device doesn’t have enough for Baylee in the browser. Then it’s better to play on a computer.",
    anyway: "Start anyway",
  },
  "de": {
    loading: "Baylee wird geladen …",
    first: "Der erste Besuch lädt % MB. Danach geht es sofort los.",
    title: "Baylee braucht WebGPU",
    browser: "Dieser Browser unterstützt WebGPU nicht.",
    insecure: "Öffne die Seite über HTTPS oder auf localhost.",
    adapter: "Kein geeigneter Grafikadapter gefunden.",
    which: "Verwende einen aktuellen Browser mit aktivierter Hardwarebeschleunigung.",
    startup: "Baylee konnte nicht starten",
    load: "Prüfe deine Verbindung und versuche es erneut.",
    render: "Die Grafikausgabe wurde gestoppt. Lade die Seite neu, um den Client zu starten.",
    retry: "Neu laden",
    elsewhere: "Baylee ist in einem anderen Tab offen",
    onetab: "Es kann immer nur ein Tab spielen.",
    here: "Hier spielen",
    heavy: "Baylee braucht viel Arbeitsspeicher",
    memory: "Wenn diese Seite von selbst neu lädt, reicht der Speicher dieses Geräts nicht für Baylee im Browser. Dann spielst du besser am Computer.",
    anyway: "Trotzdem starten",
  },
  "fr": {
    loading: "Chargement de Baylee…",
    first: "La première visite télécharge % Mo. Ensuite, le jeu démarre aussitôt.",
    title: "Baylee nécessite WebGPU",
    browser: "Ce navigateur ne prend pas en charge WebGPU.",
    insecure: "Ouvrez la page en HTTPS ou sur localhost.",
    adapter: "Aucune carte graphique compatible détectée.",
    which: "Utilisez un navigateur récent et activez l’accélération matérielle.",
    startup: "Impossible de démarrer Baylee",
    load: "Vérifiez votre connexion et réessayez.",
    render: "Le rendu s’est arrêté. Rechargez la page pour relancer le client.",
    retry: "Recharger",
    elsewhere: "Baylee est ouvert dans un autre onglet",
    onetab: "Un seul onglet peut jouer à la fois.",
    here: "Jouer ici",
    heavy: "Baylee a besoin de beaucoup de mémoire",
    memory: "Si cette page se recharge toute seule, cet appareil n’en a pas assez pour Baylee dans le navigateur. Mieux vaut alors jouer sur un ordinateur.",
    anyway: "Démarrer quand même",
  },
  "es": {
    loading: "Cargando Baylee…",
    first: "La primera visita descarga % MB. Después, el juego arranca al momento.",
    title: "Baylee necesita WebGPU",
    browser: "Este navegador no admite WebGPU.",
    insecure: "Abre la página con HTTPS o en localhost.",
    adapter: "No se encontró un adaptador gráfico compatible.",
    which: "Usa un navegador actualizado con la aceleración de hardware activada.",
    startup: "No se pudo iniciar Baylee",
    load: "Comprueba la conexión e inténtalo de nuevo.",
    render: "Se detuvo el renderizado. Recarga la página para reiniciar el cliente.",
    retry: "Recargar",
    elsewhere: "Baylee está abierto en otra pestaña",
    onetab: "Solo una pestaña puede jugar a la vez.",
    here: "Jugar aquí",
    heavy: "Baylee necesita mucha memoria",
    memory: "Si esta página se recarga sola, este dispositivo no tiene suficiente para Baylee en el navegador. En ese caso, es mejor jugar en Windows, Linux o Mac.",
    anyway: "Iniciar de todos modos",
  },
  "it": {
    loading: "Caricamento di Baylee…",
    first: "La prima visita scarica % MB. Poi il gioco parte subito.",
    title: "Baylee richiede WebGPU",
    browser: "Questo browser non supporta WebGPU.",
    insecure: "Apri la pagina tramite HTTPS o su localhost.",
    adapter: "Nessuna scheda grafica compatibile trovata.",
    which: "Usa un browser aggiornato con l’accelerazione hardware attiva.",
    startup: "Impossibile avviare Baylee",
    load: "Controlla la connessione e riprova.",
    render: "Il rendering si è interrotto. Ricarica la pagina per riavviare il client.",
    retry: "Ricarica",
    elsewhere: "Baylee è aperto in un'altra scheda",
    onetab: "Può giocare una sola scheda alla volta.",
    here: "Gioca qui",
    heavy: "Baylee ha bisogno di molta memoria",
    memory: "Se questa pagina si ricarica da sola, questo dispositivo non ne ha abbastanza per Baylee nel browser. In quel caso è meglio giocare al computer.",
    anyway: "Avvia comunque",
  },
  "pt-BR": {
    loading: "Carregando Baylee…",
    first: "A primeira visita baixa % MB. Depois, o jogo começa na hora.",
    title: "Baylee requer WebGPU",
    browser: "Este navegador não oferece suporte a WebGPU.",
    insecure: "Abra a página via HTTPS ou em localhost.",
    adapter: "Nenhum adaptador gráfico compatível encontrado.",
    which: "Use um navegador atualizado com a aceleração de hardware ativada.",
    startup: "Não foi possível iniciar Baylee",
    load: "Verifique sua conexão e tente de novo.",
    render: "A renderização parou. Recarregue a página para reiniciar o cliente.",
    retry: "Recarregar",
    elsewhere: "O Baylee está aberto em outra aba",
    onetab: "Só uma aba pode jogar por vez.",
    here: "Jogar aqui",
    heavy: "O Baylee precisa de muita memória",
    memory: "Se esta página recarregar sozinha, este aparelho não tem o suficiente para o Baylee no navegador. Nesse caso, é melhor jogar no computador.",
    anyway: "Iniciar mesmo assim",
  },
  "ru": {
    loading: "Загрузка Baylee…",
    first: "При первом посещении загружается % МБ. Потом игра запускается сразу.",
    title: "Для Baylee нужен WebGPU",
    browser: "Этот браузер не поддерживает WebGPU.",
    insecure: "Откройте страницу по HTTPS или на localhost.",
    adapter: "Подходящий графический адаптер не найден.",
    which: "Обновите браузер и включите аппаратное ускорение.",
    startup: "Не удалось запустить Baylee",
    load: "Проверьте подключение и повторите попытку.",
    render: "Отрисовка остановлена. Обновите страницу для перезапуска клиента.",
    retry: "Обновить страницу",
    elsewhere: "Baylee открыт в другой вкладке",
    onetab: "Играть можно только в одной вкладке.",
    here: "Играть здесь",
    heavy: "Baylee нужно много памяти",
    memory: "Если эта страница перезагружается сама, этому устройству не хватает памяти для Baylee в браузере. Тогда лучше играть на компьютере.",
    anyway: "Всё равно запустить",
  },
  "ja": {
    loading: "Baylee を読み込み中…",
    first: "初回は % MB をダウンロードします。次回からはすぐに始まります。",
    title: "Baylee には WebGPU が必要です",
    browser: "このブラウザーは WebGPU に対応していません。",
    insecure: "HTTPS または localhost で開いてください。",
    adapter: "対応するグラフィックアダプターが見つかりません。",
    which: "最新のブラウザーでハードウェアアクセラレーションを有効にしてください。",
    startup: "Baylee を起動できません",
    load: "接続を確認して、もう一度お試しください。",
    render: "描画が停止しました。ページを再読み込みして再起動してください。",
    retry: "再読み込み",
    elsewhere: "Baylee は別のタブで開いています",
    onetab: "同時にプレイできるタブは 1 つだけです。",
    here: "ここでプレイ",
    heavy: "Baylee は多くのメモリを使います",
    memory: "このページがひとりでに再読み込みされるときは、ブラウザで Baylee を動かすためのメモリがこの端末では足りていません。その場合はパソコンでのプレイをおすすめします。",
    anyway: "それでも始める",
  },
  "ko": {
    loading: "Baylee 불러오는 중…",
    first: "처음 방문할 때 %MB를 내려받습니다. 다음부터는 바로 시작됩니다.",
    title: "Baylee에는 WebGPU가 필요합니다",
    browser: "이 브라우저는 WebGPU를 지원하지 않습니다.",
    insecure: "HTTPS 또는 localhost로 페이지를 여세요.",
    adapter: "호환되는 그래픽 어댑터를 찾을 수 없습니다.",
    which: "최신 브라우저에서 하드웨어 가속을 켜세요.",
    startup: "Baylee를 시작할 수 없습니다",
    load: "연결을 확인하고 다시 시도하세요.",
    render: "렌더링이 중단되었습니다. 페이지를 새로고침해 클라이언트를 다시 시작하세요.",
    retry: "새로고침",
    elsewhere: "Baylee가 다른 탭에서 열려 있습니다",
    onetab: "한 번에 한 탭에서만 플레이할 수 있습니다.",
    here: "여기서 플레이",
    heavy: "Baylee는 메모리를 많이 사용합니다",
    memory: "이 페이지가 저절로 새로고침된다면 브라우저에서 Baylee를 실행하기에는 이 기기의 메모리가 부족한 것입니다. 그럴 때는 컴퓨터에서 플레이하는 편이 좋습니다.",
    anyway: "그래도 시작",
  },
  "zh-Hans": {
    loading: "正在加载 Baylee…",
    first: "首次访问需要下载 % MB，之后会立即启动。",
    title: "Baylee 需要 WebGPU",
    browser: "此浏览器不支持 WebGPU。",
    insecure: "请使用 HTTPS 或 localhost 打开页面。",
    adapter: "未找到兼容的图形适配器。",
    which: "请使用新版浏览器并启用硬件加速。",
    startup: "无法启动 Baylee",
    load: "请检查网络连接后重试。",
    render: "渲染已停止。请刷新页面以重启客户端。",
    retry: "刷新",
    elsewhere: "Baylee 已在另一个标签页中打开",
    onetab: "同一时间只能在一个标签页中游戏。",
    here: "在此游戏",
    heavy: "Baylee 需要大量内存",
    memory: "如果此页面自行重新加载，说明这台设备的内存不足以在浏览器中运行 Baylee。这时最好改用电脑。",
    anyway: "仍要启动",
  },
  "zh-Hant": {
    loading: "正在載入 Baylee…",
    first: "首次造訪需要下載 % MB，之後會立即啟動。",
    title: "Baylee 需要 WebGPU",
    browser: "此瀏覽器不支援 WebGPU。",
    insecure: "請使用 HTTPS 或 localhost 開啟頁面。",
    adapter: "找不到相容的顯示卡。",
    which: "請使用最新版瀏覽器並啟用硬體加速。",
    startup: "無法啟動 Baylee",
    load: "請檢查網路連線後再試。",
    render: "畫面算繪已停止。請重新載入頁面以重新啟動用戶端。",
    retry: "重新載入",
    elsewhere: "Baylee 已在另一個分頁中開啟",
    onetab: "同一時間只能在一個分頁中遊戲。",
    here: "在此遊戲",
    heavy: "Baylee 需要大量記憶體",
    memory: "如果此頁面自行重新載入，表示這台裝置的記憶體不足以在瀏覽器中執行 Baylee。這時最好改用電腦。",
    anyway: "仍要啟動",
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
// How long a first visit takes is the line's, and the line's alone: said once
// the wait is longer than a start out of the cache.
const megabytes = document.querySelector("script[data-wasm]").dataset.megabytes;
setTimeout(() => {
  if (!megabytes) return;
  const size = document.createElement("small");
  size.textContent = words.first.replaceAll("%", megabytes);
  loading.append(size);
}, 2500);

// A page of words with one button, in the place of the game.
function say(reason, heading, lines, label, press) {
  const box = document.createElement("main");
  box.id = "baylee-unsupported";
  box.dataset.reason = reason;
  const title = document.createElement("h1");
  title.textContent = heading;
  box.append(title);
  for (const line of lines) {
    const p = document.createElement("p");
    p.textContent = line;
    box.append(p);
  }
  const button = document.createElement("button");
  button.textContent = label;
  button.addEventListener("click", () => press(box));
  box.append(button);
  box.setAttribute("role", "alert");
  document.body.append(box);
  button.focus();
}

function explain(reason) {
  loading.remove();
  if (document.getElementById("baylee-unsupported")) return;
  const supported = reason === "load" || reason === "render" || reason === "onetab";
  say(
    reason,
    reason === "render" ? "Baylee" : reason === "onetab" ? words.elsewhere
      : supported ? words.startup : words.title,
    supported ? [words[reason]] : [words[reason], words.which],
    reason === "onetab" ? words.here : words.retry,
    () => {
      if (reason === "onetab") sessionStorage.setItem("baylee-play", "here");
      location.reload();
    },
  );
}

// A phone or a tablet may lack the memory the game takes. Its browser then
// throws the page away and loads it again, as often as it dies. So its player
// is told first, and nothing is downloaded before the tap. A device that has
// drawn the game once has the file and goes straight in, unless this tab's page
// went without being left: then it died, and the player reads why.
const DRAWN = "baylee:drawn";
const PLAYING = "baylee:playing";
// The test the client makes (`shellkit::size::touch_first`).
const touchFirst = matchMedia("(pointer: coarse)").matches;
async function enoughMemory() {
  let drawn = false;
  let died = false;
  try {
    drawn = localStorage.getItem(DRAWN) === "1";
    died = Boolean(sessionStorage.getItem(PLAYING));
    sessionStorage.removeItem(PLAYING);
    addEventListener("baylee-ready", () => {
      localStorage.setItem(DRAWN, "1");
      sessionStorage.setItem(PLAYING, "1");
      addEventListener("pagehide", () => sessionStorage.removeItem(PLAYING));
    }, { once: true });
  } catch {
    // Storage is shut: every visit is the first.
  }
  if (drawn && !died) return;
  loading.remove();
  const lines = [words.memory];
  if (megabytes && !drawn) lines.push(words.first.replaceAll("%", megabytes));
  await new Promise(resolve => say("memory", words.heavy, lines, words.anyway, box => {
    box.remove();
    document.body.append(loading);
    resolve();
  }));
}

// Starts the account's worker and hands it the address as the page was opened.
// The game takes it over with what it said until then, a `null` for a failure.
async function startAccount(fragment) {
  const script = tag.dataset.account;
  const heard = [];
  // A worker takes no digest, so its script is fetched with its own first. The
  // browser then has it, under this name for good.
  await fetch(script, { integrity: tag.dataset.accountIntegrity, mode: "same-origin" });
  const worker = new Worker(script, { type: "module" });
  worker.onmessage = event => heard.push(event.data);
  worker.onerror = worker.onmessageerror = () => heard.push(null);
  worker.postMessage(fragment);
  return { worker, heard, script };
}

// The game takes a step with every frame, and a hidden page has none. Another
// player would wait for one who has long said to skip the turn, and Baylee
// Central would take the seat at a ranked game for empty. So a hidden page
// steps by a clock. A worker keeps it: the page's own may beat once a minute.
async function playOnWhileHidden() {
  // The frames the game asks for and has not got. While the page is hidden the
  // browser gives none of them, and the clock gives them in its place.
  const frame = requestAnimationFrame.bind(window), noFrame = cancelAnimationFrame.bind(window);
  const asked = new Map();
  window.requestAnimationFrame = step => {
    const id = frame(now => { asked.delete(id); step(now); });
    asked.set(id, step);
    return id;
  };
  window.cancelAnimationFrame = id => { asked.delete(id); noFrame(id); };
  // Its digest first and a name for good, as the account's.
  const script = tag.dataset.clock;
  if (!script) return; // `cargo dev web-staging` did not lay out this build
  await fetch(script, { integrity: tag.dataset.clockIntegrity, mode: "same-origin" });
  const clock = new Worker(script);
  clock.onmessage = () => {
    if (!document.hidden) return;
    for (const [id, step] of [...asked]) {
      if (!asked.delete(id)) continue; // called off by the one before
      noFrame(id);
      step(performance.now());
    }
  };
  const tell = () => clock.postMessage(document.hidden);
  document.addEventListener("visibilitychange", tell);
  tell();
}

const tag = document.querySelector("script[data-wasm]");
const reason = await missingWebGpu() || (holdsTheTable ? null : "onetab");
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
  // The account is there before the game is loaded: what the website sent the
  // browser back with is good for a minute.
  const account = ownPage ? startAccount(linked ? "" : brought) : null;
  account?.catch(() => {}); // said below, where the game waits for it
  playOnWhileHidden().catch(() => {}); // a page that rests while hidden still plays
  if (touchFirst) await enoughMemory();
  // The session is there before the client asks for it.
  const signedIn = await cameBack;
  if (signedIn) window.bayleeSignIn = signedIn;
  try {
    if (account) window.bayleeAccount = await account;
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
