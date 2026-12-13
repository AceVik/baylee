# M2 / M2-deep on a Colab runtime without any rclone traffic from Drive (13 Dec: 9 runtimes died within ~20 s to 6 min of bulk rclone downloads).
# The inputs come over plain HTTPS from a private bucket through V4 signed URLs (a JSON map {"h2/kit/trainer-....tar.gz": "https://..."}, file on /dev/shm,
# never printed); the layout under /content/drive-local is the one the kernels expect of "Drive" (H2_DRIVE), and the kernels run unchanged on it.
#   fetch:  python m2_http_runner.py fetch URLS.json [--limit-rate 20M] [--only PREFIX ...]   curl with retry, sha256 where m2.sha256/kit.sha256 know it, atomic rename
#   run:    python m2_http_runner.py run m2|deep [play|playonly]                                       fit (and optionally play) of one variant, error.txt on a crash
# The system python of the runtime is used (H2_PY): no venv, no multi-GB wheel install. Missing packages (onnx, onnxruntime, orjson) are small pip installs.
import os, sys, json, hashlib, subprocess, time, traceback

ROOT = os.environ.get("H2_DRIVE", "/content/drive-local")

def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 24), b""): h.update(b)
    return h.hexdigest()

def known_sha(rel):
    """Checksum of `rel` from kit.sha256 / m2.sha256 when one of the two lists it (those files are fetched first)."""
    for lst, base in ((f"{ROOT}/h2/kit/kit.sha256", "h2/kit/"), (f"{ROOT}/h2/m2/m2.sha256", "h2/m2/")):
        if os.path.exists(lst) and rel.startswith(base):
            for l in open(lst):
                p = l.split()
                if len(p) == 2 and base + p[1] == rel: return p[0]
    return None

def curl(url, part, rate):
    cmd = ["curl", "-fsS", "--retry", "8", "--retry-all-errors", "--retry-delay", "3", "--connect-timeout", "20", "-C", "-", "-o", part, url]
    if rate: cmd[1:1] = ["--limit-rate", rate]
    return subprocess.run(cmd, capture_output=True, text=True)

def fetch_all(urls_file, rate="20M", only=()):
    urls = json.load(open(urls_file))
    order = sorted(urls, key=lambda r: (not r.endswith("sha256"), os.path.basename(r) in ("hl-data.tar", "ref-play.tar"), r))   # checksum lists first, big files last
    for rel in order:
        if only and not any(rel.startswith(p) for p in only): continue
        dst = f"{ROOT}/{rel}"
        want = known_sha(rel)
        if os.path.exists(dst) and (want is None or sha256_file(dst) == want): continue
        os.makedirs(os.path.dirname(dst), exist_ok=True); part = f"{os.path.dirname(dst)}/.{os.path.basename(dst)}.part"
        for attempt in range(3):
            t = time.time(); r = curl(urls[rel], part, rate)
            if r.returncode == 0 and (want is None or sha256_file(part) == want): break
            print(f"[http] {rel} attempt {attempt + 1} failed (curl exit {r.returncode}{'' if r.returncode else ', checksum'})", flush=True)
            if os.path.exists(part) and r.returncode == 0: os.remove(part)   # a complete file with a wrong sha is never resumed
        else: raise SystemExit(f"fetch failed: {rel}")
        os.replace(part, dst); n = os.path.getsize(dst)
        print(f"[http] {rel} {n >> 20} MB in {time.time() - t:.0f} s", flush=True)

def run_stage(variant, play):
    """The kernel's own fit_m2 (+ play_m2) on the local staging folder."""
    os.environ.setdefault("H2_DRIVE", ROOT); os.environ.setdefault("H2_PY", sys.executable)
    sys.argv = ["m2-kernel.py", "fit"]   # the kernel's STATUS_FILE logic reads argv[1]
    src = open(f"{ROOT}/h2/m2/m2-kernel.py").read().split('\nif __name__ == "__main__"')[0]
    g = {"__name__": "m2kernel"}; exec(compile(src, "m2-kernel.py", "exec"), g)
    g["use"](variant)
    if play and not os.path.isdir(f"{ROOT}/h2/play/highlander"):   # terra11-main's reference chunks of the H2 play (read only)
        subprocess.run(["tar", "-xf", f"{ROOT}/h2/m2/ref-play.tar", "-C", ROOT], check=True)
    try:
        if play != "only": g["fit_m2"]()
        if play: g["play_m2"]()
        g["status"]("m2-http", "done"); return 0
    except g["StopPoint"] as e:
        g["say"]("STOP:", e); return 3
    except BaseException:
        out = g["H2"]; os.makedirs(f"{out}/fit", exist_ok=True)
        open(f"{out}/error.txt", "w").write(time.strftime("%Y-%m-%d %H:%M:%S UTC ", time.gmtime()) + traceback.format_exc())
        g["status"]("m2-http", "error", error=traceback.format_exc()[-400:]); return 1

if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["fetch"]:
        rate = a[a.index("--limit-rate") + 1] if "--limit-rate" in a else "20M"
        only = tuple(a[i + 1] for i, x in enumerate(a) if x == "--only")
        fetch_all(a[1], rate, only)
    elif a[:1] == ["run"]: sys.exit(run_stage(a[1], "only" if "playonly" in a[2:] else "play" in a[2:]))
    else: raise SystemExit(__doc__)
