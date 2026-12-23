// What a page's frames cost, for `cargo tools web drive` and `measure`: put
// into the page before its own scripts, never part of the client.
(() => {
  // When a picture was drawn, and the main thread's time for it: every task
  // since the last one, whether it ran as an animation frame or as a timer.
  const drawn = [];
  const tasks = [];
  const work = [];
  window.__watch = { drawn, tasks, work, refresh: [], film: 0 };
  let busy = 0;
  const keep = (list, entry) => {
    list.push(entry);
    if (list.length > 36000) list.splice(0, 18000);
  };
  const timed = callback => (...args) => {
    const began = performance.now();
    try {
      return callback(...args);
    } finally {
      busy += performance.now() - began;
    }
  };
  const next = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = callback => next(timed(callback));
  // The display's own beat, whatever the client makes of it.
  const beat = at => {
    keep(window.__watch.refresh, at);
    next(beat);
  };
  next(beat);
  if (window.scheduler?.postTask) {
    const post = scheduler.postTask.bind(scheduler);
    scheduler.postTask = (callback, options) => post(timed(callback), options);
  }
  try {
    new PerformanceObserver(list => {
      for (const task of list.getEntries()) tasks.push([task.startTime, task.duration]);
    }).observe({ type: "longtask", buffered: true });
  } catch {
    // Not every browser reports its long tasks.
  }
  // The client's own memory, for its size.
  for (const way of ["instantiate", "instantiateStreaming"]) {
    const make = WebAssembly[way].bind(WebAssembly);
    WebAssembly[way] = async (...args) => {
      const made = await make(...args);
      const memory = Object.values((made.instance ?? made).exports)
        .find(thing => thing instanceof WebAssembly.Memory);
      if (memory) window.__watch.memory = memory;
      return made;
    };
  }
  if (window.GPUCanvasContext) {
    const take = GPUCanvasContext.prototype.getCurrentTexture;
    let last = 0;
    GPUCanvasContext.prototype.getCurrentTexture = function (...args) {
      const now = performance.now();
      if (now - last > 1) {
        keep(drawn, [now, busy]);
        busy = 0;
        last = now;
      }
      return take.apply(this, args);
    };
  }
  // The pictures of a film the client draws.
  if (window.GPUDevice?.prototype.importExternalTexture) {
    const take = GPUDevice.prototype.importExternalTexture;
    GPUDevice.prototype.importExternalTexture = function (what) {
      // Its trial with four pixels is no film.
      if (what.source.displayWidth > 2) window.__watch.film += 1;
      return take.call(this, what);
    };
  }
  // How long the GPU takes over what a frame hands it.
  if (window.GPUQueue) {
    const submit = GPUQueue.prototype.submit;
    let waiting = 0;
    GPUQueue.prototype.submit = function (...args) {
      const done = submit.apply(this, args);
      if (waiting < 3) {
        waiting += 1;
        const began = performance.now();
        this.onSubmittedWorkDone().then(() => {
          waiting -= 1;
          keep(work, [began, performance.now() - began]);
        });
      }
      return done;
    };
  }
})();
