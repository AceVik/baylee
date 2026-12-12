# terra12b fit on a GCP G4 VM (owner, 12 Dec: "start small, train, stream the rest"). A thin layer over the H2 kernel (the kit's h2-kernel.py,
# verified by sha256): the same trainer flags (one epoch, lr 1e-5, L2-SP 1e-3, bf16), the same export with the pilot class Terra-low baked in,
# but: the start net is terra12 (colab:h2/fit), the data is the packed stream colab:<root>/data/stream (`cargo tools stream-pack`, read with
# `--stream-manifest`), the fit folder is pushed to colab:<root>/fit with `rclone copy` (no FUSE), the export goes to colab:<root>/export, and
# nothing here is a blocking gate: the loss-falls check and the pre-check are recorded, only a non-finite loss or a broken export stops it.
#
# Driven by `cargo tools h2b-launch` (the launcher, the watcher on acenb). On the VM, as root:
#   h2b_kernel.py keygen            -> installs pyrage into /opt/k, writes an ephemeral age identity to /dev/shm, prints `RECIPIENT age1...`
#   h2b_kernel.py run  < sealed     -> unseals the `colab` rclone remote from stdin into this process's memory, deletes the identity, forks the fit
# The credentials live in CREDS and reach only rclone children (the fetcher, the pushes), never the trainer. Dry run on acenb (native rclone
# config, no seal, CPU): H2B_LOCAL=1 H2B_REMOTE_ROOT=h2b-smoke H2_TEST='{"cpu":true,...}' H2_PY=<venv python> h2b_kernel.py fit
# Other env: H2_WORK (default /mnt/work), H2B_STAGE (local copy of what the H2 kernel reads from "Drive"), H2B_NO_POWEROFF.
import os, sys, json, time, hashlib, subprocess, threading, shutil, glob, signal, traceback, tarfile

E = os.environ
RROOT = E.get("H2B_REMOTE_ROOT", "h2b")
REMOTE = f"colab:{RROOT}"
LOCAL = E.get("H2B_LOCAL") == "1"
WORKD = E.get("H2_WORK", "/mnt/work")
STAGE = E.get("H2B_STAGE", f"{WORKD}/stage")
E["H2_DRIVE"], E["H2_WORK"] = STAGE, WORKD
LOG = E.get("H2B_LOG", "/var/log/h2b-kernel.log")
CREDS = {}   # RCLONE_CONFIG_COLAB_*; only rclone children get them (renv)


def renv(): return dict(os.environ, **CREDS)


def rc(*args, check=True, timeout=None):
    r = subprocess.run(["rclone", *args], env=renv(), capture_output=True, text=True, timeout=timeout)
    if check and r.returncode: raise RuntimeError(f"rclone {args[0]} failed (exit {r.returncode}): {r.stderr.strip()[-300:]}")
    return r


# ---- the seal ----------------------------------------------------------------------------------------------------------------------------
IDENT = "/dev/shm/h2b.id"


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


# ---- load the H2 kernel ------------------------------------------------------------------------------------------------------------------
H2_KERNEL_SHA = "aba637392afcfadec9a577433d6b9f26773a48723f1e174e15a333407091a2bf"


def stage_h2_kit():
    """The kit files the H2 kernel reads (manifest, requirements, binaries, decks) next to the kernel, then the h2b kit."""
    os.makedirs(STAGE, exist_ok=True)
    inc = [a for i in ("h2-kernel.py", "kit.sha256", "baylee-venv.requirements.txt", "bin-ops-*", "bin-main-*", "live-decks-*") for a in ("--include", i)]
    rc("copy", "colab:h2/kit", f"{STAGE}/h2/kit", "--transfers", "8", *inc)
    rc("copy", f"{REMOTE}/kit", f"{STAGE}/h2b/kit", "--transfers", "8")


def load_h2():
    src = open(f"{STAGE}/h2/kit/h2-kernel.py").read()
    if hashlib.sha256(src.encode()).hexdigest() != H2_KERNEL_SHA: raise RuntimeError("h2-kernel.py is not the kit's version")
    exec(compile(src.split("# ---- entry:")[0], "h2-kernel.py", "exec"), globals())


if len(sys.argv) > 1 and sys.argv[1] not in ("keygen", "run", "fit"): sys.exit("usage: h2b_kernel.py keygen | run | fit")
if len(sys.argv) > 1 and sys.argv[1] == "keygen":
    keygen(); sys.exit(0)

KIT_JSON = None


def daemon_start():
    sealed = sys.stdin.buffer.read()
    unseal(sealed)
    if os.fork(): return False
    os.setsid(); os.makedirs(os.path.dirname(LOG), exist_ok=True)
    fd = os.open(LOG, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o640); os.dup2(fd, 1); os.dup2(fd, 2)
    os.dup2(os.open(os.devnull, os.O_RDONLY), 0)
    return True


def boot():
    """Stage and load the H2 kernel, then override what differs; called once, after the unseal."""
    global KIT_JSON
    stage_h2_kit(); load_h2(); KIT_JSON = json.load(open(f"{STAGE}/h2b/kit/h2b.kit.json"))
    g = globals()
    g["H2"] = f"{STAGE}/h2b"                      # status, fit/, export/ of this run (the H2 kernel's functions read this global)
    g["FIT_LOCAL"] = f"{WORKD}/h2b-fit"
    g["SYNC"] = int(E.get("H2B_SYNC", "120"))
    g["FIT_FLAGS"] = ["240" if p == "--checkpoint-every" else a for p, a in zip(["", *g["FIT_FLAGS"]], g["FIT_FLAGS"])]   # 240 steps = ~6 min at 1.57 s/step
    g["STREAM_LOCAL"] = f"{WORKD}/stream"
    g["STREAM_SRC"] = E.get("H2B_STREAM_SRC", f"{REMOTE}/data/stream")   # H2B_STREAM_SRC: smoke tests only
    g["FIT_HOURS_MAX"] = 1e9                       # no time gate here; the VM's own 12 h limit is the cap


# ---- status, hard stops (only for a broken loss or export) -------------------------------------------------------------------------------
def push_status():
    if os.path.exists(f"{H2}/status.json"): rc("copyto", f"{H2}/status.json", f"{REMOTE}/status.json", check=False)


def install_overrides():
    g = globals(); status0 = g["status"]; stop0 = g["stop"]

    def status(stage, state, **kv):
        e = status0(stage, state, **kv); push_status(); return e

    def stop(point, why, **kv):
        try: stop0(point, why, **kv)
        finally:
            for p in glob.glob(f"{H2}/STOP-*.json"): rc("copyto", p, f"{REMOTE}/{os.path.basename(p)}", check=False)
    g["status"], g["stop"], g["train_cmd"] = status, stop, h2b_train_cmd   # after the H2 kernel was exec'd: its definitions would win otherwise


def md5_of(path):
    h = hashlib.md5()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 24), b""): h.update(b)
    return h.hexdigest()


# ---- setup -------------------------------------------------------------------------------------------------------------------------------
def fetcher(part):
    cmd = [E.get("H2B_FETCH_PY", "/usr/bin/python3"), f"{TRAINER}/stream_fetch.py", "--src", STREAM_SRC, "--dst", STREAM_LOCAL, "--part", part]
    return subprocess.Popen(cmd, env=renv(), stdout=open(f"{WORKD}/fetch-{part}.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)


def check_stream_manifest():
    want = KIT_JSON["stream_manifest_sha256"]
    got = sha_of(f"{STREAM_LOCAL}/manifest.json")
    if got != want: raise RuntimeError(f"stream manifest sha256 {got} differs from the kit's {want}")


def setup_h2b(data=True):
    """Order: trainer (small) -> fetch starter+val in the background -> venv -> terra12 -> (the rest keeps arriving while the trainer runs)."""
    os.makedirs(STATE, exist_ok=True); os.makedirs(WORKD, exist_ok=True)
    tr = KIT_JSON["trainer"]; tar = f"{STAGE}/h2b/kit/{tr['file']}"
    if sha_of(tar) != tr["sha256"]: raise RuntimeError("trainer tar differs from the kit manifest")
    if not os.path.exists(f"{STATE}/trainer.ok"):
        os.makedirs(f"{WORKD}/h2-trainer", exist_ok=True)
        with tarfile.open(tar) as t: t.extractall(f"{WORKD}/h2-trainer")
        open(f"{STATE}/trainer.ok", "w").write("ok")
    untar(kit_file("bin-ops-"), OPS, "bin-ops")   # train_ops: the trainer's native tensor cache (trajectory_cache4) and contract checks
    os.makedirs(STREAM_LOCAL, exist_ok=True)
    start, rest = (fetcher("start"), []) if data else (None, [])
    def after_start():
        if start.wait() == 0: rest.append(fetcher("rest"))
    if data: threading.Thread(target=after_start, daemon=True).start()
    if not py_ok(): make_venv()
    keepalive()
    d = f"{MODELS}/terra12"; os.makedirs(d, exist_ok=True)
    for name in ("net.pt", "meta.json"):
        if not os.path.exists(f"{d}/{name}") or md5_of(f"{d}/{name}") != KIT_JSON["terra12"][name]:
            rc("copyto", f"colab:h2/fit/{name}", f"{d}/{name}")
            if md5_of(f"{d}/{name}") != KIT_JSON["terra12"][name]: raise RuntimeError(f"terra12 {name} md5 differs from the kit manifest")
    if data:
        if start.wait() != 0: raise RuntimeError("the start fetch failed: " + open(f"{WORKD}/fetch-start.log").read()[-500:])
        check_stream_manifest()
    gpu = sh("nvidia-smi --query-gpu=name,memory.total --format=csv,noheader") or "none"
    tv = sh(f"{PY} -c 'import torch; print(torch.__version__, torch.cuda.is_available())'")
    if shutil.which("nvidia-smi") and not TEST.get("cpu") and not tv.endswith("True"): raise RuntimeError("torch sees no CUDA: " + tv)
    say(f"setup h2b ok | gpu {gpu} | vCPU {len(os.sched_getaffinity(0))} | disk free {shutil.disk_usage(WORKD).free >> 30} GiB | torch {tv}")
    return rest


def stop_keepalive():
    pid = f"{STATE}/ka.pid"
    if os.path.exists(pid):
        try: os.kill(int(open(pid).read()), signal.SIGTERM)
        except (OSError, ValueError): pass
        os.remove(pid)


# ---- the fit -----------------------------------------------------------------------------------------------------------------------------
def h2b_train_cmd(resume):
    """`--stream-manifest`, one epoch, never --max-steps outside a dry run (the batch count is estimated from the starter shard)."""
    nw = TEST.get("num_workers", max(1, min(4, (len(os.sched_getaffinity(0)) or 2) - 1)))
    c = [PY, "-u", "train5.py", "--init", f"{MODELS}/terra12", "--stream-manifest", STREAM_LOCAL, "--pilot-plan", "stream", "--out", FIT_LOCAL, *FIT_FLAGS,
         "--num-workers", str(nw), "--stream-poll", "1", "--stream-wait-timeout", str(TEST.get("wait_timeout", 5400))]
    for k in ("max_steps", "batch_size", "unroll", "checkpoint_every"):
        if TEST.get(k) is not None: c += [f"--{k.replace('_', '-')}", str(TEST[k])]
    if TEST.get("cpu"): c += ["--precision", "fp32"]
    if TEST.get("max_steps"): c += ["--skip-final-validation"]
    c += TEST.get("extra", [])
    return c + (["--resume", f"{FIT_LOCAL}/last.pt"] if resume else [])


class RcloneDrive:
    """The fit folder <-> colab:<root>/fit with `rclone copy`; last.pt keeps its predecessor as last.prev.pt (server-side copy)."""
    def __init__(s): s.l, s.r, s.seen = FIT_LOCAL, f"{REMOTE}/fit", None
    def pull_last(s):
        if os.path.exists(f"{s.l}/last.pt"): return "local"
        for name in ("last.pt", "last.prev.pt"):
            if rc("lsf", f"{s.r}/{name}", check=False).stdout.strip():
                os.makedirs(s.l, exist_ok=True); rc("copyto", f"{s.r}/{name}", f"{s.l}/last.pt"); return "drive " + name
        return "fresh"
    def push(s, final=False):
        last = f"{s.l}/last.pt"
        if os.path.exists(last):
            st = os.stat(last); key = (st.st_size, st.st_mtime_ns)
            if key != s.seen and rc("lsf", f"{s.r}/last.pt", check=False).stdout.strip(): rc("copyto", f"{s.r}/last.pt", f"{s.r}/last.prev.pt", check=False)
            s.seen = key
        r = rc("copy", s.l, s.r, "--exclude", ".*", "--exclude", "*.partial*", "--exclude", "checks.log", "--transfers", "4", check=False)
        if r.returncode: say("push failed:", r.stderr[-200:])
        return 0 if r.returncode else 1


def install_gate():
    """gate_200 of the H2 kernel stopped the run when the loss did not fall; here it records, and only a non-finite loss stops."""
    import math
    def gate_200(steps, plan, seen_at):
        losses = [l for _, l in steps]
        if not all(math.isfinite(l) for l in losses): stop(3, "loss is NaN or infinite", steps=steps[-8:])
        first = [l for s, l in steps if 25 <= s <= 100]; late = [l for s, l in steps if 125 <= s <= 200]
        if not first or not late: return
        lo = min((st for st in seen_at if st >= 25), default=None); hi = max(seen_at, default=0)
        rate = round((seen_at[hi] - seen_at[lo]) / (hi - lo), 2) if lo is not None and hi - lo >= 100 else None
        rec = dict(first_mean=sum(first) / len(first), late_mean=sum(late) / len(late), s_per_step=rate, total_steps=plan, falls=sum(late) / len(late) < sum(first) / len(first))
        write_json(f"{H2}/fit/gate200.passed", rec); say("step-200 record (no gate):", rec)
    globals()["gate_200"] = gate_200


def remote_has(path): return bool(rc("lsf", f"{REMOTE}/{path}", check=False).stdout.strip())


def fit_stage():
    status("h2b", "setup", provisioning=E.get("H2B_PROVISIONING", "?"))
    dr = RcloneDrive(); os.makedirs(FIT_LOCAL, exist_ok=True); rest = []
    if remote_has("fit/DONE"):   # a new VM after the fit: only the export is missing
        setup_h2b(data=False)
        for f in ("net.pt", "meta.json"): rc("copyto", f"{REMOTE}/fit/{f}", f"{FIT_LOCAL}/{f}")
    else:
        rest = setup_h2b(); stop_keepalive(); install_gate()
        status("h2b", "training-start", note="starter and val local, the rest streams")
        fit_train(dr)    # H2 kernel: trainer with resume, retries, sync loop; DONE marker locally
        if rest and rest[0].poll() not in (None, 0): raise RuntimeError("the background fetch failed: " + open(f"{WORKD}/fetch-rest.log").read()[-500:])
        dr.push(final=True)
        rc("copy", f"{H2}/fit", f"{REMOTE}/fit")   # fit.log, gate200 record, DONE
    export_and_publish(dr)


def export_and_publish(dr):
    """The export exactly as terra12's (export_net with the baked class, parity < 1e-4), the 8-deal smoke when the main binary is there,
    a comparison with terra12's export meta, then export/ to Drive and checked by size."""
    status("h2b", "export")
    export_net("terra12b", FIT_LOCAL, ["--pilot-class", CLASS])
    smoke = None
    try:
        untar(kit_file("bin-main-"), MAINBIN, "bin-main"); untar(kit_file("live-decks-"), WORKD, "decks"); build_manifests()
        smoke8("terra12b"); smoke = "ok"
    except BaseException as e:   # recorded, not blocking (the owner made terra12b the base regardless)
        smoke = f"failed: {type(e).__name__}: {str(e)[-200:]}"; say("smoke8:", smoke)
    new = json.load(open(f"{H2}/export/terra12b.meta.json"))
    r = rc("cat", "colab:h2/export/terra12.meta.json", check=False)
    cmp = {"smoke8": smoke}
    if r.returncode == 0:
        old = json.loads(r.stdout); cmp.update(keys_only_new=sorted(set(new) - set(old)), keys_only_old=sorted(set(old) - set(new)),
                                               differing=sorted(k for k in set(new) & set(old) if new[k] != old[k] and not isinstance(new[k], (float, dict, list))))
    write_json(f"{H2}/export/export-compare.json", cmp)
    rc("copy", f"{H2}/export", f"{REMOTE}/export", "--transfers", "4")
    for name in ("terra12b.tar", "terra12b.meta.json"):
        want = os.path.getsize(f"{H2}/export/{name}"); got = rc("size", "--json", f"{REMOTE}/export/{name}").stdout
        if json.loads(got)["bytes"] != want: raise RuntimeError(f"upload of {name} is incomplete")
    status("h2b", "done", export=f"{RROOT}/export/terra12b.tar", compare=cmp)


def fit_main():
    try:
        boot(); install_overrides()
        fit_stage(); return 0
    except BaseException:
        tb = traceback.format_exc()
        try: status("h2b", "error", error=tb[-600:]); rc("copyto", LOG, f"{REMOTE}/kernel-error.log", check=False)
        except BaseException: pass
        print(tb, flush=True); return 1


def main():
    cmd = sys.argv[1]
    code = 0
    if cmd == "run" and not daemon_start(): return 0
    code = fit_main()
    if not E.get("H2B_NO_POWEROFF") and not LOCAL: subprocess.run(["poweroff"])   # GPU billing ends; the watcher deletes the VM (state done, error or stop)
    return code


if __name__ == "__main__" and len(sys.argv) > 1:
    sys.exit(main())
