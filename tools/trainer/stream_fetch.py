"""Fetch a packed stream (`cargo tools stream-pack`) from Drive (or any path) to local disk, in manifest order.

Every file is copied to `.<name>.part` beside its place, checked against the manifest's size and sha256, and only then renamed
(atomic): the trainer (`training4/stream.py`) treats a file that exists as complete and verified. A wrong checksum is retried
(`--retries`), then the fetcher stops with `fetch-error.json` and exit 1; the trainer's own check would refuse the file anyway.

    python stream_fetch.py --src colab:Baylee/AI/h2/m2/stream --dst /content/stream --part start   # manifest, common, val, starter
    python stream_fetch.py --src ... --dst ... --part rest                                          # shards 1.. in order

`--src` is an rclone path (`remote:dir`, or a plain directory, e.g. the FUSE mount); without rclone a plain copy is used.
Progress and throughput go to `<dst>/fetch-status.json`.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import shutil
import subprocess
import sys
import threading
import time
from pathlib import Path

BLOCK = 1 << 24


class NotUploadedYet(OSError):
    """The source file is not there (yet): the upload to Drive is still running. Waited for, never a failure by itself."""


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(BLOCK), b""):
            h.update(chunk)
    return h.hexdigest()


class Fetcher:
    def __init__(self, src, dst, transfers=16, streams=8, retries=3, use_rclone=None, log=print, bwlimit=None, wait_secs=3 * 3600, poll_secs=60):
        self.bwlimit = bwlimit
        self.wait_secs, self.poll_secs = wait_secs, poll_secs
        self.src, self.dst = src.rstrip("/"), Path(dst)
        self.transfers, self.streams, self.retries, self.log = transfers, streams, retries, log
        self.rclone = shutil.which("rclone") if use_rclone is None else (use_rclone and shutil.which("rclone"))
        self.dst.mkdir(parents=True, exist_ok=True)
        self.stats = {}
        self._lock = threading.Lock()

    def _copy(self, name, part):
        """One file from the source to `part`."""
        if self.rclone:
            cmd = [self.rclone, "copyto", f"{self.src}/{name}", str(part), "--transfers", str(self.transfers),
                   "--multi-thread-streams", str(self.streams), "--multi-thread-cutoff", "32M", "--buffer-size", "16M",
                   "--retries", "3", "--low-level-retries", "10"] + (["--bwlimit", self.bwlimit] if self.bwlimit else [])
            r = subprocess.run(cmd, capture_output=True, text=True)
            if r.returncode and ("not found" in r.stderr.lower() or "no such file" in r.stderr.lower()):
                raise NotUploadedYet(f"{name} is not on the source yet")
            if r.returncode:
                raise OSError(f"rclone copyto {name}: {r.stderr.strip()[-300:]}")
        else:
            try:
                shutil.copyfile(f"{self.src}/{name}", part)
            except FileNotFoundError as error:
                raise NotUploadedYet(f"{name} is not on the source yet") from error

    def fetch(self, name, size=None, sha256=None):
        """`name` into dst, verified; skipped when it is there already. Returns seconds taken (0 if present)."""
        final = self.dst / name
        if final.exists():
            return 0.0
        part = self.dst / f".{name}.part"
        waited_since = None
        attempt = 0
        while True:
            attempt += 1
            began = time.monotonic()
            part.unlink(missing_ok=True)
            try:
                self._copy(name, part)
                got = os.path.getsize(part)
                if size is not None and got != size:
                    raise OSError(f"{name}: {got} bytes, expected {size}")
                if sha256 is not None and sha256_file(part) != sha256:
                    raise OSError(f"{name}: sha256 mismatch")
            except NotUploadedYet as error:
                part.unlink(missing_ok=True)
                attempt -= 1  # waiting is not a failed attempt; only a size or sha mismatch (or another copy error) counts
                waited_since = waited_since or time.monotonic()
                if time.monotonic() - waited_since > self.wait_secs:
                    raise OSError(f"{name}: not on the source after {self.wait_secs} s") from error
                self.log(f"[fetch] {name} not uploaded yet, polling in {self.poll_secs} s")
                time.sleep(self.poll_secs)
                continue
            except OSError as error:
                part.unlink(missing_ok=True)
                self.log(f"[fetch] {name} attempt {attempt}/{self.retries} failed: {error}")
                if attempt >= self.retries:
                    raise
                time.sleep(min(30, 2 ** attempt))
                waited_since = None
                continue
            os.replace(part, final)
            took = time.monotonic() - began
            self.stats[name] = {"bytes": size or got, "seconds": round(took, 2), "mb_per_s": round((size or got) / took / 1e6, 1)}
            self.log(f"[fetch] {name} {(size or got) >> 20} MB in {took:.1f} s ({self.stats[name]['mb_per_s']} MB/s)")
            self._status()
            return took

    def _status(self, **extra):
        with self._lock:
            tmp = self.dst / ".fetch-status.json.tmp"
            tmp.write_text(json.dumps({"files": self.stats, **extra}, indent=1))
            os.replace(tmp, self.dst / "fetch-status.json")

    def manifest(self):
        self.fetch("manifest.json")
        return json.loads((self.dst / "manifest.json").read_text())

    def start(self):
        """Manifest, then common, val and the starter shard in parallel."""
        m = self.manifest()
        wanted = [m["common"], m["val"], m["train"][0]]
        with concurrent.futures.ThreadPoolExecutor(len(wanted)) as pool:
            for future in [pool.submit(self.fetch, e["file"], e["size"], e["sha256"]) for e in wanted]:
                future.result()

    def rest(self):
        """The other training shards, one after the other in manifest order."""
        m = self.manifest()
        for e in m["train"][1:]:
            self.fetch(e["file"], e["size"], e["sha256"])
        self._status(done=True)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", required=True)
    ap.add_argument("--dst", required=True)
    ap.add_argument("--part", choices=("start", "rest", "all"), default="all")
    ap.add_argument("--transfers", type=int, default=16)
    ap.add_argument("--streams", type=int, default=8)
    ap.add_argument("--retries", type=int, default=3)
    ap.add_argument("--no-rclone", action="store_true")
    ap.add_argument("--bwlimit", default=os.environ.get("STREAM_BWLIMIT"), help="rclone --bwlimit (total, e.g. 12M); Colab runtimes died under bursts of bulk downloads")
    args = ap.parse_args(argv)
    fetcher = Fetcher(args.src, args.dst, args.transfers, args.streams, args.retries, use_rclone=not args.no_rclone, bwlimit=args.bwlimit, log=lambda *a: print(*a, flush=True))
    try:
        if args.part in ("start", "all"):
            fetcher.start()
        if args.part in ("rest", "all"):
            fetcher.rest()
    except Exception as error:  # a stopped fetcher says why; the trainer's wait timeout does the rest
        (Path(args.dst) / "fetch-error.json").write_text(json.dumps({"error": str(error), "utc": time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime())}))
        print(f"[fetch] FAILED: {error}", flush=True)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
