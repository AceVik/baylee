"""Streaming training data: start on a small starter shard, consume the rest as it arrives ("start fast, stream the rest").

`cargo tools stream-pack` cuts a dataset into `common.tar` (tables, meta, plan), `val.tar`, and `train-000.tar` (the starter)
`train-001.tar` ... (about 256 MB each, a stratified random sample every one), with a `manifest.json` (order, sizes, sha256).
A fetcher (`stream_fetch.py`) puts them into one local directory, each verified and renamed into place atomically; this
module reads that directory:

- the validation shard and the starter are loaded first, training starts at once;
- the shards then follow in manifest order, each exactly once (one epoch, `--epochs 1`); a shard that is not there yet is
  waited for with a GPU keepalive (a small kernel per poll, a sleep between: no CPU spinning);
- every shard is checked against its manifest sha256 before it is read; a wrong one raises `StreamError`;
- a shard is its own small dataset (`TrajectoryDataset4`) with its own seeded lanes (shuffle seed `--seed` + shard index), so a
  run is a function of the manifest and the seed, whenever the shards arrive; the checkpoint records `{manifest, shard, pos}`
  and a resume continues at that batch of that shard.

The batch sampler yields global segment indices `shard << 32 | local`; loader workers open the shard datasets themselves.
"""
from __future__ import annotations

import collections
import hashlib
import json
import os
import shutil
import tarfile
import time
from pathlib import Path

import torch
from torch.utils.data import Dataset

import dataset4 as D4
from sampler4 import StatefulBatchSampler4

MANIFEST_VERSION = 1
PAD = 0xFFFFFFFF  # the local index of an exhausted lane (-1)
WORK = ".work"


class StreamError(RuntimeError):
    """A shard or manifest that cannot be trusted; the run stops."""


def sha256_file(path, block=1 << 24):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(block), b""):
            h.update(chunk)
    return h.hexdigest()


def check_options(args, ap):
    """Options a stream run cannot honour (they read the whole training set at once, or a second one)."""
    bad = [flag for flag, on in (
        ("--bc-replay-data", args.bc_replay_data), ("--bc-advantage-weights", args.bc_advantage_weights),
        ("--distill-bundle", getattr(args, "distill_bundle", None)), ("--window-burn-in", args.window_burn_in >= 0),
        ("--phase-profile", getattr(args, "phase_profile", None)), ("--validation-data", args.validation_data),
        ("--max-shards", args.max_shards)) if on]
    if bad:
        ap.error("--stream-manifest does not combine with " + ", ".join(bad))
    if args.epochs != 1:
        ap.error("--stream-manifest is one epoch: use --epochs 1")
    if args.pilot_plan == "stream":
        # The plan of the pack (common.tar); its sha256 is part of the checkpoint's identity, so it is resolved before that is built.
        args.pilot_plan = str(Shards(args.stream_manifest, torch.device("cpu"), args.stream_poll, args.stream_wait_timeout).plan_path())


class Keepalive:
    """A tiny matmul on the GPU each tick, so a runtime that waits for data does not look idle."""

    def __init__(self, device):
        self.device = device
        self.x = torch.randn(1024, 1024, device=device) if device.type == "cuda" else None

    def tick(self):
        if self.x is not None:
            (self.x @ self.x).sum().item()


def load_manifest(root):
    path = Path(root) / "manifest.json"
    raw = path.read_bytes()
    manifest = json.loads(raw)
    if manifest.get("version") != MANIFEST_VERSION:
        raise StreamError(f"manifest version {manifest.get('version')} is not {MANIFEST_VERSION}")
    if not manifest.get("train"):
        raise StreamError("manifest lists no training shard")
    return manifest, hashlib.sha256(raw).hexdigest()


def verify(path, entry):
    """Size and sha256 of a delivered file against its manifest entry; raises `StreamError`."""
    size = os.path.getsize(path)
    if size != entry["size"]:
        raise StreamError(f"{path}: {size} bytes, the manifest says {entry['size']}")
    got = sha256_file(path)
    if got != entry["sha256"]:
        raise StreamError(f"{path}: sha256 {got} differs from the manifest's {entry['sha256']}")


def _safe_extract(tar_path, dest, prefixes):
    with tarfile.open(tar_path) as tar:
        for member in tar:
            name = member.name
            if (not member.isfile() or name.startswith("/") or ".." in Path(name).parts
                    or not (name in prefixes or any(name.startswith(p) for p in prefixes if p.endswith("/")))):
                raise StreamError(f"{tar_path}: unexpected member {name!r}")
        tar.extractall(dest, filter="data")


class Shards:
    """The local stream directory: waits for, verifies and unpacks shards."""

    def __init__(self, root, device, poll=1.0, timeout=0.0, plan=None, log=print):
        self.root = Path(root).expanduser()
        self.work = self.root / WORK
        self.manifest, self.digest = load_manifest(self.root)
        self.entries = self.manifest["train"]
        self.device, self.poll, self.timeout, self.log = device, poll, timeout, log
        self.keepalive = Keepalive(device)
        self.waits = []  # (what, seconds)
        self.work.mkdir(parents=True, exist_ok=True)
        self.fingerprint = "stream:" + self.digest

    # -- waiting and verifying -------------------------------------------------------------------------------
    def _arrive(self, entry):
        path = self.root / entry["file"]
        if not path.exists():
            began = time.monotonic()
            self.log(f"[stream] waiting for {entry['file']}")
            while not path.exists():
                if self.timeout and time.monotonic() - began > self.timeout:
                    raise StreamError(f"{entry['file']} did not arrive within {self.timeout:g} s")
                self.keepalive.tick()
                time.sleep(self.poll)
            self.waits.append((entry["file"], time.monotonic() - began))
            self.log(f"[stream] {entry['file']} arrived after {self.waits[-1][1]:.1f} s")
        return path

    def _unpack(self, entry, name, prefixes, link_common=None, split=None):
        """Verified, unpacked dataset directory `work/name`; done once (marker holds the sha256)."""
        path = self._arrive(entry)
        target, marker = self.work / name, self.work / f"{name}.ok"
        if target.is_dir() and marker.exists() and marker.read_text() == entry["sha256"]:
            return target
        verify(path, entry)
        shutil.rmtree(target, ignore_errors=True)
        tmp = self.work / f"{name}.tmp"
        shutil.rmtree(tmp, ignore_errors=True)
        tmp.mkdir()
        _safe_extract(path, tmp, prefixes)
        if link_common is not None:
            for item in link_common.iterdir():
                if item.name not in ("meta.json", "plan.json"):
                    os.symlink(item.resolve(), tmp / item.name)
            meta = json.loads((link_common / "meta.json").read_text())
            names = sorted(p.name for p in (tmp / split).iterdir())
            meta[f"{split}_shards"] = names
            (tmp / "meta.json").write_text(json.dumps(meta))
        os.replace(tmp, target)
        marker.write_text(entry["sha256"])
        return target

    # -- the parts -------------------------------------------------------------------------------------------
    def common(self):
        entry = self.manifest["common"]
        return self._unpack(entry, "common", ("meta.json", "plan.json", "card_abilities.bin", "card_dsl.bin", "card_dsl_back.bin",
                                              "card_structure.json", "dataset_header.json", "token_dsl.bin", "rejected-games.json"))

    def plan_path(self):
        return self.common() / "plan.json"

    def val_dir(self):
        return self._unpack(self.manifest["val"], "val", ("val/", "ready/"), self.common(), "val")

    def train_dir(self, k):
        return self._unpack(self.entries[k], f"train-{k:03d}", ("train/", "ready/"), self.common(), "train")

    def release(self, k):
        """Drop the unpacked copy of a shard that is done (the tar stays: a resume or a re-run may need it)."""
        if k >= 0:
            shutil.rmtree(self.work / f"train-{k:03d}", ignore_errors=True)
            (self.work / f"train-{k:03d}.ok").unlink(missing_ok=True)


class Opener:
    """Opens the dataset of one shard exactly as the trainer wants it (plan, cut markers); used in the main process and in workers."""

    def __init__(self, shards_dir, encoder_version, unroll, max_entities, plan_path):
        self.work = Path(shards_dir)
        self.kw = dict(encoder_version=encoder_version, split="train", unroll_len=unroll, max_entities=max_entities)
        self.plan_path = plan_path

    def __call__(self, k):
        from .aux_mask import mark_cut_records
        dataset = D4.TrajectoryDataset4(self.work / f"train-{k:03d}", **self.kw)
        if self.plan_path:
            import h2_pilots
            h2_pilots.attach(dataset, h2_pilots.load_plan(self.plan_path), "train")
        mark_cut_records(dataset)
        return dataset


class StreamDataset(Dataset):
    """Global segment index `shard << 32 | local`; each process keeps the last two shard datasets it touched."""

    def __init__(self, opener, fingerprint, structure, hint):
        self.opener, self.fingerprint, self.structure, self.hint = opener, fingerprint, structure, hint
        self._cache = collections.OrderedDict()

    def __len__(self):
        return self.hint

    def __getstate__(self):
        return {**self.__dict__, "_cache": collections.OrderedDict()}

    def _shard(self, k):
        if k in self._cache:
            self._cache.move_to_end(k)
        else:
            self._cache[k] = self.opener(k)
            while len(self._cache) > 2:
                _, old = self._cache.popitem(last=False)
                old.store.close()
        return self._cache[k]

    def __getitem__(self, index):
        k, local = int(index) >> 32, int(index) & PAD
        return self._shard(k)[-1 if local == PAD else local]


class StreamSampler:
    """Batches shard by shard, in manifest order. `epoch` and `start_batch` are the trainer's (resume) fields."""

    def __init__(self, shards, opener, batch_size, seed):
        self.shards, self.opener, self.batch_size, self.seed = shards, opener, batch_size, seed
        self.epoch = 0
        self.start_batch = 0
        self.resume = None  # (shard, position) of the next batch, from a checkpoint
        self.trace = {}  # absolute batch number -> (shard, next position) after that batch
        self.estimate = None

    def _batches(self, dataset, k):
        sampler = StatefulBatchSampler4(dataset, batch_size=self.batch_size, shuffle=True, seed=self.seed)
        sampler.epoch = k
        return sampler._build_batches(advance_epoch=False)

    def prepare_estimate(self):
        """Batches of the whole epoch, estimated from the first shard (waits for it)."""
        self.shards.train_dir(0)
        first = self.opener(0)
        n = len(self._batches(first, 0))
        first.store.close()
        entries = self.shards.entries
        self.estimate = max(1, round(n * sum(e["frames"] for e in entries) / max(1, entries[0]["frames"])))
        return self.estimate

    def __len__(self):
        return self.estimate or 1

    def state(self, next_batch):
        """What a checkpoint records after `next_batch` batches: where the next one is, or None at a fresh start/end of epoch."""
        if next_batch == 0:
            return None
        if next_batch - 1 in self.trace:
            shard, pos = self.trace[next_batch - 1]
        elif next_batch == self.start_batch and self.resume:
            shard, pos = self.resume
        else:
            raise StreamError(f"no stream position for batch {next_batch}")
        return {"manifest": self.shards.digest, "shard": shard, "pos": pos}

    def __iter__(self):
        number = self.start_batch
        first, position = self.resume or (0, 0)
        for k in range(first, len(self.shards.entries)):
            self.shards.train_dir(k)
            dataset = self.opener(k)
            batches = self._batches(dataset, k)
            dataset.store.close()
            for pos in range(position if k == first else 0, len(batches)):
                self.trace[number] = (k, pos + 1)
                number += 1
                yield [(k << 32) | (PAD if i < 0 else i) for i in batches[pos]]
            self.shards.release(k - 3)
        self.finished = True
