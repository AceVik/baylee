# Mana-AI stage M3 on a Colab TPU runtime (also GPU or CPU): the JAX trainer `mana_jax` on the harvested payment situations.
# Thin launcher. The work is `python -m mana_jax.train` (population, optional teacher, distillation, export, the G1 judge) and
# `python -m mana_jax.probe` (S0: rows per second by population and batch). Plan: claude-20261209/MANA-AI-PLAN.md, sections 4, 7 and 10.
#
# Per runtime: mount Drive (/content/drive), then start a stage detached (a Colab execute_code cell dies after ~10 min):
#     exec(open("/content/drive/MyDrive/Baylee/AI/mana/kit/mana-kernel.py").read()); setup(); launch("probe"); launch("m3")
# or from a shell:  python mana-kernel.py setup|probe|m3
# Progress: <Drive>/mana/status.json and <Drive>/mana/<stage>/log.txt; a crash writes <Drive>/mana/<stage>/error.txt (BaseException).
# A runtime dies at ~24 h: start the same stage on a new one; the trainer resumes from the checkpoint on Drive (m3/ckpt).
#
# m3 REFUSES to start while kit/m3.json holds a null: the plan leaves those values to the S0 probe (population, batch, steps, the
# teacher, which shard sets train and which judge). Fill them, republish m3.json (kit.sha256 follows), then launch("m3").
# Overrides for a dry run: MANA_DRIVE, MANA_WORK, MANA_PY, MANA_CONFIG (a json file replacing kit/m3.json), MANA_TEST (json: skip_pip).
import os, sys, json, time, glob, shutil, hashlib, subprocess, traceback

E = os.environ
DRV = E.get("MANA_DRIVE", "/content/drive/MyDrive/Baylee/AI")
WORK = E.get("MANA_WORK", "/content")
PY = E.get("MANA_PY", sys.executable)
TEST = json.loads(E.get("MANA_TEST", "{}"))
MANA, KIT, DATA_DRIVE = f"{DRV}/mana", f"{DRV}/mana/kit", f"{DRV}/mana/data"
SYNC = int(E.get("MANA_SYNC", "600"))          # seconds between pushes of checkpoints and log to Drive; must stay <= 1800
STATE, SRC, DATA = f"{WORK}/.mana", f"{WORK}/mana-trainer", f"{WORK}/mana-data"
G1_MAX = 0.005                                  # plan section 7, G1: chosen dominated payments <= 0.5 % on the hold-out
OPEN_GATES = {"G0": "legality on 1 M situations (M4)", "G2": "Stufe-C regret: void, Stufe C was dropped (plan section 10)",
              "G3": "catalogue >= 95 % (M4, mana_catalog4)", "G4": "bit parity in Rust + wasm p99 (M4); parity files are written here",
              "G5": "fallback rate in games (M4)", "G6": "house A/B (M4)"}

def say(*a): print(time.strftime("%H:%M:%S", time.gmtime()), *a, flush=True)
def utc(): return time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime())

def sha_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 24), b""): h.update(b)
    return h.hexdigest()

def copy_atomic(src, dst, check=None):
    os.makedirs(os.path.dirname(dst), exist_ok=True); tmp = os.path.join(os.path.dirname(dst), "." + os.path.basename(dst) + ".tmp"); h = hashlib.sha256()
    with open(src, "rb") as a, open(tmp, "wb") as b:
        for blk in iter(lambda: a.read(1 << 24), b""): b.write(blk); h.update(blk)
        b.flush(); os.fsync(b.fileno())
    if check and h.hexdigest() != check: os.remove(tmp); raise RuntimeError(f"sha256 mismatch for {src}: {h.hexdigest()} != {check}")
    os.replace(tmp, dst); return h.hexdigest()

def write_json(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True); tmp = path + ".tmp"; json.dump(obj, open(tmp, "w"), indent=1); os.replace(tmp, path)

def status(stage, state, **kv):
    entry = dict(stage=stage, state=state, utc=utc(), **kv); write_json(f"{MANA}/status.json", entry); say(stage, state, json.dumps(kv)[:300]); return entry

# ---- kit and data, verified --------------------------------------------------------------------------------------------------------------
def manifest(path):
    if not os.path.exists(path): raise RuntimeError(f"no manifest {path}: is Drive mounted at {DRV}?")
    return {l.split(None, 1)[1].strip(): l.split()[0] for l in open(path) if l.strip()}

def fetch(rel, dst):
    """A kit file to local disk, verified against kit.sha256 (skipped when the local copy already matches)."""
    want = manifest(f"{KIT}/kit.sha256").get(rel)
    if not want: raise RuntimeError(f"{rel} is not in kit.sha256")
    if os.path.exists(dst) and sha_of(dst) == want: return want
    return copy_atomic(f"{KIT}/{rel}", dst, check=want)

def kit_file(prefix):
    hit = [r for r in manifest(f"{KIT}/kit.sha256") if os.path.basename(r).startswith(prefix)]
    if len(hit) != 1: raise RuntimeError(f"kit files for {prefix!r}: {hit}")
    return hit[0]

def pull_data(dirs):
    """Shard directories under data/ (and layout.json) to local disk; every file checked against data.sha256, then the shard headers' own sha256."""
    want = manifest(f"{MANA}/data.sha256"); n = 0
    for rel, sha in want.items():
        if not (rel == "layout.json" or any(rel.startswith(f"shards/{d}/") for d in dirs)): continue
        dst = f"{DATA}/{rel}"
        if not (os.path.exists(dst) and os.path.getsize(dst) == os.path.getsize(f"{DATA_DRIVE}/{rel}") and sha_of(dst) == sha):
            copy_atomic(f"{DATA_DRIVE}/{rel}", dst, check=sha)
        n += 1
    missing = [d for d in dirs if not any(r.startswith(f"shards/{d}/") for r in want)]
    if missing: raise RuntimeError(f"shard sets not in data.sha256: {missing}")
    return n

def setup():
    """Trainer from the kit, optax pinned without touching the runtime's jax, the device recorded. Safe to run again."""
    os.makedirs(STATE, exist_ok=True)
    if not os.path.isdir(DRV): raise RuntimeError(f"Drive not mounted: {DRV}")
    tar = f"{WORK}/{os.path.basename(kit_file('mana-trainer-'))}"; fetch(kit_file("mana-trainer-"), tar)
    if not os.path.exists(f"{STATE}/{os.path.basename(tar)}.ok"):
        shutil.rmtree(SRC, ignore_errors=True); os.makedirs(SRC)
        subprocess.run(["tar", "-xf", tar, "-C", SRC], check=True); open(f"{STATE}/{os.path.basename(tar)}.ok", "w").write("ok")
    req = f"{WORK}/mana-requirements.txt"; fetch("requirements.txt", req)
    if not TEST.get("skip_pip"):
        pins = subprocess.run([PY, "-c", "import importlib.metadata as m\nfor n in ('jax','jaxlib','numpy','libtpu'):\n"
                               " try: print(f'{n}=={m.version(n)}')\n except Exception: pass"], capture_output=True, text=True).stdout
        open(f"{STATE}/constraints.txt", "w").write(pins)   # pip may not move what the runtime ships
        r = subprocess.run([PY, "-m", "pip", "install", "-q", "-r", req, "-c", f"{STATE}/constraints.txt"], capture_output=True, text=True)
        if r.returncode: raise RuntimeError("pip: " + (r.stdout + r.stderr)[-600:])
    info = subprocess.run([PY, "-c", "import jax,optax,json;print(json.dumps(dict(jax=jax.__version__,optax=optax.__version__,devices=[str(d) for d in jax.devices()])))"],
                          capture_output=True, text=True, cwd=SRC + "/tools/trainer")
    if info.returncode: raise RuntimeError("jax/optax import: " + info.stderr[-600:])
    got = json.loads(info.stdout.strip().splitlines()[-1]); say("setup ok", got, "| vCPU", len(os.sched_getaffinity(0)), "| disk free GiB", shutil.disk_usage(WORK).free >> 30)
    write_json(f"{MANA}/setup.json", dict(utc=utc(), **got)); return got

# ---- config: the plan leaves values open; none is invented here --------------------------------------------------------------------------
def config():
    path = E.get("MANA_CONFIG") or f"{KIT}/m3.json"
    cfg = json.load(open(path)); holes = sorted(k for k, v in cfg.items() if v is None and not k.startswith("_"))
    if holes: raise RuntimeError(f"m3 stays closed: the plan leaves these open (kit/m3.json, see its _why): {holes}")
    return cfg

# ---- Drive mirror of the checkpoint ------------------------------------------------------------------------------------------------------
class Mirror:
    """Local ckpt dir <-> Drive m3/ckpt. The trainer writes <phase>.npz (and keeps .prev.npz); both go to Drive."""
    def __init__(s, local): s.l, s.d, s.seen = local, f"{MANA}/m3/ckpt", {}
    def pull(s):
        os.makedirs(s.l, exist_ok=True); got = 0
        for p in glob.glob(f"{s.d}/*.npz"):
            dst = f"{s.l}/{os.path.basename(p)}"
            if not os.path.exists(dst): copy_atomic(p, dst); got += 1
        return got
    def push(s):
        n = 0
        for p in glob.glob(f"{s.l}/*.npz"):
            st = os.stat(p); key = (st.st_size, st.st_mtime_ns)
            if s.seen.get(p) != key: copy_atomic(p, f"{s.d}/{os.path.basename(p)}"); s.seen[p] = key; n += 1
        return n

def tail(path, n=300):
    try: return open(path, errors="replace").read()[-n:].replace("\n", " | ")
    except OSError: return ""

def supervise(stage, cmd, log, mirror=None, attempts=3):
    """Run the trainer as its own session; push checkpoint and log to Drive every SYNC seconds; restart from the checkpoint if it dies."""
    tries = 0
    while True:
        with open(log, "a") as lf: lf.write(f"\n=== {stage} attempt {tries + 1} {utc()} ===\n")
        p = subprocess.Popen(cmd, stdout=open(log, "a"), stderr=subprocess.STDOUT, cwd=SRC + "/tools/trainer", start_new_session=True,
                             env=dict(E, PYTHONUNBUFFERED="1", PYTHONPATH=SRC + "/tools/trainer"))
        last = time.time()
        while p.poll() is None:
            time.sleep(min(20, SYNC))
            if time.time() - last >= SYNC:
                n = mirror.push() if mirror else 0; copy_atomic(log, f"{MANA}/{stage}/trainer.log"); last = time.time()
                status(stage, "running", checkpoints_pushed=n, tail=tail(log))
        if p.returncode == 0:
            if mirror: mirror.push()
            copy_atomic(log, f"{MANA}/{stage}/trainer.log"); return
        if mirror: mirror.push()
        tries += 1; say(f"trainer exit {p.returncode}; tail:", tail(log, 600))
        if tries >= attempts: raise RuntimeError(f"trainer failed {tries} times, last exit {p.returncode}: {tail(log, 600)}")

# ---- stages ------------------------------------------------------------------------------------------------------------------------------
def probe():
    """S0: rows per second by population and batch on this device, on the first shard set of m3.json (or the sets in MANA_PROBE_SETS; any real shards measure the same)."""
    got = setup(); sets = E.get("MANA_PROBE_SETS", "a-hl2").split(","); pull_data(sets)
    grid = E.get("MANA_PROBE_GRID", "16x512 16x1024 64x512 64x1024 128x1024 256x1024 256x2048").split()
    out = f"{WORK}/probe.json"; status("probe", "running", grid=grid, **got)
    supervise("probe", [PY, "-u", "-m", "mana_jax.probe", "--layout", f"{DATA}/layout.json", "--train", *[f"{DATA}/shards/{d}" for d in sets], "--grid", *grid,
                        "--stretch", str(TEST.get("stretch", 20)), "--out", out], f"{WORK}/probe.log", attempts=1)
    copy_atomic(out, f"{MANA}/probe/probe.json"); return json.load(open(out))

def train_cmd(cfg, out, ckpt):
    c = [PY, "-u", "-m", "mana_jax.train", "--layout", f"{DATA}/layout.json", "--out", out, "--checkpoint-dir", ckpt,
         "--checkpoint-seconds", str(cfg.get("checkpoint_seconds", 600)), "--width", str(cfg["width"]), "--rounds", str(cfg["rounds"]),
         "--population", str(cfg["population"]), "--steps", str(cfg["steps"]), "--batch", str(cfg["batch"]), "--seed", str(cfg["seed"]),
         "--log-every", str(cfg["log_every"]), "--teacher-width", str(cfg["teacher_width"]), "--teacher-rounds", str(cfg["teacher_rounds"]),
         "--teacher-steps", str(cfg["teacher_steps"]), "--train", *[f"{DATA}/shards/{d}" for d in cfg["train"]],
         "--val", *[f"{n}={DATA}/shards/{d}" for n, d in cfg["val"].items()]]
    return c

def gate(report):
    """G1 (plan section 7): the chosen payment is a dominated one at most G1_MAX of the time on the hold-out, in integers. The rest is M4."""
    g1 = {}
    for name, e in report["exported"].items():
        g1[name] = {s: dict(dominated=v, planner=report["sets"][s]["planner_dominated"], cheapest=report["sets"][s]["cheapest_dominated"],
                            rows_with_a_dominated_payment=report["sets"][s]["rows_with_a_dominated_payment"], passed=v <= G1_MAX)
                    for s, v in e["dominated"].items()}
    verdict = dict(g1=g1, g1_max=G1_MAX, passed=bool(g1) and all(x["passed"] for per in g1.values() for x in per.values()), open_gates=OPEN_GATES, utc=utc())
    return verdict

def m3():
    cfg = config(); got = setup()      # config first: a closed config costs no download
    out, ckpt = f"{WORK}/m3/out", f"{WORK}/m3/ckpt"; os.makedirs(out, exist_ok=True)
    if os.path.exists(f"{MANA}/m3/DONE"): status("m3", "complete", note="already done; gate.json on Drive"); return json.load(open(f"{MANA}/m3/gate.json"))
    pull_data(sorted(set(cfg["train"]) | set(cfg["val"].values()))); mirror = Mirror(ckpt); pulled = mirror.pull()
    status("m3", "running", resumed_checkpoints=pulled, config=cfg, **got)
    supervise("m3", train_cmd(cfg, out, ckpt), f"{WORK}/m3/log.local.txt", mirror)
    report = json.load(open(f"{out}/report.json")); verdict = gate(report)
    for f in sorted(os.listdir(out)): copy_atomic(f"{out}/{f}", f"{MANA}/m3/out/{f}")
    write_json(f"{MANA}/m3/gate.json", verdict); write_json(f"{MANA}/m3/DONE", dict(utc=utc(), config=cfg))
    status("m3", "complete", g1_passed=verdict["passed"], g1={n: {s: x["dominated"] for s, x in per.items()} for n, per in verdict["g1"].items()}); return verdict

STAGES = {"setup": setup, "probe": probe, "m3": m3}

# ---- entry: a stage detached from the cell -----------------------------------------------------------------------------------------------
def launch(stage):
    """Start a stage as its own process (start_new_session): it survives the cell. stdout goes to <Drive>/mana/<stage>/log.txt; a crash writes error.txt."""
    if stage == "m3": config()          # refuse here, in the cell, while a value is open
    os.makedirs(f"{MANA}/{stage}", exist_ok=True)
    me = os.path.join(KIT, "mana-kernel.py") if os.path.exists(os.path.join(KIT, "mana-kernel.py")) else os.path.abspath(__file__)
    p = subprocess.Popen([sys.executable, me, stage], stdout=open(f"{MANA}/{stage}/log.txt", "a"), stderr=subprocess.STDOUT, start_new_session=True,
                         env=dict(E, PYTHONUNBUFFERED="1")); say(f"launched {stage} as pid {p.pid}, log {MANA}/{stage}/log.txt"); return p.pid

def main(stage):
    try:
        STAGES[stage]()
        if stage != "m3": status(stage, "done")
        return 0
    except BaseException:
        os.makedirs(f"{MANA}/{stage}", exist_ok=True); text = utc() + " UTC " + traceback.format_exc()
        open(f"{MANA}/{stage}/error.txt", "w").write(text); status(stage, "error", error=text[-400:]); return 1

if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] in STAGES:
    sys.exit(main(sys.argv[1]))
