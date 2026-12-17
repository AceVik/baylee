"""The planner prior: the loss target, the loss that follows from it, and the departure count."""

import jax.numpy as jnp
import numpy as np

from mana_jax import model, train2
from mana_jax.test_model2 import LAYOUT, SHAPE, quantized_layers, random_rows

NONE, PLANNER = 0, 1


def row_of(cands) -> np.ndarray:
    """A row whose candidates are `(planner, front, dominated, group)` tuples (None = absent)."""
    row = np.zeros(LAYOUT.row_bytes, np.uint8)
    for slot, cand in enumerate(cands):
        if cand is None:
            continue
        planner, front, dominated, group = cand
        at = LAYOUT.offsets[2] + slot * LAYOUT.candidate_bytes
        row[at + LAYOUT.col("flags")] = LAYOUT.flag_present | (LAYOUT.flag_planner if planner else 0)
        row[at + LAYOUT.col("label_flags")] = (LAYOUT.flag_front if front else 0) | (LAYOUT.flag_dominated if dominated else 0)
        row[at + LAYOUT.col("group")] = group
    return row


def target_of(rows, prior):
    _, target = train2.target_mask(jnp.asarray(np.stack(rows)), LAYOUT, prior)
    return np.asarray(target)


def test_the_target_is_the_planners_group_when_the_planner_is_in_the_front() -> None:
    row = row_of([(True, True, False, 0), (False, True, False, 1), (False, True, False, 0), (False, False, True, 2), None])
    assert target_of([row], True)[0, :5].tolist() == [True, False, True, False, False]
    assert target_of([row], False)[0, :5].tolist() == [True, True, True, False, False]


def test_the_front_stays_when_the_planner_is_not_in_it() -> None:
    dominated = row_of([(True, False, True, 2), (False, True, False, 0), (False, True, False, 1)])
    other = row_of([(False, True, False, 0), (False, True, False, 1), None])  # no planner at all
    for row in (dominated, other):
        assert target_of([row], True).tolist() == target_of([row], False).tolist()
    assert target_of([dominated], True)[0, :3].tolist() == [False, True, True]


def test_a_row_without_a_front_has_no_target_and_no_loss() -> None:
    row = row_of([(True, False, False, 0), (False, False, False, 1)])
    assert not target_of([row], True).any()
    ints, floats = quantized_layers(1)
    loss = train2.loss_of(model.STE, LAYOUT, SHAPE, True, 1)
    value, _ = loss({"net": floats}, None, jnp.asarray(row[None]), None)
    assert float(value) == 0.0


def test_the_loss_is_the_negative_log_of_the_targets_mass_in_both_heads() -> None:
    rows = random_rows(32, 7)
    _, floats = quantized_layers(2)
    rows_j = jnp.asarray(rows)
    for prior in (False, True):
        loss = train2.loss_of(model.STE, LAYOUT, SHAPE, prior, 1)
        value, _ = loss({"net": floats}, None, rows_j, None)
        m, f = train2.model2.forward(model.STE, floats, rows_j, LAYOUT, SHAPE, 1)
        present, target = train2.target_mask(rows_j, LAYOUT, prior)
        expect = 0.0
        for scores in (np.asarray(m, np.float64), np.asarray(f, np.float64)):
            p = np.exp(np.where(present, scores / model.LOGIT_SCALE, -np.inf))
            p /= p.sum(axis=1, keepdims=True)
            mass = (p * np.asarray(target)).sum(axis=1)
            has = np.asarray(target).any(axis=1)
            expect += np.where(has, -np.log(np.maximum(mass, 1e-300)), 0.0).mean()
        assert abs(float(value) - expect) < 1e-3 * max(1.0, expect)


def test_the_judge_counts_departures_on_incomparable_fronts() -> None:
    rows = np.stack(
        [
            row_of([(True, True, False, 0), (False, True, False, 1), None]),  # incomparable, planner undominated
            row_of([(True, True, False, 0), (False, True, False, 0), None]),  # one group: not counted
            row_of([(True, False, True, 2), (False, True, False, 0), (False, True, False, 1)]),  # planner dominated
        ]
    )
    ints, _ = quantized_layers(4)
    stacked = [(jnp.asarray(w)[None], jnp.asarray(b)[None]) for w, b in ints]
    out = train2.judge(model.INT, LAYOUT, SHAPE, stacked, {"s": rows}, 8, 0)["s"]
    assert out["planner_front_rows"] == 1
    assert int(out["planner_departures"][0]) in (0, 1)
    m, f = train2.model2.forward(model.INT, ints, jnp.asarray(rows), LAYOUT, SHAPE, 0)
    present = np.asarray(train2.decode(rows, LAYOUT)[0])
    first, _ = train2.lexicographic(m, f, jnp.asarray(present), jnp.iinfo(jnp.int32).min)
    assert int(out["planner_departures"][0]) == int(int(first[0]) == 1)
