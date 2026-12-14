"""How many rows per second a population and batch size train at on this device.

S0 of the plan: it measures, it does not train for keeps. Each grid point runs a
stretch alone (compile included) and then three stretches; the two timings
differ by two stretches of steady work.

    python -m mana_jax.probe --layout layout.json --train shards/a-hl2 \\
        --grid 16x512 64x1024 --stretch 20 --out probe.json
"""

from __future__ import annotations

import argparse
import json
import time
from argparse import Namespace
from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from . import model, train
from .data import read_layout, read_shards


def run(layout, shape, data, population: int, batch: int, stretch: int, steps: int) -> float:
    rng = np.random.default_rng(1)
    hypers = {
        "rate": jnp.asarray(10 ** rng.uniform(-3.5, -2.3, population), jnp.float32),
        "aux": jnp.asarray(rng.choice([0.0, 0.3, 1.0], population), jnp.float32),
        "distill": jnp.zeros(population, jnp.float32),
        "planner": jnp.asarray(np.arange(population) % 2, jnp.int32),
    }
    members = jax.vmap(lambda own: train.new_member(own, shape, layout))(
        jax.random.split(jax.random.key(1), population)
    )
    args = Namespace(steps=steps, batch=batch, log_every=stretch, seed=1, teacher=None)
    began = time.time()
    done = train.train(model.STE, layout, shape, members, hypers, data, args)
    jax.block_until_ready(done)
    return time.time() - began


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--layout", type=Path, required=True)
    parser.add_argument("--train", type=Path, nargs="+", required=True)
    parser.add_argument("--grid", nargs="+", required=True, help="POPULATIONxBATCH")
    parser.add_argument("--width", type=int, default=64)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--stretch", type=int, default=20)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    layout = read_layout(args.layout)
    shape = model.Shape(args.width, args.rounds)
    data = jnp.asarray(read_shards(args.train, layout))
    points = []
    for point in args.grid:
        population, batch = (int(part) for part in point.split("x"))
        try:
            one = run(layout, shape, data, population, batch, args.stretch, args.stretch)
            three = run(layout, shape, data, population, batch, args.stretch, 3 * args.stretch)
        except Exception as error:  # out of memory ends this point, not the probe
            points.append({"population": population, "batch": batch, "error": str(error)[:300]})
            continue
        steady = max(three - one, 1e-6)
        step_s = steady / (2 * args.stretch)
        points.append(
            {
                "population": population,
                "batch": batch,
                "seconds_per_step": step_s,
                "member_rows_per_second": population * batch / step_s,
                "compile_seconds": max(one - args.stretch * step_s, 0.0),
            }
        )
        print(json.dumps(points[-1]), flush=True)
        args.out.write_text(json.dumps({"devices": [str(d) for d in jax.devices()], "rows": int(data.shape[0]), "points": points}, indent=1))
    args.out.write_text(json.dumps({"devices": [str(d) for d in jax.devices()], "rows": int(data.shape[0]), "points": points}, indent=1))


if __name__ == "__main__":
    main()
