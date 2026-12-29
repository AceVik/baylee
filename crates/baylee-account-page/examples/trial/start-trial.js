// `start.js` with a Central on this machine.
import init, { serve_at } from "./baylee_account_worker.js";
const wasm = await init();
const shown = new BroadcastChannel("memory");
shown.onmessage = async () => {
  await fetch("/worker-memory", { method: "POST", body: wasm.memory.buffer.slice(0) });
  shown.postMessage("shown");
};
serve_at(new URL(self.location).searchParams.get("central"));
