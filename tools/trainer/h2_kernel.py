# H2 (terra12) on Colab: the fit (A100), the pre-check and the play gate (L4). Thin launcher: the heavy work is the PyTorch trainer
# (train5.py), the checks (training4.h2_checks), the export (export_onnx4.py), eval4 and the Rust tools h2_pair / h2_plan.
# Spec: claude-20261209/HAUPTHEBEL-PLAN.md, section "H2-Spezifikation". Stop points are HARD: the stage writes STOP-<n>.json and
# status.json under <Drive>/h2/ and ends; another session decides. Nothing is retried, no other class or weights are tried.
#
# Per runtime: mount Drive (/content/drive), then start a stage detached (a Colab execute_code cell dies after ~10 min):
#     exec(open("/content/drive/MyDrive/Baylee/AI/h2/kit/h2-kernel.py").read()); launch("fit")      # A100: setup, checks, fit, pre-check, export
#     launch("play")                                                                                 # L4: play gate (needs fit/precheck passed)
# or from a shell:  python h2-kernel.py fit|play|setup-fit|setup-play|export-base [formats...]
# Progress: <Drive>/h2/status.json, <Drive>/h2/<stage>/log.txt; a crash writes <Drive>/h2/<stage>/error.txt (BaseException, with traceback).
# A runtime dies at ~24 h: start the same stage on a new one; the fit resumes from Drive fit/last.pt, the play skips finished chunks.
# Overrides for a dry run: H2_DRIVE, H2_WORK, H2_PY, H2_TEST (json: max_steps, batch_size, unroll, checkpoint_every, cpu, deals, frames, decisions, formats).
import os, sys, json, time, glob, shutil, hashlib, re, signal, subprocess, traceback

E = os.environ
DRV = E.get("H2_DRIVE", "/content/drive/MyDrive/Baylee/AI")
WORK = E.get("H2_WORK", "/content")
TEST = json.loads(E.get("H2_TEST", "{}"))
STATUS_FILE = "status-play-base.json" if len(sys.argv) > 1 and sys.argv[1] == "play-base" else "status.json"   # play-base runs beside the fit
FIT_HOURS_MAX = float(E.get("H2_FIT_HOURS_MAX", "22"))   # stop point 3; 16 h in the spec, raised to 22 h on 10 Dec (A100 measured 4.34 s/step x 16,052 = 19.4 h; fits one 24 h runtime, resume covers a cut)
H2, KIT = f"{DRV}/h2", f"{DRV}/h2/kit"
SYNC = int(E.get("H2_SYNC", "600"))
STATE = f"{WORK}/.h2"
PY = E.get("H2_PY", f"{WORK}/baylee-venv/bin/python")
TRAINER, OPS, MAINBIN = f"{WORK}/h2-trainer/tools/trainer", f"{WORK}/bin-ops", f"{WORK}/bin-main"
DATA, MODELS, LD = f"{WORK}/data/data", f"{WORK}/models", f"{WORK}/live-decks-20261205"
FIT_LOCAL = f"{WORK}/h2-fit"
CLASS = "terra-low"                      # the class the game is played as; fixed by the spec, no other is tried
FORMATS = {"standard": "constructed", "highlander": "highlander", "commander": "commander"}   # name -> eval4 --shape
GATE = {"standard": dict(min_points=2.0, min_z=2.5), "highlander": dict(min_points=-1.5), "commander": dict(min_points=-1.5)}
# Flags of terra11's fit (HANDOVER 1240-1243), changed only as the spec says: data, pilot class, one epoch, bf16. L2-SP to the start
# (--anchor-l2 1e-3, the value of the later fits) as the spec asks; no --new-columns-lr (terra11-main's columns are trained already);
# the new pilot table has its own rate (--pilot-lr). No KL anchor. Validation only at the end (--validation-every beyond the run).
FIT_FLAGS = ["--encoder-version", "11", "--d-model", "640", "--layers", "12", "--heads", "10", "--d-ff", "2560", "--relational-steps", "2",
             "--relational-revision", "2", "--candidate-context-revision", "1", "--thinking-steps", "2", "--activation-checkpointing",
             "--batch-size", "16", "--unroll", "32", "--epochs", "1", "--lr", "1e-5", "--pilot-lr", "1e-4", "--anchor-l2", "1e-3",
             "--precision", "bf16", "--seed", "61013", "--validation-every", "1000000000", "--validation-batch-size", "4",
             "--checkpoint-every", "300"]

def say(*a): print(time.strftime("%H:%M:%S", time.gmtime()), *a, flush=True)
def sh(c, t=None):
    r = subprocess.run(c, shell=True, capture_output=True, text=True, executable="/bin/bash", timeout=t); return (r.stdout + r.stderr).strip()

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

# ---- status and hard stops ---------------------------------------------------------------------------------------------------------------
class StopPoint(Exception): pass

def write_json(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True); tmp = path + ".tmp"; json.dump(obj, open(tmp, "w"), indent=1); os.replace(tmp, path)

def status(stage, state, **kv):
    entry = dict(stage=stage, state=state, utc=time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime()), **kv)
    write_json(f"{H2}/{STATUS_FILE}", entry); say(stage, state, json.dumps(kv)[:300]); return entry

def stop(point, why, **kv):
    """A stop point of the spec: record it on Drive and end the stage. Never improvise past it."""
    write_json(f"{H2}/STOP-{point}.json", dict(point=point, why=why, utc=time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime()), **kv))
    status("stop", f"STOP-{point}", why=why, **kv); raise StopPoint(f"stop point {point}: {why}")

def no_stop():
    left = sorted(glob.glob(f"{H2}/STOP-*.json"))
    if left: raise RuntimeError("an earlier stop point stands, report it before going on: " + ", ".join(os.path.basename(p) for p in left))

# ---- kit ---------------------------------------------------------------------------------------------------------------------------------
def manifest():
    p = f"{KIT}/kit.sha256"
    if not os.path.exists(p): raise RuntimeError(f"no manifest {p}: is Drive mounted at {DRV}?")
    return {l.split()[1]: l.split()[0] for l in open(p) if l.strip()}

def fetch(rel, dst):
    """Copy a kit file (path relative to kit/) to local disk, verified against kit.sha256."""
    want = manifest().get(rel)
    if not want: raise RuntimeError(f"{rel} is not in kit.sha256")
    ok = f"{STATE}/{hashlib.sha1(dst.encode()).hexdigest()[:10]}.ok"
    if os.path.exists(dst) and os.path.exists(ok) and open(ok).read() == want: return want
    copy_atomic(f"{KIT}/{rel}", dst, check=want); open(ok, "w").write(want); return want

def kit_file(prefix):
    hit = [r for r in manifest() if os.path.basename(r).startswith(prefix)]
    if len(hit) != 1: raise RuntimeError(f"kit files for {prefix!r}: {hit}")
    return hit[0]

def py_ok():
    return os.path.exists(PY) and subprocess.run([PY, "-c", "import torch, numpy, onnx, onnxruntime"], capture_output=True).returncode == 0

def make_venv():
    if not shutil.which("uv"): sh(f"{sys.executable} -m pip install -q uv", t=600)
    req = f"{WORK}/baylee-venv.requirements.txt"; fetch("baylee-venv.requirements.txt", req); v = os.path.dirname(os.path.dirname(PY))
    out = sh(f"uv venv --python /usr/bin/python3 --prompt baylee-trainer {v} && uv pip install --python {PY} -r {req}"
             " --extra-index-url https://download.pytorch.org/whl/cu132 --index-strategy unsafe-best-match 2>&1 | tail -5", t=3600)
    if not py_ok(): raise RuntimeError("venv install failed: " + out)

def keepalive():
    """Colab reclaims GPU runtimes whose GPU idles (~24 min); a light matmul loop covers setup and copies."""
    if TEST.get("cpu") or not shutil.which("nvidia-smi") or os.path.exists(f"{STATE}/ka.pid") and os.path.exists(f"/proc/{open(f'{STATE}/ka.pid').read()}"): return
    code = "import os,time,torch\nx=torch.randn(1024,1024,device='cuda')\nwhile not os.path.exists('/content/KEEPALIVE-STOP'):\n (x@x).sum().item(); time.sleep(2)"
    p = subprocess.Popen([PY, "-c", code], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True); open(f"{STATE}/ka.pid", "w").write(str(p.pid))

def untar(rel, into, mark, zstd=True):
    if os.path.exists(f"{STATE}/{mark}.ok"): return
    tmp = f"{WORK}/{os.path.basename(rel)}"; fetch(rel, tmp)
    if zstd and not shutil.which("zstd"): sh("apt-get install -y -qq zstd", t=300)
    os.makedirs(into, exist_ok=True); r = subprocess.run(["tar", *(["-I", "zstd"] if zstd else []), "--overwrite", "-xf", tmp, "-C", into], capture_output=True, text=True)
    if r.returncode: raise RuntimeError(f"unpack {rel}: {r.stderr[-300:]}")
    os.remove(tmp); open(f"{STATE}/{mark}.ok", "w").write("ok")

def setup(role):
    """Venv, trainer, binaries, terra11-main, decks and (fit only) the data and the plan; all verified against kit.sha256."""
    os.makedirs(STATE, exist_ok=True)
    if not os.path.isdir(DRV): raise RuntimeError(f"Drive not mounted: {DRV}")
    if not py_ok(): make_venv()
    keepalive()
    untar(kit_file("trainer-"), f"{WORK}/h2-trainer", "trainer", zstd=False)
    untar(kit_file("bin-ops-"), OPS, "bin-ops"); untar(kit_file("bin-main-"), MAINBIN, "bin-main")
    untar(kit_file("live-decks-"), WORK, "decks")
    os.makedirs(f"{MODELS}/terra11-main", exist_ok=True)
    fetch("terra11-main/net.pt", f"{MODELS}/terra11-main/net.pt"); fetch("terra11-main/meta.json", f"{MODELS}/terra11-main/meta.json")
    fetch("h2-plan.json", f"{WORK}/h2-plan.json")
    if role == "fit": untar("h2-data.tar", f"{WORK}/data", "data", zstd=False)
    build_manifests()
    gpu = sh("nvidia-smi --query-gpu=name,memory.total --format=csv,noheader") or "none"
    tv = sh(f"{PY} -c 'import torch; print(torch.__version__, torch.cuda.is_available())'")
    if shutil.which("nvidia-smi") and not TEST.get("cpu") and not tv.endswith("True"): raise RuntimeError("torch sees no CUDA: " + tv)
    say(f"setup {role} ok | gpu {gpu} | vCPU {len(os.sched_getaffinity(0))} | disk free {shutil.disk_usage(WORK).free >> 30} GiB | torch {tv}")

def build_manifests():
    """Per format: manifest.colab.json = the playable test pool with the paths moved to this runtime."""
    for f in FORMATS:
        dst = f"{LD}/{f}/manifest.colab.json"
        if os.path.exists(dst): continue
        src = f"{LD}/{f}/manifest.playable-8db69ee57b.represented.json"
        if not os.path.exists(src): src = f"{LD}/{f}/manifest.playable-8db69ee57b.json"
        m = json.load(open(src))
        for d in m["decks"]: d["path"] = d["path"].replace("/home/ace/baylee-training", WORK)
        json.dump(m, open(dst, "w"))

def tool_env(extra=None):
    return dict(E, PATH=f"{OPS}:/usr/local/bin:/usr/bin:/bin", BAYLEE_TRAIN_OPS=f"{OPS}/train_ops", PYTORCH_CUDA_ALLOC_CONF="expandable_segments:True", OMP_NUM_THREADS="2",
                **({"CUDA_VISIBLE_DEVICES": ""} if TEST.get("cpu") else {}), **(extra or {}))

def run(cmd, log, cwd=TRAINER, env=None, check=True):
    with open(log, "a") as lf: r = subprocess.run(cmd, cwd=cwd, env=env or tool_env(), stdout=lf, stderr=subprocess.STDOUT)
    if check and r.returncode: raise RuntimeError(f"{' '.join(map(str, cmd))[:200]} exit {r.returncode}: " + open(log).read()[-600:])
    return r.returncode

# ---- fit ---------------------------------------------------------------------------------------------------------------------------------
def checks(mode, out, *extra):
    """training4.h2_checks warmstart|precheck; the report is a JSON file; exit 1 = failed."""
    cmd = [PY, "-u", "-m", "training4.h2_checks", mode, "--data", DATA, "--plan", f"{WORK}/h2-plan.json", "--out", out, *extra]
    if TEST.get("cpu"): cmd += ["--device", "cpu"]
    rc = run(cmd, f"{FIT_LOCAL}/checks.log", check=False)
    return rc, (json.load(open(out)) if os.path.exists(out) else {"passed": False, "error": open(f"{FIT_LOCAL}/checks.log").read()[-600:]})

def log_lines(log):
    """(step, loss, time) of the trainer's step lines, and its plan line."""
    steps, plan = [], None
    for l in open(log, errors="replace"):
        m = re.match(r"\[train4\] step=(\d+) .*?loss=([-\w.+]+)", l)
        if m: steps.append((int(m[1]), float(m[2])))
        m = re.search(r"\[train4\] plan: batches_per_epoch=(\d+) epochs=(\d+) total_steps=(\d+)", l)
        if m: plan = int(m[3])
    return steps, plan

class Drive:
    """Mirrors the fit's output dir to Drive: last.pt with the previous one kept, everything else by size+mtime."""
    def __init__(s): s.d, s.l, s.seen = f"{H2}/fit", FIT_LOCAL, {}
    def pull_last(s):
        cand = [p for p in (f"{s.d}/last.pt", f"{s.d}/last.prev.pt") if os.path.exists(p)]
        if os.path.exists(f"{s.l}/last.pt") or not cand: return "local" if os.path.exists(f"{s.l}/last.pt") else "fresh"
        os.makedirs(s.l, exist_ok=True); copy_atomic(cand[0], f"{s.l}/last.pt"); return "drive " + os.path.basename(cand[0])
    def push(s, final=False):
        os.makedirs(s.d, exist_ok=True); n = 0
        for p in glob.glob(f"{s.l}/*"):
            name = os.path.basename(p)
            if not os.path.isfile(p) or name.startswith(".") or ".partial" in p or name in ("checks.log",): continue
            st = os.stat(p); key = (st.st_size, st.st_mtime_ns)
            if s.seen.get(name) == key: continue
            if name == "last.pt" and os.path.exists(f"{s.d}/last.pt"): os.replace(f"{s.d}/last.pt", f"{s.d}/last.prev.pt")
            copy_atomic(p, f"{s.d}/{name}"); s.seen[name] = key; n += 1
        return n

def train_cmd(resume):
    nw = TEST.get("num_workers", max(1, min(4, (len(os.sched_getaffinity(0)) or 2) - 1)))
    c = [PY, "-u", "train5.py", "--init", f"{MODELS}/terra11-main", "--data", DATA, "--out", FIT_LOCAL, "--pilot-plan", f"{WORK}/h2-plan.json", *FIT_FLAGS, "--num-workers", str(nw)]
    for k in ("max_steps", "batch_size", "unroll", "checkpoint_every"):
        if TEST.get(k) is not None: c += [f"--{k.replace('_', '-')}", str(TEST[k])]
    if TEST.get("cpu"): c += ["--precision", "fp32", "--max-shards", str(TEST.get("max_shards", 6))]
    return c + (["--resume", f"{FIT_LOCAL}/last.pt"] if resume else [])

def fit():
    """Stop point 2 (warm start), the fit with stop point 3 at step 200, final validation, pre-check (stop point 5), export (stop point 4)."""
    no_stop(); setup("fit"); dr = Drive(); os.makedirs(FIT_LOCAL, exist_ok=True)
    if not os.path.exists(f"{H2}/fit/warmstart.json"):
        status("fit", "warmstart-check")
        rc, rep = checks("warmstart", f"{FIT_LOCAL}/warmstart.json", "--init", f"{MODELS}/terra11-main", "--max-frames", str(TEST.get("frames", 2000)), "--every", "20",
                         "--device", "cpu", "--threads", str(os.cpu_count() or 8))   # exact on CPU; on the GPU two nets round apart (STOP-2, 10 Dec: 5.0e-5)
        write_json(f"{H2}/fit/warmstart.json", rep)
        if not rep.get("passed"): stop(2, "terra12 with a zero table differs from terra11-main", report=rep)
    if not os.path.exists(f"{H2}/fit/DONE"):
        fit_train(dr)
    elif not os.path.exists(f"{FIT_LOCAL}/net.pt"):   # a new runtime after the fit: the net from Drive
        for f in ("net.pt", "meta.json"): copy_atomic(f"{H2}/fit/{f}", f"{FIT_LOCAL}/{f}")
    return finish(dr)

def fit_train(dr):
    log = f"{FIT_LOCAL}/fit.log"; t0 = time.time(); attempts = 0; gate_file = f"{H2}/fit/gate200.passed"
    while True:
        src = dr.pull_last(); resume = os.path.exists(f"{FIT_LOCAL}/last.pt"); c = train_cmd(resume); status("fit", "training", start=src, attempt=attempts + 1)
        with open(log, "a") as lf: lf.write(f"\n=== attempt {attempts + 1} from {src} ===\n")
        p = subprocess.Popen(c, stdout=open(log, "a"), stderr=subprocess.STDOUT, cwd=TRAINER, env=tool_env(), start_new_session=True)
        last = time.time(); seen_at = {}; old = {st for st, _ in log_lines(log)[0]}
        while p.poll() is None:
            time.sleep(20)
            steps, plan = log_lines(log)
            for st, _ in steps:
                if st not in old: seen_at.setdefault(st, time.time())
            if steps and not os.path.exists(gate_file) and steps[-1][0] >= 200:
                try: gate_200(steps, plan, seen_at)
                except StopPoint: os.killpg(p.pid, signal.SIGTERM); dr.push(); raise
            if time.time() - last >= SYNC:
                n = dr.push(); last = time.time(); s = steps[-1] if steps else (0, None)
                status("fit", "training", step=s[0], loss=s[1], total_steps=plan, synced=n, tail=open(log, errors="replace").read()[-200:].replace("\n", " | "))
        rc = p.wait()
        if rc == 0: break
        dr.push(); attempts += 1; say(f"trainer exit {rc}; tail:", open(log, errors="replace").read()[-500:])
        if attempts > 3: status("fit", "failed", exit=rc); raise RuntimeError(f"trainer failed {attempts} times; see {H2}/fit/fit.log")
    if not os.path.exists(f"{FIT_LOCAL}/net.pt"): raise RuntimeError("trainer ended without net.pt")
    dr.push(final=True); copy_atomic(log, f"{H2}/fit/fit.log")
    write_json(f"{H2}/fit/DONE", dict(wall_s=round(time.time() - t0), attempts=attempts, utc=time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime())))

def gate_200(steps, plan, seen_at):
    """Stop point 3, read once at step 200: the loss does not fall, is not finite, or the run would take more than FIT_HOURS_MAX."""
    import math
    losses = [l for _, l in steps]
    if not all(math.isfinite(l) for l in losses): stop(3, "loss is NaN or infinite", steps=steps[-8:])
    first = [l for s, l in steps if 25 <= s <= 100]; late = [l for s, l in steps if 125 <= s <= 200]
    if not first or not late: return
    # s/step from the wall time between two observed step lines (the first one from 25 on and the last), so startup and cache builds do not count
    lo = min((st for st in seen_at if st >= 25), default=None); hi = max(seen_at, default=0)
    if lo is None or hi - lo < 100: return   # (a resumed run has no fresh steps)
    rate = (seen_at[hi] - seen_at[lo]) / (hi - lo); hours = (plan or 0) * rate / 3600
    rec = dict(first_mean=sum(first) / len(first), late_mean=sum(late) / len(late), s_per_step=round(rate, 2), total_steps=plan, projected_hours=round(hours, 1))
    if rec["late_mean"] >= rec["first_mean"]: stop(3, "loss does not fall over the first 200 steps", **rec)
    if hours > FIT_HOURS_MAX and not TEST.get("cpu"): stop(3, f"the projection is above {FIT_HOURS_MAX:g} h", **rec)
    write_json(f"{H2}/fit/gate200.passed", rec); say("stop point 3 passed at step 200:", rec)

def finish(dr):
    """After the fit: the pre-check (stop point 5), then the export with the class baked in (stop point 4)."""
    no_stop()
    if not os.path.exists(f"{H2}/fit/precheck.json"):
        status("fit", "precheck")
        rc, rep = checks("precheck", f"{FIT_LOCAL}/precheck.json", "--base", f"{MODELS}/terra11-main", "--model", FIT_LOCAL, "--every", str(TEST.get("every", 1)),
                         "--max-decisions", str(TEST.get("decisions", 6000)))
        write_json(f"{H2}/fit/precheck.json", rep)
        if not rep.get("passed"): stop(5, "the pre-check missed: Terra-low teacher hits are not 2 points above terra11-main", report=rep)
    status("fit", "export")
    export_net("terra12", FIT_LOCAL, ["--pilot-class", CLASS])
    export_net("terra11-main", f"{MODELS}/terra11-main", [])
    smoke8("terra12")
    status("fit", "complete", note="net.pt, export, pre-check on Drive; start the play gate on L4 runtimes")
    return json.load(open(f"{H2}/fit/precheck.json"))

# ---- export and play ---------------------------------------------------------------------------------------------------------------------
def export_net(name, model_dir, flags):
    """export_onnx4.py, then the fp16 graphs eval4 reads (k0, k2) as one tar on Drive. A pilot class makes parity < 1e-4 a stop point."""
    tar = f"{H2}/export/{name}.tar"
    if os.path.exists(tar): return
    out = f"{WORK}/refs/{name}"; shutil.rmtree(out, ignore_errors=True); os.makedirs(FIT_LOCAL, exist_ok=True)   # the export log; a play-only runtime has no fit folder
    run([PY, "export_onnx4.py", "--model", model_dir, "--out", out, "--thinking-steps", "2", "--precision", "both", *flags], f"{FIT_LOCAL}/export-{name}.log")
    meta = json.load(open(f"{out}/model.onnx.json"))
    if flags and (meta["parity_max_abs_diff"] > 1e-4 or "pilot_class" not in meta): stop(4, "ONNX parity with the baked class is not below 1e-4", parity=meta["parity_max_abs_diff"])
    stage = f"{WORK}/refs/{name}-pack"; shutil.rmtree(stage, ignore_errors=True); os.makedirs(f"{stage}/{name}/fp16")
    for f in ("card_structure.json", "model.onnx.json", "model.k0.onnx", "model.k2.onnx", "model.onnx"): shutil.copy(f"{out}/fp16/{f}", f"{stage}/{name}/fp16/{f}")
    shutil.copy(f"{out}/model.onnx.json", f"{stage}/{name}/model.onnx.json")
    subprocess.run(["tar", "-cf", f"{stage}.tar", "-C", stage, name], check=True); copy_atomic(f"{stage}.tar", tar)
    write_json(f"{H2}/export/{name}.meta.json", meta)

def play_env():
    libs = sorted(glob.glob(f"{os.path.dirname(os.path.dirname(PY))}/lib/python*/site-packages/nvidia/*/lib"))
    e = dict(E, BAYLEE_EP="cpu" if TEST.get("cpu") else "cuda", LD_LIBRARY_PATH=":".join([MAINBIN, *libs, E.get("LD_LIBRARY_PATH", "")])); e.pop("ORT_DYLIB_PATH", None); return e

def unpack_net(name):
    d = f"{WORK}/refs/{name}"
    if not os.path.exists(f"{d}/fp16/model.k2.onnx"):
        os.makedirs(f"{WORK}/refs", exist_ok=True); subprocess.run(["tar", "-xf", f"{H2}/export/{name}.tar", "-C", f"{WORK}/refs"], check=True)
    return d

def eval_chunk(model, out, fmt, opponent, offset, deals, threads):
    shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
    c = [f"{MAINBIN}/eval4", "--model", model, "--against", opponent, "--precision", "float16", "--raw-policy", "--numbers-only", "--no-baseline", "--temperature", "0",
         "--thinking-steps", "2", "--seats", "2", "--deals", str(deals), "--deal-offset", str(offset), "--generated", "0", "--shape", FORMATS[fmt],
         "--decks-manifest", f"{LD}/{fmt}/manifest.colab.json", "--deck-split", "test", "--deck-schedule", "round-robin", "--first-seed", "97960001",
         "--policy-seed", "97960117", "--max-decisions", "5000", "--threads", str(threads), "--inference-batch", "32", "--record-out", f"{out}/records", "--out", f"{out}/eval.json"]
    with open(f"{out}/log.txt", "w") as lf: r = subprocess.run(c, env=play_env(), stdout=lf, stderr=subprocess.STDOUT)
    if r.returncode: raise RuntimeError(f"eval4 exit {r.returncode}: " + open(f"{out}/log.txt").read()[-600:])
    return json.load(open(f"{out}/eval.json"))

def smoke8(name):
    """Stop point 4, second half: 8 deals with the main binary; every game must end, the decision latency must show the GPU."""
    model = unpack_net(name); threads = max(2, len(os.sched_getaffinity(0)) - 1)
    ev = eval_chunk(model, f"{WORK}/play/smoke-{name}", "standard", "expert", 0, 8, threads)
    games = [json.loads(l) for l in open(f"{WORK}/play/smoke-{name}/records/games.jsonl")]
    bad = [g["i"] for g in games if g["outcome"]["kind"] not in ("won", "lost", "draw") or not g.get("complete", True)]
    if len(games) != 8 or bad: stop(4, "the 8 smoke deals did not all end", games=len(games), bad=bad)
    p50 = ev.get("latency_ms", {}).get("p50")
    if p50 is not None and p50 > 40 and not TEST.get("cpu"): stop(4, "decision latency shows no GPU", p50=p50)
    write_json(f"{H2}/export/smoke8-{name}.json", dict(games=len(games), wins=sum(g["outcome"]["kind"] == "won" and g["outcome"]["seat"] == g["focal_seat"] for g in games), p50=p50))

def play(formats=None, deals=None, steady=None, chunk=None):
    """The play gate: terra12 against terra11-main on the same deals, both raw, house expert, test decks, main binary, paired.
    Chunks go to Drive play/<format>/<opponent>/<net>/c<offset>/ and are skipped when present (several L4 runtimes can share the formats)."""
    steady = steady or TEST.get("steady", 512); chunk = chunk or TEST.get("chunk", 256)
    no_stop(); pre = f"{H2}/fit/precheck.json"
    if not os.path.exists(pre) or not json.load(open(pre)).get("passed"): raise RuntimeError("no passed pre-check on Drive: no play test (stop point 5)")
    setup("play"); deals = deals or TEST.get("deals", 2048); formats = formats or TEST.get("formats") or list(FORMATS)
    play_chunks({n: unpack_net(n) for n in ("terra12", "terra11-main")}, formats, deals, steady, chunk)
    return evaluate(formats)

def play_base(*formats):
    """The reference half of the play gate ahead of the fit: terra11-main alone, the same deals, flags and binary as play().
    It does not depend on terra12, so no pre-check is needed; play() later skips these chunks. Status goes to status-play-base.json."""
    steady, chunk = TEST.get("steady", 512), TEST.get("chunk", 256); deals = TEST.get("deals", 2048)
    formats = list(formats) or TEST.get("formats") or list(FORMATS)
    setup("play"); export_net("terra11-main", f"{MODELS}/terra11-main", [])
    play_chunks({"terra11-main": unpack_net("terra11-main")}, formats, deals, steady, chunk)

def play_chunks(nets, formats, deals, steady, chunk):
    threads = max(2, len(os.sched_getaffinity(0)) - 1)
    for fmt in formats:
        for opp, n_deals in (("expert", deals), ("steady", steady)):
            for off in range(0, n_deals, chunk):
                for net, model in nets.items():
                    d = f"{H2}/play/{fmt}/{opp}/{net}/c{off:05d}"
                    if os.path.exists(f"{d}/games.jsonl"): continue
                    t0 = time.time(); status("play", "running", format=fmt, opponent=opp, net=net, offset=off)
                    eval_chunk(model, f"{WORK}/play/{fmt}-{opp}-{net}-{off}", fmt, opp, off, min(chunk, n_deals - off), threads)
                    copy_atomic(f"{WORK}/play/{fmt}-{opp}-{net}-{off}/eval.json", f"{d}/eval.json"); copy_atomic(f"{WORK}/play/{fmt}-{opp}-{net}-{off}/records/games.jsonl", f"{d}/games.jsonl")
                    say(f"play {fmt} {opp} {net} deals {off}+{min(chunk, n_deals - off)}: {round(time.time() - t0)} s")

def evaluate(formats=None):
    """h2_pair per format and opponent from what is on Drive; the gate verdict is read once and is the last state."""
    out = {}
    for fmt in formats or list(FORMATS):
        for opp in ("expert", "steady"):
            a, b = f"{H2}/play/{fmt}/{opp}/terra12", f"{H2}/play/{fmt}/{opp}/terra11-main"
            if not (os.path.isdir(a) and os.path.isdir(b)): continue
            gate = GATE[fmt] if opp == "expert" else {}
            flags = [f"--{k.replace('_', '-')}={v}" for k, v in gate.items()]
            r = subprocess.run([f"{OPS}/h2_pair", "--candidate", a, "--reference", b, "--out", f"{H2}/play/{fmt}-{opp}.json", *flags], capture_output=True, text=True)
            if r.returncode: raise RuntimeError("h2_pair: " + r.stderr[-400:])
            out[f"{fmt}-{opp}"] = json.loads(r.stdout)
    write_json(f"{H2}/play/result.json", out); status("play", "evaluated", result={k: (v["pairing"]["points"], v["pairing"]["z"], v["passed"]) for k, v in out.items()}); return out

# ---- entry: a stage detached from the cell ---------------------------------------------------------------------------------------------
STAGES = {"fit": fit, "play": play, "setup-fit": lambda: setup("fit"), "setup-play": lambda: setup("play"), "evaluate": evaluate,
          "export-base": lambda: (setup("play"), export_net("terra11-main", f"{MODELS}/terra11-main", [])), "play-base": play_base}

def launch(stage, *args):
    """Start a stage as its own process (start_new_session): it survives the cell, and a crash writes error.txt."""
    os.makedirs(f"{H2}/{stage}", exist_ok=True); me = os.path.join(KIT, "h2-kernel.py") if os.path.exists(os.path.join(KIT, "h2-kernel.py")) else os.path.abspath(__file__)
    p = subprocess.Popen([sys.executable, me, stage, *args], stdout=open(f"{H2}/{stage}/log.txt", "a"), stderr=subprocess.STDOUT, start_new_session=True,
                         env=dict(E, PYTHONUNBUFFERED="1")); say(f"launched {stage} as pid {p.pid}, log {H2}/{stage}/log.txt"); return p.pid

def main(argv):
    stage, args = argv[0], argv[1:]
    try:
        r = STAGES[stage](*args) if stage != "play" else play(formats=args or None)
        status(stage, "done"); return 0
    except StopPoint as e:
        say("STOP:", e); return 3
    except BaseException:
        os.makedirs(f"{H2}/{stage}", exist_ok=True); open(f"{H2}/{stage}/error.txt", "w").write(time.strftime("%Y-%m-%d %H:%M:%S UTC ", time.gmtime()) + traceback.format_exc())
        status(stage, "error", error=traceback.format_exc()[-400:]); return 1

if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] in STAGES:
    sys.exit(main(sys.argv[1:]))
