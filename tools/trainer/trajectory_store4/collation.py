"""Training batches collated by native Rust (`trajectory_cache4 collate`).

The service decodes a batch's frames on threads and writes the batch once, as one file of
little-endian arrays: the arrays of `dataset4.collate_trajectories` over
`TrajectoryDataset4.__getitem__`, bit for bit (`baylee_train_ops::trajectory::collate`). This
module maps that file copy-on-write, unlinks it and wraps each array as a tensor without a copy;
the mapping lives as long as a tensor of the batch does. The service reads the frames through
each store's own verified file, inherited as a descriptor, and never rereads the shards.

One service reads several datasets (a lane names its own), and a compact one writes the wide row
arrays without their padding (`Batch.rows`, `padded`): a batch pads every frame to its longest
menu and its fullest board, and the rows are a fraction of that.
"""
from __future__ import annotations

import os
import shutil
import signal
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import orjson
import torch

#: Where batch files are written when the host has it: pages there are never written back.
SHARED_MEMORY = Path("/dev/shm")
DTYPES = {"float32": np.float32, "int64": np.int64, "bool": np.bool_}


def batch_directory() -> str:
    """A private directory for batch files, under /dev/shm where it is writable."""
    shared = SHARED_MEMORY.is_dir() and os.access(SHARED_MEMORY, os.W_OK)
    return tempfile.mkdtemp(prefix="baylee-collate-", dir=SHARED_MEMORY if shared else None)


def frame_locations(index, rows) -> list[list[int]]:
    """`[offset, length]` of each frame row in the store's frame file."""
    rows = np.asarray(rows, dtype=np.int64)
    # Offsets stay unsigned: a row a packed set does not hold has the largest one.
    return [list(pair) for pair in zip(index["offset"][rows].tolist(), index["length"][rows].tolist())]


#: A compact batch's row arrays and the array that counts each frame's rows.
ROW_COUNTS = {"entity_feat": "entity_count", "entity_dsl": "entity_count", "entity_rules": "entity_count",
              "cand_feat": "cand_count", "cand_dsl": "cand_count", "cand_rules": "cand_count"}
#: The mask whose last axis is the slots a count's rows are padded to.
SLOTS = {"entity_count": "entity_mask", "cand_count": "cand_mask"}


class Batch(dict):
    """A batch's tensors by name. A compact batch holds its wide arrays (`ROW_COUNTS`) in `rows`
    instead, each as its rows alone, `[rows, ...]` in lane, frame and slot order; `entity_count`
    and `cand_count` (`[lanes, unroll]`) say how many rows each frame has. `padded` gives the array
    of `collate_trajectories`."""

    def __init__(self, tensors=(), rows=None):
        super().__init__(tensors)
        self.rows = rows or {}
        #: The arrays' names in the order of `collate_trajectories`' keys.
        self.order = list(self)

    def padded_shape(self, name) -> tuple:
        """The shape of array `name` as `collate_trajectories` gives it."""
        if name not in self.rows:
            return tuple(self[name].shape)
        return (*self[SLOTS[ROW_COUNTS[name]]].shape, *self.rows[name].shape[1:])

    def padded_bytes(self, name) -> int:
        return int(np.prod(self.padded_shape(name))) * (self.rows[name] if name in self.rows
                                                         else self[name]).element_size()

    def frame_refs(self, name) -> torch.Tensor:
        """Array `name`'s rows where the batch is compact, else the array: the rule references of
        the batch either way (padding refers to rule 0, which every reader skips)."""
        return self.rows[name] if name in self.rows else self[name]


def row_slots(count: torch.Tensor, slots: int) -> torch.Tensor:
    """`[..., slots]`: the slots a frame's rows fill, the first `count` of them."""
    return torch.arange(slots, device=count.device) < count[..., None]


def padded(batch, name, move=None, cache=None) -> torch.Tensor:
    """Array `name` of `batch` as `collate_trajectories` gives it. `move` copies a host tensor to
    the device it is wanted on (default: it stays). A compact batch's rows are moved and written
    into zeros there, each frame's rows into its first slots: only the rows cross to the device.
    `cache` (a dict) keeps one batch's slot masks between its arrays."""
    move = move or (lambda tensor: tensor)
    rows = getattr(batch, "rows", {})
    if name not in rows:
        return move(batch[name])
    cache = {} if cache is None else cache
    counted = ROW_COUNTS[name]
    if counted not in cache:
        cache[counted] = row_slots(move(batch[counted]), batch[SLOTS[counted]].shape[-1])
    values = move(rows[name])
    out = torch.zeros(batch.padded_shape(name), dtype=values.dtype, device=values.device)
    out[cache[counted]] = values
    return out


def padded_frame(batch, name, t, move, cache) -> torch.Tensor:
    """Frame `t` of `padded(batch, name)`, `[lanes, slots, ...]`, built on its own: for a batch
    whose padded arrays are too large to hold whole. `cache` keeps the batch's rows and counts on
    the device between its frames."""
    rows = getattr(batch, "rows", {})
    if name not in rows:
        return move(batch[name][:, t])
    counted = ROW_COUNTS[name]
    if counted not in cache:
        count = move(batch[counted])
        # Where each frame's rows start: the rows lie in lane, frame and slot order.
        flat = count.reshape(-1)
        cache[counted] = count, (flat.cumsum(0) - flat).reshape(count.shape)
    if name not in cache:
        cache[name] = move(rows[name])
    count, start = cache[counted]
    slots = batch[SLOTS[counted]].shape[-1]
    filled = row_slots(count[:, t], slots)
    values = cache[name]
    out = torch.zeros((count.shape[0], slots, *values.shape[1:]), dtype=values.dtype, device=values.device)
    out[filled] = values[(start[:, t, None] + torch.arange(slots, device=values.device))[filled]]
    return out


def padded_batch(batch) -> dict[str, torch.Tensor]:
    """Every array of `batch` as `collate_trajectories` gives it, in its key order."""
    if not getattr(batch, "rows", {}):
        return dict(batch)
    cache = {}
    return {name: padded(batch, name, cache=cache) for name in batch.order if name not in SLOTS}


def load_batch(descriptor) -> Batch:
    """The tensors of a written batch file, which is unlinked once mapped."""
    path = descriptor["path"]
    try:
        mapped = np.memmap(path, dtype=np.uint8, mode="c", shape=(descriptor["bytes"],))
    finally:
        os.unlink(path)
    batch = Batch()
    for array in descriptor["arrays"]:
        tensor = torch.from_numpy(np.ndarray(array["shape"], DTYPES[array["dtype"]], buffer=mapped,
                                             offset=array["offset"]))
        (batch.rows if array.get("rows") else batch)[array["name"]] = tensor
        batch.order.append(array["name"])
    return batch


class BatchRefused(ValueError):
    """The service refused one batch (a malformed or unreadable frame) and serves the next."""

    def __init__(self, batch, error):
        super().__init__(f"collate batch {batch}: {error}")
        self.batch = batch


class CollationService:
    """One `trajectory_cache4 collate` process over the frame files of `parts`, each a
    `(store, dataset directory)`; a lane names its part.

    `config` names the encoder's constants (`collate::Config`). Requests are answered in order;
    a caller sends the next ones before it reads an answer, so they are written while it works.
    `record` (a path) has the service write its configuration and requests there, for a replay
    (`trajectory_cache4 collate --discard`).
    """

    def __init__(self, parts, config, threads: int, record=None):
        from . import _executable
        descriptors = []
        for store, _ in parts:
            if not len(store.index):
                raise ValueError("An empty trajectory store has no batches")
            # Open (and in a new process verify) the store's mapping here: its file is the service's.
            store.open_for_forked_workers()
            descriptors.append(store._file.fileno())
        self.executable = _executable()
        self.directory = batch_directory()
        self.outstanding = 0
        command = [self.executable, "collate", "--out-dir", self.directory, "--threads", str(int(threads))]
        if record is not None:
            command += ["--record", str(record)]
        try:
            self.process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                            stderr=subprocess.PIPE, pass_fds=descriptors)
        except BaseException:
            shutil.rmtree(self.directory, ignore_errors=True)
            raise
        self._send(dict(config, parts=[
            dict(data_dir=str(data_dir), frames=f"/dev/fd/{descriptor}", source=str(store.data_path))
            for (store, data_dir), descriptor in zip(parts, descriptors)]))

    def _send(self, message) -> None:
        try:
            self.process.stdin.write(orjson.dumps(message) + b"\n")
            self.process.stdin.flush()
        except BrokenPipeError:
            raise self._failure() from None

    def _stop_input(self) -> None:
        try:
            self.process.stdin.close()
        except BrokenPipeError:
            pass

    def _failure(self) -> ValueError:
        self._stop_input()
        self.process.wait()
        detail = self.process.stderr.read().decode(errors="replace").strip()
        code = self.process.returncode
        if not detail and code < 0:
            try:
                detail = f"killed by {signal.Signals(-code).name}"
            except ValueError:
                detail = f"killed by signal {-code}"
            if -code == signal.SIGBUS:
                # The service writes a batch through a mapping of its file.
                detail += f": the file system of {self.directory} ran out of space for a batch"
        return ValueError(f"{self.executable} collate: {detail or f'exit {code}'}")

    def request(self, number: int, lanes) -> None:
        """Ask for one batch: per lane `{index, new, frames}`, or None for an exhausted lane."""
        self._send({"batch": number, "lanes": lanes})
        self.outstanding += 1

    def receive(self) -> Batch:
        """The tensors of the oldest requested batch. A batch the service refused raises `BatchRefused`
        (the service goes on with the next); a service that ended raises ValueError."""
        line = self.process.stdout.readline()
        if not line:
            raise self._failure()
        self.outstanding -= 1
        descriptor = orjson.loads(line)
        if "error" in descriptor:
            raise BatchRefused(descriptor["batch"], descriptor["error"])
        return load_batch(descriptor)

    def alive(self) -> bool:
        return self.process.poll() is None

    def close(self) -> None:
        """Stop the service, at once if it still works on requests, and remove unread batches."""
        try:
            if self.process.poll() is None and self.outstanding:
                self.process.kill()
            self._stop_input()
            self.process.wait()
            self.process.stdout.close()
            self.process.stderr.close()
        finally:
            shutil.rmtree(self.directory, ignore_errors=True)
