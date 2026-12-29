// Starts the account's program in its worker. Everything it does is in the module.
import init, { serve } from "./baylee_account_worker.js";
// What the page says before the module is there to hear it.
const early = [];
onmessage = event => early.push(event.data);
// `cargo dev web-staging` puts the digest in, and names by their content.
const program = new URL("./baylee_account_worker_bg.wasm", import.meta.url);
await init({ module_or_path: new Request(program, { integrity: "", mode: "same-origin" }) });
serve(early);
