# M2 (FORMAT-ARCH-DECISION 12 Dec): the H2 fit on Highlander data only, then played against terra11-main in Highlander. Thin layer over the kit's
# h2-kernel.py (same trainer, flags, pre-check, export and play code, verified by sha256); it changes only where things live and what is read:
#   - outputs go to <Drive>/h2/m2/ (never h2/play, h2/export or h2/fit); kit files still come from <Drive>/h2/kit/;
#   - the plan and the data are the Highlander subset of H2's (`h2_subset`): h2/m2/hl-plan.json, hl-data.tar, checked against h2/m2/m2.sha256;
#   - the pre-check is a measurement here: it is recorded, not a stop point (the net is played either way);
#   - the play is Highlander only, the reference is terra11-main's existing chunks under h2/play/ (read only).
# Run (Drive mounted, Colab):  exec(open("/content/drive/MyDrive/Baylee/AI/h2/m2/m2-kernel.py").read()); launch("all")
# Stages: all (fit -> pre-check -> export -> play -> evaluate), fit, play, evaluate, setup-fit, setup-play. Resumable like the H2 kernel.
import os, sys, hashlib

_DRV = os.environ.get("H2_DRIVE", "/content/drive/MyDrive/Baylee/AI")
_H2_KERNEL_SHA = "aba637392afcfadec9a577433d6b9f26773a48723f1e174e15a333407091a2bf"
_src = open(f"{_DRV}/h2/kit/h2-kernel.py").read()
if hashlib.sha256(_src.encode()).hexdigest() != _H2_KERNEL_SHA: raise RuntimeError("h2-kernel.py is not the kit's version")
_src = _src.split("# ---- entry:")[0]
exec(compile(_src, "h2-kernel.py", "exec"), globals())   # everything of the H2 kernel except its entry point, in this namespace

H2_ROOT = H2                                  # <Drive>/h2: the H2 run, read only here (reference chunks)
H2 = f"{H2_ROOT}/m2"                          # everything M2 writes
M2_FILES = {"h2-plan.json": "hl-plan.json", "h2-data.tar": "hl-data.tar"}   # what setup() asks the kit for -> the Highlander subset in m2/
FORMAT = "highlander"

_kit_fetch = fetch
def fetch(rel, dst):
    """The kit's fetch, except that the plan and the data come from m2/ (checked against m2.sha256)."""
    if rel not in M2_FILES: return _kit_fetch(rel, dst)
    name = M2_FILES[rel]; want = {l.split()[1]: l.split()[0] for l in open(f"{H2}/m2.sha256") if l.strip()}[name]
    ok = f"{STATE}/{hashlib.sha1(dst.encode()).hexdigest()[:10]}.ok"
    if os.path.exists(dst) and os.path.exists(ok) and open(ok).read() == want: return want
    copy_atomic(f"{H2}/{name}", dst, check=want); open(ok, "w").write(want); return want

def finish_m2(dr):
    """Pre-check as a measurement (no stop point), then the export of the net with the class baked in (parity < 1e-4 stays a stop point)."""
    no_stop()
    if not os.path.exists(f"{H2}/fit/precheck.json"):
        status("fit", "precheck")
        rc, rep = checks("precheck", f"{FIT_LOCAL}/precheck.json", "--base", f"{MODELS}/terra11-main", "--model", FIT_LOCAL, "--every", "1", "--max-decisions", "6000")
        write_json(f"{H2}/fit/precheck.json", rep)
    status("fit", "export")
    export_net("m2", FIT_LOCAL, ["--pilot-class", CLASS])
    smoke8("m2")
    status("fit", "complete", note="net.pt, export, pre-check in m2/; play next")

def fit_m2():
    no_stop(); setup("fit"); dr = Drive(); os.makedirs(FIT_LOCAL, exist_ok=True)
    if not os.path.exists(f"{H2}/fit/warmstart.json"):
        status("fit", "warmstart-check")
        rc, rep = checks("warmstart", f"{FIT_LOCAL}/warmstart.json", "--init", f"{MODELS}/terra11-main", "--max-frames", "2000", "--every", "5",
                         "--device", "cpu", "--threads", str(os.cpu_count() or 8))
        write_json(f"{H2}/fit/warmstart.json", rep)
        if not rep.get("passed"): stop(2, "a zero pilot table differs from terra11-main", report=rep)
    if not os.path.exists(f"{H2}/fit/DONE"): fit_train(dr)
    elif not os.path.exists(f"{FIT_LOCAL}/net.pt"):
        for f in ("net.pt", "meta.json"): copy_atomic(f"{H2}/fit/{f}", f"{FIT_LOCAL}/{f}")
    finish_m2(dr)

def play_m2():
    """Highlander only: m2 against house expert (2048 deals) and steady (512), the chunks and flags of terra11-main's half; chunks go to m2/play/."""
    no_stop()
    if not os.path.exists(f"{H2}/fit/precheck.json"): raise RuntimeError("no pre-check record: fit first")
    setup("play"); play_chunks({"m2": unpack_net("m2")}, [FORMAT], 2048, 512, 256)
    return evaluate_m2()

def evaluate_m2():
    """h2_pair, candidate = m2/play/..., reference = terra11-main's chunks of the H2 play (read only); result in m2/result.json."""
    out = {}
    for opp in ("expert", "steady"):
        a, b = f"{H2}/play/{FORMAT}/{opp}/m2", f"{H2_ROOT}/play/{FORMAT}/{opp}/terra11-main"
        flags = [f"--{k.replace('_', '-')}={v}" for k, v in (GATE[FORMAT] if opp == "expert" else {}).items()]
        r = subprocess.run([f"{OPS}/h2_pair", "--candidate", a, "--reference", b, "--out", f"{H2}/play/{FORMAT}-{opp}.json", *flags], capture_output=True, text=True)
        if r.returncode: raise RuntimeError("h2_pair: " + r.stderr[-400:])
        out[f"{FORMAT}-{opp}"] = json.loads(r.stdout)
    write_json(f"{H2}/result.json", out); status("play", "evaluated", result={k: (v["pairing"]["points"], v["pairing"]["z"], v["passed"]) for k, v in out.items()}); return out

def all_m2():
    fit_m2(); play_m2()

STAGES = {"all": all_m2, "fit": fit_m2, "play": play_m2, "evaluate": evaluate_m2, "setup-fit": lambda: setup("fit"), "setup-play": lambda: setup("play")}

def launch(stage, *args):
    """Start a stage as its own process (start_new_session): it survives the cell; a crash writes m2/<stage>/error.txt."""
    os.makedirs(f"{H2}/{stage}", exist_ok=True); me = f"{H2}/m2-kernel.py"
    p = subprocess.Popen([sys.executable, me, stage, *args], stdout=open(f"{H2}/{stage}/log.txt", "a"), stderr=subprocess.STDOUT, start_new_session=True,
                         env=dict(E, PYTHONUNBUFFERED="1")); say(f"launched {stage} as pid {p.pid}, log {H2}/{stage}/log.txt"); return p.pid

def main(argv):
    stage = argv[0]
    try:
        STAGES[stage](*argv[1:]); status(stage, "done"); return 0
    except StopPoint as e:
        say("STOP:", e); return 3
    except BaseException:
        os.makedirs(f"{H2}/{stage}", exist_ok=True); open(f"{H2}/{stage}/error.txt", "w").write(time.strftime("%Y-%m-%d %H:%M:%S UTC ", time.gmtime()) + traceback.format_exc())
        status(stage, "error", error=traceback.format_exc()[-400:]); return 1

if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] in STAGES:
    sys.exit(main(sys.argv[1:]))
