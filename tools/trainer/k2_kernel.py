# Kritiker 2.0 (K2) stage-1 learner on a GCP G4 VM (plan: claude-20261211/KRITIKER-2-PLAN.md, K1; claude-20261212/SELBSTLERNEN-PLAN.md 3.1 option A).
# One file, driven by `cargo tools gpu-launch --job k2-learner` (launcher and watcher on acenb). On the VM, as root:
#   k2_kernel.py keygen            -> installs pyrage into /opt/k, writes an ephemeral age identity to /dev/shm, prints `RECIPIENT age1...`
#   k2_kernel.py run  < sealed     -> unseals the `colab` rclone remote from stdin into this process's memory (CREDS), deletes the identity,
#                                     forks the job (log /var/log/k2-kernel.log)
#   k2_kernel.py fit               -> the same job without the seal and the fork (acenb dry run, native rclone config, K2_LOCAL=1)
# The credentials reach only rclone children, never the trainer.
#
# Phases (each idempotent; a recreated VM after a spot preemption repeats the cheap ones and resumes the fit from colab:<root>/fit/critic.resume):
#   setup   kit (trainer, native ops, venv, init net), all verified against k2.kit.json; the round-0 packs fetched in the background
#   gate    TF32 against float32 on the same batches (critic5 --precision-gate --gate-candidate tf32); TF32 only if it passes (<= 10 %)
#   bench   --bench-steps at two lane counts -> lanes, steps/s, the ETA; a projection above K2_MAX_HOURS stops (STOP-2), as the plan says
#   fit     train_critic5 stage 1 (MC only, no move head, condition tables, endgame head, Platt on the calibration split), --follow the packs
#   k1      train_critic5 --measure-only over the gate split of ALL packs, base head as --reference; read once, never retried
# Outputs on Drive (colab:<root>): status.json, plan.json, precision.json, fit/ (resume state), critic/ (critic.pt, critic.baked.pt, report),
# k1.json/.txt (the full reading), k1-gate.json (the plan's thresholds, verdict per check). state=done only when critic.pt and k1-gate.json are there.
import os, sys, json, time, hashlib, subprocess, threading, shutil, signal, traceback, re, tarfile, math
from concurrent.futures import ThreadPoolExecutor

E = os.environ
RROOT = E.get("K2_REMOTE_ROOT", "k2/learner")
REMOTE = f"colab:{RROOT}"
PACKS_SRC = E.get("K2_PACKS_SRC", "colab:k2/r0/packs")
LOCAL = E.get("K2_LOCAL") == "1"
TEST = json.loads(E.get("K2_TEST", "{}"))
W = E.get("K2_WORK", "/mnt/work")
STATE = f"{W}/state"
LOG = E.get("K2_LOG", "/var/log/k2-kernel.log")
TRAIN_LOG = f"{W}/train.log"
CREDS = {}
MAX_HOURS = float(E.get("K2_MAX_HOURS", "20"))           # the plan's stop rule: a projection above 20 h stops the fit
EPOCHS = int(E.get("K2_EPOCHS", "2"))
MAX_STEPS = int(E.get("K2_MAX_STEPS", "0"))              # 0: the natural end (EPOCHS epochs); set it only on purpose
LANES_TRY = TEST.get("lanes_try", [[32, "on"], [64, "on"], [32, "off"], [64, "off"]])   # (lanes = histories per step, activation checkpointing)
GATE_STEPS = int(TEST.get("gate_steps", 8))
CHECKPOINT_EVERY = int(TEST.get("checkpoint_every", 10))
K1_FLOOR = int(TEST.get("k1_floor", 1000))          # games per format in the gate split; a fifth of it (200) wins and as many losses (the plan's minimum)
BAKE = "house:expert,sample"

PY = TEST.get("py", "/opt/k2venv/bin/python")
TRAINER = f"{W}/trainer/tools/trainer"
OPS = TEST.get("ops", f"{W}/bin-ops")
PACKS = f"{W}/packs"          # every fetched pack, by name
FIRST, FOLLOW, PROBE = f"{W}/first", f"{W}/follow", f"{W}/probe"   # links into PACKS: the first pack, the rest, a few for the probes
INIT = TEST.get("init", f"{W}/init")                   # terra11-main (the net round 0 was played by)
FIT = f"{W}/fit"
OUT = f"{W}/critic"
HB = {}                       # the heartbeat's view of the job (status.json)
HB_LOCK = threading.Lock()


def say(*a): print(time.strftime("%H:%M:%S", time.gmtime()), *a, flush=True)
def utc(): return time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime())
def renv(): return dict(os.environ, **CREDS)


def rc(*args, check=True, timeout=None, capture=True):
    r = subprocess.run(["rclone", *args], env=renv(), capture_output=capture, text=True, timeout=timeout)
    if check and r.returncode: raise RuntimeError(f"rclone {args[0]} failed (exit {r.returncode}): {(r.stderr or '').strip()[-300:]}")
    return r


def remote_has(path): return bool(rc("lsf", f"{REMOTE}/{path}", check=False).stdout.strip())
def write_json(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True); tmp = path + ".tmp"; json.dump(obj, open(tmp, "w"), indent=1, sort_keys=True); os.replace(tmp, path)


def sha_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 24), b""): h.update(b)
    return h.hexdigest()


# ---- the seal (as h2b_kernel.py) ---------------------------------------------------------------------------------------------------------
IDENT = "/dev/shm/k2.id"


def keygen():
    subprocess.run(["/opt/k/bin/pip", "install", "-q", "pyrage"], check=True)
    import pyrage
    ident = pyrage.x25519.Identity.generate()
    fd = os.open(IDENT, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600); os.write(fd, str(ident).encode()); os.close(fd)
    print("RECIPIENT", ident.to_public(), flush=True)


def unseal(sealed):
    """The sealed `colab` remote -> CREDS (RCLONE_CONFIG_COLAB_<KEY>); the identity is deleted at once. Nothing is printed."""
    import pyrage
    ident = pyrage.x25519.Identity.from_str(open(IDENT).read().strip())
    try: remote = json.loads(pyrage.decrypt(sealed, [ident]))
    finally: os.remove(IDENT)
    for k, v in remote.items(): CREDS[f"RCLONE_CONFIG_COLAB_{k.upper()}"] = str(v)
    if CREDS.get("RCLONE_CONFIG_COLAB_TYPE") != "drive": raise RuntimeError("unsealed remote is not a drive remote")


# ---- status: one writer, a heartbeat that never lets status.json go stale (the watcher deletes a VM whose status is 45 min old) ----------
def push_status():
    with HB_LOCK: entry = dict(HB, utc=utc())
    write_json(f"{W}/status.json", entry)
    rc("copyto", f"{W}/status.json", f"{REMOTE}/status.json", check=False)


def status(state, **kv):
    with HB_LOCK: HB.update(stage="k2-learner", state=state, **kv)
    say("status", state, json.dumps(kv)[:300]); push_status()


def heartbeat():
    def loop():
        while True:
            time.sleep(60)
            try:
                fit_progress_into_status(); push_status()
            except BaseException as e: say("heartbeat:", e)
    threading.Thread(target=loop, daemon=True).start()


STEP = re.compile(r"\[critic5\] step=(\d+) epoch=(\d+) seat_ce=(\S+) move_ce=\S+ grad_norm=(\S+) .*?elapsed_s=(\d+) frames_per_s=(\S+) decisions_per_s=(\S+)")
JOINED = re.compile(r"\[critic5\] joined \S+ at step=\d+: \d+ fit histories \(now (\d+)\)")


def parse_log(text):
    """The last step line of a trainer log and the fit histories after the last join (None where there is none yet)."""
    last = None; histories = None
    for line in text.splitlines():
        m = STEP.search(line)
        if m: last = dict(step=int(m[1]), epoch=int(m[2]), seat_ce=m[3], grad_norm=m[4], elapsed_s=int(m[5]), frames_per_s=m[6], decisions_per_s=m[7])
        j = JOINED.search(line)
        if j: histories = int(j[1])
    return last, histories


def eta_hours(last, histories, hps, epochs, max_steps):
    """Hours still to go from the last step line: seconds per step so far times the steps left (epochs x histories / hps, or --max-steps)."""
    if not last or not last["step"]: return None
    total = epochs * math.ceil(histories / hps) if histories else None
    if max_steps: total = min(total, max_steps) if total else max_steps
    if not total: return None
    per = last["elapsed_s"] / last["step"]
    return max(total - last["step"], 0) * per / 3600


def log_state(path=None):
    """(last step line, fit histories after the last join) of the whole trainer log: the join lines are at its start."""
    last, hist = parse_log(read_tail(path or TRAIN_LOG, 64_000_000)); return last, hist


def read_tail(path, n=200_000):
    try:
        with open(path, "rb") as f:
            f.seek(0, 2); size = f.tell(); f.seek(max(0, size - n)); return f.read().decode(errors="replace")
    except OSError: return ""


def fit_progress_into_status():
    if HB.get("state") != "training": return
    last, hist = log_state()
    if last:
        with HB_LOCK:
            HB["progress"] = last
            e = eta_hours(last, hist or HB.get("histories"), HB.get("hps", 1), HB.get("epochs", EPOCHS), HB.get("max_steps", 0))
            if e is not None: HB["eta_hours"] = round(e, 2)


# ---- stop points: written to Drive, the watcher deletes the VM ----------------------------------------------------------------------------
class StopPoint(Exception): pass


def stop(point, why, **kv):
    write_json(f"{W}/STOP-{point}.json", dict(point=point, why=why, utc=utc(), **kv))
    rc("copyto", f"{W}/STOP-{point}.json", f"{REMOTE}/STOP-{point}.json", check=False)
    status(f"STOP-{point}", why=why, **kv); raise StopPoint(f"stop point {point}: {why}")


# ---- kit ---------------------------------------------------------------------------------------------------------------------------------
def sh(c, t=None):
    r = subprocess.run(c, shell=True, capture_output=True, text=True, executable="/bin/bash", timeout=t); return (r.stdout + r.stderr).strip()


def fetch_verified(src, dst, sha):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if not (os.path.exists(dst) and sha_of(dst) == sha):
        rc("copyto", src, dst)
        if sha_of(dst) != sha: raise RuntimeError(f"sha256 of {src} differs from the kit's")


def gpu_gib():
    """The card's memory in GiB, None without one."""
    if not shutil.which("nvidia-smi"): return None
    try: return float(sh("nvidia-smi --query-gpu=memory.total --format=csv,noheader,nounits | head -1")) / 1024
    except ValueError: return None


def gpu_name():
    return sh("nvidia-smi --query-gpu=name,memory.total --format=csv,noheader") if shutil.which("nvidia-smi") else "none"


def venv_ok():
    return os.path.exists(PY) and subprocess.run([PY, "-c", "import torch, numpy"], capture_output=True).returncode == 0


def setup_kit(kit):
    os.makedirs(STATE, exist_ok=True)
    stage = f"{W}/kitfiles"
    t = kit["trainer"]; fetch_verified(f"{REMOTE}/kit/{t['file']}", f"{stage}/{t['file']}", t["sha256"])
    if not os.path.exists(f"{STATE}/trainer.ok"):
        os.makedirs(f"{W}/trainer", exist_ok=True)
        with tarfile.open(f"{stage}/{t['file']}") as tf: tf.extractall(f"{W}/trainer")
        open(f"{STATE}/trainer.ok", "w").write("ok")
    if not TEST.get("ops"):
        o = kit["ops"]; fetch_verified(o["src"], f"{stage}/ops.tar.zst", o["sha256"])
        if not os.path.exists(f"{STATE}/ops.ok"):
            os.makedirs(OPS, exist_ok=True)
            r = subprocess.run(["tar", "-I", "zstd", "-xf", f"{stage}/ops.tar.zst", "-C", OPS], capture_output=True, text=True)
            if r.returncode: raise RuntimeError("unpack ops: " + r.stderr[-300:])
            open(f"{STATE}/ops.ok", "w").write("ok")
    if not TEST.get("py") and not venv_ok():
        q = kit["requirements"]; fetch_verified(q["src"], f"{stage}/requirements.txt", q["sha256"])
        out = sh(f"uv venv --python /usr/bin/python3 --prompt k2 /opt/k2venv && uv pip install --python {PY} -r {stage}/requirements.txt"
                 " --extra-index-url https://download.pytorch.org/whl/cu132 --index-strategy unsafe-best-match 2>&1 | tail -5", t=3600)
        if not venv_ok(): raise RuntimeError("venv install failed: " + out)
    if not TEST.get("init"):
        for name, sha in kit["init"]["files"].items(): fetch_verified(f"{kit['init']['src']}/{name}", f"{INIT}/{name}", sha)
    gpu = gpu_name()
    tv = sh(f"{PY} -c 'import torch; print(torch.__version__, torch.cuda.is_available())'")
    if shutil.which("nvidia-smi") and not TEST.get("cpu") and not tv.endswith("True"): raise RuntimeError("torch sees no CUDA: " + tv)
    say(f"setup ok | gpu {gpu} | vCPU {len(os.sched_getaffinity(0))} | disk free {shutil.disk_usage(W).free >> 30} GiB | torch {tv}")
    return gpu


# ---- the packs: fetched, verified against the manifest the kit names, unpacked, linked ------------------------------------------------------
class Packs:
    """Fetch order is the manifest's (pack-NNNN ascending, the order a learner follows them). `ready` is set when every pack is verified and unpacked."""

    def __init__(self, manifest):
        self.m = manifest; self.names = [p["name"] for p in manifest["packs"]]
        if TEST.get("pack_limit"): self.names = self.names[: TEST["pack_limit"]]
        self.by = {p["name"]: p for p in manifest["packs"]}
        self.done = set(); self.error = None; self.thread = None

    def fetch_one(self, name):
        if os.path.exists(f"{STATE}/{name}.ok"): self.done.add(name); return
        meta = self.by[name]; d = f"{PACKS}/{name}"
        shutil.rmtree(d, ignore_errors=True)
        rc("copy", f"{PACKS_SRC}/{name}", d, "--transfers", "4", "--checkers", "4")
        files = {"small_tar": f"{d}/small.tar", "pack_bin": f"{d}/sets/{name}/pack.bin", "pack_idx": f"{d}/sets/{name}/pack.idx"}
        for key, path in files.items():
            if sha_of(path) != meta["sha256"][key]: raise RuntimeError(f"{name}: sha256 of {key} differs from the manifest")
        with tarfile.open(files["small_tar"]) as tf: tf.extractall(d)
        os.remove(files["small_tar"])
        if not os.path.isfile(f"{d}/pack.json"): raise RuntimeError(f"{name}: no pack.json after unpacking small.tar")
        open(f"{STATE}/{name}.ok", "w").write("ok"); self.done.add(name)

    def order(self):
        """The probes' packs first (spread over the round), then the rest."""
        probes = [self.names[i] for i in sorted({0, *(len(self.names) * k // 4 for k in (1, 2, 3))})]
        return probes + [n for n in self.names if n not in probes]

    def run(self):
        try:
            with ThreadPoolExecutor(int(TEST.get("fetch_threads", 3))) as ex:
                for f in [ex.submit(self.fetch_one, n) for n in self.order()]: f.result()
        except BaseException as e:
            self.error = f"{type(e).__name__}: {e}"; say("pack fetch failed:", self.error)

    def start(self):
        os.makedirs(PACKS, exist_ok=True); self.thread = threading.Thread(target=self.run, daemon=True); self.thread.start()

    def wait(self, names):
        while not set(names) <= self.done:
            if self.error: raise RuntimeError("pack fetch: " + self.error)
            if not self.thread.is_alive(): raise RuntimeError("pack fetch ended without the packs")
            with HB_LOCK: HB["packs_fetched"] = len(self.done)
            time.sleep(5)

    def link(self):
        """FOLLOW gets every pack but the first (links: the paths a resume replays stay the same); FIRST and PROBE were made for the probes."""
        self.wait(self.names)
        shutil.rmtree(FOLLOW, ignore_errors=True); os.makedirs(FOLLOW)
        for n in self.names[1:]: os.symlink(f"{PACKS}/{n}", f"{FOLLOW}/{n}")

    def classes(self):
        return sorted({c for n in self.names for c in self.by[n]["pilots"]})


# ---- trainer commands ----------------------------------------------------------------------------------------------------------------------
def tool_env():
    return dict(E, PATH=f"{OPS}:/usr/local/bin:/usr/bin:/bin", BAYLEE_TRAIN_OPS=f"{OPS}/train_ops", PYTORCH_CUDA_ALLOC_CONF="expandable_segments:True",
                **({"CUDA_VISIBLE_DEVICES": ""} if TEST.get("cpu") else {}))


def base_args(classes, first):
    """Stage 1 as claude/k2-w8's W8-RESULT.md gives it (MC only, no move head, condition tables, endgame head), without --fold: the fit split is
    every deal (the plan's 24,000 games), the pack was planned for both folds. --holdout-floor 0 in the run (its first pack alone has too few
    hold-out games); the K1 reading has its own floor."""
    return [PY, "-u", "train_critic5.py", "--pack", f"{FIRST}/{first}", "--pilot-weight", "plan", "--deck-hold-out-every", "0", "--unroll", "32",
            "--seed", "31431", "--lr-upper", "3e-5", "--lr-heads", "1e-4", "--intercept-lr", "1e-2", "--move-head", "off", "--condition", "on",
            "--endgame-weight", "0.1", "--calibration-share", "10", "--pilot-classes", ",".join(classes),
            *(["--device", "cpu"] if TEST.get("cpu") else []), *TEST.get("extra", [])]


def run_logged(cmd, log, check=True):
    with open(log, "a") as lf: r = subprocess.run(cmd, cwd=TRAINER, env=tool_env(), stdout=lf, stderr=subprocess.STDOUT)
    if check and r.returncode: raise RuntimeError(f"{' '.join(map(str, cmd))[:160]} exit {r.returncode}: " + read_tail(log, 800))
    return r.returncode


def pick(path):
    return json.load(open(path))


# ---- phases ------------------------------------------------------------------------------------------------------------------------------
def phase_gate(base, init, packs):
    """TF32 against float32: same weights and batches, gradient-norm and loss differences, the W8 tolerance (10 %). Read once; a recreated VM reuses it."""
    if remote_has("precision.json"):
        rec = json.loads(rc("cat", f"{REMOTE}/precision.json").stdout); say("precision verdict from Drive:", rec["chosen"]); return rec
    status("gate", note="TF32 against fp32, same batches")
    report = f"{W}/gate-tf32.json"
    cmd = base + ["--init", init, "--follow", PROBE, "--lanes", str(TEST.get("gate_lanes", 16)), "--histories-per-step", str(TEST.get("gate_lanes", 16)), "--precision-gate", str(GATE_STEPS), "--gate-candidate", "tf32",
                  "--holdout-floor", "0", "--report", report]
    run_logged(cmd, f"{W}/gate.log")
    r = pick(report)
    rec = dict(chosen="tf32" if r["passed"] else "fp32", candidate="tf32", passed=r["passed"], tolerance=r["tolerance"], steps=r["steps"],
               worst_grad_norm_difference=r["worst_relative_difference"], mean_grad_norm_difference=r["mean_relative_difference"],
               min_cosine=r["min_cosine"], worst_loss_difference=r["worst_loss_relative_difference"], detail=r["steps_detail"],
               gpu=gpu_name(), utc=utc())
    write_json(f"{W}/precision.json", rec); rc("copyto", f"{W}/precision.json", f"{REMOTE}/precision.json")
    return rec


def choose_length(hours1, sps, limit, epochs, max_steps, epochs_set):
    """(epochs, max_steps, rule): 2 epochs if they fit `limit` hours, else 1 epoch, else 1 epoch cut to the steps that fit. An explicit K2_MAX_STEPS or K2_EPOCHS wins."""
    if max_steps or epochs_set: return epochs, max_steps, "env"
    if hours1 * 2 <= limit: return 2, 0, "2 epochs fit"
    if hours1 <= limit: return 1, 0, "1 epoch fits"
    return 1, int(limit * 3600 / sps), "1 epoch cut to the steps that fit"


def phase_bench(base, init, precision, packs_total_frames):
    """Throughput at each lane count (histories per step = lanes); the best one that fits the card. Read once, kept in plan.json."""
    if remote_has("plan.json"):
        plan = json.loads(rc("cat", f"{REMOTE}/plan.json").stdout); say("plan from Drive:", plan["lanes"], plan["precision"]); return plan
    status("bench", note="lanes", precision=precision)
    rows = []
    for lanes, checkpointing in LANES_TRY:
        report = f"{W}/bench-{lanes}-{checkpointing}.json"
        cmd = base + ["--init", init, "--follow", PROBE, "--lanes", str(lanes), "--histories-per-step", str(lanes), "--precision", precision,
                      "--activation-checkpointing", checkpointing, "--bench-steps", "2", "--bench-warmup", "1", "--holdout-floor", "0", "--report", report]
        r = run_logged(cmd, f"{W}/bench.log", check=False)
        if r or not os.path.exists(report): rows.append(dict(lanes=lanes, checkpointing=checkpointing, failed=True, tail=read_tail(f"{W}/bench.log", 400))); continue
        b = pick(report); b["lanes"] = lanes; b["checkpointing"] = checkpointing; b.pop("steps_detail", None); rows.append(b)
        rc("copyto", report, f"{REMOTE}/{os.path.basename(report)}", check=False)
    total = gpu_gib() or 1e9
    ok = [r for r in rows if not r.get("failed") and r.get("peak_reserved_bytes", 0) / 2**30 <= 0.9 * total]
    if not ok: stop(2, "no lane count ran in the benchmark", rows=rows)
    best = max(ok, key=lambda r: r["frames_per_s"])
    fps, sps = best["frames_per_s"], best.get("seconds_per_step")
    hours1 = packs_total_frames / fps / 3600
    # The coordinator's rule (13 Dec): 2 epochs if they fit MAX_HOURS, else 1 epoch, else 1 epoch cut to the steps that fit; recorded, no stop.
    epochs, max_steps, rule = choose_length(hours1, sps, MAX_HOURS, EPOCHS, MAX_STEPS, bool(E.get("K2_EPOCHS")))
    hours = hours1 * epochs if not max_steps else max_steps * sps / 3600
    plan = dict(precision=precision, lanes=best["lanes"], checkpointing=best["checkpointing"], frames_per_s=fps, seconds_per_step=sps, epochs=epochs,
                max_steps=max_steps, rule=rule, natural_hours_1_epoch=round(hours1, 2), rows=rows, train_frames=packs_total_frames, utc=utc(),
                eta_hours=round(hours, 2), truncated=bool(max_steps))
    write_json(f"{W}/plan.json", plan); rc("copyto", f"{W}/plan.json", f"{REMOTE}/plan.json")
    return plan


class Pusher:
    """fit/ <-> colab:<root>/fit with `rclone copy`; critic.resume keeps its predecessor as critic.resume.prev (server-side copy)."""
    def __init__(s): s.r, s.seen = f"{REMOTE}/fit", None
    def pull(s):
        os.makedirs(FIT, exist_ok=True)
        for name in ("critic.resume", "critic.resume.prev"):
            if remote_has(f"fit/{name}"): rc("copyto", f"{s.r}/{name}", f"{FIT}/critic.resume"); return "drive " + name
        return "fresh"
    def push(s):
        path = f"{FIT}/critic.resume"
        if os.path.exists(path):
            st = os.stat(path); key = (st.st_size, st.st_mtime_ns)
            if key != s.seen:
                if remote_has("fit/critic.resume"): rc("copyto", f"{s.r}/critic.resume", f"{s.r}/critic.resume.prev", check=False)
                if rc("copyto", path, f"{s.r}/critic.resume", check=False).returncode == 0: s.seen = key
        rc("copyto", TRAIN_LOG, f"{s.r}/train.log", check=False)


def phase_fit(base, init, plan, histories_hint):
    if remote_has("fit/DONE") and remote_has("critic/critic.pt"): say("fit finished on an earlier VM"); return
    pusher = Pusher(); how = pusher.pull(); say("fit state:", how)
    with HB_LOCK: HB.update(hps=plan["lanes"], max_steps=plan["max_steps"], epochs=plan["epochs"], rule=plan["rule"], truncated=plan["truncated"], histories=histories_hint)
    status("training", precision=plan["precision"], lanes=plan["lanes"], resumed=how)
    cmd = base + ["--init", init, "--follow", FOLLOW, "--follow-every", str(TEST.get("follow_every", 10)), "--lanes", str(plan["lanes"]),
                  "--histories-per-step", str(plan["lanes"]), "--precision", plan["precision"], "--activation-checkpointing", plan["checkpointing"], "--epochs", str(plan["epochs"]), "--holdout-floor", "0",
                  "--checkpoint-every", str(CHECKPOINT_EVERY), "--checkpoint", f"{FIT}/critic.resume", "--out", f"{OUT}/critic.pt", "--report", f"{OUT}/report.json",
                  "--bake-condition", BAKE]
    if plan["max_steps"]: cmd += ["--max-steps", str(plan["max_steps"])]
    os.makedirs(OUT, exist_ok=True)
    for attempt in range(3):
        c = cmd + (["--resume", f"{FIT}/critic.resume"] if os.path.exists(f"{FIT}/critic.resume") else [])
        proc = subprocess.Popen(c, cwd=TRAINER, env=tool_env(), stdout=open(TRAIN_LOG, "a"), stderr=subprocess.STDOUT, start_new_session=True)
        began = time.time(); nan_seen = False
        while proc.poll() is None:
            time.sleep(20)
            try: pusher.push()
            except BaseException as e: say("push:", e)
            last, hist = log_state()
            if last and re.search(r"nan|inf", last["seat_ce"] + last["grad_norm"], re.I):
                os.killpg(proc.pid, signal.SIGTERM); proc.wait(); stop(1, "loss or gradient norm is NaN/inf", progress=last)
            if last and last["step"] >= 100:
                e = eta_hours(last, hist or histories_hint, plan["lanes"], plan["epochs"], plan["max_steps"])
                spent = last["elapsed_s"] / 3600
                if e is not None and spent + e > MAX_HOURS * 1.15:   # a margin over the plan's 20 h: the benchmark's pace is not exact
                    os.killpg(proc.pid, signal.SIGTERM); proc.wait()
                    stop(3, f"after {last['step']} steps the projection is {spent + e:.1f} h, above {MAX_HOURS} h", progress=last)
        if proc.returncode == 0: break
        tail = read_tail(TRAIN_LOG, 3000)
        say(f"trainer exit {proc.returncode} (attempt {attempt + 1})")
        if "out of memory" in tail.lower() or attempt == 2 or not os.path.exists(f"{FIT}/critic.resume"):
            raise RuntimeError(f"trainer exit {proc.returncode}: " + tail[-600:])
    pusher.push()
    status("uploading", note="critic")
    rc("copy", OUT, f"{REMOTE}/critic", "--transfers", "4")
    for name in ("critic.pt", "critic.baked.pt"):
        want = os.path.getsize(f"{OUT}/{name}"); got = json.loads(rc("size", "--json", f"{REMOTE}/critic/{name}").stdout)["bytes"]
        if got != want: raise RuntimeError(f"upload of {name} is incomplete")
    open(f"{W}/DONE", "w").write(utc()); rc("copyto", f"{W}/DONE", f"{REMOTE}/fit/DONE")


def k1_verdict(report):
    """The plan's K1 thresholds as critic5 computes them (metrics.K1), one verdict per check; nothing is added or loosened here."""
    k1 = report["k2"]["k1_reading"]
    return dict(passed=k1["passed"], thresholds=k1["thresholds"], checks=k1["checks"],
                old_gate1_raw=report["raw"]["gate1_passed"], old_gate1_calibrated=report["calibrated"]["gate1_passed"],
                reference=report.get("reference"), utc=utc())


def phase_k1(base, init_base, k1_init):
    """K1 once: the critic on the gate split of every pack, its Platt layer from the calibration split, the base head as --reference. Never retried."""
    if remote_has("k1-gate.json"): say("K1 already read"); return
    status("k1", note="measure-only over all packs; read once")
    report = f"{W}/k1.json"
    cmd = base + ["--init", k1_init, "--follow", FOLLOW, "--measure-only", "--reference", f"{init_base}/net.pt", "--lanes", "16", "--holdout-floor", str(K1_FLOOR),
                  "--condition", "on", "--endgame-weight", "0.1", "--report", report]
    run_logged(cmd, f"{W}/k1.log")
    verdict = k1_verdict(pick(report))
    write_json(f"{W}/k1-gate.json", verdict)
    for name in ("k1.json", "k1.txt"): rc("copyto", f"{W}/{name}", f"{REMOTE}/{name}")
    rc("copyto", f"{W}/k1.log", f"{REMOTE}/k1.log", check=False)
    rc("copyto", f"{W}/k1-gate.json", f"{REMOTE}/k1-gate.json")
    return verdict


def job():
    status("setup", provisioning=E.get("K2_PROVISIONING", "?"))
    if remote_has("k1-gate.json") and remote_has("critic/critic.pt"):
        status("done", note="already finished on an earlier VM"); return
    os.makedirs(W, exist_ok=True); os.makedirs(STATE, exist_ok=True)
    rc("copy", f"{REMOTE}/kit", f"{W}/kit")
    kit = json.load(open(f"{W}/kit/k2.kit.json"))
    gpu = setup_kit(kit)
    manifest_text = rc("cat", f"{PACKS_SRC}/manifest.json").stdout
    if hashlib.sha256(manifest_text.encode()).hexdigest() != kit["packs_manifest_sha256"]: raise RuntimeError("the packs manifest differs from the kit's")
    manifest = json.loads(manifest_text)
    if not manifest.get("complete"): raise RuntimeError("the packs manifest is not complete")
    packs = Packs(manifest); packs.start()
    status("setup", note="packs fetching", gpu=gpu, packs=len(packs.names))
    base = base_args(packs.classes(), packs.names[0])
    packs.wait(packs.order()[:4])
    for d in (FIRST, PROBE): shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    os.symlink(f"{PACKS}/{packs.names[0]}", f"{FIRST}/{packs.names[0]}")
    for n in packs.order()[1:4]: os.symlink(f"{PACKS}/{n}", f"{PROBE}/{n}")   # the probes run before the other packs are in
    totals = manifest["totals"]["frames"]
    train_frames = totals["train"]
    prec = phase_gate(base, INIT, packs)
    plan = phase_bench(base, INIT, prec["chosen"], train_frames)
    status("fetch", note="waiting for the last packs", **{k: plan[k] for k in ("precision", "lanes", "eta_hours", "epochs", "max_steps", "rule", "truncated")})
    packs.link()
    k1_init = f"{OUT}/critic.pt"
    if not (remote_has("fit/DONE") and remote_has("critic/critic.pt")):
        phase_fit(base, INIT, plan, None)
    elif not os.path.exists(k1_init):
        os.makedirs(OUT, exist_ok=True); rc("copyto", f"{REMOTE}/critic/critic.pt", k1_init)
    verdict = phase_k1(base, INIT, k1_init)
    status("done", precision=plan["precision"], lanes=plan["lanes"], k1_passed=verdict and verdict["passed"], critic=f"{RROOT}/critic/critic.pt", k1=f"{RROOT}/k1-gate.json")


# ---- entry -------------------------------------------------------------------------------------------------------------------------------
def daemon_start():
    sealed = sys.stdin.buffer.read(); unseal(sealed)
    if os.fork(): return False
    os.setsid(); os.makedirs(os.path.dirname(LOG), exist_ok=True)
    fd = os.open(LOG, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o640); os.dup2(fd, 1); os.dup2(fd, 2)
    os.dup2(os.open(os.devnull, os.O_RDONLY), 0)
    return True


def main():
    cmd = sys.argv[1]
    if cmd == "keygen": keygen(); return 0
    if cmd == "run" and not daemon_start(): return 0
    code = 0
    try:
        heartbeat(); job()
    except BaseException:
        tb = traceback.format_exc(); code = 1; print(tb, flush=True)
        if "StopPoint" not in tb.splitlines()[-1]:
            try: status("error", error=tb[-600:]); rc("copyto", LOG, f"{REMOTE}/kernel-error.log", check=False)
            except BaseException: pass
    if not E.get("K2_NO_POWEROFF") and not LOCAL: subprocess.run(["poweroff"])   # GPU billing ends; the watcher deletes the VM
    return code


if __name__ == "__main__" and len(sys.argv) > 1:
    if sys.argv[1] not in ("keygen", "run", "fit"): sys.exit("usage: k2_kernel.py keygen | run | fit")
    sys.exit(main())
