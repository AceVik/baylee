# M2 with "start fast, stream the rest" (spec: the owner's stream-data plan, 12 Dec). A thin layer over m2_kernel.py (itself over the kit's
# h2-kernel.py, verified by sha256): the same trainer, flags, fit loop (resume, retries) and stop points, but the data is not one 2.4 GB tar
# that must be unpacked before the first step. It is the packed stream <Drive>/h2/m2/stream/ (`cargo tools stream-pack`: common.tar, val.tar,
# train-000.tar = starter, train-001.tar ... of ~256 MB, manifest.json with sha256), and the order is:
#   1. a GPU keepalive on Colab's own python, before anything is installed (Colab reclaims GPU runtimes whose GPU idles at the start);
#   2. the fetcher copies manifest, common, val and starter to local disk in parallel (rclone copyto straight from Drive, not over FUSE), while
#      the venv, trainer and binaries are set up;
#   3. the trainer starts (`--stream-manifest`) on the starter shard;
#   4. a background fetcher copies the other shards in order, each checked against its sha256 and renamed into place atomically; the trainer
#      waits (with a keepalive kernel) for a shard that is not there yet.
# Everything it writes goes to <Drive>/h2/m2/stream/run*/ (status, fit, report); M2's own folders are never touched.
# Run (RCLONE_CONFIG_COLAB_* set; first `rclone copyto colab:h2/m2/stream/m2_stream_kernel.py /content/m2_stream_kernel.py`, then):
#   exec(open("/content/m2_stream_kernel.py").read()); launch("stream-fit")     (with a mounted Drive instead: H2_DRIVE and the kernel from there)
# Dry runs: H2_DRIVE, H2_WORK, H2_PY, H2_TEST (json: max_steps, batch_size, unroll, checkpoint_every, precision, no_push, cpu, extra [flags]), STREAM_SRC, STREAM_RUN.
import os, sys, json, time, hashlib, subprocess, threading

# No FUSE mount anywhere (runtimes died during rclone mounts): with RCLONE_CONFIG_COLAB_* set, "Drive" is a local staging folder that only
# `rclone copy`/`copyto` fill (the few kit files this fit needs) and empty (results, checkpoints).
_LOCAL = bool(os.environ.get("RCLONE_CONFIG_COLAB_TYPE")) and (not os.environ.get("H2_DRIVE") or os.environ.get("STREAM_LOCAL_DRIVE") == "1")
if _LOCAL: os.environ["H2_DRIVE"] = "/content/drive-local"; os.environ["STREAM_LOCAL_DRIVE"] = "1"
_DRV0 = os.environ.get("H2_DRIVE", "/content/drive/MyDrive/Baylee/AI")
_T0 = time.time()
_WORK0 = os.environ.get("H2_WORK", "/content")
_STATE0 = f"{_WORK0}/.h2"

def _event(name, **kv):
    os.makedirs(_WORK0, exist_ok=True)
    line = dict(t=round(time.time() - _T0, 1), utc=time.strftime("%H:%M:%S", time.gmtime()), event=name, **kv)
    with open(f"{_WORK0}/stream-events.jsonl", "a") as f: f.write(json.dumps(line) + "\n")
    print("[stream-kernel]", json.dumps(line), flush=True)

def early_keepalive():
    """Step 1: a small matmul every second on Colab's own python (torch is there at once), so the GPU is never idle while the venv installs."""
    os.makedirs(_STATE0, exist_ok=True)
    pid = f"{_STATE0}/ka.pid"
    if os.path.exists(pid) and os.path.exists(f"/proc/{open(pid).read().strip()}"): return
    if os.environ.get("H2_TEST") and json.loads(os.environ["H2_TEST"]).get("cpu"): return
    # A visible load, not a heartbeat: ~70 % utilisation (a 1 matmul/s loop reads as 0 % in nvidia-smi and the runtimes died anyway).
    code = ("import os,time,torch\nif not torch.cuda.is_available(): raise SystemExit(0)\nx=torch.randn(4096,4096,device='cuda',dtype=torch.half)\n"
            "open('/tmp/ka.first','w').write(str(time.time()))\n"
            "while not os.path.exists('/content/KEEPALIVE-STOP'):\n for _ in range(8): x=(x@x).clamp(-1,1)\n torch.cuda.synchronize(); time.sleep(0.05)")
    p = subprocess.Popen([sys.executable, "-c", code], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    open(pid, "w").write(str(p.pid)); _event("keepalive_started", pid=p.pid)

early_keepalive()

def heartbeat(tag=None, every=15):
    """A runtime that dies leaves nothing behind: every few seconds its state (time, memory, load, events, log tails) is copied to Drive (rclone copyto, no FUSE)."""
    if not os.environ.get("RCLONE_CONFIG_COLAB_TYPE"): return
    tag = tag or os.environ.get("STREAM_RUN", "run")
    def loop():
        while True:
            try:
                mem = [l for l in open("/proc/meminfo") if l.split(":")[0] in ("MemTotal", "MemAvailable")]
                tail = lambda p, n=2000: open(p, errors="replace").read()[-n:] if os.path.exists(p) else ""
                body = "\n".join([time.strftime("%H:%M:%S UTC", time.gmtime()), "up_s=%d" % (time.time() - _T0), open("/proc/loadavg").read().strip(), *[m.strip() for m in mem],
                                   subprocess.run("pgrep -fc rclone; nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader; df -h /content | tail -1", shell=True, capture_output=True, text=True).stdout.strip(),
                                   "--- events", tail(f"{_WORK0}/stream-events.jsonl", 1500), "--- kernel", tail("/content/run-log/kernel.log"), "--- fetch-start", tail(f"{_WORK0}/fetch-start.log", 600),
                                   "--- fetch-rest", tail(f"{_WORK0}/fetch-rest.log", 600), "--- fit", tail(f"{_WORK0}/h2-fit-stream/fit.log", 1200)])
                open("/content/.hb.txt", "w").write(body)
                subprocess.run(["rclone", "copyto", "/content/.hb.txt", f"colab:h2/m2/stream/heartbeat-{tag}.txt"], capture_output=True, timeout=60)
            except Exception: pass
            time.sleep(every)
    threading.Thread(target=loop, daemon=True).start()

heartbeat()

def stage_drive():
    """rclone copy of what the kernels read from Drive: the kit's kernel, manifest, requirements, trainer, native tools, start net; M2's kernel, shas, overlay."""
    if not _LOCAL or os.path.exists(f"{_DRV0}/h2/m2/m2-kernel.py"): return
    t = time.time()
    for src, dst, inc in (("colab:h2/kit", f"{_DRV0}/h2/kit", ["h2-kernel.py", "kit.sha256", "baylee-venv.requirements.txt", "trainer-*", "bin-ops-*", "terra11-main/*"]),
                          ("colab:h2/m2", f"{_DRV0}/h2/m2", ["m2-kernel.py", "m2.sha256", "overlay.tar"])):
        cmd = ["rclone", "copy", src, dst, "--transfers", "8", "--multi-thread-streams", "8"] + (["--bwlimit", os.environ["STREAM_BWLIMIT"]] if os.environ.get("STREAM_BWLIMIT") else []) + [a for i in inc for a in ("--include", i)]
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode: raise RuntimeError("staging " + src + ": " + r.stderr[-300:])
    _event("drive_staged", seconds=round(time.time() - t))

stage_drive()
_m2 = open(f"{_DRV0}/h2/m2/m2-kernel.py").read()
exec(compile(_m2.split('\nif __name__ == "__main__"')[0], "m2-kernel.py", "exec"), globals())   # the M2 kernel (and through it the H2 kernel), without its entry

STREAM_DIR = f"{M2_DIR}/stream"
STREAM_SRC = E.get("STREAM_SRC") or ("colab:h2/m2/stream" if _LOCAL else STREAM_DIR)   # rclone path or plain directory
REMOTE_RUN = f"colab:h2/m2/stream/{E.get('STREAM_RUN', 'run')}"
STREAM_LOCAL = f"{WORK}/stream"
H2 = f"{STREAM_DIR}/{E.get('STREAM_RUN', 'run')}"        # status, fit/, report: only inside stream/
FIT_LOCAL = f"{WORK}/h2-fit-stream"
OVERLAY = f"{WORK}/stream-overlay"
TEST = json.loads(E.get("H2_TEST", "{}"))
ev = _event

if TEST.get("system_python"):
    # Three Colab GPU runtimes died ~30-60 s into the venv install (torch cu132 wheels, several GB). With Colab's own torch nothing big is installed.
    PY = sys.executable
    def py_ok():
        if subprocess.run([PY, "-c", "import torch, numpy"], capture_output=True).returncode: return False
        if subprocess.run([PY, "-c", "import orjson"], capture_output=True).returncode: subprocess.run([PY, "-m", "pip", "install", "-q", "orjson"], check=True)
        return True

def stage_overlay():
    """The fetcher and the trainer's stream code travel as stream/overlay-stream.tar (relative to tools/trainer); the fetcher is needed first."""
    if os.path.exists(f"{OVERLAY}/stream_fetch.py"): return
    os.makedirs(OVERLAY, exist_ok=True); tmp = f"{WORK}/overlay-stream.tar"
    if STREAM_SRC.startswith("/"): copy_atomic(f"{STREAM_SRC}/overlay-stream.tar", tmp)
    else: subprocess.run(["rclone", "copyto", f"{STREAM_SRC}/overlay-stream.tar", tmp], check=True)
    subprocess.run(["tar", "-xf", tmp, "-C", OVERLAY], check=True)

def fetcher(part, wait=False):
    cmd = [sys.executable, f"{OVERLAY}/stream_fetch.py", "--src", STREAM_SRC, "--dst", STREAM_LOCAL, "--part", part]
    p = subprocess.Popen(cmd, stdout=open(f"{WORK}/fetch-{part}.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)
    return p

def setup_stream():
    """What the fit needs (venv, trainer, native tools, the start net) without the 2.4 GB data tar; the overlay on top of the trainer."""
    os.makedirs(STATE, exist_ok=True)
    if not os.path.isdir(DRV): raise RuntimeError(f"Drive not mounted: {DRV}")
    if not py_ok(): make_venv()
    keepalive()
    untar(kit_file("trainer-"), f"{WORK}/h2-trainer", "trainer", zstd=False)
    untar(kit_file("bin-ops-"), OPS, "bin-ops")
    os.makedirs(f"{MODELS}/terra11-main", exist_ok=True)
    fetch("terra11-main/net.pt", f"{MODELS}/terra11-main/net.pt"); fetch("terra11-main/meta.json", f"{MODELS}/terra11-main/meta.json")
    if not os.path.exists(f"{STATE}/overlay.ok"):
        tmp = f"{WORK}/overlay.tar"; fetch_m2("overlay.tar", tmp)
        subprocess.run(["tar", "--overwrite", "-xf", tmp, "-C", TRAINER], check=True); open(f"{STATE}/overlay.ok", "w").write("ok")
    if not os.path.exists(f"{STATE}/overlay-stream.ok"):
        subprocess.run(["tar", "--overwrite", "-xf", f"{WORK}/overlay-stream.tar", "-C", TRAINER], check=True); open(f"{STATE}/overlay-stream.ok", "w").write("ok")
    gpu = sh("nvidia-smi --query-gpu=name,memory.total --format=csv,noheader") or "none"
    tv = sh(f"{PY} -c 'import torch; print(torch.__version__, torch.cuda.is_available())'")
    if shutil.which("nvidia-smi") and not TEST.get("cpu") and not tv.endswith("True"): raise RuntimeError("torch sees no CUDA: " + tv)
    say(f"setup stream ok | gpu {gpu} | vCPU {len(os.sched_getaffinity(0))} | disk free {shutil.disk_usage(WORK).free >> 30} GiB | torch {tv}")
    ev("setup_done", gpu=gpu)

def train_cmd(resume):
    nw = TEST.get("num_workers", max(1, min(4, (len(os.sched_getaffinity(0)) or 2) - 1)))
    c = [PY, "-u", "train5.py", "--init", init_dir(), "--stream-manifest", STREAM_LOCAL, "--pilot-plan", "stream", "--out", FIT_LOCAL,
         *FIT_FLAGS, "--num-workers", str(nw), "--stream-poll", "1", "--stream-wait-timeout", str(TEST.get("wait_timeout", 5400))]
    for k in ("max_steps", "batch_size", "unroll", "checkpoint_every"):
        if TEST.get(k) is not None: c += [f"--{k.replace('_', '-')}", str(TEST[k])]
    if TEST.get("precision"): c += ["--precision", TEST["precision"]]
    if TEST.get("max_steps"): c += ["--skip-final-validation"]
    c += TEST.get("extra", [])
    return c + (["--resume", f"{FIT_LOCAL}/last.pt"] if resume else [])

def report(t_train, dr):
    """What the owner asked to see: the events, the fetch throughput per file, the waits of the trainer."""
    log = open(f"{FIT_LOCAL}/fit.log", errors="replace").read()
    waits = [l for l in log.splitlines() if l.startswith("[stream] ")]
    st = json.load(open(f"{STREAM_LOCAL}/fetch-status.json")) if os.path.exists(f"{STREAM_LOCAL}/fetch-status.json") else {}
    rep = dict(events=[json.loads(l) for l in open(f"{WORK}/stream-events.jsonl")], fetch=st.get("files"), fetch_done=st.get("done"), stream_lines=waits,
               train_seconds=round(time.time() - t_train), steps=log_lines(f"{FIT_LOCAL}/fit.log")[0][-1:] )
    write_json(f"{H2}/stream-report.json", rep); return rep

def stream_fit():
    """Keepalive (already running) -> fetch start parts while the runtime is set up -> train on the starter -> fetch the rest in the background."""
    no_stop(); os.makedirs(STATE, exist_ok=True); os.makedirs(FIT_LOCAL, exist_ok=True); early_keepalive(); ev("stream_fit_begin")
    stage_overlay(); shutil.copy(f"{OVERLAY}/stream_fetch.py", f"{WORK}/stream_fetch.py")
    start = fetcher("start"); ev("fetch_start_launched")
    setup_stream()
    if start.wait() != 0: raise RuntimeError("the start fetch failed: " + open(f"{WORK}/fetch-start.log").read()[-500:])
    ev("starter_and_val_local")
    rest = []
    def launch_rest():
        time.sleep(float(TEST.get("rest_delay", 10))); rest.append(fetcher("rest")); ev("fetch_rest_launched")
    threading.Thread(target=launch_rest, daemon=True).start()
    dr = RcloneDrive() if _LOCAL else Drive(); t0 = time.time(); ev("trainer_launching")
    fit_train(dr)
    ev("fit_done")
    if rest and rest[0].poll() not in (None, 0): raise RuntimeError("the background fetch failed: " + open(f"{WORK}/fetch-rest.log").read()[-500:])
    rep = report(t0, dr); status("stream-fit", "done", report_file=f"{H2}/stream-report.json"); publish_run()
    if not TEST.get("max_steps") and not TEST.get("no_finish"): finish_m2(dr)
    return rep

class RcloneDrive(Drive):
    """The fit folder goes to Drive with `rclone copy` (last.pt first), and a new runtime pulls last.pt with `rclone copyto`; no FUSE."""
    def pull_last(s):
        if os.path.exists(f"{s.l}/last.pt"): return "local"
        for name in ("last.pt", "last.prev.pt"):
            if subprocess.run(["rclone", "lsf", f"{REMOTE_RUN}/fit/{name}"], capture_output=True).stdout.strip():
                os.makedirs(s.l, exist_ok=True); subprocess.run(["rclone", "copyto", f"{REMOTE_RUN}/fit/{name}", f"{s.l}/last.pt"], check=True); return "drive " + name
        return "fresh"
    def push(s, final=False):
        if TEST.get("no_push"): return 0
        r = subprocess.run(["rclone", "copy", s.l, f"{REMOTE_RUN}/fit", "--exclude", ".*", "--exclude", "*.partial*", "--exclude", "checks.log", "--transfers", "4"], capture_output=True, text=True)
        if r.returncode: say("push failed:", r.stderr[-200:])
        return 1

def publish_run():
    """Status, report and logs of this run (not the checkpoints) to Drive."""
    if _LOCAL: subprocess.run(["rclone", "copy", H2, REMOTE_RUN, "--exclude", "fit/**", "--exclude", ".*"], capture_output=True)

STAGES = {"stream-fit": stream_fit}

def launch(stage, *args):
    """Start a stage as its own process (start_new_session): it survives the cell; a crash writes <run>/<stage>/error.txt."""
    os.makedirs(f"{H2}/{stage}", exist_ok=True)
    p = subprocess.Popen([sys.executable, E.get("STREAM_KERNEL", "/content/m2_stream_kernel.py") if os.path.exists(E.get("STREAM_KERNEL", "/content/m2_stream_kernel.py")) else f"{STREAM_DIR}/m2_stream_kernel.py", stage, *args], stdout=open(f"{H2}/{stage}/log.txt", "a"), stderr=subprocess.STDOUT,
                         start_new_session=True, env=dict(E, PYTHONUNBUFFERED="1")); say(f"launched {stage} as pid {p.pid}, log {H2}/{stage}/log.txt"); return p.pid

def main(argv):
    stage = argv[0]
    try:
        STAGES[stage](*argv[1:]); return 0
    except StopPoint as e:
        say("STOP:", e); return 3
    except BaseException:
        os.makedirs(f"{H2}/{stage}", exist_ok=True); open(f"{H2}/{stage}/error.txt", "w").write(time.strftime("%Y-%m-%d %H:%M:%S UTC ", time.gmtime()) + traceback.format_exc())
        status(stage, "error", error=traceback.format_exc()[-400:]); return 1

if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] in STAGES:
    sys.exit(main(sys.argv[1:]))
