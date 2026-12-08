"""PyTorch dataset adapter over caches admitted and packed by native Rust.

Only read-only mmap decoding stays beside the tensor loader. Validation,
fingerprints, shard parsing, packing and cache publication have no Python fallback.
"""
from __future__ import annotations
import json
import mmap
import os
from pathlib import Path
import shutil
import struct
import subprocess
import zlib
import numpy as np
import torch

INDEX = np.dtype([("game", "<u4"), ("seat", "<u4"), ("cursor", "<u8"),
                  ("offset", "<u8"), ("length", "<u4"), ("flags", "<u4")])
BST4_MAGIC = b"BST4"
BST4_HDR = struct.Struct("<4s10I2i9f12I")
# A distillation dataset (`bundle_distillation_v1`) ends a recorded seat's
# decision frame in this block after the payload: the magic, a u8 subtype code
# (index in meta `bundle_distillation.subtypes`, 255 none), three zero bytes and
# a u64 mask of the groups that fired (bit i: `bundle_distillation.groups[i]`).
# `baylee_train_ops::tactician_labels::distill_block` writes it.
DISTILL_BLOCK = struct.Struct("<4sB3sQ")
DISTILL_BLOCK_MAGIC = b"BDX1"
NO_SUBTYPE = 255
# The index offset of a row whose frame a packed set does not hold (`trajectory::pack`).
ABSENT = 2 ** 64 - 1


class AbsentFrame(LookupError):
    """A packed set was asked for a frame it does not hold."""


def bst4_payload_end(header) -> int:
    """Where a BST4 frame's own payload ends (after its free mask), from its
    unpacked `BST4_HDR`: a distillation block may follow it."""
    (n_ent, ent_width, ent_rule_cols, seat_width, global_width, n_edg,
     n_cand, cand_width, cand_rule_cols, n_pair, n_mm, n_fm) = header[22:34]
    return (BST4_HDR.size + n_ent * (ent_width * 4 + 7 + ent_rule_cols * 8)
            + seat_width * 32 + global_width * 4 + n_edg * 12
            + n_cand * (cand_width * 4 + 8 + cand_rule_cols * 8) + n_pair * 4 + n_mm + n_fm)


def bst4_distill_block(raw: bytes):
    """A BST4 frame's distillation block as `(subtype, fired_mask)`, or None
    when the frame ends at its payload. Any other trailing bytes are refused."""
    end = bst4_payload_end(BST4_HDR.unpack_from(raw))
    if len(raw) == end:
        return None
    if len(raw) != end + DISTILL_BLOCK.size:
        raise ValueError(f"BST4 frame has {len(raw) - end} trailing bytes that are no distillation block")
    magic, subtype, reserved, fired = DISTILL_BLOCK.unpack_from(raw, end)
    if magic != DISTILL_BLOCK_MAGIC or reserved != b"\0\0\0":
        raise ValueError("BST4 frame ends in a malformed distillation block")
    return subtype, fired

def _executable():
    executable = shutil.which("trajectory_cache4")
    if executable is None:
        root = Path(__file__).resolve().parents[3]
        executable = next((str(root / "target" / profile / "trajectory_cache4")
                           for profile in ("release", "debug")
                           if (root / "target" / profile / "trajectory_cache4").is_file()), None)
    if executable is None:
        raise RuntimeError("Build native tensor-cache support: cargo build --release -p baylee-train-ops --bin trajectory_cache4")
    return executable

def _native(arguments, payload=None):
    executable = _executable()
    result = subprocess.run([executable, *map(str, arguments)], input=payload, capture_output=True)
    if result.returncode:
        # Name the binary: without a pinned one on PATH this is the checkout's
        # target/ build, which can predate the contract it is asked about.
        raise ValueError(f"{executable}: {result.stderr.decode(errors='replace').strip()}")
    return result.stdout

def validate_bc_dataset(root, meta):
    """Delegate immutable companion admission before constructing Torch datasets."""
    _native(["validate", "--data-dir", root, "--metadata-stdin"], json.dumps(meta).encode())

def reject_shadow_policy_gradient(meta):
    """Delegate teacher-only rejection before a Torch policy-gradient update."""
    _native(["validate", "--policy-gradient"], json.dumps(meta).encode())

def pack_step_bst4(step, roots):
    """Native binary fixture bridge for Torch encoder equivalence tests."""
    return _native(["pack"], json.dumps({"step": step, "roots": roots}).encode())

class TrajectoryStore4(torch.utils.data.Dataset):
    """Read-only frame store for PyTorch DataLoader worker processes."""
    def __init__(self, data_dir: Path, split: str, shards: list[str]):
        super().__init__()
        command = ["build", "--data-dir", data_dir, "--split", split]
        for shard in shards:
            command += ["--shard", shard]
        self._cache_command = command
        receipt = json.loads(_native(command))
        self.fingerprint = receipt["fingerprint"]
        self.data_path = Path(receipt["data_path"])
        self.index_path = Path(receipt["index_path"])
        # A packed set (`trajectory_cache4 pack-run`) holds the frames one planned run reads and
        # the whole index of the set they were taken from, under that set's fingerprint.
        self.packed = bool(receipt.get("packed"))
        self.index = (np.memmap(self.index_path, mode="r", dtype=INDEX)
                      if receipt["records"] else np.empty(0, dtype=INDEX))
        self._pid = self._file = self._map = None

    def __len__(self):
        return len(self.index)

    def __getitem__(self, row):
        return self.read_raw(row)

    def read_raw(self, row):
        return zlib.decompress(self._compressed(row))

    def read_header(self, row):
        """A BST4 frame's unpacked `BST4_HDR`, decompressing no further than the header."""
        raw = zlib.decompressobj().decompress(self._compressed(row), BST4_HDR.size)
        if raw[:4] != BST4_MAGIC or len(raw) != BST4_HDR.size:
            raise ValueError("Trajectory frame has no BST4 header")
        return BST4_HDR.unpack_from(raw)

    def _open(self):
        """Verify the source and map its frames in this process, once."""
        if self._pid != os.getpid():
            self.close()
            receipt = json.loads(_native(self._cache_command))
            if receipt['fingerprint'] != self.fingerprint:
                raise ValueError('Trajectory source changed before tensor mmap load')
            self.index = (np.memmap(self.index_path, mode='r', dtype=INDEX)
                          if receipt['records'] else np.empty(0, dtype=INDEX))
            self._file = self.data_path.open("rb")
            # A packed set may hold no frame at all, and an empty file cannot be mapped.
            self._map = (mmap.mmap(self._file.fileno(), 0, access=mmap.ACCESS_READ)
                         if os.fstat(self._file.fileno()).st_size else None)
            self._pid = os.getpid()

    def _compressed(self, row):
        self._open()
        record = self.index[row]
        start, length = int(record["offset"]), int(record["length"])
        if start == ABSENT:
            raise AbsentFrame(f"{self.data_path.parent}: the pack holds no frame for row {int(row)} (game "
                              f"{int(record['game'])}, seat {int(record['seat'])}, cursor {int(record['cursor'])}): "
                              f"the run reads a history its plan did not")
        return self._map[start:start + length]

    def read(self, row):
        raw = self.read_raw(row)
        if raw[:4] != BST4_MAGIC:
            return json.loads(raw)
        h = BST4_HDR.unpack_from(raw)
        return {"game_id": h[2], "seat": h[3], "step_cursor": h[4], "turn": h[5],
                "is_decision": bool(h[6] & 1), "is_terminal": bool(h[6] & 2),
                "head": h[7], "pending_kind": h[8], "loss_weight": h[13], "outcome": h[15],
                "target": {"single_idx": h[12], "scalar_norm": h[14]},
                "aux": dict(zip(("turns_remaining_norm", "my_final_life_norm", "opp_min_final_life_norm", "next_life_delta_norm"), h[16:20])),
                "_bst4": raw}

    def open_for_forked_workers(self):
        """Open and verify the mapping in this process before forking loader workers.

        A worker that adopts it (`adopt_forked`) skips its own receipt: the native build
        rehashes every shard under one lock, seconds per worker and pass, in series."""
        if len(self.index):
            self._open()

    def adopt_forked(self):
        """In a worker forked after `open_for_forked_workers`: read through the inherited,
        already verified read-only mapping."""
        if self._map is not None:
            self._pid = os.getpid()

    def __getstate__(self):
        return {**self.__dict__, "_pid": None, "_file": None, "_map": None}

    def close(self):
        if self._map is not None:
            self._map.close()
        if self._file is not None:
            self._file.close()
        self._pid = self._file = self._map = None
