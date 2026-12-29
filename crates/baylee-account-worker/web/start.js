// Starts the account's program in its worker. Everything it does is in the module.
import init, { serve } from "./baylee_account_worker.js";
await init();
serve();
