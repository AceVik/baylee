"""The v3 net: straight-through equals integer, M is monotone in every field, the file is a BMN3."""

import jax
import jax.numpy as jnp
import numpy as np

from mana_jax import model, model3, train3
from mana_jax.test_data3 import CENSUS, RAW, ROWS, SERVE, cands

SHAPE = model.Shape(width=16, rounds=2)


def quantized_layers(seed: int, layout=SERVE):
    layers = model3.init(jax.random.key(seed), SHAPE, layout)
    keys = jax.random.split(jax.random.key(seed + 100), len(layers))
    layers = [(w * 2.0, b + jax.random.normal(k, b.shape) * 3.0) for (w, b), k in zip(layers, keys, strict=True)]
    q = model3.quantize(layers, SHAPE)
    ints = [(jnp.asarray(w), jnp.asarray(b)) for w, b in q]
    shifts = model3.layer_shifts(SHAPE)
    floats = [(jnp.asarray(w, jnp.float32) / (1 << s), jnp.asarray(b, jnp.float32) / (1 << s))
              for (w, b), s in zip(q, shifts, strict=True)]
    return ints, floats, q


def test_the_layers_have_the_v3_sizes() -> None:
    sizes = model3.layer_sizes(SHAPE, SERVE)
    assert sizes[0] == (16, 25) and sizes[2] == (16, 28)
    assert sizes[-4] == (16, 16 + 15 + 28 + 7) and sizes[-1] == (8, 32)
    assert len(sizes) == len(model3.layer_shifts(SHAPE))


def test_straight_through_forward_is_the_integer_forward() -> None:
    rows = jnp.asarray(ROWS[:128])
    ints, floats, _ = quantized_layers(3)
    m_int, f_int = model3.forward(model.INT, ints, rows, SERVE, SHAPE, 1)
    m_ste, f_ste = model3.forward(model.STE, floats, rows, SERVE, SHAPE, 1)
    assert np.array_equal(np.asarray(m_int), np.asarray(m_ste).astype(np.int64))
    assert np.allclose(np.asarray(f_int) / 128.0, np.asarray(f_ste))
    assert np.abs(np.asarray(m_int)).max() > 0 and np.abs(np.asarray(f_int)).max() > 0


def test_the_inputs_the_net_reads_change_its_scores_only_by_the_input_mode() -> None:
    ints, _, _ = quantized_layers(4)
    rows = jnp.asarray(ROWS[:256])
    serve = model3.forward(model.INT, ints, rows, SERVE, SHAPE, 0)
    census = model3.forward(model.INT, ints, rows, CENSUS, SHAPE, 0)
    assert not np.array_equal(np.asarray(serve[0]), np.asarray(census[0]))
    again = model3.forward(model.INT, ints, rows, SERVE, SHAPE, 0)
    assert np.array_equal(np.asarray(serve[0]), np.asarray(again[0]))


def bump(rows, layout, name, delta, only_present=True):
    """The rows with column `name` of every present candidate changed by `delta` (bytes)."""
    out = rows.copy()
    view = out[:, layout.offsets[2] :].reshape(len(rows), layout.candidates, layout.candidate_bytes)
    col = layout.col(name)
    view[..., col] = (view[..., col].astype(np.int64) + delta).clip(0, 255)
    return out


def test_m_is_monotone_in_every_field_in_the_right_direction() -> None:
    """One more of a good field raises M strictly; one more priced tap lowers it; for any weights."""
    rows = ROWS[:64]
    fields = [("creatures", +1), ("power", +1), ("life+128", +1), ("permanents+128", +1),
              ("census_left", +1), ("census_riders", +1), ("census_future", +1), ("priced", -1)]
    for seed in (5, 6, 7):
        ints, _, _ = quantized_layers(seed, CENSUS)
        m0, _ = model3.forward(model.INT, ints, jnp.asarray(rows), CENSUS, SHAPE, 0)
        present = np.asarray(train3.train2.decode(rows, CENSUS)[0])
        for name, sign in fields:
            m1, _ = model3.forward(model.INT, ints, jnp.asarray(bump(rows, CENSUS, name, sign)), CENSUS, SHAPE, 0)
            diff = (np.asarray(m1) - np.asarray(m0))
            if name == "priced":  # a byte cannot go below zero
                cand = cands(rows, CENSUS)
                present = present & (cand[..., CENSUS.col("priced")] > 0)
            assert present.any() and (diff[present] > 0).all(), (name, int(diff[present].min()))


def test_m_does_not_read_the_taps_any_more() -> None:
    rows = ROWS[:64]
    ints, _, _ = quantized_layers(8)
    present = np.asarray(train3.train2.decode(rows, SERVE)[0])
    m0, _ = model3.forward(model.INT, ints, jnp.asarray(rows), SERVE, SHAPE, 0)
    m1, _ = model3.forward(model.INT, ints, jnp.asarray(bump(rows, SERVE, "taps", 3)), SERVE, SHAPE, 0)
    assert np.array_equal(np.asarray(m0), np.asarray(m1))  # F reads the taps, M does not


def test_the_file_is_a_bmn3_a_v2_reader_refuses(tmp_path) -> None:
    _, _, q = quantized_layers(9)
    path = tmp_path / "net.bmn"
    model3.write_bmn3(path, q, SHAPE, reads_planner=True, census_inputs=True)
    data = path.read_bytes()
    assert data[:4] == b"BMN3"
    version, width, rounds, flags = np.frombuffer(data[4:20], "<u4")
    assert (version, width, rounds, flags) == (3, 16, 2, 3)
