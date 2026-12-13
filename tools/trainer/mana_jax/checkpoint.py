"""A training phase's state on disk, so a killed run goes on where it stopped.

The state is the members, their optimizer states and the PRNG key at a stretch
boundary, plus the number of steps done. A stretch is a pure function of that
state, so a resumed run computes what a straight run would have.
"""

from __future__ import annotations

import os
import time
from pathlib import Path

import jax
import numpy as np


class Checkpoint:
    """`directory/name.npz`, written beside a temporary file and renamed into place."""

    def __init__(self, directory: Path, name: str, fingerprint: str, every: float) -> None:
        directory.mkdir(parents=True, exist_ok=True)
        self.path = directory / f"{name}.npz"
        self.fingerprint = fingerprint
        self.every = every
        self.saved = time.time()

    def load(self, template):
        """`(state, steps_done)` shaped like `template`, or `None` without a file."""
        for path in (self.path, self.path.with_suffix(".prev.npz")):
            if not path.exists():
                continue
            try:
                with np.load(path) as file:
                    if str(file["fingerprint"]) != self.fingerprint:
                        raise ValueError(f"{path}: written for another configuration")
                    leaves, treedef = jax.tree.flatten(template)
                    loaded = [file[f"leaf{at}"] for at in range(len(leaves))]
                    done = int(file["done"])
            except (OSError, KeyError, EOFError) as error:
                print(f"{path}: unreadable ({error}), trying the one before", flush=True)
                continue
            for have, want in zip(loaded, leaves, strict=True):
                if have.shape != np.shape(want):
                    raise ValueError(f"{path}: a leaf of shape {have.shape}, wanted {np.shape(want)}")
            return jax.tree.unflatten(treedef, [jax.numpy.asarray(leaf) for leaf in loaded]), done
        return None

    def save(self, state, done: int, *, force: bool = False) -> bool:
        """Writes when `every` seconds have passed since the last write, or when forced."""
        if not force and time.time() - self.saved < self.every:
            return False
        leaves = [np.asarray(leaf) for leaf in jax.tree.leaves(state)]
        temporary = self.path.with_name(f".{self.path.name}.tmp")
        with open(temporary, "wb") as file:
            np.savez(
                file,
                fingerprint=self.fingerprint,
                done=done,
                **{f"leaf{at}": leaf for at, leaf in enumerate(leaves)},
            )
            file.flush()
            os.fsync(file.fileno())
        if self.path.exists():
            os.replace(self.path, self.path.with_suffix(".prev.npz"))
        os.replace(temporary, self.path)
        self.saved = time.time()
        return True
