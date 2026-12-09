"""Shards of `mana4-shard-v1` rows and the layout they are read by.

The layout (sizes, column scales, flags) comes from `mana_data4 layout`, which
prints what `baylee-mana-net` compiles in: the trainer holds no copy of it.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path

import numpy as np


@dataclass(frozen=True)
class Layout:
    """The shape of a row."""

    row_bytes: int
    classes: int
    class_features: int
    demands: int
    demand_features: int
    context: int
    candidates: int
    candidate_bytes: int
    class_scale: tuple[int, ...]
    demand_scale: tuple[int, ...]
    context_scale: tuple[int, ...]
    candidate_scale: tuple[int, ...]
    flag_planner: int
    flag_dominated: int
    flag_front: int
    flag_present: int

    @property
    def offsets(self) -> tuple[int, int, int]:
        """Where the demands, the context and the candidates begin."""
        demands = self.classes * self.class_features
        context = demands + self.demands * self.demand_features
        return demands, context, context + self.context


def read_layout(path: Path) -> Layout:
    """The layout `mana_data4 layout` wrote."""
    raw = json.loads(path.read_text())
    if raw["format"] != "mana4-shard-v1":
        raise ValueError(f"{path}: not a mana4-shard-v1 layout")
    flags = raw["flags"]
    return Layout(
        row_bytes=raw["row_bytes"],
        classes=raw["classes"],
        class_features=raw["class_features"],
        demands=raw["demands"],
        demand_features=raw["demand_features"],
        context=raw["context"],
        candidates=raw["candidates"],
        candidate_bytes=raw["candidate_bytes"],
        class_scale=tuple(raw["class_scale"]),
        demand_scale=tuple(raw["demand_scale"]),
        context_scale=tuple(raw["context_scale"]),
        candidate_scale=tuple(raw["candidate_scale"]),
        flag_planner=flags["planner"],
        flag_dominated=flags["dominated"],
        flag_front=flags["front"],
        flag_present=flags["present"],
    )


def read_shards(directories: list[Path], layout: Layout, *, verify: bool = True) -> np.ndarray:
    """Every row under `directories`, as one `(rows, row_bytes)` byte array."""
    parts = []
    for directory in directories:
        shards = sorted(directory.rglob("shard-*.bin"))
        if not shards:
            raise FileNotFoundError(f"{directory}: no shards")
        for shard in shards:
            raw = np.fromfile(shard, dtype=np.uint8)
            header = json.loads(shard.with_suffix(".json").read_text())
            if header["layout"]["row_bytes"] != layout.row_bytes:
                raise ValueError(f"{shard}: rows of another size")
            if raw.size != header["rows"] * layout.row_bytes:
                raise ValueError(f"{shard}: not the {header['rows']} rows its header names")
            if verify and hashlib.sha256(raw.tobytes()).hexdigest() != header["sha256"]:
                raise ValueError(f"{shard}: SHA-256 differs from its header")
            parts.append(raw.reshape(-1, layout.row_bytes))
    return np.concatenate(parts)
