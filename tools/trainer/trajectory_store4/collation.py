"""Training batches collated by native Rust (`trajectory_cache4 collate`).

The service decodes a batch's frames on threads and writes the batch once, as one file of
little-endian arrays: the arrays of `dataset4.collate_trajectories` over
`TrajectoryDataset4.__getitem__`, bit for bit (`baylee_train_ops::trajectory::collate`). This
module maps that file copy-on-write, unlinks it and wraps each array as a tensor without a copy;
the mapping lives as long as a tensor of the batch does. The service reads the frames through
the store's own verified file, inherited as a descriptor, and never rereads the shards.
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
    return np.stack([index["offset"][rows].astype(np.int64),
                     index["length"][rows].astype(np.int64)], 1).tolist()


def load_batch(descriptor) -> dict[str, torch.Tensor]:
    """The tensors of a written batch file, which is unlinked once mapped."""
    path = descriptor["path"]
    try:
        mapped = np.memmap(path, dtype=np.uint8, mode="c", shape=(descriptor["bytes"],))
    finally:
        os.unlink(path)
    return {array["name"]: torch.from_numpy(np.ndarray(array["shape"], DTYPES[array["dtype"]],
                                                       buffer=mapped, offset=array["offset"]))
            for array in descriptor["arrays"]}


class CollationService:
    """One `trajectory_cache4 collate` process over a store's frame file.

    `config` names the encoder's constants (`collate::Config`). Requests are answered in order;
    a caller sends the next ones before it reads an answer, so they are written while it works.
    """

    def __init__(self, store, data_dir, config, threads: int):
        from . import _executable
        if not len(store.index):
            raise ValueError("An empty trajectory store has no batches")
        # Open (and in a new process verify) the store's mapping here: its file is the service's.
        store.open_for_forked_workers()
        descriptor = store._file.fileno()
        self.executable = _executable()
        self.directory = batch_directory()
        self.outstanding = 0
        try:
            self.process = subprocess.Popen(
                [self.executable, "collate", "--data-dir", str(data_dir), "--frames", f"/dev/fd/{descriptor}",
                 "--out-dir", self.directory, "--threads", str(int(threads))],
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, pass_fds=(descriptor,))
        except BaseException:
            shutil.rmtree(self.directory, ignore_errors=True)
            raise
        self._send(config)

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

    def receive(self) -> dict[str, torch.Tensor]:
        """The tensors of the oldest requested batch."""
        line = self.process.stdout.readline()
        if not line:
            raise self._failure()
        self.outstanding -= 1
        return load_batch(orjson.loads(line))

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
