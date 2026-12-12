"""P1 of Mana v2: the option vector, already in a v1 row, as an input.

A v1 candidate carries, as labels, what its payment leaves payable (a bit per
demand), the sum of payable pairs, creatures kept, power kept, the life and
permanents deltas, taps and priced taps. Here they are inputs, to two heads
that share the situation encoder:

* **M (monotone)**: `score = sum_i w_i * x_i` over those fields (taps and priced
  negated, so that more is better in every field), with
  `w_i = softplus(g(situation, demand_i)) + EPS`. The weights read the situation
  only; there is no per-candidate term, and the candidate's used-per-class
  stays out. A candidate that is at least as good in every field and better in
  one therefore scores strictly higher: `monotone_dominance_holds` in the tests.
* **F (free)**: a free score over the v1 candidate path (used per class) and the
  same fields.

Both are floats (this is a feasibility test, not a weights file), judged by how
often the pick is a dominated candidate; a tie that includes a dominated
candidate counts as an error.
"""

from __future__ import annotations

import jax
import jax.numpy as jnp
import numpy as np

from . import model
from .data import Layout

EPS = 1e-3
# pairs, creatures, power, life, permanents, -taps, -priced: divisors, for the optimiser only.
SCALAR_DIVISORS = (4.0, 4.0, 8.0, 4.0, 1.0, 8.0, 8.0)
SCALARS = len(SCALAR_DIVISORS)
FIELDS = ("pair", "creatures", "power", "life", "permanents", "taps", "priced")
HEADS = {"M": 0, "F": 1}


def option_fields(candidates, layout: Layout):
    """`(payable bit per demand, scalar fields)` of every candidate, from its label bytes.

    The scalars are in the order of `FIELDS`, signed so that larger is better.
    """
    labels = candidates[..., layout.classes :]
    bits = labels[..., 3] | (labels[..., 4] << 8)
    payable = ((bits[..., None] >> jnp.arange(layout.demands)) & 1).astype(jnp.float32)
    scalars = jnp.stack(
        [
            labels[..., 5],
            labels[..., 6],
            labels[..., 7],
            labels[..., 8] - 128,
            labels[..., 9] - 128,
            -labels[..., 1],
            -labels[..., 0],
        ],
        axis=-1,
    ).astype(jnp.float32)
    return payable, scalars / jnp.asarray(SCALAR_DIVISORS)


def _linear(key, rows, cols, scale):
    return jax.random.normal(key, (rows, cols)) * scale, jnp.zeros(rows)


def new_member(key, shape: model.Shape, layout: Layout):
    """Encoder weights (as v1) and the two heads' own."""
    d = shape.width
    keys = jax.random.split(key, 8)
    return {
        "net": model.init(keys[0], shape, layout),
        # g(situation, demand_i): demand token, demand pool, context -> one weight.
        "m_demand": (_linear(keys[1], d, 3 * d, jnp.sqrt(2.0 / (3 * d))), _linear(keys[2], 1, d, 0.01)),
        # g(situation) for the scalar fields.
        "m_scalar": (_linear(keys[3], d, 2 * d, jnp.sqrt(2.0 / (2 * d))), _linear(keys[4], SCALARS, d, 0.01)),
        # F: v1 candidate hidden layer and the fields -> width -> score.
        "f": (
            _linear(keys[5], d, d + layout.demands + SCALARS, jnp.sqrt(2.0 / (d + layout.demands + SCALARS))),
            _linear(keys[6], 1, d, 0.05),
        ),
    }


def _two(params, x):
    (w1, b1), (w2, b2) = params
    return jax.nn.relu(x @ w1.T + b1) @ w2.T + b2


def monotone_scores(params, seen, payable, scalars, asked):
    """Head M: `(batch, candidates)` scores, increasing in every field.

    `seen` is `model.Encoded` of the batch; `asked` masks the demand slots in use.
    """
    d, ctx, pool = seen.d, seen.ctx, seen.demand_pool
    beside = jnp.concatenate(
        [d, jnp.broadcast_to(pool[:, None], d.shape), jnp.broadcast_to(ctx[:, None], d.shape)], axis=-1
    )
    per_demand = jax.nn.softplus(_two(params["m_demand"], beside / 32.0)[..., 0]) + EPS
    per_scalar = jax.nn.softplus(_two(params["m_scalar"], jnp.concatenate([pool, ctx], -1) / 32.0)) + EPS
    bits = jnp.einsum("bkd,bd->bk", payable, per_demand * asked)
    return bits + jnp.einsum("bks,bs->bk", scalars, per_scalar)


def scores_of(params, rows, layout: Layout, shape: model.Shape, head):
    """Scores `(batch, candidates)` of one member; `head` is 0 (M) or 1 (F), per member."""
    classes, demands, context, candidates = model.split(rows.astype(jnp.int32), layout)
    seen = model.encode(model.FLOAT, params["net"], classes, demands, context, layout, shape)
    payable, scalars = option_fields(candidates, layout)
    asked = (demands[..., 0] > 0).astype(jnp.float32)
    if isinstance(head, int) and head == HEADS["F"]:
        return free_scores(params, rows, layout, shape, payable, scalars)
    mono = monotone_scores(params, seen, payable, scalars, asked)
    if isinstance(head, int):
        return mono
    free = free_scores(params, rows, layout, shape, payable, scalars)
    return jnp.where(head == HEADS["F"], free, mono)


def free_scores(params, rows, layout: Layout, shape: model.Shape, payable, scalars):
    """Head F: the v1 candidate path (used per class, taps, priced) and the fields."""
    _, hidden = model.forward(model.FLOAT, params["net"], rows, layout, shape, 0)
    return _two(params["f"], jnp.concatenate([hidden / 32.0, payable, scalars], -1))[..., 0]


def loss_of(layout: Layout, shape: model.Shape, heads: str):
    """`-log` of the probability the net gives the front as a whole, as in v1."""
    from .train import label_parts, masked_logits

    fixed = None if heads == "both" else HEADS[heads]

    def loss(params, hyper, rows, _teacher):
        head = hyper["head"] if fixed is None else fixed
        scores = scores_of(params, rows, layout, shape, head)
        present, front, *_ = label_parts(rows, layout)
        logits = jnp.where(present, scores, -1e9)
        every = jax.nn.logsumexp(logits, axis=-1)
        right = jax.nn.logsumexp(jnp.where(front, logits, -1e9), axis=-1)
        main = jnp.where(front.any(axis=-1), every - right, 0.0).mean()
        return main, main

    return loss


def judge_scores(layout: Layout, shape: model.Shape, members, heads, sets, chunk):
    """Per set, scores `(members, rows, candidates)` as float32 numpy."""

    @jax.jit
    def run(members, heads, rows):
        return jax.vmap(lambda m, h: scores_of(m, rows, layout, shape, h))(members, heads)

    return {
        name: np.concatenate(
            [np.asarray(run(members, heads, jnp.asarray(rows[at : at + chunk]))) for at in range(0, len(rows), chunk)],
            axis=1,
        )
        for name, rows in sets.items()
    }


def decode(rows: np.ndarray, layout: Layout):
    """Present, dominated and planner masks, the option vector and the demand tokens, in numpy."""
    cand = rows[:, layout.offsets[2] :].reshape(-1, layout.candidates, layout.candidate_bytes)
    lab = cand[..., layout.classes :].astype(np.int64)
    flags = lab[..., 2]
    present = (flags & layout.flag_present) > 0
    dominated = present & ((flags & layout.flag_dominated) > 0)
    planner = present & ((flags & layout.flag_planner) > 0)
    bits = lab[..., 3] | (lab[..., 4] << 8)
    payable = (bits[..., None] >> np.arange(layout.demands)) & 1
    scalars = np.stack(
        [lab[..., 5], lab[..., 6], lab[..., 7], lab[..., 8] - 128, lab[..., 9] - 128, -lab[..., 1], -lab[..., 0]],
        -1,
    )
    demands = rows[:, layout.offsets[0] : layout.offsets[1]].reshape(-1, layout.demands, layout.demand_features)
    return present, dominated, planner, payable, scalars, demands


def picks(scores: np.ndarray, present: np.ndarray, dominated: np.ndarray):
    """`(first, worst)`: the pick is dominated, with the first of equals or with any of them."""
    masked = np.where(present, scores.astype(np.float64), -np.inf)
    best = masked.max(axis=1, keepdims=True)
    tied = present & (masked == best)
    first = np.take_along_axis(dominated, masked.argmax(axis=1)[:, None], axis=1)[:, 0]
    worst = (tied & dominated).any(axis=1)
    return first, worst


def error_parts(rows: np.ndarray, scores: np.ndarray, layout: Layout) -> dict:
    """The errors of one net on one set, by the part the best dominator gains.

    Same reading as the r2 `ERRORS.md`: per error, the dominators of the pick are
    recomputed from the row's own fields and the one that gains the fewest parts
    is taken. Parts: card and ability (demands of that kind that become payable),
    then `FIELDS`. A pick with no dominator in the fields is `unreconstructible`.
    """
    present, dominated, _, payable, scalars, demands = decode(rows, layout)
    open_rows = dominated.any(axis=1)
    first, worst = picks(scores, present, dominated)
    masked = np.where(present, scores.astype(np.float64), -np.inf)
    best = masked.max(axis=1)
    wrong = worst & open_rows
    by_part: dict[str, int] = {}
    by_count: dict[int, list[int]] = {}
    ties = 0
    for at in range(len(rows)):
        count = int(present[at].sum())
        if open_rows[at]:
            by_count.setdefault(count, [0, 0])[1] += 1
        if not wrong[at]:
            continue
        by_count[count][0] += 1
        tied = np.where(present[at] & (masked[at] == best[at]) & dominated[at])[0]
        pick = int(tied[0])
        ties += int((present[at] & (masked[at] == best[at])).sum() > 1)
        vectors = np.concatenate([payable[at], scalars[at]], axis=-1)
        gains = []
        for other in np.where(present[at])[0]:
            if other == pick:
                continue
            if (vectors[other] >= vectors[pick]).all() and (vectors[other] > vectors[pick]).any():
                gain = payable[at, other] > payable[at, pick]
                parts = set()
                if (gain & (demands[at, :, 0] == 2)).any():
                    parts.add("card")
                if (gain & (demands[at, :, 0] == 3)).any():
                    parts.add("ability")
                parts |= {FIELDS[i] for i in range(SCALARS) if scalars[at, other, i] > scalars[at, pick, i]}
                gains.append(parts)
        key = "unreconstructible" if not gains else "+".join(sorted(min(gains, key=len)))
        by_part[key] = by_part.get(key, 0) + 1
    asked = max(int(open_rows.sum()), 1)
    return {
        "rows": int(len(rows)),
        "open": int(open_rows.sum()),
        "errors": int(wrong.sum()),
        "rate": float(wrong.sum() / asked),
        "errors_first_index": int((first & open_rows).sum()),
        "rate_first_index": float((first & open_rows).sum() / asked),
        "errors_with_a_tie": ties,
        "by_part": dict(sorted(by_part.items(), key=lambda kv: -kv[1])),
        "by_candidates": {str(k): v for k, v in sorted(by_count.items())},
    }
