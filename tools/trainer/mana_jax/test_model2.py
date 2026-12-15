"""The v2 net: straight-through equals integer, M is monotone, the pick is lexicographic.

The layout is the one `mana_data4 layout --v2` prints (what `baylee-mana-net` compiles in);
the fixture the Rust test reads is read back from Python here.
"""

from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from mana_jax import model, model2, train2
from mana_jax.data2 import layout_of

FIXTURE = Path(__file__).resolve().parents[3] / "crates/baylee-mana-net/tests/data/v2"
LAYOUT = layout_of(__import__("json").loads((FIXTURE / "layout.json").read_text()))
SHAPE = model.Shape(width=16, rounds=2)


def random_rows(count: int, seed: int) -> np.ndarray:
    """Rows with plausible fields: a few classes and demands, up to eight present candidates."""
    rng = np.random.default_rng(seed)
    rows = np.zeros((count, LAYOUT.row_bytes), np.uint8)
    cls, dem, ctx, cand = LAYOUT.offsets[0], LAYOUT.offsets[0] + LAYOUT.classes * LAYOUT.class_features, None, None
    demands_at, context_at, cands_at = LAYOUT.offsets
    for r in range(count):
        n_class = rng.integers(2, 7)
        for k in range(n_class):
            token = rng.integers(0, 3, LAYOUT.class_features).astype(np.uint8)
            token[0] = rng.integers(1, 5)
            rows[r, k * LAYOUT.class_features : (k + 1) * LAYOUT.class_features] = token
        n_dem = rng.integers(1, 9)
        for k in range(n_dem):
            token = rng.integers(0, 4, LAYOUT.demand_features).astype(np.uint8)
            token[0] = 1 if k == 0 else rng.integers(2, 4)
            at = demands_at + k * LAYOUT.demand_features
            rows[r, at : at + LAYOUT.demand_features] = token
        rows[r, context_at : context_at + LAYOUT.context] = rng.integers(0, 12, LAYOUT.context)
        for k in range(rng.integers(2, 9)):
            at = cands_at + k * LAYOUT.candidate_bytes
            c = np.zeros(LAYOUT.candidate_bytes, np.uint8)
            c[: LAYOUT.classes] = rng.integers(0, 3, LAYOUT.classes)
            c[LAYOUT.col("taps")] = rng.integers(1, 6)
            c[LAYOUT.col("priced")] = rng.integers(0, 2)
            c[LAYOUT.col("flags")] = LAYOUT.flag_present | (rng.integers(0, 2) & LAYOUT.flag_planner)
            c[LAYOUT.col("pay") : LAYOUT.col("pay") + 2] = np.frombuffer(
                np.uint16(rng.integers(0, 1 << n_dem) & ~1).tobytes(), np.uint8)
            c[LAYOUT.col("pair") : LAYOUT.col("pair") + 4] = np.frombuffer(
                np.uint32(rng.integers(0, 1 << 28)).tobytes(), np.uint8)
            c[LAYOUT.col("creatures")] = rng.integers(0, 4)
            c[LAYOUT.col("power")] = rng.integers(0, 12)
            c[LAYOUT.col("life+128")] = 128 + rng.integers(-3, 1)
            c[LAYOUT.col("permanents+128")] = 128 + rng.integers(-1, 1)
            rows[r, at : at + LAYOUT.candidate_bytes] = c
    return rows


def quantized_layers(seed: int):
    layers = model2.init(jax.random.key(seed), SHAPE, LAYOUT)
    # Random biases and weights that use the whole range.
    keys = jax.random.split(jax.random.key(seed + 100), len(layers))
    layers = [(w * 2.0, b + jax.random.normal(k, b.shape) * 3.0) for (w, b), k in zip(layers, keys, strict=True)]
    q = model2.quantize(layers, SHAPE)
    ints = [(jnp.asarray(w), jnp.asarray(b)) for w, b in q]
    shifts = model2.layer_shifts(SHAPE)
    floats = [(jnp.asarray(w, jnp.float32) / (1 << s), jnp.asarray(b, jnp.float32) / (1 << s))
              for (w, b), s in zip(q, shifts, strict=True)]
    return ints, floats


def test_straight_through_forward_is_the_integer_forward() -> None:
    rows = jnp.asarray(random_rows(64, 1))
    ints, floats = quantized_layers(3)
    m_int, f_int = model2.forward(model.INT, ints, rows, LAYOUT, SHAPE, 0)
    m_ste, f_ste = model2.forward(model.STE, floats, rows, LAYOUT, SHAPE, 0)
    assert np.array_equal(np.asarray(m_int), np.asarray(m_ste).astype(np.int64))
    assert np.allclose(np.asarray(f_int) / 128.0, np.asarray(f_ste))
    assert np.abs(np.asarray(m_int)).max() > 0 and np.abs(np.asarray(f_int)).max() > 0


def test_a_statically_dominating_candidate_scores_strictly_more_in_m() -> None:
    rows = random_rows(64, 2)
    ints, _ = quantized_layers(5)
    base = rows.copy()
    first = LAYOUT.offsets[2]
    # Candidate 1 becomes candidate 0 plus one more payable demand, one more creature, one fewer tap.
    for r in range(len(rows)):
        a = first
        b = first + LAYOUT.candidate_bytes
        rows[r, b : b + LAYOUT.candidate_bytes] = rows[r, a : a + LAYOUT.candidate_bytes]
        pay = int.from_bytes(rows[r, a + LAYOUT.col("pay") : a + LAYOUT.col("pay") + 2].tobytes(), "little")
        pay |= 1 << 5
        rows[r, b + LAYOUT.col("pay") : b + LAYOUT.col("pay") + 2] = np.frombuffer(np.uint16(pay).tobytes(), np.uint8)
        rows[r, a + LAYOUT.col("pay") : a + LAYOUT.col("pay") + 2] = np.frombuffer(
            np.uint16(pay & ~(1 << 5)).tobytes(), np.uint8)
        rows[r, b + LAYOUT.col("creatures")] = rows[r, a + LAYOUT.col("creatures")] + 1
        rows[r, b + LAYOUT.col("taps")] = max(int(rows[r, a + LAYOUT.col("taps")]) - 1, 0)
        # Which payment taps what must not matter to M.
        rows[r, b : b + LAYOUT.classes] = rng_used(r)
    m, _ = model2.forward(model.INT, ints, jnp.asarray(rows), LAYOUT, SHAPE, 0)
    m = np.asarray(m)
    assert (m[:, 1] > m[:, 0]).all()
    # M does not read the taps per class: changing them changes nothing.
    other = rows.copy()
    for r in range(len(other)):
        other[r, first : first + LAYOUT.classes] = rng_used(r + 1000)
    m_other, _ = model2.forward(model.INT, ints, jnp.asarray(other), LAYOUT, SHAPE, 0)
    assert np.array_equal(m, np.asarray(m_other))
    del base


def rng_used(seed: int) -> np.ndarray:
    return np.random.default_rng(seed).integers(0, 3, LAYOUT.classes).astype(np.uint8)


def test_the_pick_is_the_best_f_among_the_exact_best_m_and_the_first_of_equals() -> None:
    m = jnp.asarray([[1, 3, 3, 3, 2, 3]], jnp.int32)
    f = jnp.asarray([[9, 0, 5, 5, 99, 4]], jnp.int32)
    present = jnp.asarray([[True, True, True, True, True, False]])
    first, tied = train2.lexicographic(m, f, present, jnp.iinfo(jnp.int32).min)
    assert int(first[0]) == 2
    assert np.asarray(tied[0]).tolist() == [False, False, True, True, False, False]


def test_the_rust_fixture_scores_are_the_integer_forward() -> None:
    rows = np.fromfile(FIXTURE / "rows.bin", dtype=np.uint8).reshape(-1, LAYOUT.row_bytes)
    raw = (FIXTURE / "net.bmn").read_bytes()
    assert raw[:4] == b"BMN2"
    version, width, rounds, reads = np.frombuffer(raw[4:20], "<u4")
    assert version == 1
    shape = model.Shape(int(width), int(rounds))
    at, layers = 20, []
    while at < len(raw):
        out, inp, _ = np.frombuffer(raw[at : at + 12], "<u4")
        at += 12
        weights = np.frombuffer(raw[at : at + out * inp], np.int8).reshape(out, inp)
        at += out * inp
        bias = np.frombuffer(raw[at : at + 4 * out], "<i4")
        at += 4 * out
        layers.append((jnp.asarray(weights), jnp.asarray(bias)))
    assert len(layers) == len(model2.layer_sizes(shape, LAYOUT))
    theirs = np.fromfile(FIXTURE / "scores.bin", dtype="<i4").reshape(len(rows), LAYOUT.candidates, 2)
    m, f = model2.forward(model.INT, layers, jnp.asarray(rows), LAYOUT, shape, int(reads))
    present, _, _ = train2.decode(rows, LAYOUT)
    assert np.array_equal(np.where(present, np.asarray(m), 0), theirs[..., 0])
    assert np.array_equal(np.where(present, np.asarray(f), 0), theirs[..., 1])
