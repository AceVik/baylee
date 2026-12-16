"""P7 training pieces: the loss on v3 labels, the dropped FALLBACK rows, the judge's groups."""

import jax.numpy as jnp
import numpy as np

from mana_jax import model, model3, train3
from mana_jax.data3 import fallback_of, source_of
from mana_jax.test_data3 import CENSUS, ROWS, SERVE
from mana_jax.test_model3 import SHAPE, quantized_layers


def test_the_loss_ignores_fallback_rows_when_asked_and_not_otherwise() -> None:
    _, floats, _ = quantized_layers(2)
    fallback = fallback_of(ROWS, SERVE)
    rows = jnp.asarray(ROWS[fallback][:16])
    dropped = train3.loss_of(model.STE, SERVE, SHAPE, True, 0, True)({"net": floats}, None, rows, None)[0]
    kept = train3.loss_of(model.STE, SERVE, SHAPE, True, 0, False)({"net": floats}, None, rows, None)[0]
    assert float(dropped) == 0.0 and float(kept) > 0.0
    mixed = jnp.asarray(ROWS[:64])
    assert float(train3.loss_of(model.STE, SERVE, SHAPE, True, 0, True)({"net": floats}, None, mixed, None)[0]) > 0.0


def test_the_planner_prior_reads_the_v3_group() -> None:
    from mana_jax import train2
    rows = jnp.asarray(ROWS[:128])
    present, plain = train2.target_mask(rows, SERVE, False)
    _, prior = train2.target_mask(rows, SERVE, True)
    assert (np.asarray(prior) <= np.asarray(plain)).all()
    cand = np.asarray(rows)[:, SERVE.offsets[2] :].reshape(128, 32, SERVE.candidate_bytes)
    assert np.array_equal(np.asarray(plain), np.asarray(present) & ((cand[..., SERVE.col("label_flags")] & 4) > 0))


def test_the_judge_splits_open_rows_by_fallback_and_source() -> None:
    ints, _, _ = quantized_layers(3)
    stacked = [(w[None], b[None]) for w, b in ints]
    out = train3.judge(model.INT, SERVE, SHAPE, stacked, {"s": ROWS}, 64, 0)["s"]
    t = train3.tally(out, 0)
    assert t["all"]["open"] == t["resolved"]["open"] + t["fallback"]["open"]
    assert t["all"]["errors"] == t["resolved"]["errors"] + t["fallback"]["errors"]
    by_source = sum(t[f"source_{n}"]["open"] for n in train3.SOURCE_NAMES)
    assert by_source == t["resolved"]["open"]
    assert np.array_equal(out["source"], source_of(ROWS, SERVE))
    other = train3.judge(model.INT, train3.with_inputs(SERVE, "census"), SHAPE, stacked, {"s": ROWS}, 64, 0)["s"]
    assert other["open"].sum() == out["open"].sum()
