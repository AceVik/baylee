// The second instance of the client's module: the compiled module comes from
// the page, so nothing is loaded or compiled twice.
let glue, wasm, probe;
const memory = () => wasm.memory.buffer.byteLength;
const does = {
  // Its memory alone, with imports that do nothing and nothing started.
  async bare() {
    const imports = {};
    for (const { module, name, kind } of WebAssembly.Module.imports(self.compiled)) {
      if (kind !== "function") throw new Error(`${module}.${name} is a ${kind}`);
      (imports[module] ??= {})[name] = () => 0;
    }
    wasm = (await WebAssembly.instantiate(self.compiled, imports)).exports;
  },
  async full(script) {
    glue = await import(script);
    wasm = await glue.default({ module_or_path: self.compiled });
  },
  deal(seed, search) { probe?.free(); probe = glue.HostProbe.deal(seed, search); return !!probe; },
  // Plays until the game is over, or for `limit` ms; the slowest steps last.
  play(limit) {
    const steps = [], until = performance.now() + limit;
    let going = true;
    while (going && performance.now() < until) {
      const at = performance.now();
      going = probe.step();
      steps.push(performance.now() - at);
    }
    steps.sort((a, b) => a - b);
    const at = share => Math.round(steps[Math.floor((steps.length - 1) * share)] * 100) / 100;
    return { over: probe.over(), turn: probe.turn(), steps: steps.length, "ms in all": Math.round(steps.reduce((a, b) => a + b, 0)),
      median: at(0.5), p95: at(0.95), p99: at(0.99), max: at(1), "asked searched walled": [...probe.searched()],
      hash: probe.hash(), record: probe.record_bytes() };
  },
};
onmessage = async ({ data: { id, what, args, compiled } }) => {
  if (compiled) { self.compiled = compiled; return postMessage({ ready: true }); }
  const at = performance.now();
  let said, error;
  try { said = await does[what](...args); } catch (why) { error = String(why.stack ?? why); }
  postMessage({ id, said, error, took: Math.round(performance.now() - at), memory: wasm && memory() });
};
