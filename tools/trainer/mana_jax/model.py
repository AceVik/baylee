"""The net, twice: in the integers `baylee-mana-net` computes, and in floats to train.

`forward(INT, ...)` is the reference: `int32` sums, arithmetic shifts, clamps,
bit for bit what `baylee_mana_net::Net::scores` does (its module comment is the
definition). `forward(Ste(...), ...)` computes the same values in floats and
lets gradients through the rounding (straight-through), and `forward(FLOAT,
...)` leaves the rounding out altogether, for a teacher.

A layer's weights are floats in units of one activation step: `Wq = round(W ·
2^shift)` clipped into `i8`, `bq = round(b · 2^shift)`.
"""

from __future__ import annotations

from dataclasses import dataclass

import jax
import jax.numpy as jnp
import numpy as np

from .data import Layout

EMBED_SHIFT = 6
WIDE_SHIFT = 7
POOL_SHIFT = 3
HALVES_SHIFT = 2
# A score in activation steps, over this, is a logit.
LOGIT_SCALE = 16.0


@dataclass(frozen=True)
class Shape:
    """A net's size."""

    width: int
    rounds: int


def layer_shifts(shape: Shape) -> list[int]:
    """The shift of every layer, in the weights file's order."""
    return [EMBED_SHIFT] * 3 + [WIDE_SHIFT] * (2 * shape.rounds) + [WIDE_SHIFT, WIDE_SHIFT]


def layer_sizes(shape: Shape, layout: Layout) -> list[tuple[int, int]]:
    """`(rows, cols)` of every layer, in the weights file's order."""
    d = shape.width
    return (
        [(d, layout.class_features), (d, layout.demand_features), (d, layout.context)]
        + [(d, 3 * d)] * (2 * shape.rounds)
        + [(d, 4 * d + 3), (1, d)]
    )


def init(key: jax.Array, shape: Shape, layout: Layout) -> list[tuple[jax.Array, jax.Array]]:
    """Fresh float weights: one `(W, b)` per layer."""
    layers = []
    for at, (rows, cols) in enumerate(layer_sizes(shape, layout)):
        key, own = jax.random.split(key)
        weights = jax.random.normal(own, (rows, cols)) * jnp.sqrt(2.0 / cols)
        bias = jnp.zeros(rows) if at + 1 == len(layer_sizes(shape, layout)) else jnp.full(rows, 4.0)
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


class Int:
    """The reference arithmetic, on what `quantize` gives."""

    dtype = jnp.int32

    @staticmethod
    def sums(layer, shift, x):
        weights, bias = layer
        return x @ weights.astype(jnp.int32).T + bias

    @staticmethod
    def clamp(value, shift):
        return jnp.clip(jnp.right_shift(value + (1 << (shift - 1)), shift), 0, 127)

    @staticmethod
    def score(value, shift):
        return value


INT = Int()


class Ste:
    """The same values in floats, with gradients through the rounding."""

    dtype = jnp.float32

    @staticmethod
    def sums(layer, shift, x):
        weights, bias = layer
        scale = float(1 << shift)
        hard = jnp.clip(jnp.round(weights * scale), -127, 127)
        soft = jnp.clip(weights * scale, -127, 127)
        quantized = soft + jax.lax.stop_gradient(hard - soft)
        bias = bias * scale + jax.lax.stop_gradient(jnp.round(bias * scale) - bias * scale)
        return x @ quantized.T + bias

    @staticmethod
    def clamp(value, shift):
        scale = float(1 << shift)
        soft = jnp.clip(value / scale, 0.0, 127.0)
        hard = jnp.clip(jnp.floor((value + scale / 2) / scale), 0.0, 127.0)
        return soft + jax.lax.stop_gradient(hard - soft)

    @staticmethod
    def score(value, shift):
        return value / float(1 << shift)


STE = Ste()


class Float:
    """No rounding at all: a teacher's arithmetic."""

    dtype = jnp.float32

    @staticmethod
    def sums(layer, shift, x):
        weights, bias = layer
        return (x @ weights.T + bias) * float(1 << shift)

    @staticmethod
    def clamp(value, shift):
        return jnp.clip(value / float(1 << shift), 0.0, 127.0)

    @staticmethod
    def score(value, shift):
        return value / float(1 << shift)


FLOAT = Float()


def split(rows: jax.Array, layout: Layout):
    """A batch of rows as class tokens, demand tokens, context and candidates."""
    demands, context, candidates = layout.offsets
    batch = rows.shape[0]
    return (
        rows[:, :demands].reshape(batch, layout.classes, layout.class_features),
        rows[:, demands:context].reshape(batch, layout.demands, layout.demand_features),
        rows[:, context:candidates],
        rows[:, candidates:].reshape(batch, layout.candidates, layout.candidate_bytes),
    )


class Encoded:
    """What the situation alone says, before any candidate is looked at."""

    def __init__(self, members, class_mask, c, d, ctx, demand_pool):
        self.members, self.class_mask, self.c, self.d = members, class_mask, c, d
        self.ctx, self.demand_pool = ctx, demand_pool


def encode(ops, layers, classes, demands, context, layout: Layout, shape: Shape) -> Encoded:
    """The class and demand tokens after the message rounds, the context and the demand pool."""
    shifts = layer_shifts(shape)

    def scaled(tokens, scale):
        return jnp.minimum(tokens * jnp.asarray(scale, jnp.int32), 127).astype(ops.dtype)

    def dense(at, x):
        return ops.clamp(ops.sums(layers[at], shifts[at], x), shifts[at])

    members = classes[..., 0]
    class_mask = (members > 0).astype(ops.dtype)[..., None]
    demand_mask = (demands[..., 0] > 0).astype(ops.dtype)[..., None]
    c = dense(0, scaled(classes, layout.class_scale))
    d = dense(1, scaled(demands, layout.demand_scale))
    ctx = dense(2, scaled(context, layout.context_scale))

    def pooled(tokens, mask):
        return ops.clamp((tokens * mask).sum(axis=1), POOL_SHIFT)

    def beside(tokens, pool):
        wide = jnp.broadcast_to(pool[:, None, :], tokens.shape)
        own = jnp.broadcast_to(ctx[:, None, :], tokens.shape)
        return jnp.concatenate([tokens, wide, own], axis=-1)

    for at in range(shape.rounds):
        class_pool, demand_pool = pooled(c, class_mask), pooled(d, demand_mask)
        c, d = dense(3 + 2 * at, beside(c, demand_pool)), dense(4 + 2 * at, beside(d, class_pool))
    demand_pool = pooled(d, demand_mask)
    return Encoded(members, class_mask, c, d, ctx, demand_pool)


def forward(ops, layers, rows: jax.Array, layout: Layout, shape: Shape, reads_planner):
    """Scores `(batch, candidates)` and the candidates' hidden layer.

    `rows` are bytes. With `INT` the scores are the `int32` of the Rust net;
    otherwise they are in activation steps. `reads_planner` (0 or 1) says
    whether the net is told which candidate is the planner's own.
    """
    classes, demands, context, candidates = split(rows.astype(jnp.int32), layout)
    shifts = layer_shifts(shape)
    seen = encode(ops, layers, classes, demands, context, layout, shape)
    members, class_mask, c, ctx, demand_pool = (
        seen.members, seen.class_mask, seen.c, seen.ctx, seen.demand_pool
    )

    def scaled(tokens, scale):
        return jnp.minimum(tokens * jnp.asarray(scale, jnp.int32), 127).astype(ops.dtype)

    def dense(at, x):
        return ops.clamp(ops.sums(layers[at], shifts[at], x), shifts[at])

    used = candidates[..., : layout.classes]
    labels = candidates[..., layout.classes :]
    left = jnp.maximum(members[:, None, :] - used, 0)
    tokens = c * class_mask
    tapped = ops.clamp(jnp.einsum("bkc,bcd->bkd", used.astype(ops.dtype), tokens), HALVES_SHIFT)
    untapped = ops.clamp(jnp.einsum("bkc,bcd->bkd", left.astype(ops.dtype), tokens), HALVES_SHIFT)
    planner = (labels[..., 2] & layout.flag_planner > 0) * reads_planner
    scalars = scaled(
        jnp.stack([labels[..., 0], labels[..., 1], planner.astype(jnp.int32)], axis=-1),
        layout.candidate_scale,
    )
    wide = jnp.concatenate(
        [
            tapped,
            untapped,
            jnp.broadcast_to(demand_pool[:, None, :], tapped.shape),
            jnp.broadcast_to(ctx[:, None, :], tapped.shape),
            scalars,
        ],
        axis=-1,
    )
    last = len(shifts) - 1
    hidden = dense(last - 1, wide)
    scores = ops.score(ops.sums(layers[last], shifts[last], hidden), shifts[last])[..., 0]
    return scores, hidden


def write_bmn(path, quantized, shape: Shape, *, reads_planner: bool) -> None:
    """A `BMN1` weights file (`baylee_mana_net::Net::from_bytes`)."""
    out = bytearray(b"BMN1")
    out += np.asarray([2, shape.width, shape.rounds, int(reads_planner)], "<u4").tobytes()
    for (weights, bias), shift in zip(quantized, layer_shifts(shape), strict=True):
        out += np.asarray([weights.shape[0], weights.shape[1], shift], "<u4").tobytes()
        out += weights.astype(np.int8).tobytes()
        out += bias.astype("<i4").tobytes()
    with open(path, "wb") as file:
        file.write(out)
