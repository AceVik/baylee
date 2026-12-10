"""What `test_mana_jax.py` leaves out of the float-against-integer check.

That file proves the straight-through forward equals the integer forward on
random rows and a small net. Here: the shipped shape (width 64, 2 rounds), real
rows, both readings of the planner flag, the hidden layer, saturating inputs,
the Rust fixture read from Python, and a resumed run that equals a straight one.
"""

from argparse import Namespace
from pathlib import Path

import jax
import jax.numpy as jnp
import numpy as np

from mana_jax import model, train
from mana_jax.checkpoint import Checkpoint
from mana_jax.data import Layout, read_layout

FIXTURE = Path(__file__).resolve().parents[3] / "crates/baylee-mana-net/tests/data"
SHIPPED = model.Shape(width=64, rounds=2)
# The layout `mana_data4 layout` prints (what `baylee-mana-net` compiles in), not a made-up one.
LAYOUT = read_layout(FIXTURE / "layout.json")


def fixture_rows() -> np.ndarray:
    return np.fromfile(FIXTURE / "rows.bin", dtype=np.uint8).reshape(-1, LAYOUT.row_bytes)


def quantized(layers, shape):
    return [(jnp.asarray(w), jnp.asarray(b)) for w, b in model.quantize(layers, shape)]


def read_bmn(path: Path) -> tuple[model.Shape, bool, list]:
    """The layers of a `BMN1` file, as `model.write_bmn` laid them out."""
    raw = path.read_bytes()
    assert raw[:4] == b"BMN1"
    version, width, rounds, reads = np.frombuffer(raw[4:20], "<u4")
    assert version == 2
    at, layers = 20, []
    while at < len(raw):
        out, inp, _ = np.frombuffer(raw[at : at + 12], "<u4")
        at += 12
        weights = np.frombuffer(raw[at : at + out * inp], np.int8).reshape(out, inp)
        at += out * inp
        bias = np.frombuffer(raw[at : at + 4 * out], "<i4")
        at += 4 * out
        layers.append((jnp.asarray(weights), jnp.asarray(bias)))
    return model.Shape(int(width), int(rounds)), bool(reads), layers


def test_the_fixture_scores_are_the_integer_forward() -> None:
    shape, reads, layers = read_bmn(FIXTURE / "net.bmn")
    assert len(layers) == len(model.layer_sizes(shape, LAYOUT))
    theirs = np.fromfile(FIXTURE / "scores.bin", dtype="<i4").reshape(-1, LAYOUT.candidates)
    rows = fixture_rows()
    ours, _ = model.forward(model.INT, layers, jnp.asarray(rows), LAYOUT, shape, int(reads))
    flags = rows[:, LAYOUT.offsets[2] :].reshape(-1, LAYOUT.candidates, LAYOUT.candidate_bytes)
    present = flags[..., LAYOUT.classes + 2] & LAYOUT.flag_present > 0
    assert present.sum() > 48
    np.testing.assert_array_equal(np.asarray(ours)[present], theirs[present])


def test_the_shipped_shape_trains_in_floats_what_it_computes_in_integers() -> None:
    layers = model.init(jax.random.key(11), SHIPPED, LAYOUT)
    rows = jnp.asarray(fixture_rows())
    for reads in (0, 1):
        exact, hidden = model.forward(model.INT, quantized(layers, SHIPPED), rows, LAYOUT, SHIPPED, reads)
        soft, soft_hidden = model.forward(model.STE, layers, rows, LAYOUT, SHIPPED, reads)
        scale = 1 << model.WIDE_SHIFT
        np.testing.assert_array_equal(np.asarray(exact), np.asarray(soft * scale).astype(np.int32))
        np.testing.assert_array_equal(np.asarray(hidden), np.asarray(soft_hidden).astype(np.int32))
        assert int(jnp.abs(exact).max()) > 0


def test_saturated_inputs_clamp_the_same_in_both() -> None:
    layers = model.init(jax.random.key(2), model.Shape(16, 2), LAYOUT)
    rows = jnp.full((8, LAYOUT.row_bytes), 255, dtype=jnp.uint8)
    shape = model.Shape(16, 2)
    exact, hidden = model.forward(model.INT, quantized(layers, shape), rows, LAYOUT, shape, 1)
    soft, _ = model.forward(model.STE, layers, rows, LAYOUT, shape, 1)
    assert int(hidden.max()) <= 127 and int(hidden.min()) >= 0
    np.testing.assert_array_equal(
        np.asarray(exact), np.asarray(soft * (1 << model.WIDE_SHIFT)).astype(np.int32)
    )


class Killed(Checkpoint):
    """Dies after its `after`-th write, as a killed process would."""

    after = 0

    def save(self, state, done, *, force=False):
        super().save(state, done, force=force)
        type(self).after -= 1
        if type(self).after == 0:
            raise KeyboardInterrupt
        return True


def tiny_run(directory: Path, steps: int, checkpoint: bool, die_after: int = 0):
    """Two members, a stretch of two steps, on the fixture rows."""
    layout: Layout = LAYOUT
    shape = model.Shape(8, 1)
    args = Namespace(steps=steps, batch=16, log_every=2, seed=3, teacher=None)
    data = jnp.asarray(np.tile(fixture_rows(), (4, 1)))
    hypers = {
        "rate": jnp.asarray([1e-3, 3e-3], jnp.float32),
        "aux": jnp.asarray([0.3, 1.0], jnp.float32),
        "distill": jnp.zeros(2, jnp.float32),
        "planner": jnp.asarray([0, 1], jnp.int32),
    }
    members = jax.vmap(lambda own: train.new_member(own, shape, layout))(
        jax.random.split(jax.random.key(1), 2)
    )
    Killed.after = die_after
    kind = Killed if die_after else Checkpoint
    keeper = kind(directory, "students", "tiny", every=0.0) if checkpoint else None
    return train.train(model.STE, layout, shape, members, hypers, data, args, None, keeper)


def test_a_resumed_run_is_the_straight_run(tmp_path: Path) -> None:
    straight = tiny_run(tmp_path / "straight", 6, checkpoint=True)
    try:
        tiny_run(tmp_path / "killed", 6, checkpoint=True, die_after=2)
    except KeyboardInterrupt:
        pass
    assert (tmp_path / "killed" / "students.npz").exists()
    resumed = tiny_run(tmp_path / "killed", 6, checkpoint=True)
    for a, b in zip(jax.tree.leaves(straight), jax.tree.leaves(resumed), strict=True):
        np.testing.assert_array_equal(np.asarray(a), np.asarray(b))
