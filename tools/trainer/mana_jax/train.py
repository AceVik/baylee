"""Trains a population of mana nets at once and writes the best as `BMN1` files.

    python -m mana_jax.train --layout layout.json --train shards/a-hl2 shards/a-cmd4 \\
        --val gate=shards/test-gate --out runs/r1

One `vmap` carries every member through the same batches: the members differ
in learning rate, in the weight of the auxiliary targets, in whether they are
told the planner's own payment, and in their seed. With `--teacher-width` a
float net of that width is trained first and the members also learn its
distribution over the payments.

The target is a set: every payment on the front (dominated by none) is right,
so the loss is `-log` of the probability the net gives the front as a whole.
What each payment leaves payable, the exact option vector, is an auxiliary
target read off the candidates' hidden layer.

On a Colab TPU runtime: mount Drive, copy `Baylee/AI/mana/data` to local disk,
`pip install optax` (JAX is there), and run the line above from
`Baylee/AI/mana/trainer`. The rows live on the chip as bytes (2,456 a row), so
a million rows take 2.5 GB; raise `--population` and `--batch` until the chip is
busy.

Members are judged in the integer arithmetic of the weights file, on rows no
member trained on, by how often the payment they pick is a dominated one. The
first `--val` set picks the members that are written out; report the others.
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np
import optax

from . import model
from .checkpoint import Checkpoint
from .data import Layout, read_layout, read_shards

AUX_SCALARS = 5


def label_parts(rows: jax.Array, layout: Layout):
    """Present, front and dominated masks, and the auxiliary targets."""
    _, demands, _, candidates = model.split(rows.astype(jnp.int32), layout)
    labels = candidates[..., layout.classes :]
    flags = labels[..., 2]
    present = flags & layout.flag_present > 0
    front = present & (flags & layout.flag_front > 0)
    dominated = present & (flags & layout.flag_dominated > 0)
    bits = labels[..., 3] | (labels[..., 4] << 8)
    payable = (bits[..., None] >> jnp.arange(layout.demands)) & 1
    asked = (demands[..., 0] > 0)[:, None, :]
    scalars = jnp.stack(
        [
            labels[..., 5] / 4.0,
            labels[..., 6] / 4.0,
            labels[..., 7] / 8.0,
            (labels[..., 8] - 128) / 4.0,
            (labels[..., 9] - 128) / 1.0,
        ],
        axis=-1,
    )
    return present, front, dominated, payable.astype(jnp.float32), asked, scalars


def masked_logits(scores, present):
    return jnp.where(present, scores / model.LOGIT_SCALE, -1e9)


def loss_of(ops, layout: Layout, shape: model.Shape):
    """The loss of one member on one batch."""

    def loss(params, hyper, rows, teacher_logits):
        scores, hidden = model.forward(ops, params["net"], rows, layout, shape, hyper["planner"])
        present, front, _, payable, asked, scalars = label_parts(rows, layout)
        logits = masked_logits(scores, present)
        every = jax.nn.logsumexp(logits, axis=-1)
        right = jax.nn.logsumexp(jnp.where(front, logits, -1e9), axis=-1)
        # A row whose front was cut away says nothing.
        main = jnp.where(front.any(axis=-1), every - right, 0.0).mean()

        weights, bias = params["aux"]
        out = (hidden / 32.0) @ weights.T + bias
        seen = present[..., None] & asked
        bits = optax.sigmoid_binary_cross_entropy(out[..., : layout.demands], payable)
        bits = (bits * seen).sum() / jnp.maximum(seen.sum(), 1)
        rest = ((out[..., layout.demands :] - scalars) ** 2 * present[..., None]).sum()
        rest = rest / jnp.maximum(present.sum(), 1) / AUX_SCALARS

        log_own = jax.nn.log_softmax(logits, axis=-1)
        soft = jax.nn.softmax(teacher_logits, axis=-1)
        distill = -(jnp.where(present, soft * log_own, 0.0)).sum(axis=-1).mean()
        return main + hyper["aux"] * (bits + rest) + hyper["distill"] * distill, main

    return loss


def new_member(key, shape: model.Shape, layout: Layout):
    net_key, aux_key = jax.random.split(key)
    aux = jax.random.normal(aux_key, (layout.demands + AUX_SCALARS, shape.width)) * 0.05
    return {
        "net": model.init(net_key, shape, layout),
        "aux": (aux, jnp.zeros(layout.demands + AUX_SCALARS)),
    }


def train(ops, layout, shape, members, hypers, data, args, teacher=None, checkpoint=None, loss_fn=None):
    """`args.steps` steps of every member, to a whole stretch of `args.log_every`.

    With a `checkpoint` the run goes on from the steps it holds and writes itself
    back at stretch boundaries.

    `loss_fn` replaces the v1 loss (the oracle heads). With `args.host_data` the rows stay
    in host memory as a numpy array and every stretch is given its batches, drawn from
    `(seed, first step)`; otherwise they live on the device and are drawn inside it."""
    loss = loss_fn or loss_of(ops, layout, shape)
    host = getattr(args, "host_data", False)
    optimizer = optax.chain(optax.clip_by_global_norm(1.0), optax.scale_by_adam())
    states = jax.vmap(optimizer.init)(members)
    count = jax.tree.leaves(hypers)[0].shape[0]

    def one(params, state, hyper, rows, teacher_logits, progress):
        (_, main), grads = jax.value_and_grad(loss, has_aux=True)(
            params, hyper, rows, teacher_logits
        )
        updates, state = optimizer.update(grads, state)
        rate = hyper["rate"] * 0.5 * (1.0 + jnp.cos(jnp.pi * progress))
        params = jax.tree.map(lambda p, u: p - rate * u, params, updates)
        return params, state, main

    def step(members, states, rows, progress):
        if teacher is None:
            teacher_logits = jnp.zeros((args.batch, layout.candidates))
        else:
            present = label_parts(rows, layout)[0]
            scores, _ = model.forward(model.FLOAT, teacher["net"], rows, layout, args.teacher, 1)
            teacher_logits = masked_logits(scores, present)
        return jax.vmap(one, in_axes=(0, 0, 0, None, None, None))(
            members, states, hypers, rows, teacher_logits, progress
        )

    # A whole stretch of steps is one call, so the chip is not left waiting
    # for the host between steps. The rows are an argument, not a closure: a
    # captured array is baked into the program as a constant, and 1.4 M rows
    # (3.5 GB) crashed XLA's lowering on 11 Dec.
    @jax.jit
    def stretch(members, states, key, first, data):
        def body(carry, at):
            members, states, key = carry
            key, own = jax.random.split(key)
            rows = data[jax.random.randint(own, (args.batch,), 0, data.shape[0])]
            members, states, main = step(members, states, rows, (first + at) / args.steps)
            return (members, states, key), main

        carry, mains = jax.lax.scan(body, (members, states, key), jnp.arange(args.log_every))
        return *carry, mains[-1]

    @jax.jit
    def stretch_of_batches(members, states, key, first, batches):
        def body(carry, at_rows):
            members, states = carry
            at, rows = at_rows
            members, states, main = step(members, states, rows, (first + at) / args.steps)
            return (members, states), main

        carry, mains = jax.lax.scan(
            body, (members, states), (jnp.arange(args.log_every), batches)
        )
        return *carry, key, mains[-1]

    key = jax.random.key(args.seed + 1)
    done = 0
    if checkpoint is not None:
        loaded = checkpoint.load((members, states, jax.random.key_data(key)))
        if loaded is not None:
            (members, states, data_of_key), done = loaded
            key = jax.random.wrap_key_data(data_of_key)
            print(f"resumed at step {done}", flush=True)
    began = time.time()
    for first in range(done, args.steps, args.log_every):
        if host:
            own = np.random.default_rng([args.seed, first])
            batches = data[own.integers(0, len(data), (args.log_every, args.batch))]
            members, states, key, main = stretch_of_batches(members, states, key, first, batches)
        else:
            members, states, key, main = stretch(members, states, key, first, data)
        main = np.asarray(main)
        if checkpoint is not None:
            checkpoint.save(
                (members, states, jax.random.key_data(key)),
                first + args.log_every,
                force=first + args.log_every >= args.steps,
            )
        print(
            f"step {first + args.log_every} · {count} members · loss best {main.min():.4f} "
            f"median {np.median(main):.4f} · {time.time() - began:.0f} s",
            flush=True,
        )
    return members


def judge(layout, shape, quantized, planner, sets, chunk):
    """Per member and set: how often the pick is dominated, in integers."""

    @jax.jit
    def picks(quantized, planner, rows):
        def one(layers, reads):
            scores, _ = model.forward(model.INT, layers, rows, layout, shape, reads)
            present, _, dominated, *_ = label_parts(rows, layout)
            pick = jnp.argmax(jnp.where(present, scores, jnp.iinfo(jnp.int32).min), axis=-1)
            return jnp.take_along_axis(dominated, pick[:, None], axis=-1)[:, 0]

        return jax.vmap(one)(quantized, planner)

    out = {}
    for name, rows in sets.items():
        flags = rows[:, layout.offsets[2] :].reshape(-1, layout.candidates, layout.candidate_bytes)
        labels = flags[..., layout.classes :].astype(np.int64)
        flags = labels[..., 2]
        present = flags & layout.flag_present > 0
        dominated = present & (flags & layout.flag_dominated > 0)
        open_rows = dominated.any(axis=1)
        planner_pick = (dominated & (flags & layout.flag_planner > 0)).any(axis=1)
        # The plain rule: fewest priced taps, then fewest taps, the first of equals.
        price = np.where(present, labels[..., 0] * 256 + labels[..., 1], 1 << 30)
        cheapest = np.take_along_axis(dominated, price.argmin(axis=1)[:, None], axis=1)[:, 0]
        wrong = np.concatenate(
            [
                np.asarray(picks(quantized, planner, jnp.asarray(rows[at : at + chunk])))
                for at in range(0, len(rows), chunk)
            ],
            axis=1,
        )
        asked = max(int(open_rows.sum()), 1)
        out[name] = {
            "rows": int(len(rows)),
            "rows_with_a_dominated_payment": int(open_rows.sum()),
            "planner_dominated": float(planner_pick.sum() / asked),
            "cheapest_dominated": float(cheapest.sum() / asked),
            "uniform_dominated": float(
                (dominated.sum(axis=1) / np.maximum(present.sum(axis=1), 1))[open_rows].mean()
            )
            if open_rows.any()
            else 0.0,
            "members_dominated": (wrong.sum(axis=1) / asked).tolist(),
        }
    return out


def run_oracle(args, layout, shape, train_rows, sets, walk_sets=None) -> None:
    """P1: the option fields as inputs, heads M and F (`mana_jax.oracle`). Writes `report.json`."""
    from . import oracle

    data = train_rows if args.host_data else jnp.asarray(train_rows)
    count = args.population
    rng = np.random.default_rng(args.seed)
    heads = {"M": [0] * count, "F": [1] * count, "MF": [0] * count, "both": [at % 2 for at in range(count)]}[args.head]
    hypers = {
        "rate": jnp.asarray(10 ** rng.uniform(-3.5, -2.3, count), jnp.float32),
        "head": jnp.asarray(heads, jnp.int32),
    }
    members = jax.vmap(lambda own: oracle.new_member(own, shape, layout))(
        jax.random.split(jax.random.key(args.seed), count)
    )
    members = train(model.FLOAT, layout, shape, members, hypers, data, args,
                    loss_fn=oracle.loss_of(layout, shape, args.head))
    scores = oracle.judge_scores(layout, shape, members, hypers["head"], sets, 2048)
    if args.head == "MF":
        run_mf(args, layout, shape, members, sets, walk_sets, scores, train_rows)
        return
    report = {
        "shape": {"width": shape.width, "rounds": shape.rounds}, "steps": args.steps,
        "batch": args.batch, "training_rows": int(len(train_rows)), "heads": args.head,
        "devices": [str(device) for device in jax.devices()],
        "hypers": {name: np.asarray(value).tolist() for name, value in hypers.items()},
        "members": {}, "chosen": {},
    }
    for name, rows in sets.items():
        present, dominated, *_ = oracle.decode(rows, layout)
        asked = max(int(dominated.any(axis=1).sum()), 1)
        worst = np.stack([oracle.picks(scores[name][at], present, dominated)[1] & dominated.any(axis=1)
                          for at in range(count)])
        first = np.stack([oracle.picks(scores[name][at], present, dominated)[0] & dominated.any(axis=1)
                          for at in range(count)])
        report["members"][name] = {"open": asked, "worst_tie": (worst.sum(1) / asked).tolist(),
                                   "first_index": (first.sum(1) / asked).tolist()}
    for head, number in oracle.HEADS.items():
        of = [at for at in range(count) if heads[at] == number]
        if not of:
            continue
        # The member is chosen by its mean over the held-out sets (they are all the gate has),
        # so the best is optimistic; the median over `of` is reported next to it.
        mean = lambda at: np.mean([report["members"][n]["worst_tie"][at] for n in sets])
        best = min(of, key=mean)
        report["chosen"][head] = {
            "member": best,
            "median_over_members": {n: float(np.median([report["members"][n]["worst_tie"][at] for at in of])) for n in sets},
            "sets": {n: oracle.error_parts(sets[n] if walk_sets is None else walk_sets[n], scores[n][best], layout)
                     for n in sets},
        }
        if walk_sets is not None:
            # `error_parts` reads the walk's fields; the static ones are the inputs.
            report["chosen"][head]["static_fields_errors_by_part"] = {
                n: oracle.error_parts(sets[n], scores[n][best], layout)["by_part"] for n in sets}
    if walk_sets is not None:
        report["static_only_baseline"] = {n: oracle.static_baseline(sets[n], walk_sets[n], layout) for n in sets}
    (args.out / "report.json").write_text(json.dumps(report, indent=1))
    print(json.dumps({head: {n: s["rate"] for n, s in c["sets"].items()} for head, c in report["chosen"].items()}, indent=1))


def run_mf(args, layout, shape, members, sets, walk_sets, mono, train_rows) -> None:
    """Lexicographic M + F: reports M alone, F alone and the lexicographic pick (argmax F among the exact top-M candidates), per set and member."""
    from . import oracle

    count = args.population
    free = oracle.judge_scores(layout, shape, members, jnp.ones(count, jnp.int32), sets, 2048)
    report = {"steps": args.steps, "training_rows": int(len(train_rows)), "chosen": {}, "members": {}}
    variants = {
        "M": lambda n, at: mono[n][at],
        "F": lambda n, at: free[n][at],
        "MF": lambda n, at: oracle.lexicographic(mono[n][at], free[n][at], oracle.decode(sets[n], layout)[0]),
    }
    for variant, scores_of_member in variants.items():
        rates = {}
        for n, rows in sets.items():
            present, dominated, *_ = oracle.decode(rows, layout)
            open_rows = dominated.any(axis=1)
            asked = max(int(open_rows.sum()), 1)
            rates[n] = [float((oracle.picks(scores_of_member(n, at), present, dominated)[1] & open_rows).sum() / asked)
                        for at in range(count)]
        best = min(range(count), key=lambda at: np.mean([rates[n][at] for n in sets]))
        walk = lambda n: sets[n] if walk_sets is None else walk_sets[n]
        report["chosen"][variant] = {
            "member": best,
            "median_over_members": {n: float(np.median(rates[n])) for n in sets},
            "sets": {n: oracle.error_parts(walk(n), scores_of_member(n, best), layout) for n in sets},
            "uniform_among_ties": {n: oracle.tie_baseline(scores_of_member(n, best), sets[n], layout) for n in sets},
        }
    if walk_sets is not None:
        report["static_only_baseline"] = {n: oracle.static_baseline(sets[n], walk_sets[n], layout) for n in sets}
    (args.out / "report.json").write_text(json.dumps(report, indent=1))
    print(json.dumps({v: {n: s["rate"] for n, s in c["sets"].items()} for v, c in report["chosen"].items()}, indent=1))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--layout", type=Path, required=True)
    parser.add_argument("--train", type=Path, nargs="+", required=True)
    parser.add_argument("--val", nargs="+", required=True, help="name=directory")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--width", type=int, default=64)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--population", type=int, default=16)
    parser.add_argument("--steps", type=int, default=20_000)
    parser.add_argument("--batch", type=int, default=1024)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--teacher-width", type=int, default=0)
    parser.add_argument("--teacher-rounds", type=int, default=3)
    parser.add_argument("--teacher-steps", type=int, default=0)
    parser.add_argument("--log-every", type=int, default=500)
    parser.add_argument("--parity-rows", type=int, default=256)
    parser.add_argument(
        "--checkpoint-dir",
        type=Path,
        help="state is written here at stretch boundaries and resumed from it",
    )
    parser.add_argument("--checkpoint-seconds", type=float, default=600.0)
    parser.add_argument("--oracle-inputs", action="store_true",
                        help="P1: the option fields of a candidate are inputs (heads M and F)")
    parser.add_argument("--head", choices=["M", "F", "both", "MF"], default="both",
                        help="with --oracle-inputs: the monotone head, the free one, or both side by side")
    parser.add_argument("--paired", action="store_true",
                        help="P2b: every --train/--val directory holds S/ (static option fields) and W/ "
                             "(walk) shards of the same rows; inputs are S, labels are W")
    parser.add_argument("--host-data", action="store_true",
                        help="keep the rows in host memory and send each stretch its batches")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=args.checkpoint_dir is not None)

    layout = read_layout(args.layout)
    shape = model.Shape(args.width, args.rounds)
    walk_sets = None
    if args.paired:
        from . import oracle

        def paired(directory):
            return oracle.combine(read_shards([directory / "S"], layout), read_shards([directory / "W"], layout), layout)

        train_rows = np.concatenate([paired(directory) for directory in args.train])
        sets, walk_sets = {}, {}
        for named in args.val:
            name, _, directory = named.partition("=")
            sets[name] = paired(Path(directory))
            walk_sets[name] = read_shards([Path(directory) / "W"], layout)
    else:
        train_rows = read_shards(args.train, layout)
        sets = {}
        for named in args.val:
            name, _, directory = named.partition("=")
            sets[name] = read_shards([Path(directory)], layout)
    print(
        f"{len(train_rows)} training rows · "
        + " · ".join(f"{name} {len(rows)}" for name, rows in sets.items())
        + f" · {jax.devices()}",
        flush=True,
    )
    if args.oracle_inputs:
        return run_oracle(args, layout, shape, train_rows, sets, walk_sets)
    data = train_rows if args.host_data else jnp.asarray(train_rows)
    key = jax.random.key(args.seed)
    # What a checkpoint must agree with; the schedule and the batches follow from it.
    fingerprint = json.dumps(
        {name: str(value) for name, value in sorted(vars(args).items())
         if name not in ("out", "checkpoint_dir", "checkpoint_seconds", "parity_rows", "layout", "train", "val")}
        | {"rows": len(train_rows)}
    )

    def checkpoint_of(name):
        if args.checkpoint_dir is None:
            return None
        return Checkpoint(args.checkpoint_dir, name, fingerprint, args.checkpoint_seconds)

    teacher = None
    if args.teacher_width:
        args.teacher = model.Shape(args.teacher_width, args.teacher_rounds)
        key, own = jax.random.split(key)
        one = jax.tree.map(lambda leaf: leaf[None], new_member(own, args.teacher, layout))
        hyper = {name: jnp.asarray([value]) for name, value in
                 {"rate": 1e-3, "aux": 0.3, "distill": 0.0, "planner": 1}.items()}
        steps, args.steps = args.steps, args.teacher_steps or args.steps
        one = train(model.FLOAT, layout, args.teacher, one, hyper, data, args,
                    checkpoint=checkpoint_of("teacher"))
        args.steps = steps
        teacher = jax.tree.map(lambda leaf: leaf[0], one)

    count = args.population
    rng = np.random.default_rng(args.seed)
    hypers = {
        "rate": jnp.asarray(10 ** rng.uniform(-3.5, -2.3, count), jnp.float32),
        "aux": jnp.asarray(rng.choice([0.0, 0.3, 1.0], count), jnp.float32),
        "distill": jnp.asarray(
            rng.choice([0.0, 0.5], count) if teacher is not None else np.zeros(count), jnp.float32
        ),
        "planner": jnp.asarray(np.arange(count) % 2, jnp.int32),
    }
    members = jax.vmap(lambda own: new_member(own, shape, layout))(jax.random.split(key, count))
    members = train(model.STE, layout, shape, members, hypers, data, args, teacher,
                    checkpoint=checkpoint_of("students"))

    # In integers from here on: what the weights file holds.
    nets = [jax.tree.map(lambda leaf, at=at: np.asarray(leaf[at]), members["net"])
            for at in range(count)]
    quantized = [model.quantize(net, shape) for net in nets]
    stacked = jax.tree.map(lambda *leaves: jnp.stack(leaves), *quantized)
    judged = judge(layout, shape, stacked, hypers["planner"], sets, 4096)
    first = next(iter(sets))
    report = {
        "shape": {"width": shape.width, "rounds": shape.rounds},
        "steps": args.steps,
        "batch": args.batch,
        "training_rows": int(len(train_rows)),
        "devices": [str(device) for device in jax.devices()],
        "hypers": {name: np.asarray(value).tolist() for name, value in hypers.items()},
        "sets": judged,
        "exported": {},
    }
    for reads in (0, 1):
        of = [at for at in range(count) if int(hypers["planner"][at]) == reads]
        if not of:
            continue
        best = min(of, key=lambda at: judged[first]["members_dominated"][at])
        name = "mana-net-planner.bmn" if reads else "mana-net.bmn"
        model.write_bmn(args.out / name, quantized[best], shape, reads_planner=bool(reads))
        rows = sets[first][: args.parity_rows]
        layers = [(jnp.asarray(w), jnp.asarray(b)) for w, b in quantized[best]]
        scores, _ = model.forward(model.INT, layers, jnp.asarray(rows), layout, shape, reads)
        rows.tofile(args.out / f"{name}.parity-rows.bin")
        np.asarray(scores).astype("<i4").tofile(args.out / f"{name}.parity-scores.bin")
        report["exported"][name] = {
            "member": best,
            "dominated": {set_name: judged[set_name]["members_dominated"][best] for set_name in sets},
        }
    (args.out / "report.json").write_text(json.dumps(report, indent=1))
    print(json.dumps({"exported": report["exported"]}, indent=1))


if __name__ == "__main__":
    main()
