"""P5: trains the v2 nets (heads M and F, one encoder) and judges them in the integer path.

    python -m mana_jax.train2 --train shards/a-cmd2/train ... --val cmd2=shards/a-cmd2/val ... \\
        --out runs/p5 [--ops ste|float]

Sixteen members train at once (one `vmap`), differing in learning rate and seed. The loss of a
member is `-log P(front)` under the softmax of M plus the same under the softmax of F, on a
shared encoder. `--ops ste` trains in the straight-through form of the integer net, so what
is judged and exported is what was trained; `--ops float` leaves the rounding out (the float
judge, to tell quantisation from data).

The judge reads the **walk** labels: a pick is an error when it is dominated in the walk, and
a tie that includes a dominated candidate counts as one (the worst tie, the strict gate). The
pick is lexicographic: candidates at exactly the greatest M, then the greatest F. In `ste`
mode the members are judged in integers (`model2.forward(INT, ...)`), the arithmetic of the
Rust inference; the best member (mean over the held-out sets) is exported as `net.bmn`
beside parity fixtures (rows, M and F per slot, the pick).
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from . import model, model2, train
from .checkpoint import Checkpoint
from .data2 import Layout, read_layout, read_shards

IMIN = np.iinfo(np.int32).min


def label_masks(rows, layout: Layout):
    """Present, front and dominated masks of the rows' candidates (jax)."""
    cand = rows[:, layout.offsets[2] :].reshape(-1, layout.candidates, layout.candidate_bytes).astype(jnp.int32)
    present = (cand[..., layout.col("flags")] & layout.flag_present) > 0
    lab = cand[..., layout.col("label_flags")]
    front = present & ((lab & layout.flag_front) > 0)
    dominated = present & ((lab & layout.flag_dominated) > 0)
    return present, front, dominated


def planner_masks(rows, layout: Layout):
    """`(present, planner, group)` of the rows' candidates (jax): the planner's slot and every label group."""
    cand = rows[:, layout.offsets[2] :].reshape(-1, layout.candidates, layout.candidate_bytes).astype(jnp.int32)
    flags = cand[..., layout.col("flags")]
    present = (flags & layout.flag_present) > 0
    planner = present & ((flags & layout.flag_planner) > 0)
    return present, planner, cand[..., layout.col("group")]


def target_mask(rows, layout: Layout, planner_prior: bool):
    """`(present, target)`: the candidates the loss wants the probability mass on.

    By default the whole walk front. With `planner_prior`, a row whose planner candidate is in the
    front keeps only the front members in the planner's group (the same walk vector); otherwise
    (no planner in the front, or no planner candidate) the front, as before.
    """
    present, front, _ = label_masks(rows, layout)
    if not planner_prior:
        return present, front
    _, planner, group = planner_masks(rows, layout)
    planner_front = planner & front
    has = planner_front.any(axis=-1, keepdims=True)
    planner_group = jnp.sum(jnp.where(planner_front, group, 0), axis=-1, keepdims=True)
    same = front & (group == planner_group)
    return present, jnp.where(has, same, front)


def loss_of(ops, layout: Layout, shape: model.Shape, planner_prior: bool = False, reads_planner: int = 0):
    """`-log P(target)` under M plus under F, the encoder shared (target: see `target_mask`)."""

    def loss(params, hyper, rows, _teacher):
        m, f = model2.forward(ops, params["net"], rows, layout, shape, reads_planner)
        present, front = target_mask(rows, layout, planner_prior)
        total = 0.0
        for scores in (m, f):
            logits = jnp.where(present, scores / model.LOGIT_SCALE, -1e9)
            every = jax.nn.logsumexp(logits, axis=-1)
            right = jax.nn.logsumexp(jnp.where(front, logits, -1e9), axis=-1)
            total += jnp.where(front.any(axis=-1), every - right, 0.0).mean()
        return total, total

    return loss


def new_member(key, shape: model.Shape, layout: Layout):
    return {"net": model2.init(key, shape, layout)}


def lexicographic(m, f, present, int_min):
    """The pick's slot, and whether it is tied: candidates at the greatest M, then the greatest F.

    Returns `(first, tied)`: the first slot at the greatest `(M, F)`, and the mask of every slot
    at it.
    """
    mm = jnp.where(present, m, int_min)
    top = present & (mm == mm.max(axis=-1, keepdims=True))
    ff = jnp.where(top, f, int_min)
    tied = top & (ff == ff.max(axis=-1, keepdims=True))
    return jnp.argmax(ff, axis=-1), tied


def judge(ops, layout: Layout, shape: model.Shape, stacked, sets, chunk, reads_planner: int = 0):
    """Per set, per member: errors of the lexicographic pick (worst tie and first of equals).

    `stacked` are the members' layers (quantized for `INT`). Returns `{set: dict of arrays}`.
    """
    int_min = jnp.iinfo(jnp.int32).min if ops is model.INT else -jnp.inf

    @jax.jit
    def run(stacked, rows):
        present, _, dominated = label_masks(rows, layout)

        def one(layers):
            m, f = model2.forward(ops, layers, rows, layout, shape, reads_planner)
            first, tied = lexicographic(m, f, present, int_min)
            wrong_first = jnp.take_along_axis(dominated, first[:, None], axis=-1)[:, 0]
            wrong_worst = (tied & dominated).any(axis=-1)
            ties = tied.sum(axis=-1) > 1
            # Planner departure (`planner_front` in mana_census4): the planner is undominated, the
            # undominated candidates span >= 2 groups, and the pick's group is not the planner's.
            _, planner, group = planner_masks(rows, layout)
            undominated = present & ~dominated
            planner_group = jnp.sum(jnp.where(planner, group, 0), axis=-1)
            pick_group = jnp.take_along_axis(group, first[:, None], axis=-1)[:, 0]
            low = jnp.min(jnp.where(undominated, group, 1 << 20), axis=-1)
            high = jnp.max(jnp.where(undominated, group, -1), axis=-1)
            incomparable = (planner & undominated).any(axis=-1) & (low != high)
            departure = incomparable & (pick_group != planner_group)
            return wrong_first, wrong_worst, ties, departure, incomparable

        return jax.vmap(one)(stacked)

    out = {}
    for name, rows in sets.items():
        _, dominated = decode(rows, layout)[:2]
        open_rows = dominated.any(axis=1)
        parts = [run(stacked, jnp.asarray(rows[at : at + chunk])) for at in range(0, len(rows), chunk)]
        first, worst, ties, departure, incomparable = (
            np.concatenate([np.asarray(p[i]) for p in parts], axis=1) for i in range(5))
        asked = max(int(open_rows.sum()), 1)
        out[name] = {
            "open": int(open_rows.sum()),
            "first": (first & open_rows).sum(axis=1) / asked,
            "worst": (worst & open_rows).sum(axis=1) / asked,
            "errors_worst": (worst & open_rows).sum(axis=1),
            "ties_in_errors": ((worst & ties) & open_rows).sum(axis=1),
            "wrong_rows": worst & open_rows,
            "planner_front_rows": int(incomparable[0].sum()),
            "planner_departures": departure.sum(axis=1),
        }
    return out


def decode(rows: np.ndarray, layout: Layout):
    """`present, dominated` masks (numpy) of the rows' candidates."""
    cand = rows[:, layout.offsets[2] :].reshape(-1, layout.candidates, layout.candidate_bytes).astype(np.int64)
    present = (cand[..., layout.col("flags")] & layout.flag_present) > 0
    dominated = present & ((cand[..., layout.col("label_flags")] & layout.flag_dominated) > 0)
    return present, dominated, cand


def breakdown(rows: np.ndarray, wrong: np.ndarray, layout: Layout) -> dict:
    """The report's extra columns for one member and one set: ability alone, by candidate count, input twins.

    `wrong` is the member's mask of rows it gets wrong (worst tie). *Ability alone*: a wrong row whose
    best walk dominator gains abilities and no card, pair, or board field over the pick is not
    decidable here, so the report counts the wrong rows by the kind of demand that the dominators
    of the (first) tied dominated candidate gain: card, ability, pair, board.
    """
    present, dominated, cand = decode(rows, layout)
    open_rows = dominated.any(axis=1)
    counts = present.sum(axis=1)
    by_count: dict[str, list[int]] = {}
    for count, is_open, is_wrong in zip(counts[open_rows], open_rows[open_rows], wrong[open_rows], strict=True):
        by_count.setdefault(str(int(count)), [0, 0])[1] += 1
        by_count[str(int(count))][0] += int(is_wrong)
    demands = rows[:, layout.offsets[0] : layout.offsets[1]].reshape(-1, layout.demands, layout.demand_features)
    kinds = demands[..., 0]
    walk_pay = cand[..., layout.col("walk_pay")] | (cand[..., layout.col("walk_pay") + 1] << 8)
    walk_pair = sum(cand[..., layout.col("walk_pair") + i] << (8 * i) for i in range(4))
    board_cols = ["walk_creatures", "walk_power", "walk_life+128", "walk_permanents+128"]
    board = np.stack([cand[..., layout.col(c)] for c in board_cols], axis=-1)
    taps = -cand[..., layout.col("taps")]
    priced = -cand[..., layout.col("priced")]
    parts: dict[str, int] = {}
    for at in np.where(wrong & open_rows)[0]:
        pick_mask = present[at] & dominated[at]
        pick = int(np.argmax(pick_mask))
        gains_all = []
        for other in np.where(present[at])[0]:
            if other == pick:
                continue
            pay_ge = (walk_pay[at, other] & walk_pay[at, pick]) == walk_pay[at, pick]
            pair_ge = (walk_pair[at, other] & walk_pair[at, pick]) == walk_pair[at, pick]
            board_ge = (board[at, other] >= board[at, pick]).all() and taps[at, other] >= taps[at, pick] and priced[at, other] >= priced[at, pick]
            if not (pay_ge and pair_ge and board_ge):
                continue
            gain_pay = walk_pay[at, other] & ~walk_pay[at, pick]
            gained = set()
            for slot in range(1, layout.demands):
                if gain_pay >> slot & 1:
                    gained.add({2: "card", 3: "ability"}.get(int(kinds[at, slot]), "other"))
            if walk_pair[at, other] & ~walk_pair[at, pick]:
                gained.add("pair")
            if (board[at, other] > board[at, pick]).any() or taps[at, other] > taps[at, pick] or priced[at, other] > priced[at, pick]:
                gained.add("board")
            if gained:
                gains_all.append(gained)
        key = "+".join(sorted(min(gains_all, key=len))) if gains_all else "no_dominator"
        parts[key] = parts.get(key, 0) + 1
    return {"by_part": dict(sorted(parts.items(), key=lambda kv: -kv[1])),
            "by_candidates": {k: v for k, v in sorted(by_count.items(), key=lambda kv: int(kv[0]))}}


def input_twins(rows: np.ndarray, layout: Layout) -> dict:
    """Open rows where two candidates read the same to a net but carry different flags: the floor."""
    present, dominated, cand = decode(rows, layout)
    cut = layout.col("label_flags")
    floor = 0
    for at in np.where(dominated.any(axis=1))[0]:
        seen: dict[bytes, bool] = {}
        mixed = False
        for slot in np.where(present[at])[0]:
            key = cand[at, slot, :cut].astype(np.uint8).tobytes()
            flag = bool(dominated[at, slot])
            if key in seen and seen[key] != flag:
                mixed = True
            seen.setdefault(key, flag)
            if mixed:
                break
        floor += int(mixed)
    open_rows = int(dominated.any(axis=1).sum())
    return {"rows": floor, "of_open": open_rows, "share": floor / max(open_rows, 1)}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--train", type=Path, nargs="+", required=True)
    parser.add_argument("--val", nargs="+", required=True, help="name=directory")
    parser.add_argument("--out", type=Path, required=True)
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
    parser.add_argument("--planner-prior", action="store_true",
                        help="loss target: the front members in the planner's walk group when the planner is in the front")
    parser.add_argument("--reads-planner", action="store_true",
                        help="the net reads the planner flag (also the header flag of the .bmn)")
    parser.add_argument("--checkpoint-dir", type=Path, help="write the training state here, and go on from it when it is found")
    parser.add_argument("--checkpoint-seconds", type=float, default=300.0)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)

    layout = read_layout(args.train[0])
    shape = model.Shape(args.width, args.rounds)
    train_rows = read_shards(args.train, layout)
    sets = {}
    for named in args.val:
        name, _, directory = named.partition("=")
        sets[name] = read_shards([Path(directory)], layout)
    print(
        f"{len(train_rows)} training rows · " + " · ".join(f"{n} {len(r)}" for n, r in sets.items())
        + f" · {jax.devices()}",
        flush=True,
    )
    ops = model.STE if args.ops == "ste" else model.FLOAT
    reads = int(args.reads_planner)
    count = args.population
    rng = np.random.default_rng(args.seed)
    hypers = {"rate": jnp.asarray(10 ** rng.uniform(-3.5, -2.3, count), jnp.float32)}
    members = jax.vmap(lambda own: new_member(own, shape, layout))(jax.random.split(jax.random.key(args.seed), count))
    data = train_rows if args.host_data else jnp.asarray(train_rows)
    checkpoint = None
    if args.checkpoint_dir is not None:
        # What a checkpoint must agree with; the schedule and the batches follow from it.
        fingerprint = json.dumps(
            {name: str(value) for name, value in sorted(vars(args).items())
             if name not in ("out", "checkpoint_dir", "checkpoint_seconds", "parity_rows", "train", "val")}
            | {"rows": len(train_rows)}
        )
        checkpoint = Checkpoint(args.checkpoint_dir, "members", fingerprint, args.checkpoint_seconds)
    began = time.time()
    members = train.train(ops, layout, shape, members, hypers, data, args, checkpoint=checkpoint,
                          loss_fn=loss_of(ops, layout, shape, args.planner_prior, reads))
    train_seconds = time.time() - began

    nets = [jax.tree.map(lambda leaf, at=at: np.asarray(leaf[at]), members["net"]) for at in range(count)]
    report = {
        "ops": args.ops, "shape": {"width": shape.width, "rounds": shape.rounds}, "steps": args.steps,
        "batch": args.batch, "training_rows": int(len(train_rows)), "train_seconds": train_seconds,
        "devices": [str(device) for device in jax.devices()],
        "rates": np.asarray(hypers["rate"]).tolist(), "sets": {},
    }
    if args.ops == "ste":
        quantized = [model2.quantize(net, shape) for net in nets]
        stacked = jax.tree.map(lambda *leaves: jnp.stack([jnp.asarray(x) for x in leaves]), *quantized)
        judged = judge(model.INT, layout, shape, stacked, sets, 1024, reads)
    else:
        stacked = jax.tree.map(lambda *leaves: jnp.stack(leaves), *[jax.tree.map(jnp.asarray, net) for net in nets])
        judged = judge(model.FLOAT, layout, shape, stacked, sets, 1024, reads)
    mean = np.mean([judged[n]["worst"] for n in sets], axis=0)
    best = int(np.argmin(mean))
    report["best_member"] = best
    for name, result in judged.items():
        report["sets"][name] = {
            "rows": int(len(sets[name])), "open": result["open"],
            "worst_per_member": result["worst"].tolist(), "first_per_member": result["first"].tolist(),
            "best": {"errors": int(result["errors_worst"][best]), "rate": float(result["worst"][best]),
                     "rate_first_of_equals": float(result["first"][best]),
                     "errors_that_are_ties": int(result["ties_in_errors"][best])},
            "median_rate": float(np.median(result["worst"])),
            "planner_front_rows": result["planner_front_rows"],
            "planner_departures_best": int(result["planner_departures"][best]),
            "planner_departures_per_member": result["planner_departures"].tolist(),
            **breakdown(sets[name], result["wrong_rows"][best], layout),
            "input_twins_floor": input_twins(sets[name], layout),
        }
    if args.ops == "ste":
        model2.write_bmn2(args.out / "net.bmn", quantized[best], shape, reads_planner=args.reads_planner)
        export_parity(args, layout, shape, quantized[best], sets, reads)
    (args.out / "report.json").write_text(json.dumps(report, indent=1))
    print(json.dumps({n: s["best"] for n, s in report["sets"].items()}, indent=1))


def export_parity(args, layout, shape, layers, sets, reads_planner: int = 0) -> None:
    """Rows, M and F per slot, and the pick of the JAX integer forward: the Rust test's fixture.

    The rows are chosen so that the lexicographic path is exercised: every kind of row, among them
    ones where two candidates tie at the greatest M, the first rows of every set fill the rest.
    """
    layers = [(jnp.asarray(w), jnp.asarray(b)) for w, b in layers]
    pool = np.concatenate([rows[: args.parity_rows] for rows in sets.values()])
    m, f = model2.forward(model.INT, layers, jnp.asarray(pool), layout, shape, reads_planner)
    present, _, _ = decode(pool, layout)
    m, f = np.asarray(m), np.asarray(f)
    mm = np.where(present, m, IMIN)
    top = present & (mm == mm.max(axis=1, keepdims=True))
    tied = top.sum(axis=1) > 1
    chosen = list(np.where(tied)[0][: args.parity_rows // 2])
    chosen += [at for at in range(len(pool)) if at not in set(chosen)][: args.parity_rows - len(chosen)]
    chosen = np.asarray(sorted(chosen))
    rows = pool[chosen]
    first, _ = lexicographic(jnp.asarray(np.where(present[chosen], m[chosen], IMIN)), jnp.asarray(f[chosen]),
                             jnp.asarray(present[chosen]), IMIN)
    scores = np.stack([np.where(present[chosen], m[chosen], 0), np.where(present[chosen], f[chosen], 0)], axis=-1)
    rows.tofile(args.out / "parity-rows.bin")
    scores.astype("<i4").tofile(args.out / "parity-scores.bin")
    np.asarray(first).astype("<i4").tofile(args.out / "parity-picks.bin")
    print(f"parity fixture: {len(rows)} rows, {int((tied[chosen]).sum())} with a tie at the top M", flush=True)


if __name__ == "__main__":
    main()
