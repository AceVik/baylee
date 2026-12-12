"""P1 heads: the monotone head cannot pick a dominated candidate, and both heads train."""

from argparse import Namespace
from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from mana_jax import model, oracle, train
from mana_jax.data import read_layout

FIXTURE = Path(__file__).resolve().parents[3] / "crates/baylee-mana-net/tests/data"
LAYOUT = read_layout(FIXTURE / "layout.json")
SHAPE = model.Shape(8, 1)


def fixture_rows() -> np.ndarray:
    return np.fromfile(FIXTURE / "rows.bin", dtype=np.uint8).reshape(-1, LAYOUT.row_bytes)


def hand_row(vectors: list[dict]) -> np.ndarray:
    """A fixture row whose candidates are exactly `vectors` (dicts of option fields)."""
    row = fixture_rows()[0].copy()
    start = LAYOUT.offsets[2]
    for at in range(LAYOUT.candidates):
        cand = row[start + at * LAYOUT.candidate_bytes : start + (at + 1) * LAYOUT.candidate_bytes]
        cand[:] = 0
        if at >= len(vectors):
            continue
        v = vectors[at]
        label = cand[LAYOUT.classes :]
        label[0], label[1] = v["priced"], v["taps"]
        label[2] = LAYOUT.flag_present | (LAYOUT.flag_dominated if v.get("dominated") else LAYOUT.flag_front)
        label[3], label[4] = v["bits"] & 255, v["bits"] >> 8
        label[5], label[6], label[7] = v["pairs"], v["creatures"], v["power"]
        label[8], label[9] = 128 + v["life"], 128 + v["permanents"]
        cand[at % LAYOUT.classes] = 1  # a different payment each
    return row


def dominates(a: dict, b: dict) -> bool:
    mine = [a["bits"] & b["bits"] == b["bits"], a["pairs"] >= b["pairs"], a["creatures"] >= b["creatures"],
            a["power"] >= b["power"], a["life"] >= b["life"], a["permanents"] >= b["permanents"],
            a["taps"] <= b["taps"], a["priced"] <= b["priced"]]
    return all(mine) and a != b


def test_the_monotone_head_never_picks_a_dominated_candidate() -> None:
    base = dict(bits=0b0101, pairs=2, creatures=1, power=2, life=0, permanents=0, taps=3, priced=1)
    vectors = [
        base,
        base | dict(bits=0b0001, dominated=True),            # fewer payable demands
        base | dict(life=-2, dominated=True),                 # pain
        base | dict(taps=5, priced=2, dominated=True),        # more taps
        base | dict(bits=0b0111, pairs=3),                    # one more demand and pair: dominates all
        base | dict(bits=0b0011, creatures=0, power=0),       # incomparable with the others
    ]
    vectors[4]["dominated"] = False
    row = hand_row(vectors)[None]
    for number in range(40):
        params = oracle.new_member(jax.random.key(number), SHAPE, LAYOUT)
        # Random weights everywhere, the encoder included.
        params = jax.tree.map(lambda leaf: leaf + 0.5 * jax.random.normal(jax.random.key(number + 99), leaf.shape), params)
        scores = np.asarray(oracle.scores_of(params, jnp.asarray(row), LAYOUT, SHAPE, 0))[0]
        for a in range(len(vectors)):
            for b in range(len(vectors)):
                if dominates(vectors[a], vectors[b]):
                    assert scores[a] > scores[b], (number, a, b, scores[:6])
        present, dominated, *_ = oracle.decode(row, LAYOUT)
        first, worst = oracle.picks(scores[None], present, dominated)
        assert not worst[0]


def test_the_heads_train_from_host_batches() -> None:
    rows = np.tile(fixture_rows(), (4, 1))
    args = Namespace(steps=4, batch=16, log_every=2, seed=3, teacher=None, host_data=True)
    hypers = {"rate": jnp.asarray([1e-3, 3e-3], jnp.float32), "head": jnp.asarray([0, 1], jnp.int32)}
    members = jax.vmap(lambda own: oracle.new_member(own, SHAPE, LAYOUT))(jax.random.split(jax.random.key(1), 2))
    after = train.train(model.FLOAT, LAYOUT, SHAPE, members, hypers, rows, args,
                        loss_fn=oracle.loss_of(LAYOUT, SHAPE, "both"))
    moved = [not np.array_equal(np.asarray(a), np.asarray(b))
             for a, b in zip(jax.tree.leaves(members["m_scalar"]), jax.tree.leaves(after["m_scalar"]), strict=True)]
    assert any(moved)
    scores = oracle.judge_scores(LAYOUT, SHAPE, after, hypers["head"], {"x": rows[:8]}, 4)["x"]
    assert scores.shape == (2, 8, LAYOUT.candidates) and np.isfinite(scores).all()
