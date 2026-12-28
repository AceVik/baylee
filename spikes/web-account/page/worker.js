// The account worker: it answers one question after another, as the desktop's
// `central-account` thread does.
import init, * as account from "./pkg/account_worker.js";
const sent = [];
const send = XMLHttpRequest.prototype.send;
XMLHttpRequest.prototype.send = function (body) {
  const at = performance.now();
  try { return send.call(this, body); }
  finally { sent.push([this.status, Math.round((performance.now() - at) * 10) / 10, body?.length ?? 0]); }
};
let signed, socket, claim;
const does = {
  login(...args) { signed = new account.Signed(...args); },
  claim(...args) { claim = new account.Claim(...args); return claim.code(); },
  redeem() { if (!claim.approved()) throw new Error("not approved"); signed = claim.redeem(); },
  socket(url, token) {
    socket = new WebSocket(url, ["baylee.v1", "bearer." + (token ?? signed.token())]);
    socket.onmessage = ({ data }) => postMessage({ frame: data, at: Date.now() });
    socket.onclose = ({ code }) => postMessage({ frame: "closed " + code, at: Date.now() });
  },
  // Stops the worker for `ms`, by the wait the account code uses.
  stop(ms) { Atomics.wait(new Int32Array(new WebAssembly.Memory({ initial: 1, maximum: 1, shared: true }).buffer), 0, 0, ms); },
  shared() { return { isolated: self.crossOriginIsolated, named: typeof SharedArrayBuffer, suspending: typeof WebAssembly.Suspending }; },
  // One blocking request, to see what it may do.
  blocking(method, url, body, timeout) {
    const asked = new XMLHttpRequest();
    asked.open(method, url, false);
    asked.responseType = "arraybuffer";
    if (timeout) asked.timeout = timeout;
    asked.setRequestHeader("Authorization", "Bearer made-up");
    asked.setRequestHeader("Content-Type", "application/json");
    asked.send(body);
    return [asked.status, asked.responseURL];
  },
  async reach(url) { return (await fetch(url, { method: "POST", body: "x" })).status; },
};
const wasm = await init();
onmessage = async ({ data: { id, what, args } }) => {
  sent.length = 0;
  const from = Date.now(), at = performance.now();
  let said, error;
  try {
    const call = does[what] ?? (signed && signed[what] ? signed[what].bind(signed) : account[what]);
    said = await call(...args);
  } catch (why) { error = String(why); }
  postMessage({ id, said, error, took: Math.round((performance.now() - at) * 10) / 10, sent: [...sent],
    memory: wasm.memory.buffer.byteLength, from, at: Date.now() });
};
postMessage({ ready: true, memory: wasm.memory.buffer.byteLength, took: performance.now() });
