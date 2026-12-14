"""The version 2 net (`BMN2`), twice: in the integers `baylee-mana-net` computes, and in floats to train.

`forward(INT, ...)` is the reference: `int32` sums, arithmetic shifts, clamps, bit for bit
what `baylee_mana_net::net2::Net::scores` does (the module comment of `net2.rs` is the
definition). `forward(STE, ...)` has the same values in floats with gradients through the
rounding; `forward(FLOAT, ...)` leaves the rounding out (the float judge).

Two scores for every payment, both over the same encoder:

* **M**, monotone: `sum (a_s + 1) pay_s + sum (half(p_a + p_b) + 1) pair_ab + sum (g_k + 1) x_k`
  over the *static* fields, each weight an activation of the situation alone. Every weight is
  at least one and nothing is shifted after the sum, so a candidate whose static vector
  dominates another's scores strictly more. Used-per-class is not an input of M.
* **F**, free: a hidden layer over the candidate path (used per class) and the static fields.

The pick is lexicographic: the greatest M exactly, then the greatest F, the first of equals.
"""

from __future__ import annotations

import jax
import jax.numpy as jnp
import numpy as np

from . import model
from .data2 import Layout
from .model import FLOAT, INT, STE, Shape  # noqa: F401  (re-exported for callers)

PAIR_CARDS = 8
M_FIELDS = 6
SCALARS_IN_HIDDEN = 3  # taps, priced, planner
# pay bits (slots 1..15), pair bits, creatures, power, life, permanents
def f_fields(layout: Layout) -> int:
    return (layout.demands - 1) + layout.pairs + 4


def layer_shifts(shape: Shape) -> list[int]:
    """The shift of every layer, in the weights file's order."""
    # embed x3, rounds, candidate, F hidden, F score, M demand weights, M board weights
    return [model.EMBED_SHIFT] * 3 + [model.WIDE_SHIFT] * (2 * shape.rounds) + [model.WIDE_SHIFT] * 5


def layer_sizes(shape: Shape, layout: Layout) -> list[tuple[int, int]]:
    """`(rows, cols)` of every layer, in the weights file's order."""
    d = shape.width
    return (
        [(d, layout.class_features), (d, layout.demand_features), (d, layout.context)]
        + [(d, 3 * d)] * (2 * shape.rounds)
        + [(d, 4 * d + SCALARS_IN_HIDDEN), (d, d + f_fields(layout)), (1, d), (2, 3 * d), (M_FIELDS, 2 * d)]
    )


def init(key: jax.Array, shape: Shape, layout: Layout) -> list[tuple[jax.Array, jax.Array]]:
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


def quantize(layers, shape: Shape) -> list[tuple[np.ndarray, np.ndarray]]:
    """The integers a weights file holds: `(i8 weights, i32 biases)` per layer."""
    out = []
    for (weights, bias), shift in zip(layers, layer_shifts(shape), strict=True):
        scale = float(1 << shift)
        out.append(
            (
                np.clip(np.rint(np.asarray(weights) * scale), -127, 127).astype(np.int8),
                np.rint(np.asarray(bias) * scale).astype(np.int32),
            )
        )
    return out


def _half(ops, value):
    """`(value + 1) >> 1`: the average of two activations, rounded half up."""
    if ops is INT:
        return jnp.right_shift(value + 1, 1)
    soft = value / 2.0
    if ops is FLOAT:
        return soft
    return soft + jax.lax.stop_gradient(jnp.floor((value + 1.0) / 2.0) - soft)


def _pair_slots(pairs: int) -> tuple[np.ndarray, np.ndarray]:
    """The cards `(a, b)`, `a < b`, of each pair bit, in `pair_index` order."""
    ia, ib = [], []
    for a in range(PAIR_CARDS):
        for b in range(a + 1, PAIR_CARDS):
            ia.append(a)
            ib.append(b)
    assert len(ia) == pairs
    return np.asarray(ia), np.asarray(ib)


def candidate_fields(candidates, layout: Layout):
    """The static fields of every candidate, as ints: pay bits, pair bits, board fields."""
    pay = candidates[..., layout.col("pay")] | (candidates[..., layout.col("pay") + 1] << 8)
    pair = (
        candidates[..., layout.col("pair")]
        | (candidates[..., layout.col("pair") + 1] << 8)
        | (candidates[..., layout.col("pair") + 2] << 16)
        | (candidates[..., layout.col("pair") + 3] << 24)
    )
    pay_bits = (pay[..., None] >> jnp.arange(1, layout.demands)) & 1
    pair_bits = (pair[..., None] >> jnp.arange(layout.pairs)) & 1
    creatures = candidates[..., layout.col("creatures")]
    power = candidates[..., layout.col("power")]
    life = candidates[..., layout.col("life+128")] - 128
    permanents = candidates[..., layout.col("permanents+128")] - 128
    taps = candidates[..., layout.col("taps")]
    priced = candidates[..., layout.col("priced")]
    board = jnp.stack([creatures, power, life, permanents, -taps, -priced], axis=-1)
    return pay_bits, pair_bits, board


def forward(ops, layers, rows: jax.Array, layout: Layout, shape: Shape, reads_planner):
    """`(M, F)`, each `(batch, candidates)`. With `INT` both are the `int32` of the Rust net.

    Otherwise they are in activation steps for F (as `model.forward`) and in the integer units of the sum for M.
    """
    classes, demands, context, candidates = model.split(rows.astype(jnp.int32), layout)
    shifts = layer_shifts(shape)
    d = shape.width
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
    free_in = jnp.concatenate(
        [
            hidden,
            (pay_bits * layout.bit_scale).astype(ops.dtype),
            (pair_bits * layout.bit_scale).astype(ops.dtype),
            scaled(candidates[..., layout.col("creatures")], cs[3])[..., None],
            scaled(candidates[..., layout.col("power")], cs[4])[..., None],
            signed_scaled(board[..., 2], cs[5])[..., None],
            signed_scaled(board[..., 3], cs[6])[..., None],
        ],
        axis=-1,
    )
    free_hidden = dense(base + 1, free_in)
    f = ops.score(ops.sums(layers[base + 2], shifts[base + 2], free_hidden), shifts[base + 2])[..., 0]

    # M: the weights come from the situation alone.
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
    ia, ib = _pair_slots(layout.pairs)
    pair_weight = _half(ops, weights[:, ia + 1, 1] + weights[:, ib + 1, 1]) + 1
    board_weight = dense(base + 4, jnp.concatenate([pool, ctx], axis=-1)) + 1
    m = (
        jnp.einsum("bks,bs->bk", pay_bits.astype(ops.dtype), pay_weight)
        + jnp.einsum("bkp,bp->bk", pair_bits.astype(ops.dtype), pair_weight)
        + jnp.einsum("bkf,bf->bk", board.astype(ops.dtype), board_weight)
    )
    return m, f


def write_bmn2(path, quantized, shape: Shape, *, reads_planner: bool) -> None:
    """A `BMN2` weights file (`baylee_mana_net::net2::Net::from_bytes`)."""
    out = bytearray(b"BMN2")
    out += np.asarray([1, shape.width, shape.rounds, int(reads_planner)], "<u4").tobytes()
    for (weights, bias), shift in zip(quantized, layer_shifts(shape), strict=True):
        out += np.asarray([weights.shape[0], weights.shape[1], shift], "<u4").tobytes()
        out += weights.astype(np.int8).tobytes()
        out += bias.astype("<i4").tobytes()
    with open(path, "wb") as file:
        file.write(out)
