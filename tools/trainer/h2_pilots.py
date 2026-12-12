"""The H2 pilot plan in the trainer: each trajectory's pilot class and policy-weight scale.

`h2_plan` (Rust, `baylee-train-ops`) reads a `convert4 --live-bc` dataset's ready markers and writes
`h2-plan.json`: per game the pilot class index of every seat and a scale for the game's policy weights
(format shares, new live decks). `attach` gives a `TrajectoryDataset4` that plan: every frame of a
`(game, seat)` trajectory then carries its seat's class (`pilot_class`) and its `loss_weight` is scaled.
Frames without policy weight stay without.
"""
import json
from pathlib import Path

import numpy as np

PLAN_VERSION = 1


def load_plan(path):
    plan = json.loads(Path(path).expanduser().read_text())
    if plan.get("version") != PLAN_VERSION:
        raise ValueError(f"Pilot plan version {plan.get('version')} is not {PLAN_VERSION}")
    return plan


def segment_tables(dataset, plan, split):
    """`(scale, pilot_class)` per segment of `dataset`, read from `plan`; every game must be in it."""
    index = dataset.store.index
    classes = len(plan["classes"])
    scale = np.zeros(len(dataset.segments), dtype=np.float32)
    pilot = np.zeros(len(dataset.segments), dtype=np.int64)
    games = plan["games"]
    for number, rows in enumerate(dataset.segments):
        first = int(rows[0])
        game, seat = str(int(index["game"][first])), int(index["seat"][first])
        line = games.get(game)
        if line is None:
            raise ValueError(f"Game {game} is not in the pilot plan")
        if line["split"] != split:
            raise ValueError(f"Game {game} is {line['split']} in the plan, {split} in the data")
        if seat >= len(line["pilots"]):
            raise ValueError(f"Game {game} has no pilot for seat {seat}")
        # terra12b plans scale each seat (House and Baylee seats are capped); H2 plans have one scale.
        seat_scale = line.get("seat_scale")
        if seat_scale is not None and seat >= len(seat_scale):
            raise ValueError(f"Game {game} has no scale for seat {seat}")
        scale[number] = line["scale"] if seat_scale is None else seat_scale[seat]
        pilot[number] = line["pilots"][seat]
    if pilot.max(initial=0) > classes:
        raise ValueError("A pilot class lies beyond the class list")
    return scale, pilot


def attach(dataset, plan, split):
    """Give `dataset` its pilot classes and weight scales; returns a small summary."""
    dataset.pilot_segments = segment_tables(dataset, plan, split)
    scale, pilot = dataset.pilot_segments
    return {"segments": len(pilot), "classes_present": int(len(np.unique(pilot))),
            "mean_scale": float(scale.mean()) if len(scale) else 0.}
