// Starts the account's program in its worker. Everything it does is in the module.
// What the page says before the module is there to hear it.
const early = [];
onmessage = event => early.push(event.data);
// `cargo dev web-staging` names both by their content and puts their digests in.
// An import takes none in a worker, so the module is fetched with its digest
// first; the browser then has it, under that name for good.
const module = new URL("./baylee_account_worker.js", import.meta.url);
await fetch(module, { integrity: "", mode: "same-origin" });
const { default: init, serve } = await import(module);
const program = new URL("./baylee_account_worker_bg.wasm", import.meta.url);
await init({ module_or_path: new Request(program, { integrity: "", mode: "same-origin" }) });
serve(early);
