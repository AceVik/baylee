// The page's end of the spike: it names workers and waits for their answers.
const workers = {};
const waiting = new Map();
let next = 0;
window.begin = (name, script = "/account/worker.js", compiled) => new Promise(ready => {
  const worker = new Worker(script, { type: "module" });
  worker.frames = [];
  workers[name] = worker;
  if (compiled) worker.postMessage({ compiled });
  worker.onerror = event => ready({ error: event.message || "the worker did not load" });
  worker.onmessage = ({ data }) => {
    if (data.ready) ready(data);
    else if (data.frame) worker.frames.push(data);
    else { waiting.get(data.id)?.(data); waiting.delete(data.id); }
  };
});
window.ask = (name, what, ...args) => new Promise(done => {
  const id = ++next;
  waiting.set(id, done);
  workers[name].postMessage({ id, what, args });
});
window.frames_of = name => workers[name].frames;
window.end = name => { workers[name].terminate(); delete workers[name]; };
