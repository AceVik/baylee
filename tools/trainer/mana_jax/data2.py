"""Shards of `mana4-shard-v2` rows and the layout their headers carry.

A v2 row is one row: static input fields and walk label fields side by side
(`baylee_mana_net::shape2`). The layout is read from a shard's own header, so
the trainer holds no copy of the shape.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path

import numpy as np

FORMAT = "mana4-shard-v2"


@dataclass(frozen=True)
class Layout:
    """The shape of a v2 row. Field names match `data.Layout` where `model.encode` reads them."""

    row_bytes: int
    classes: int
    class_features: int
    demands: int
    demand_features: int
    context: int
    candidates: int
    candidate_bytes: int
    pairs: int
    class_scale: tuple[int, ...]
    demand_scale: tuple[int, ...]
    context_scale: tuple[int, ...]
    candidate_scale: tuple[int, ...]
    bit_scale: int
    columns: dict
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

    def col(self, name: str) -> int:
        """Where a candidate's field starts."""
        value = self.columns[name]
        return value[0] if isinstance(value, list) else value


def layout_of(raw: dict) -> Layout:
    """The layout a shard header (or `mana_data4 layout`) names."""
    if raw["format"] != FORMAT:
        raise ValueError(f"not a {FORMAT} layout")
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
        pairs=raw["pairs"],
        class_scale=tuple(raw["class_scale"]),
        demand_scale=tuple(raw["demand_scale"]),
        context_scale=tuple(raw["context_scale"]),
        candidate_scale=tuple(raw["candidate_scale"]),
        bit_scale=raw["bit_scale"],
        columns=raw["candidate_columns"],
        flag_planner=flags["planner"],
        flag_dominated=flags["dominated"],
        flag_front=flags["front"],
        flag_present=flags["present"],
    )


def read_layout(directory: Path) -> Layout:
    """The layout of the first shard under `directory`."""
    first = sorted(directory.rglob("shard-*.json"))[0]
    return layout_of(json.loads(first.read_text())["layout"])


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
            if header["layout"]["format"] != FORMAT or header["layout"]["row_bytes"] != layout.row_bytes:
                raise ValueError(f"{shard}: not rows of this layout")
            if raw.size != header["rows"] * layout.row_bytes:
                raise ValueError(f"{shard}: not the {header['rows']} rows its header names")
            if verify and hashlib.sha256(raw.tobytes()).hexdigest() != header["sha256"]:
                raise ValueError(f"{shard}: SHA-256 differs from its header")
            parts.append(raw.reshape(-1, layout.row_bytes))
    return np.concatenate(parts)
