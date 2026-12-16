"""P7: trains the v3 nets (`BMN3`: heads M and F over rows that look past the resolution) and judges them.

    python -m mana_jax.train3 --train a-cmd2/train ... --val cmd2=a-cmd2/val ... --out runs/p7 \\
        [--inputs serve|census] [--fallback drop|keep] --planner-prior --reads-planner

The loss, the pick and the judge are `train2`'s (`-log P(target)` under the softmax of M plus the
same under F; the lexicographic pick, the worst tie counted), on the **v3 labels**, which
`data3.convert` writes into the label columns. What is new here:

* `--inputs serve` (default) feeds M and F the mana left a client can compute and zeros for riders
  and mana later; `census` feeds them what the fork that resolved the spell found. The judge
  always reports the same members **both ways** (`gap`): a census net judged on serve inputs is
  the train/serve gap.
* A FALLBACK row (the labels fell back to the pre-resolution vector, `-taps`) is **left out of
  the loss** with `--fallback drop` (default: the runtime cannot know a spell would have fallen
  back, and the vector it is labelled by is not the one the inputs describe); `keep` trains on
  it with its stored labels. The judge counts them apart in both cases.
* The report splits the open rows by the spell's source (hand, command zone, graveyard, exile,
  other) and by fallback.
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from . import model, model3, train, train2
from .checkpoint import Checkpoint
from .data3 import INPUT_MODES, Layout3, fallback_of, layout3_of, read_layout3, read_shards3, source_of

SOURCE_NAMES = ("hand", "command", "graveyard", "exile", "other")


def with_inputs(layout: Layout3, inputs: str) -> Layout3:
    """The same rows read with the other inputs."""
    columns = dict(layout.columns)
    columns["in_left"] = columns["static_left" if inputs == "serve" else "census_left"]
    columns["in_riders"] = columns["zero" if inputs == "serve" else "census_riders"]
    columns["in_future"] = columns["zero" if inputs == "serve" else "census_future"]
    return Layout3(**{**layout.__dict__, "columns": columns, "inputs": inputs})


def row_fallback(rows, layout: Layout3):
    """Per row (jax): whether the v3 labels fell back."""
    cand = rows[:, layout.offsets[2] :].reshape(-1, layout.candidates, layout.candidate_bytes)
    return cand[:, 0, layout.col("fallback")] > 0


def loss_of(ops, layout: Layout3, shape: model.Shape, planner_prior: bool, reads_planner: int, drop_fallback: bool):
    """`-log P(target)` under M plus under F, the encoder shared, on the v3 labels."""

    def loss(params, hyper, rows, _teacher):
        m, f = model3.forward(ops, params["net"], rows, layout, shape, reads_planner)
        present, front = train2.target_mask(rows, layout, planner_prior)
        if drop_fallback:
            front = front & ~row_fallback(rows, layout)[:, None]
        total = 0.0
        for scores in (m, f):
            logits = jnp.where(present, scores / model.LOGIT_SCALE, -1e9)
            every = jax.nn.logsumexp(logits, axis=-1)
            right = jax.nn.logsumexp(jnp.where(front, logits, -1e9), axis=-1)
            total += jnp.where(front.any(axis=-1), every - right, 0.0).mean()
        return total, total

    return loss


def new_member(key, shape: model.Shape, layout: Layout3):
    return {"net": model3.init(key, shape, layout)}


def judge(ops, layout: Layout3, shape: model.Shape, stacked, sets, chunk, reads_planner: int = 0):
    """Per set: the members' per-row verdicts and the per-row facts (open, fallback, source)."""
    int_min = jnp.iinfo(jnp.int32).min if ops is model.INT else -jnp.inf

    @jax.jit
    def run(stacked, rows):
        present, _, dominated = train2.label_masks(rows, layout)

        def one(layers):
            m, f = model3.forward(ops, layers, rows, layout, shape, reads_planner)
            first, tied = train2.lexicographic(m, f, present, int_min)
            wrong_first = jnp.take_along_axis(dominated, first[:, None], axis=-1)[:, 0]
            wrong_worst = (tied & dominated).any(axis=-1)
            _, planner, group = train2.planner_masks(rows, layout)
            undominated = present & ~dominated
            planner_group = jnp.sum(jnp.where(planner, group, 0), axis=-1)
            pick_group = jnp.take_along_axis(group, first[:, None], axis=-1)[:, 0]
            low = jnp.min(jnp.where(undominated, group, 1 << 20), axis=-1)
            high = jnp.max(jnp.where(undominated, group, -1), axis=-1)
            incomparable = (planner & undominated).any(axis=-1) & (low != high)
            return wrong_first, wrong_worst, incomparable & (pick_group != planner_group), incomparable

        return jax.vmap(one)(stacked)

    out = {}
    for name, rows in sets.items():
        _, dominated = train2.decode(rows, layout)[:2]
        parts = [run(stacked, jnp.asarray(rows[at : at + chunk])) for at in range(0, len(rows), chunk)]
        first, worst, departure, incomparable = (
            np.concatenate([np.asarray(p[i]) for p in parts], axis=1) for i in range(4))
        out[name] = {
            "open": dominated.any(axis=1), "fallback": fallback_of(rows, layout), "source": source_of(rows, layout),
            "first": first, "worst": worst, "departure": departure, "incomparable": incomparable,
        }
    return out


def tally(result: dict, member: int) -> dict:
    """Counts of one member on one set: errors over open rows, for every group of rows."""
    open_rows, fallback, source = result["open"], result["fallback"], result["source"]
    worst, first = result["worst"][member], result["first"][member]

    def count(mask):
        n = int((open_rows & mask).sum())
        return {"open": n, "errors": int((worst & open_rows & mask).sum()),
                "rate": float((worst & open_rows & mask).sum() / max(n, 1)),
                "rate_first_of_equals": float((first & open_rows & mask).sum() / max(n, 1))}

    everything = np.ones_like(open_rows)
    out = {"resolved": count(~fallback), "fallback": count(fallback), "all": count(everything)}
    for at, name in enumerate(SOURCE_NAMES):
        out[f"source_{name}"] = count((source == at) & ~fallback)
    out["planner_departures"] = int(result["departure"][member].sum())
    out["planner_front_rows"] = int(result["incomparable"][member].sum())
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--train", type=Path, nargs="+", required=True)
    parser.add_argument("--val", nargs="+", required=True, help="name=directory[,directory...]")
    parser.add_argument("--select-sets", nargs="+", help="the val sets the best member is picked on (default: all); the others are reported only")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--inputs", choices=INPUT_MODES, default="serve")
    parser.add_argument("--fallback", choices=["drop", "keep"], default="drop")
    parser.add_argument("--ops", choices=["ste", "float"], default="ste")
    parser.add_argument("--width", type=int, default=64)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--population", type=int, default=16)
    parser.add_argument("--steps", type=int, default=20_000)
    parser.add_argument("--batch", type=int, default=1024)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--log-every", type=int, default=500)
    parser.add_argument("--parity-rows", type=int, default=1000)
    parser.add_argument("--host-data", action="store_true", help="keep the rows in host memory")
    parser.add_argument("--planner-prior", action="store_true")
    parser.add_argument("--reads-planner", action="store_true")
    parser.add_argument("--limit-rows", type=int, help="the first rows of each training directory only (smoke runs)")
    parser.add_argument("--checkpoint-dir", type=Path)
    parser.add_argument("--checkpoint-seconds", type=float, default=300.0)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)

    layout = read_layout3(args.train[0], args.inputs)
    shape = model.Shape(args.width, args.rounds)
    train_rows = read_shards3(args.train, layout, limit=args.limit_rows)
    set_dirs = {}
    sets = {}
    for named in args.val:
        name, _, directory = named.partition("=")
        dirs = [Path(part) for part in directory.split(",")]
        set_dirs[name] = dirs[0]
        sets[name] = read_shards3(dirs, layout)
    print(f"{len(train_rows)} training rows · " + " · ".join(f"{n} {len(r)}" for n, r in sets.items())
          + f" · {jax.devices()}", flush=True)
    ops = model.STE if args.ops == "ste" else model.FLOAT
    reads = int(args.reads_planner)
    count = args.population
    rng = np.random.default_rng(args.seed)
    hypers = {"rate": jnp.asarray(10 ** rng.uniform(-3.5, -2.3, count), jnp.float32)}
    members = jax.vmap(lambda own: new_member(own, shape, layout))(jax.random.split(jax.random.key(args.seed), count))
    data = train_rows if args.host_data else jnp.asarray(train_rows)
    checkpoint = None
    if args.checkpoint_dir is not None:
        fingerprint = json.dumps(
            {name: str(value) for name, value in sorted(vars(args).items())
             if name not in ("out", "checkpoint_dir", "checkpoint_seconds", "parity_rows", "train", "val")}
            | {"rows": len(train_rows)})
        checkpoint = Checkpoint(args.checkpoint_dir, "members", fingerprint, args.checkpoint_seconds)
    began = time.time()
    members = train.train(ops, layout, shape, members, hypers, data, args, checkpoint=checkpoint,
                          loss_fn=loss_of(ops, layout, shape, args.planner_prior, reads, args.fallback == "drop"))
    train_seconds = time.time() - began

    nets = [jax.tree.map(lambda leaf, at=at: np.asarray(leaf[at]), members["net"]) for at in range(count)]
    report = {
        "ops": args.ops, "inputs": args.inputs, "fallback": args.fallback, "planner_prior": args.planner_prior,
        "shape": {"width": shape.width, "rounds": shape.rounds}, "steps": args.steps, "batch": args.batch,
        "training_rows": int(len(train_rows)), "train_seconds": train_seconds,
        "devices": [str(device) for device in jax.devices()], "rates": np.asarray(hypers["rate"]).tolist(), "sets": {},
    }
    if args.ops == "ste":
        quantized = [model3.quantize(net, shape) for net in nets]
        stacked = jax.tree.map(lambda *leaves: jnp.stack([jnp.asarray(x) for x in leaves]), *quantized)
        judge_ops = model.INT
    else:
        stacked = jax.tree.map(lambda *leaves: jnp.stack(leaves), *[jax.tree.map(jnp.asarray, net) for net in nets])
        judge_ops = model.FLOAT
    own = judge(judge_ops, layout, shape, stacked, sets, 1024, reads)
    other_inputs = "census" if args.inputs == "serve" else "serve"
    other = judge(judge_ops, with_inputs(layout, other_inputs), shape, stacked, sets, 1024, reads)
    # The best member: the mean rate over the sets' resolved open rows, on the net's own inputs.
    chosen = args.select_sets or list(sets)
    rates = np.mean([tally_all(own[n]) for n in chosen], axis=0)
    report["selected_on"] = chosen
    best = int(np.argmin(rates))
    report["best_member"] = best
    for name in sets:
        report["sets"][name] = {
            "rows": int(len(sets[name])),
            "best": tally(own[name], best),
            "median_resolved_rate": float(np.median(
                [tally(own[name], at)["resolved"]["rate"] for at in range(count)])),
            "gap": {"inputs": other_inputs, "best": tally(other[name], best)},
            "resolved_rate_per_member": [tally(own[name], at)["resolved"]["rate"] for at in range(count)],
        }
    if args.ops == "ste":
        model3.write_bmn3(args.out / "net.bmn", quantized[best], shape, reads_planner=args.reads_planner,
                          census_inputs=args.inputs == "census")
    (args.out / "report.json").write_text(json.dumps(report, indent=1))
    if args.ops == "ste":
        export_parity(args, layout, shape, quantized[best], sets, set_dirs, reads)
    print(json.dumps({n: {"resolved": s["best"]["resolved"], "all": s["best"]["all"]}
                      for n, s in report["sets"].items()}, indent=1))


def tally_all(result: dict) -> np.ndarray:
    """Per member: the error rate on the resolved open rows."""
    open_rows = result["open"] & ~result["fallback"]
    return (result["worst"] & open_rows).sum(axis=1) / max(int(open_rows.sum()), 1)


def export_parity(args, layout, shape, layers, sets, set_dirs, reads_planner: int = 0) -> None:
    """The v3 rows (as the shards hold them), M and F per slot and the pick of the JAX integer forward.

    The first `parity_rows` rows of every set, among them the rows where two candidates tie at the
    greatest M (half of the fixture when there are that many).
    """
    layers = [(jnp.asarray(w), jnp.asarray(b)) for w, b in layers]
    names = list(sets)
    pool = np.concatenate([read_shards3([set_dirs[n]], layout, limit=args.parity_rows)[: args.parity_rows]
                           for n in names])
    raw = np.concatenate([read_shards3([set_dirs[n]], layout, limit=args.parity_rows, raw=True)[: args.parity_rows]
                          for n in names])
    assert len(raw) == len(pool)
    m, f = model3.forward(model.INT, layers, jnp.asarray(pool), layout, shape, reads_planner)
    present, _, _ = train2.decode(pool, layout)
    m, f = np.asarray(m), np.asarray(f)
    mm = np.where(present, m, train2.IMIN)
    top = present & (mm == mm.max(axis=1, keepdims=True))
    tied = top.sum(axis=1) > 1
    chosen = list(np.where(tied)[0][: args.parity_rows // 2])
    chosen += [at for at in range(len(pool)) if at not in set(chosen)][: args.parity_rows - len(chosen)]
    chosen = np.asarray(sorted(chosen))
    first, _ = train2.lexicographic(jnp.asarray(np.where(present[chosen], m[chosen], train2.IMIN)),
                                    jnp.asarray(f[chosen]), jnp.asarray(present[chosen]), train2.IMIN)
    scores = np.stack([np.where(present[chosen], m[chosen], 0), np.where(present[chosen], f[chosen], 0)], axis=-1)
    raw[chosen].tofile(args.out / "parity-rows.bin")
    scores.astype("<i4").tofile(args.out / "parity-scores.bin")
    np.asarray(first).astype("<i4").tofile(args.out / "parity-picks.bin")
    print(f"parity fixture: {len(chosen)} v3 rows, {int(tied[chosen].sum())} with a tie at the top M", flush=True)


if __name__ == "__main__":
    main()
