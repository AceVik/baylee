"""The version 3 net (`BMN3`), twice: in the integers `baylee_mana_net::net3` computes, and in floats to train.

`forward(INT, ...)` is the reference (the module comment of `net3.rs` is the definition); the
`STE` and `FLOAT` forms are as in `model2`. What differs from v2:

* the class token has 25 inputs (the v2 24 and the amount after the resolution) and the context
  28 (the v2 24, the format byte among them, and a one-hot of where the spell is cast from);
* the pay bits are the static ones **after** the resolution (`data3.convert` puts them in the
  v2 column);
* head **M** weighs eight board fields instead of six: `creatures, power, life, permanents, left,
  -priced, riders, future`. Mana left replaces `-taps`; riders and mana later join. Every weight
  is at least one and every field is "more is better", so a candidate that dominates another in
  these fields and the pay and pair bits scores strictly more (`test_model3`);
* head **F** reads three more scalars (left, riders, future) beside the v2 four.

`left`, `riders` and `future` are read from the layout's `in_*` columns, which name the serve or
the census inputs (`data3`).
"""

from __future__ import annotations

import jax
import jax.numpy as jnp
import numpy as np

from . import model, model2
from .data3 import Layout3
from .model import FLOAT, INT, STE, Shape  # noqa: F401  (re-exported for callers)

M_FIELDS = 8
F_SCALARS = 7  # creatures, power, life, permanents, left, riders, future
VERSION = 3


def f_fields(layout: Layout3) -> int:
    return (layout.demands - 1) + layout.pairs + F_SCALARS


layer_shifts = model2.layer_shifts


def layer_sizes(shape: Shape, layout: Layout3) -> list[tuple[int, int]]:
    """`(rows, cols)` of every layer, in the weights file's order."""
    d = shape.width
    return (
        [(d, layout.class_features), (d, layout.demand_features), (d, layout.context)]
        + [(d, 3 * d)] * (2 * shape.rounds)
        + [(d, 4 * d + model2.SCALARS_IN_HIDDEN), (d, d + f_fields(layout)), (1, d), (2, 3 * d), (M_FIELDS, 2 * d)]
    )


def init(key: jax.Array, shape: Shape, layout: Layout3) -> list[tuple[jax.Array, jax.Array]]:
    """Fresh float weights: one `(W, b)` per layer."""
    sizes = layer_sizes(shape, layout)
    layers = []
    for at, (rows, cols) in enumerate(sizes):
        key, own = jax.random.split(key)
        weights = jax.random.normal(own, (rows, cols)) * jnp.sqrt(2.0 / cols)
        score_layer = at == len(sizes) - 3
        bias = jnp.zeros(rows) if score_layer else jnp.full(rows, 4.0)
        layers.append((weights, bias))
    return layers


quantize = model2.quantize


def candidate_fields(candidates, layout: Layout3):
    """Pay bits, pair bits and the eight board fields of every candidate, as ints."""
    pay_bits, pair_bits, board2 = model2.candidate_fields(candidates, layout)
    left = candidates[..., layout.col("in_left")]
    riders = candidates[..., layout.col("in_riders")]
    future = candidates[..., layout.col("in_future")]
    creatures, power, life, permanents, _, nprice = (board2[..., i] for i in range(6))
    board = jnp.stack([creatures, power, life, permanents, left, nprice, riders, future], axis=-1)
    return pay_bits, pair_bits, board


def forward(ops, layers, rows: jax.Array, layout: Layout3, shape: Shape, reads_planner):
    """`(M, F)`, each `(batch, candidates)`. With `INT` both are the `int32` of the Rust net."""
    classes, demands, context, candidates = model.split(rows.astype(jnp.int32), layout)
    shifts = layer_shifts(shape)
    seen = model.encode(ops, layers, classes, demands, context, layout, shape)
    members, class_mask, c, tokens_d, ctx, pool = (
        seen.members, seen.class_mask, seen.c, seen.d, seen.ctx, seen.demand_pool
    )
    base = 3 + 2 * shape.rounds

    def scaled(values, scale):
        return jnp.minimum(values * jnp.asarray(scale, jnp.int32), 127).astype(ops.dtype)

    def signed_scaled(values, scale):
        return jnp.clip(values * scale, -127, 127).astype(ops.dtype)

    def dense(at, x):
        return ops.clamp(ops.sums(layers[at], shifts[at], x), shifts[at])

    used = candidates[..., : layout.classes]
    left = jnp.maximum(members[:, None, :] - used, 0)
    tokens = c * class_mask
    tapped = ops.clamp(jnp.einsum("bkc,bcd->bkd", used.astype(ops.dtype), tokens), model.HALVES_SHIFT)
    untapped = ops.clamp(jnp.einsum("bkc,bcd->bkd", left.astype(ops.dtype), tokens), model.HALVES_SHIFT)
    flags = candidates[..., layout.col("flags")]
    planner = ((flags & layout.flag_planner) > 0).astype(jnp.int32) * reads_planner
    cs = layout.candidate_scale
    taps_in = scaled(candidates[..., layout.col("taps")], cs[0])
    priced_in = scaled(candidates[..., layout.col("priced")], cs[1])
    planner_in = scaled(planner, cs[2])
    wide = jnp.concatenate(
        [
            tapped,
            untapped,
            jnp.broadcast_to(pool[:, None, :], tapped.shape),
            jnp.broadcast_to(ctx[:, None, :], tapped.shape),
            jnp.stack([taps_in, priced_in, planner_in], axis=-1),
        ],
        axis=-1,
    )
    hidden = dense(base, wide)

    pay_bits, pair_bits, board = candidate_fields(candidates, layout)
    ls, rs, fs = layout.input_scale
    free_in = jnp.concatenate(
        [
            hidden,
            (pay_bits * layout.bit_scale).astype(ops.dtype),
            (pair_bits * layout.bit_scale).astype(ops.dtype),
            scaled(candidates[..., layout.col("creatures")], cs[3])[..., None],
            scaled(candidates[..., layout.col("power")], cs[4])[..., None],
            signed_scaled(board[..., 2], cs[5])[..., None],
            signed_scaled(board[..., 3], cs[6])[..., None],
            scaled(board[..., 4], ls)[..., None],
            scaled(board[..., 6], rs)[..., None],
            scaled(board[..., 7], fs)[..., None],
        ],
        axis=-1,
    )
    free_hidden = dense(base + 1, free_in)
    f = ops.score(ops.sums(layers[base + 2], shifts[base + 2], free_hidden), shifts[base + 2])[..., 0]

    beside = jnp.concatenate(
        [
            tokens_d,
            jnp.broadcast_to(pool[:, None, :], tokens_d.shape),
            jnp.broadcast_to(ctx[:, None, :], tokens_d.shape),
        ],
        axis=-1,
    )
    weights = dense(base + 3, beside)  # (batch, demands, 2)
    present = (demands[..., 0] > 0)[..., None].astype(ops.dtype)
    weights = weights * present
    pay_weight = weights[:, 1:, 0] + 1
    ia, ib = model2._pair_slots(layout.pairs)
    pair_weight = model2._half(ops, weights[:, ia + 1, 1] + weights[:, ib + 1, 1]) + 1
    board_weight = dense(base + 4, jnp.concatenate([pool, ctx], axis=-1)) + 1
    m = (
        jnp.einsum("bks,bs->bk", pay_bits.astype(ops.dtype), pay_weight)
        + jnp.einsum("bkp,bp->bk", pair_bits.astype(ops.dtype), pair_weight)
        + jnp.einsum("bkf,bf->bk", board.astype(ops.dtype), board_weight)
    )
    return m, f


def write_bmn3(path, quantized, shape: Shape, *, reads_planner: bool, census_inputs: bool) -> None:
    """A `BMN3` weights file (`baylee_mana_net::net3::Net::from_bytes`)."""
    out = bytearray(b"BMN3")
    flags = int(reads_planner) | (int(census_inputs) << 1)
    out += np.asarray([VERSION, shape.width, shape.rounds, flags], "<u4").tobytes()
    for (weights, bias), shift in zip(quantized, layer_shifts(shape), strict=True):
        out += np.asarray([weights.shape[0], weights.shape[1], shift], "<u4").tobytes()
        out += weights.astype(np.int8).tobytes()
        out += bias.astype("<i4").tobytes()
    with open(path, "wb") as file:
        file.write(out)
