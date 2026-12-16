"""Shards of `mana4-shard-v3` rows, read into the training row of the v3 net.

A v3 row is the v2 row, the amounts after the resolution, an 8-byte header (byte 0: where the
spell is cast from) and a trailer per candidate (`baylee_mana_net::shape3`). `read_shards3`
turns each into the **training row** the model reads (`model3`), the same four blocks as a v2 row:

* a class token of 25 features: the v2 24 and the class's amount after;
* the demand tokens as they were;
* a context of 28 features: the v2 24 (the format byte among them) and a one-hot of the source
  (command, graveyard, exile, other; a hand cast is all zeros);
* a candidate of 63 bytes: the v2 57 with three changed and six added.
  The pay bits (35, 36) are the **static pay bits after the resolution** (trailer bytes 1, 2);
  the label flags and group (45, 46) are the **v3** ones (trailer bytes 4 and 5, masked to
  dominated/front: a reader never compares the byte, `FALLBACK` is its own column); the added
  columns are `static_left`, `census_left`, `census_riders`, `census_future`, `fallback`, `zero`.

The inputs of M and F for mana left, riders and mana later are `in_left`, `in_riders`,
`in_future`: the **serve** ones (static mana left, 0, 0: what a client can compute) or the
**census** ones (what the fork that resolved the spell found; on a FALLBACK row, where the byte
holds `-taps`, the serve ones stand). The layout names which. Walk fields (v2 pre-resolution
labels) stay in the row for the report and are read by no net.

The layout comes from a shard's own header (the riders and future offsets, which the A2 shards
do not name, default to the ones `shape3` fixes).
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from .data2 import Layout

FORMAT3 = "mana4-shard-v3"
V2_ROW = 3000  # shape2::ROW_BYTES
SOURCES = 4
FLAG_FALLBACK = 8
LABEL_MASK = 2 | 4  # dominated, front
# What the inputs are multiplied by in head F: mana left, riders, mana later (shape3).
INPUT_SCALE = (8, 64, 8)
CLASS_AFTER_SCALE = 16
SOURCE_SCALE = 64
EXTRA_NAMES = ("static_left", "census_left", "census_riders", "census_future", "fallback", "zero")
INPUT_MODES = ("serve", "census")


@dataclass(frozen=True)
class Layout3(Layout):
    """The training row's layout; `Layout`'s fields describe the **converted** row."""

    inputs: str = "serve"
    input_scale: tuple[int, ...] = INPUT_SCALE
    raw_row_bytes: int = 3296
    amounts_at: int = 3000
    header_at: int = 3032
    extras_at: int = 3040
    extra_bytes: int = 8
    columns3: dict | None = None


def layout3_of(raw: dict, inputs: str = "serve") -> Layout3:
    """The training layout of a v3 shard header's layout."""
    if raw["format"] != FORMAT3:
        raise ValueError(f"not a {FORMAT3} layout")
    if inputs not in INPUT_MODES:
        raise ValueError(f"inputs must be one of {INPUT_MODES}")
    trailer = raw["trailer"]
    flags = raw["flags"]
    columns = dict(raw["candidate_columns"])
    base = raw["candidate_bytes"]
    for at, name in enumerate(EXTRA_NAMES):
        columns[name] = base + at
    columns["in_left"] = columns["static_left" if inputs == "serve" else "census_left"]
    columns["in_riders"] = columns["zero" if inputs == "serve" else "census_riders"]
    columns["in_future"] = columns["zero" if inputs == "serve" else "census_future"]
    extra = trailer["extra_columns"]
    columns3 = {"static_left": extra["static_left"], "static_pay": extra["static_pay"],
                "walk_left": extra["walk_left+128"], "label_flags3": extra["label_flags"],
                "group3": extra["group"], "riders": extra.get("riders", 6), "future": extra.get("future", 7)}
    class_features = raw["class_features"] + 1
    context = raw["context"] + SOURCES
    candidate_bytes = base + len(EXTRA_NAMES)
    row_bytes = (raw["classes"] * class_features + raw["demands"] * raw["demand_features"] + context
                 + raw["candidates"] * candidate_bytes)
    return Layout3(
        row_bytes=row_bytes,
        classes=raw["classes"],
        class_features=class_features,
        demands=raw["demands"],
        demand_features=raw["demand_features"],
        context=context,
        candidates=raw["candidates"],
        candidate_bytes=candidate_bytes,
        pairs=raw["pairs"],
        class_scale=(*raw["class_scale"], CLASS_AFTER_SCALE),
        demand_scale=tuple(raw["demand_scale"]),
        context_scale=(*raw["context_scale"], *([SOURCE_SCALE] * SOURCES)),
        candidate_scale=tuple(raw["candidate_scale"]),
        bit_scale=raw["bit_scale"],
        columns=columns,
        flag_planner=flags["planner"],
        flag_dominated=flags["dominated"],
        flag_front=flags["front"],
        flag_present=flags["present"],
        inputs=inputs,
        raw_row_bytes=raw["row_bytes"],
        amounts_at=trailer["amounts_after"][0],
        header_at=trailer["header"][0],
        extras_at=trailer["candidate_extras"][0],
        extra_bytes=trailer["candidate_extras"][2],
        columns3=columns3,
    )


def read_layout3(directory: Path, inputs: str = "serve") -> Layout3:
    """The training layout of the first shard under `directory`."""
    first = sorted(directory.rglob("shard-*.json"))[0]
    return layout3_of(json.loads(first.read_text())["layout"], inputs)


def convert(raw: np.ndarray, layout: Layout3) -> np.ndarray:
    """`(rows, raw_row_bytes)` v3 rows as `(rows, row_bytes)` training rows (see the module comment)."""
    n = len(raw)
    lay, c3 = layout, layout.columns3
    v2_cb = lay.candidate_bytes - len(EXTRA_NAMES)
    out = np.zeros((n, lay.row_bytes), np.uint8)
    classes_v2 = raw[:, : lay.classes * (lay.class_features - 1)].reshape(n, lay.classes, lay.class_features - 1)
    after = raw[:, lay.amounts_at : lay.amounts_at + lay.classes]
    classes = np.concatenate([classes_v2, after[..., None]], axis=-1)
    d_at, c_at, k_at = lay.offsets
    v2_demands_at = lay.classes * (lay.class_features - 1)
    out[:, :d_at] = classes.reshape(n, -1)
    out[:, d_at:c_at] = raw[:, v2_demands_at : v2_demands_at + lay.demands * lay.demand_features]
    ctx_at = v2_demands_at + lay.demands * lay.demand_features
    ctx_v2 = lay.context - SOURCES
    out[:, c_at : c_at + ctx_v2] = raw[:, ctx_at : ctx_at + ctx_v2]
    source = raw[:, lay.header_at].astype(np.int64)
    for hot in range(SOURCES):
        out[:, c_at + ctx_v2 + hot] = source == hot + 1
    cand_at = ctx_at + ctx_v2
    cands = raw[:, cand_at : cand_at + lay.candidates * v2_cb].reshape(n, lay.candidates, v2_cb)
    extras = raw[:, lay.extras_at : lay.extras_at + lay.candidates * lay.extra_bytes].reshape(
        n, lay.candidates, lay.extra_bytes)
    cc = np.zeros((n, lay.candidates, lay.candidate_bytes), np.uint8)
    cc[..., :v2_cb] = cands
    col = lay.col
    cc[..., col("pay")] = extras[..., c3["static_pay"]]
    cc[..., col("pay") + 1] = extras[..., c3["static_pay"] + 1]
    cc[..., col("label_flags")] = extras[..., c3["label_flags3"]] & LABEL_MASK
    cc[..., col("group")] = extras[..., c3["group3"]]
    present = (cands[..., col("flags")] & lay.flag_present) > 0
    fallback = (present & ((extras[..., c3["label_flags3"]] & FLAG_FALLBACK) > 0)).any(axis=1)
    static_left = extras[..., c3["static_left"]]
    walk = extras[..., c3["walk_left"]].astype(np.int64) - 128
    resolved = ~fallback[:, None]
    cc[..., col("static_left")] = static_left
    cc[..., col("census_left")] = np.where(resolved, np.clip(walk, 0, 255), static_left)
    cc[..., col("census_riders")] = np.where(resolved, extras[..., c3["riders"]], 0)
    cc[..., col("census_future")] = np.where(resolved, extras[..., c3["future"]], 0)
    cc[..., col("fallback")] = fallback[:, None]
    out[:, k_at:] = cc.reshape(n, -1)
    return out


def source_of(rows: np.ndarray, layout: Layout3) -> np.ndarray:
    """Per training row: 0 hand, 1 command, 2 graveyard, 3 exile, 4 other."""
    ctx = rows[:, layout.offsets[1] + layout.context - SOURCES : layout.offsets[1] + layout.context]
    return np.where(ctx.any(axis=1), ctx.argmax(axis=1) + 1, 0)


def fallback_of(rows: np.ndarray, layout: Layout3) -> np.ndarray:
    """Per training row: whether the v3 labels fell back to the pre-resolution vector."""
    cand = rows[:, layout.offsets[2] :].reshape(len(rows), layout.candidates, layout.candidate_bytes)
    return cand[:, 0, layout.col("fallback")] > 0


def read_shards3(directories: list[Path], layout: Layout3, *, verify: bool = True, limit: int | None = None,
                 raw: bool = False) -> np.ndarray:
    """Every row under `directories` (`limit`: the first rows of each directory only).

    As training rows, or with `raw=True` as the v3 rows the shards hold. The result is allocated
    once (the row counts are in the shard headers), so the peak is the data plus one shard.
    """
    plan: list[tuple[Path, dict, int]] = []
    for directory in directories:
        shards = sorted(directory.rglob("shard-*.bin"))
        if not shards:
            raise FileNotFoundError(f"{directory}: no shards")
        taken = 0
        for shard in shards:
            if limit is not None and taken >= limit:
                break
            header = json.loads(shard.with_suffix(".json").read_text())
            if header["layout"]["format"] != FORMAT3 or header["layout"]["row_bytes"] != layout.raw_row_bytes:
                raise ValueError(f"{shard}: not rows of this layout")
            rows = header["rows"] if limit is None else min(header["rows"], limit - taken)
            taken += rows
            plan.append((shard, header, rows))
    width = layout.raw_row_bytes if raw else layout.row_bytes
    out = np.empty((sum(rows for _, _, rows in plan), width), np.uint8)
    at = 0
    for shard, header, rows in plan:
        data = np.fromfile(shard, dtype=np.uint8)
        if data.size != header["rows"] * layout.raw_row_bytes:
            raise ValueError(f"{shard}: not the {header['rows']} rows its header names")
        if verify and hashlib.sha256(data.tobytes()).hexdigest() != header["sha256"]:
            raise ValueError(f"{shard}: SHA-256 differs from its header")
        part = data.reshape(-1, layout.raw_row_bytes)[:rows]
        out[at : at + rows] = part if raw else convert(part, layout)
        at += rows
    return out
