// Runs the browser test and hands its server what came of it.
import init, { Trial } from "./trial.js";
const post = (path, body) => fetch(path, { method: "POST", body });
const store = (step) => new Promise((done, failed) => {
  const worker = new Worker(`store.js?${step}`, { type: "module" });
  worker.onmessage = ({ data }) => { worker.terminate(); done(data); };
  worker.onerror = ({ message }) => failed(new Error(`store: ${message}`));
});
// The script that ships must start the same program; the live Central is not asked.
const listens = () => new Promise((done) => {
  const worker = new Worker("start.js", { type: "module" });
  worker.onmessage = ({ data }) => { worker.terminate(); done(data === "ready"); };
  worker.onerror = () => done(false);
});
let said = {};
try {
  if (sessionStorage.said) {
    said = { ...JSON.parse(sessionStorage.said), after: await store("look") };
    await post("/said", JSON.stringify(said));
  } else {
    const wasm = await init();
    said.listens = await listens();
    const trial = new Trial("start-trial.js" + location.search);
    said.who = await trial.sign_in();
    await post("/signed-in");
    Object.assign(said, JSON.parse(await trial.answers()));
    await post("/memory", wasm.memory.buffer.slice(0));
    const worker = new BroadcastChannel("memory");
    await new Promise((shown) => { worker.onmessage = shown; worker.postMessage("show"); });
    trial.sign_out();
    for (let i = 0; i < 100 && trial.lives(); i++) await new Promise((go) => setTimeout(go, 50));
    said.lives = trial.lives();
    said.kept = await store("keep");
    sessionStorage.said = JSON.stringify(said);
    location.reload();
  }
} catch (why) {
  await post("/said", JSON.stringify({ ...said, error: String(why) }));
}
