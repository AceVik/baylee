"""The float forward a mana net trains with computes the integers of its weights file."""

from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from mana_jax import model
from mana_jax.data import Layout

LAYOUT = Layout(
    row_bytes=2456, classes=32, class_features=24, demands=16, demand_features=20,
    context=24, candidates=32, candidate_bytes=42,
    class_scale=(8,) + (64,) * 23, demand_scale=(16,) * 20, context_scale=(8,) * 24,
    candidate_scale=(16, 16, 64),
    flag_planner=1, flag_dominated=2, flag_front=4, flag_present=128,
)  # fmt: skip


def rows(count: int) -> np.ndarray:
    rng = np.random.default_rng(7)
    out = rng.integers(0, 4, (count, LAYOUT.row_bytes), dtype=np.uint8)
    # Some empty class slots.
    out[:, : 32 * 24 : 24] *= rng.integers(0, 2, (count, 32), dtype=np.uint8)
    return out


def quantized(layers, shape):
    return [(jnp.asarray(w), jnp.asarray(b)) for w, b in model.quantize(layers, shape)]


def test_the_training_forward_is_the_integer_forward() -> None:
    shape = model.Shape(width=16, rounds=2)
    layers = model.init(jax.random.key(3), shape, LAYOUT)
    data = jnp.asarray(rows(64))
    exact, _ = model.forward(model.INT, quantized(layers, shape), data, LAYOUT, shape, 1)
    trained, _ = model.forward(model.STE, layers, data, LAYOUT, shape, 1)
    assert exact.dtype == jnp.int32
    assert int(jnp.abs(exact).max()) > 0
    np.testing.assert_array_equal(
        np.asarray(exact), np.asarray(trained * (1 << model.WIDE_SHIFT)).astype(np.int32)
    )


def test_a_net_that_is_not_told_the_planner_ignores_it() -> None:
    shape = model.Shape(width=16, rounds=1)
    layers = quantized(model.init(jax.random.key(5), shape, LAYOUT), shape)
    data = rows(8)
    flipped = data.copy()
    flags = slice(LAYOUT.offsets[2] + LAYOUT.classes + 2, None, LAYOUT.candidate_bytes)
    flipped[:, flags] ^= LAYOUT.flag_planner

    def scores(reads: int) -> list[np.ndarray]:
        return [
            np.asarray(model.forward(model.INT, layers, jnp.asarray(x), LAYOUT, shape, reads)[0])
            for x in (data, flipped)
        ]

    blind, told = scores(0), scores(1)
    np.testing.assert_array_equal(blind[0], blind[1])
    assert not np.array_equal(told[0], told[1])


def test_a_weights_file_has_the_size_its_layers_give(tmp_path: Path) -> None:
    shape = model.Shape(width=8, rounds=1)
    layers = model.init(jax.random.key(1), shape, LAYOUT)
    path = tmp_path / "net.bmn"
    model.write_bmn(path, model.quantize(layers, shape), shape, reads_planner=False)
    sizes = model.layer_sizes(shape, LAYOUT)
    assert path.stat().st_size == 20 + sum(12 + rows * cols + 4 * rows for rows, cols in sizes)
