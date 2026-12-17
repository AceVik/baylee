# RL generation 1 (SELBSTLERNEN-PLAN 3.3) on a GCP G4 VM: PPO on terra12b-deep from its own on-policy games, the export of the result and the mirror-pair gate.
# One file, driven by `cargo tools gpu-launch --job rl-g1` (launcher and watcher on acenb). On the VM, as root:
#   rl_g1_kernel.py keygen | run < sealed | fit      (as k2_kernel.py: the sealed `colab` remote reaches only rclone children)
# The kernel only sequences; the logic is in the trainer (recurrent_ppo4), convert4, train_ops, eval4 and h2_pair.
#
# Phases (each idempotent; a recreated VM repeats the cheap ones and resumes the fit from colab:<root>/fit/last.pt):
#   setup    kit (trainer, binaries, venv, base net, decks, critic) verified against rl-g1.kit.json
#   records  the filed blocks of the collection, each verified against the manifest the kit names
#   convert  convert4 --exclude-unclean-games --keep-fallback-games over all blocks (runtime fallback answers carry no
#            log-probability and are masked from the policy loss, so such games stay); the cap/abnormal rate per format (a guard, STOP-3 above 4 %)
#   admit    train_ops admit-policy bound to the base net's checkpoint
#   fit      train_rl4 --episode-batch: lambda 1, KL anchor per format, value-trunk-grad off, the K2 critic as baseline if the kit has one
#   export   export_onnx4 with terra-low baked in (fp16 as terra12b's, fp32 for the next collection)
#   gate     mirror pairs, 2,048 deals (1,024 tables) per format vs house Expert: G1 and terra12b-deep, plus terra11-main in Highlander and
#            Commander; fresh seeds (k2_collect::plan::G1_GATE_SEEDS), the live rule (eval4 default, 1 free mulligan); read once
# Outputs on Drive (colab:<root>): status.json, collection-report.json, fit/ (last.pt, net.pt, meta.json), export/ (g1.tar, g1-fp32.tar), gate/ (chunks, result.json).
import os, sys, json, time, hashlib, subprocess, threading, shutil, traceback, re, tarfile, glob

E = os.environ
RROOT = E.get("RLG1_REMOTE_ROOT", "rl/g1")
REMOTE = f"colab:{RROOT}"
LOCAL = E.get("RLG1_LOCAL") == "1"
TEST = json.loads(E.get("RLG1_TEST", "{}"))
W = E.get("RLG1_WORK", "/mnt/work")
STATE = f"{W}/state"
LOG = E.get("RLG1_LOG", "/var/log/rl-g1-kernel.log")
CREDS = {}
PY = TEST.get("py", "/opt/rlg1venv/bin/python")
TRAINER = f"{W}/trainer/tools/trainer"
BIN = TEST.get("bin", f"{W}/bin")
BASE = f"{W}/base"                      # terra12b-deep: net.pt, meta.json
RECORDS = f"{W}/records"
DATASET = f"{W}/dataset"
ADMISSION = f"{W}/admission.json"
FIT = f"{W}/fit"
LD = f"{W}/live-decks-20261205"
PILOT = "terra-low"
MAX_EXCLUDED = 0.04                     # the plan's block limit for answer_cap, applied to every kind of excluded game
GATE_SEEDS = {"standard": 98_200_001, "highlander": 98_210_001, "commander": 98_220_001}   # a cell each, fresh (blocked in k2-collect); +policy 116
FORMATS = {"standard": "constructed", "highlander": "highlander", "commander": "commander"}
DEALS = int(TEST.get("deals", 2048))
CHUNK = int(TEST.get("chunk", 256))
HB = {}
HB_LOCK = threading.Lock()
KIT = {}


def say(*a): print(time.strftime("%H:%M:%S", time.gmtime()), *a, flush=True)
def utc(): return time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime())
def renv(): return dict(os.environ, **CREDS)


def rc(*args, check=True, timeout=None):
    r = subprocess.run(["rclone", *args], env=renv(), capture_output=True, text=True, timeout=timeout)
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
def sh(c, t=None):
    r = subprocess.run(c, shell=True, capture_output=True, text=True, executable="/bin/bash", timeout=t); return (r.stdout + r.stderr).strip()


# ---- the seal (as k2_kernel.py) -----------------------------------------------------------------------------------------------------------
IDENT = "/dev/shm/rlg1.id"


def keygen():
    subprocess.run(["/opt/k/bin/pip", "install", "-q", "pyrage"], check=True)
    import pyrage
    ident = pyrage.x25519.Identity.generate()
    fd = os.open(IDENT, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600); os.write(fd, str(ident).encode()); os.close(fd)
    print("RECIPIENT", ident.to_public(), flush=True)


def unseal(sealed):
    import pyrage
    ident = pyrage.x25519.Identity.from_str(open(IDENT).read().strip())
    try: remote = json.loads(pyrage.decrypt(sealed, [ident]))
    finally: os.remove(IDENT)
    for k, v in remote.items(): CREDS[f"RCLONE_CONFIG_COLAB_{k.upper()}"] = str(v)
    if CREDS.get("RCLONE_CONFIG_COLAB_TYPE") != "drive": raise RuntimeError("unsealed remote is not a drive remote")


# ---- status ---------------------------------------------------------------------------------------------------------------------------------
def push_status():
    with HB_LOCK: entry = dict(HB, utc=utc())
    write_json(f"{W}/status.json", entry)
    rc("copyto", f"{W}/status.json", f"{REMOTE}/status.json", check=False)


def status(state, **kv):
    with HB_LOCK: HB.update(stage="rl-g1", state=state, **kv)
    say("status", state, json.dumps(kv)[:300]); push_status()


def heartbeat():
    def loop():
        while True:
            time.sleep(60)
            try: push_status()
            except BaseException as e: say("heartbeat:", e)
    threading.Thread(target=loop, daemon=True).start()


class StopPoint(Exception): pass


def stop(point, why, **kv):
    write_json(f"{W}/STOP-{point}.json", dict(point=point, why=why, utc=utc(), **kv))
    rc("copyto", f"{W}/STOP-{point}.json", f"{REMOTE}/STOP-{point}.json", check=False)
    status(f"STOP-{point}", why=why, **kv); raise StopPoint(f"stop point {point}: {why}")


# ---- kit --------------------------------------------------------------------------------------------------------------------------------------
def fetch_verified(src, dst, sha):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if not (os.path.exists(dst) and sha_of(dst) == sha):
        rc("copyto", src, dst)
        if sha_of(dst) != sha: raise RuntimeError(f"sha256 of {src} differs from the kit's")


def venv_ok():
    return os.path.exists(PY) and subprocess.run([PY, "-c", "import torch, numpy"], capture_output=True).returncode == 0


def setup_kit(kit):
    os.makedirs(STATE, exist_ok=True); stage = f"{W}/kitfiles"
    t = kit["trainer"]; fetch_verified(f"{REMOTE}/kit/{t['file']}", f"{stage}/{t['file']}", t["sha256"])
    if not os.path.exists(f"{STATE}/trainer.ok"):
        os.makedirs(f"{W}/trainer", exist_ok=True)
        with tarfile.open(f"{stage}/{t['file']}") as tf: tf.extractall(f"{W}/trainer")
        open(f"{STATE}/trainer.ok", "w").write("ok")
    if not TEST.get("bin"):
        b = kit["bins"]; fetch_verified(f"{REMOTE}/kit/{b['file']}", f"{stage}/{b['file']}", b["sha256"])
        if not os.path.exists(f"{STATE}/bins.ok"):
            os.makedirs(BIN, exist_ok=True)
            r = subprocess.run(["tar", "-I", "zstd", "-xf", f"{stage}/{b['file']}", "-C", BIN], capture_output=True, text=True)
            if r.returncode: raise RuntimeError("unpack bins: " + r.stderr[-300:])
            open(f"{STATE}/bins.ok", "w").write("ok")
    if not TEST.get("py") and not venv_ok():
        q = kit["requirements"]; fetch_verified(q["src"], f"{stage}/requirements.txt", q["sha256"])
        out = sh(f"uv venv --python /usr/bin/python3 --prompt rlg1 /opt/rlg1venv && uv pip install --python {PY} -r {stage}/requirements.txt"
                 " --extra-index-url https://download.pytorch.org/whl/cu132 --index-strategy unsafe-best-match 2>&1 | tail -5", t=3600)
        if not venv_ok(): raise RuntimeError("venv install failed: " + out)
    if not TEST.get("base"):
        for name, sha in kit["base"]["files"].items(): fetch_verified(f"{kit['base']['src']}/{name}", f"{BASE}/{name}", sha)
    if not os.path.exists(f"{STATE}/decks.ok") and not TEST.get("decks"):
        d = kit["live_decks"]; fetch_verified(d["src"], f"{stage}/live-decks.tar.zst", d["sha256"])
        subprocess.run(["tar", "-I", "zstd", "-xf", f"{stage}/live-decks.tar.zst", "-C", W], check=True); build_manifests(); open(f"{STATE}/decks.ok", "w").write("ok")
    c = kit.get("critic")
    if c: fetch_verified(c["src"], f"{W}/critic/critic.baked.pt", c["sha256"])
    tv = sh(f"{PY} -c 'import torch; print(torch.__version__, torch.cuda.is_available())'")
    if shutil.which("nvidia-smi") and not TEST.get("cpu") and not tv.endswith("True"): raise RuntimeError("torch sees no CUDA: " + tv)
    say(f"setup ok | vCPU {len(os.sched_getaffinity(0))} | disk free {shutil.disk_usage(W).free >> 30} GiB | torch {tv}")


def build_manifests():
    """Per format: manifest.colab.json = the playable test pool with the paths moved to this machine (as h2_kernel.py)."""
    for f in FORMATS:
        dst = f"{LD}/{f}/manifest.colab.json"
        if os.path.exists(dst): continue
        src = f"{LD}/{f}/manifest.playable-8db69ee57b.represented.json"
        if not os.path.exists(src): src = f"{LD}/{f}/manifest.playable-8db69ee57b.json"
        m = json.load(open(src))
        for d in m["decks"]: d["path"] = d["path"].replace("/home/ace/baylee-training", W)
        json.dump(m, open(dst, "w"))


def tool_env():
    libs = sorted(glob.glob(f"{os.path.dirname(os.path.dirname(PY))}/lib/python*/site-packages/nvidia/*/lib"))
    return dict(E, PATH=f"{BIN}:/usr/local/bin:/usr/bin:/bin", BAYLEE_TRAIN_OPS=f"{BIN}/train_ops", PYTORCH_CUDA_ALLOC_CONF="expandable_segments:True",
                LD_LIBRARY_PATH=":".join([BIN, *libs, E.get("LD_LIBRARY_PATH", "")]), **({"CUDA_VISIBLE_DEVICES": "", "BAYLEE_EP": "cpu"} if TEST.get("cpu") else {"BAYLEE_EP": "cuda"}))


def run_logged(cmd, log, cwd=None, check=True):
    with open(log, "a") as lf: r = subprocess.run(cmd, cwd=cwd or TRAINER, env=tool_env(), stdout=lf, stderr=subprocess.STDOUT)
    if check and r.returncode: raise RuntimeError(f"{' '.join(map(str, cmd))[:200]} exit {r.returncode}: " + open(log, errors="replace").read()[-800:])
    return r.returncode


# ---- records, convert, admit ------------------------------------------------------------------------------------------------------------
def phase_records(kit):
    blocks = kit["records"]["blocks"]; status("records", blocks=len(blocks))
    for b in blocks:
        local = f"{RECORDS}/{b['id']}"
        if os.path.exists(f"{local}/.ok"): continue
        shutil.rmtree(local, ignore_errors=True)
        rc("copy", f"{kit['records']['src']}/{b['id']}", local, "--transfers", "8")
        if sha_of(f"{local}/manifest.json") != b["sha256"] and not TEST.get("loose_manifest"):
            raise RuntimeError(f"block {b['id']}: manifest differs from the kit's")
        open(f"{local}/.ok", "w").write("ok")


def combined_train_manifest():
    """convert4 takes one --train-manifest: the live decks' manifests of the three formats, merged. A deck it does not know passes (the pool kept
    test, val and gate decks out at collection time and audited every run)."""
    out = f"{W}/train-manifest.json"
    if os.path.exists(out): return out
    parts = [json.load(open(p)) for p in sorted(glob.glob(f"{LD}/*/manifest.colab.json"))]
    if not parts: raise RuntimeError("no live-deck manifests to guard the conversion")
    merged = dict(parts[0], decks=[d for p in parts for d in p["decks"]], variant="combined-3fmt")
    write_json(out, merged); return out


def excluded_report(kit):
    """Per format (the block's planned one, never a record's label: B29): games, games convert4 left out (capped, refused, fallback, incomplete),
    and the share. Read from convert4's own list; the block's folder names the format."""
    fmt_of = {b["id"]: json.load(open(f"{RECORDS}/{b['id']}/manifest.json"))["block"]["format"] for b in kit["records"]["blocks"]}
    games = {f: 0 for f in FORMATS}
    for b in kit["records"]["blocks"]: games[fmt_of[b["id"]]] += json.load(open(f"{RECORDS}/{b['id']}/manifest.json"))["counts"]["games"]
    cut = {f: 0 for f in FORMATS}; reasons = {}
    rejected = json.load(open(f"{DATASET}/rejected-games.json")) if os.path.exists(f"{DATASET}/rejected-games.json") else []
    rows = rejected.get("games", rejected) if isinstance(rejected, dict) else rejected
    for row in rows:
        run = row.get("run", "")
        block = next((i for i in fmt_of if f"/{i}/" in run + "/"), None)
        if block is None: continue
        cut[fmt_of[block]] += 1; reasons[row.get("reason", "?")] = reasons.get(row.get("reason", "?"), 0) + 1
    per = {f: dict(games=games[f], excluded=cut[f], rate=(cut[f] / games[f] if games[f] else 0.0)) for f in FORMATS}
    return dict(per_format=per, reasons=reasons, limit=MAX_EXCLUDED, r0_reference="commander 0.5 % answer_cap (k2/r0-COUNT.md); standard and highlander ~0")


def phase_convert(kit):
    if os.path.exists(f"{STATE}/convert.ok"): return
    status("convert"); shutil.rmtree(DATASET, ignore_errors=True)
    runs = ",".join(f"{RECORDS}/{b['id']}/records" for b in kit["records"]["blocks"])
    run_logged([f"{BIN}/convert4", "--runs", runs, "--train-manifest", combined_train_manifest(), "--out", DATASET, "--encoder-version", "11", "--include-passive-obs",
                "--val-every", "0", "--threads", str(max(1, len(os.sched_getaffinity(0)) - 2)), "--exclude-unclean-games", "--keep-fallback-games",
                "--on-policy-unrepresented-quota", "0.001"], f"{W}/convert.log", cwd=W)
    report = excluded_report(kit); write_json(f"{W}/collection-report.json", report); rc("copyto", f"{W}/collection-report.json", f"{REMOTE}/collection-report.json")
    over = {f: r for f, r in report["per_format"].items() if r["rate"] > MAX_EXCLUDED}
    if over: stop(3, "capped or abnormal games above the limit in a format (cause may lie in the engine: report only)", over=over)
    open(f"{STATE}/convert.ok", "w").write("ok")


def phase_admit():
    if os.path.exists(f"{STATE}/admit.ok"): return
    status("admit")
    run_logged([f"{BIN}/train_ops", "admit-policy", "--data", DATASET, "--source-checkpoint", f"{BASE}/net.pt", "--collection-manifest", f"{DATASET}/collection.json", "--out", ADMISSION], f"{W}/admit.log", cwd=W)
    open(f"{STATE}/admit.ok", "w").write("ok")


# ---- fit ----------------------------------------------------------------------------------------------------------------------------------
class Pusher:
    """Copies last.pt to Drive while the fit runs, so a recreated VM resumes."""
    def __init__(self): self.stop = threading.Event(); self.t = threading.Thread(target=self.loop, daemon=True)
    def loop(self):
        while not self.stop.wait(600): self.push()
    def push(self):
        for f in ("last.pt",):
            p = f"{FIT}/{f}"
            if os.path.exists(p): rc("copyto", p, f"{REMOTE}/fit/{f}", check=False)
    def __enter__(self): self.t.start(); return self
    def __exit__(self, *a): self.stop.set(); self.push()


def fit_cmd(kit, resume):
    c = [PY, "-u", "train_rl4.py", "--init", BASE, "--rollout-data", DATASET, "--admission", ADMISSION, "--out", FIT,
         "--device", "cpu" if TEST.get("cpu") else "cuda", "--thinking-steps", "2", "--pilot-class", kit["pilot_class"],
         "--batch-size", str(TEST.get("lanes", 8)), "--unroll", "32", "--epochs", "1", "--max-steps", str(TEST.get("max_steps", 100000)),
         "--lr", "1e-5", "--target-kl", "0.02", "--value-trunk-grad", "off", "--gae-lambda", str(kit["lambda"]),
         "--episode-batch", str(TEST.get("group", 32)), "--audit-every", str(TEST.get("audit_every", 125)),
         "--audit-batch-size", str(TEST.get("audit_lanes", 32)), "--collation", "native",
         "--beta-kl-by-format", kit["beta_kl_by_format"], "--seed", "31431"]
    if kit.get("critic"): c += ["--critic-checkpoint", f"{W}/critic/critic.baked.pt"]
    if TEST.get("cpu"): c += ["--collation-threads", "2"]
    return c + (["--resume", f"{FIT}/last.pt"] if resume else []) + TEST.get("extra", [])


def phase_fit(kit):
    if remote_has("fit/net.pt") and remote_has("fit/meta.json"):
        os.makedirs(FIT, exist_ok=True)
        for f in ("net.pt", "meta.json"):
            if not os.path.exists(f"{FIT}/{f}"): rc("copyto", f"{REMOTE}/fit/{f}", f"{FIT}/{f}")
        return
    resume = remote_has("fit/last.pt")
    if resume:
        os.makedirs(FIT, exist_ok=True)
        if not os.path.exists(f"{FIT}/last.pt"): rc("copyto", f"{REMOTE}/fit/last.pt", f"{FIT}/last.pt")
    else:
        # A fresh fit: train_rl4 refuses an existing --out ("Preserving existing full-PPO output"),
        # so only the parent is made, and an empty FIT left by an earlier attempt is removed.
        os.makedirs(os.path.dirname(FIT), exist_ok=True)
        if os.path.isdir(FIT) and not os.listdir(FIT): os.rmdir(FIT)
    status("fit", resume=resume, critic=bool(kit.get("critic")))
    with Pusher(): run_logged(fit_cmd(kit, resume and os.path.exists(f"{FIT}/last.pt")), f"{W}/fit.log")
    if not os.path.exists(f"{FIT}/net.pt"): raise RuntimeError("the fit ended without net.pt")
    log = open(f"{W}/fit.log", errors="replace").read()
    accepted = [json.loads(l.split("[episode-ppo-gate] ", 1)[1]) for l in log.splitlines() if "[episode-ppo-gate] " in l]
    if not accepted or not accepted[-1].get("accepted"):
        stop(4, "the last behavior gate rolled the update back: the generation is rejected", gates=accepted[-3:])
    for f in ("net.pt", "meta.json"):
        if os.path.exists(f"{FIT}/{f}"): rc("copyto", f"{FIT}/{f}", f"{REMOTE}/fit/{f}")
    rc("copyto", f"{W}/fit.log", f"{REMOTE}/fit/fit.log", check=False)


# ---- export, gate ------------------------------------------------------------------------------------------------------------------------
def phase_export():
    if remote_has("export/g1.tar") and remote_has("export/g1-fp32.tar"):
        for n in ("g1.tar",):
            if not os.path.exists(f"{W}/refs/g1/model.onnx.json"): os.makedirs(f"{W}/refs", exist_ok=True); rc("copyto", f"{REMOTE}/export/{n}", f"{W}/g1.tar"); subprocess.run(["tar", "-xf", f"{W}/g1.tar", "-C", f"{W}/refs"], check=True)
        return
    status("export"); out = f"{W}/export-g1"; shutil.rmtree(out, ignore_errors=True)
    run_logged([PY, "export_onnx4.py", "--model", FIT, "--out", out, "--thinking-steps", "2", "--precision", "both", "--pilot-class", PILOT], f"{W}/export.log")
    meta = json.load(open(f"{out}/model.onnx.json"))
    if meta["parity_max_abs_diff"] > 1e-4 or "pilot_class" not in meta: stop(5, "ONNX parity with the baked class is not below 1e-4", parity=meta["parity_max_abs_diff"])
    stage = f"{W}/export-pack/g1"; shutil.rmtree(f"{W}/export-pack", ignore_errors=True); os.makedirs(f"{stage}/fp16")
    for f in ("card_structure.json", "model.onnx.json", "model.k0.onnx", "model.k2.onnx", "model.onnx"): shutil.copy(f"{out}/fp16/{f}", f"{stage}/fp16/{f}")
    shutil.copy(f"{out}/model.onnx.json", f"{stage}/model.onnx.json")
    subprocess.run(["tar", "-cf", f"{W}/g1.tar", "-C", f"{W}/export-pack", "g1"], check=True)
    fp32 = f"{W}/export-pack32/g1"; shutil.rmtree(f"{W}/export-pack32", ignore_errors=True); os.makedirs(fp32)
    for f in glob.glob(f"{out}/*"):
        if os.path.isfile(f): shutil.copy(f, fp32)
    subprocess.run(["tar", "-cf", f"{W}/g1-fp32.tar", "-C", f"{W}/export-pack32", "g1"], check=True)
    for n in ("g1.tar", "g1-fp32.tar"): rc("copyto", f"{W}/{n}", f"{REMOTE}/export/{n}")
    write_json(f"{W}/export-meta.json", meta); rc("copyto", f"{W}/export-meta.json", f"{REMOTE}/export/g1.meta.json")
    os.makedirs(f"{W}/refs", exist_ok=True); subprocess.run(["tar", "-xf", f"{W}/g1.tar", "-C", f"{W}/refs"], check=True)


def unpack_ref(name, src):
    d = f"{W}/refs/{name}"
    if not os.path.exists(f"{d}/fp16/model.k2.onnx"):
        tar = f"{W}/refs/{name}.tar"; os.makedirs(f"{W}/refs", exist_ok=True); rc("copyto", src, tar)
        subprocess.run(["tar", "-xf", tar, "-C", f"{W}/refs"], check=True)
        if not os.path.isdir(d): raise RuntimeError(f"{src} does not unpack to {name}/")
    return d


def eval_chunk(model, out, fmt, opponent, offset, deals, threads, first_seed):
    shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
    c = [f"{BIN}/eval4", "--model", model, "--against", opponent, "--precision", "float16", "--raw-policy", "--numbers-only", "--no-baseline", "--temperature", "0",
         "--thinking-steps", "2", "--seats", "2", "--deals", str(deals), "--deal-offset", str(offset), "--generated", "0", "--shape", FORMATS[fmt],
         "--decks-manifest", f"{LD}/{fmt}/manifest.colab.json", "--deck-split", "test", "--deck-schedule", "round-robin", "--first-seed", str(first_seed),
         "--policy-seed", str(first_seed + 116), "--max-decisions", "5000", "--threads", str(threads), "--inference-batch", "32", "--record-out", f"{out}/records", "--out", f"{out}/eval.json"]
    with open(f"{out}/log.txt", "w") as lf: r = subprocess.run(c, env=tool_env(), stdout=lf, stderr=subprocess.STDOUT)
    if r.returncode: raise RuntimeError(f"eval4 exit {r.returncode}: " + open(f"{out}/log.txt").read()[-600:])


def play_chunks(nets, fmt, opponent="expert"):
    threads = max(2, len(os.sched_getaffinity(0)) - 1)
    for off in range(0, DEALS, CHUNK):
        for name, model in nets.items():
            d = f"{REMOTE}/gate/{fmt}/{opponent}/{name}/c{off:05d}"
            if remote_has(f"gate/{fmt}/{opponent}/{name}/c{off:05d}/games.jsonl"): continue
            t0 = time.time(); status("gate", format=fmt, opponent=opponent, net=name, offset=off)
            work = f"{W}/play/{fmt}-{opponent}-{name}-{off}"
            eval_chunk(model, work, fmt, opponent, off, min(CHUNK, DEALS - off), threads, GATE_SEEDS[fmt])
            rc("copyto", f"{work}/eval.json", f"{d}/eval.json"); rc("copyto", f"{work}/records/games.jsonl", f"{d}/games.jsonl")
            say(f"gate {fmt} {opponent} {name} deals {off}+{min(CHUNK, DEALS - off)}: {round(time.time() - t0)} s")


def pull_chunks(fmt, opponent, name):
    d = f"{W}/gatechunks/{fmt}/{opponent}/{name}"
    if not os.path.isdir(d): rc("copy", f"{REMOTE}/gate/{fmt}/{opponent}/{name}", d)
    return d


def phase_gate(kit):
    if remote_has("gate/result.json"): return
    base = unpack_ref("terra12b-deep", kit["base"]["fp16_export"]); g1 = f"{W}/refs/g1"; t11 = unpack_ref("terra11-main", kit["terra11_main"]["fp16_export"])
    for fmt in FORMATS:
        nets = {"g1": g1, "terra12b-deep": base}
        if fmt != "standard": nets["terra11-main"] = t11      # the report line: Highlander and Commander against terra11-main on the same tables
        play_chunks(nets, fmt)
    out = {}
    for fmt in FORMATS:
        for ref, gate in (("terra12b-deep", dict(min_points=-1.5)), ("terra11-main", {})):
            if ref == "terra11-main" and fmt == "standard": continue
            a, b = (pull_chunks(fmt, "expert", n) for n in ("g1", ref))
            flags = [f"--{k.replace('_', '-')}={v}" for k, v in gate.items()]
            r = subprocess.run([f"{BIN}/h2_pair", "--candidate", a, "--reference", b, "--out", f"{W}/pair-{fmt}-{ref}.json", *flags], capture_output=True, text=True)
            if r.returncode: raise RuntimeError("h2_pair: " + r.stderr[-400:])
            out[f"{fmt}-expert-vs-{ref}"] = json.loads(r.stdout)
    # capped games per net and format: the guard of the plan (not above the base)
    caps = {}
    for fmt in FORMATS:
        for name in ("g1", "terra12b-deep"):
            games = [json.loads(l) for p in sorted(glob.glob(f"{W}/gatechunks/{fmt}/expert/{name}/c*/games.jsonl")) for l in open(p)]
            caps[f"{fmt}/{name}"] = dict(games=len(games), capped=sum(1 for g in games if g["outcome"]["kind"] not in ("won", "lost", "draw")))
    result = dict(pairs={k: dict(points=v["pairing"]["points"], z=v["pairing"]["z"], passed=v["passed"]) for k, v in out.items()}, detail=out, caps=caps,
                  rule="1 free mulligan (eval4 default, the live rule); seeds " + json.dumps(GATE_SEEDS), deals=DEALS)
    write_json(f"{W}/gate-result.json", result); rc("copyto", f"{W}/gate-result.json", f"{REMOTE}/gate/result.json")
    return result


def job():
    status("setup", provisioning=E.get("RLG1_PROVISIONING", "?"))
    if remote_has("gate/result.json") and remote_has("fit/net.pt"): status("done", note="already finished on an earlier VM"); return
    os.makedirs(W, exist_ok=True); os.makedirs(STATE, exist_ok=True)
    rc("copy", f"{REMOTE}/kit", f"{W}/kit"); kit = json.load(open(f"{W}/kit/rl-g1.kit.json")); KIT.update(kit)
    setup_kit(kit)
    phase_records(kit); phase_convert(kit); phase_admit(); phase_fit(kit); phase_export()
    result = phase_gate(kit) or json.loads(rc("cat", f"{REMOTE}/gate/result.json").stdout)
    status("done", pairs=result["pairs"], fit=f"{RROOT}/fit/net.pt", gate=f"{RROOT}/gate/result.json")


# ---- entry ---------------------------------------------------------------------------------------------------------------------------------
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
    if not E.get("RLG1_NO_POWEROFF") and not LOCAL: subprocess.run(["poweroff"])   # GPU billing ends; the watcher deletes the VM
    return code


if __name__ == "__main__" and len(sys.argv) > 1:
    if sys.argv[1] not in ("keygen", "run", "fit"): sys.exit("usage: rl_g1_kernel.py keygen | run | fit")
    sys.exit(main())
