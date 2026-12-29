// Starts the account's program in its worker. Everything it does is in the module.
import init, { serve } from "./baylee_account_worker.js";
// What the page says before the module is there to hear it.
const early = [];
onmessage = event => early.push(event.data);
await init();
serve(early);
