"""The v3 reader: layout, conversion of the shards' rows into training rows, FALLBACK, source, inputs."""

import json
from pathlib import Path

import numpy as np
import pytest

from mana_jax import data3

FIXTURE = Path(__file__).resolve().parents[3] / "crates/baylee-mana-net/tests/data/v3"
RAW_LAYOUT = json.loads((FIXTURE / "layout.json").read_text())
RAW = np.fromfile(FIXTURE / "sample-rows.bin", np.uint8).reshape(-1, RAW_LAYOUT["row_bytes"])
SERVE = data3.layout3_of(RAW_LAYOUT, "serve")
CENSUS = data3.layout3_of(RAW_LAYOUT, "census")
ROWS = data3.convert(RAW, SERVE)


def cands(rows, layout):
    return rows[:, layout.offsets[2] :].reshape(len(rows), layout.candidates, layout.candidate_bytes)


def trailer(raw=RAW):
    lay = SERVE
    return raw[:, lay.extras_at : lay.extras_at + lay.candidates * lay.extra_bytes].reshape(len(raw), lay.candidates, -1)


def test_the_layout_adds_what_v3_adds() -> None:
    assert (SERVE.class_features, SERVE.context, SERVE.candidate_bytes) == (25, 28, 63)
    assert len(SERVE.class_scale) == 25 and len(SERVE.context_scale) == 28
    assert SERVE.row_bytes == ROWS.shape[1] == 32 * 25 + 16 * 24 + 28 + 32 * 63
    # The shards written by A2 do not name the riders and future columns: the defaults of `shape3`.
    assert SERVE.columns3["riders"] == 6 and SERVE.columns3["future"] == 7
    with pytest.raises(ValueError):
        data3.layout3_of({**RAW_LAYOUT, "format": "mana4-shard-v2"})


def test_the_fixture_has_every_kind_of_row() -> None:
    assert data3.fallback_of(ROWS, SERVE).any() and not data3.fallback_of(ROWS, SERVE).all()
    assert (data3.source_of(ROWS, SERVE) == 1).any() and (data3.source_of(ROWS, SERVE) == 0).any()


def test_class_tokens_carry_the_amount_after_and_the_context_the_source() -> None:
    n = len(RAW)
    classes = ROWS[:, : 32 * 25].reshape(n, 32, 25)
    assert np.array_equal(classes[..., :24], RAW[:, : 32 * 24].reshape(n, 32, 24))
    assert np.array_equal(classes[..., 24], RAW[:, 3000:3032])
    source = RAW[:, 3032]
    hot = ROWS[:, SERVE.offsets[1] + 24 : SERVE.offsets[1] + 28]
    assert np.array_equal(hot.argmax(axis=1)[source > 0], source[source > 0] - 1)
    assert (hot[source == 0] == 0).all() and (hot.sum(axis=1) <= 1).all()
    assert np.array_equal(data3.source_of(ROWS, SERVE), source)
    # The format byte is the context's, untouched.
    fmt = RAW_LAYOUT["context_columns"].index("format")
    assert np.array_equal(ROWS[:, SERVE.offsets[1] + fmt], RAW[:, 1152 + fmt])


def test_pay_bits_are_the_static_ones_after_and_labels_the_v3_ones() -> None:
    c, t = cands(ROWS, SERVE), trailer()
    assert np.array_equal(c[..., SERVE.col("pay")], t[..., 1]) and np.array_equal(c[..., SERVE.col("pay") + 1], t[..., 2])
    assert np.array_equal(c[..., SERVE.col("label_flags")], t[..., 4] & 6)
    assert np.array_equal(c[..., SERVE.col("group")], t[..., 5])
    # Nothing else of the v2 candidate changed.
    v2 = RAW[:, 1176:3000].reshape(len(RAW), 32, 57)
    keep = [i for i in range(57) if i not in (35, 36, 45, 46)]
    assert np.array_equal(c[..., keep], v2[..., keep])


def walk_vector3(raw_cand, extra, fallback):
    """The v3 vector a candidate is compared by, from its walk bytes (numpy, independent of the reader)."""
    pay = int(raw_cand[47]) | int(raw_cand[48]) << 8
    pair = sum(int(raw_cand[49 + i]) << (8 * i) for i in range(4))
    vec = [(pay >> s) & 1 for s in range(1, 16)] + [(pair >> i) & 1 for i in range(28)]
    vec += [int(raw_cand[53]), int(raw_cand[54]), int(raw_cand[55]) - 128, int(raw_cand[56]) - 128]
    vec += [-int(raw_cand[32]) if fallback else int(extra[3]) - 128, -int(raw_cand[33])]
    vec += [int(extra[6]), int(extra[7])]
    return np.asarray(vec)


def test_the_v3_labels_read_back_from_the_resolved_fields() -> None:
    t = trailer()
    for at in range(len(RAW)):
        cand = RAW[at, 1176:3000].reshape(32, 57)
        present = [s for s in range(32) if cand[s, 34] & 128]
        fallback = any(t[at, s, 4] & data3.FLAG_FALLBACK for s in present)
        vecs = [walk_vector3(cand[s], t[at, s], fallback) for s in present]
        for i, s in enumerate(present):
            dominated = any((v >= vecs[i]).all() and (v > vecs[i]).any() for v in vecs)
            assert bool(t[at, s, 4] & 2) == dominated, (at, s)


def test_serve_inputs_are_the_static_ones_and_census_the_forks() -> None:
    t = trailer()
    serve, census = cands(ROWS, SERVE), cands(ROWS, CENSUS)
    assert np.array_equal(serve, census)  # one row, two readings: the same bytes
    fallback = data3.fallback_of(ROWS, SERVE)[:, None]
    present = (serve[..., SERVE.col("flags")] & 128) > 0
    for layout, left_from, riders, future in (
        (SERVE, t[..., 0], 0, 0),
        (CENSUS, np.where(fallback, t[..., 0], np.clip(t[..., 3].astype(int) - 128, 0, 255)),
         np.where(fallback, 0, t[..., 6]), np.where(fallback, 0, t[..., 7])),
    ):
        c = cands(ROWS, layout)
        assert np.array_equal(c[..., layout.col("in_left")][present], np.broadcast_to(left_from, c.shape[:2])[present])
        assert np.array_equal(c[..., layout.col("in_riders")][present], np.broadcast_to(riders, c.shape[:2])[present])
        assert np.array_equal(c[..., layout.col("in_future")][present], np.broadcast_to(future, c.shape[:2])[present])


def test_a_fallback_row_never_feeds_the_taps_as_mana_left() -> None:
    fallback = data3.fallback_of(ROWS, SERVE)
    c = cands(ROWS, CENSUS)[fallback]
    present = (c[..., CENSUS.col("flags")] & 128) > 0
    assert np.array_equal(c[..., CENSUS.col("in_left")][present], c[..., CENSUS.col("static_left")][present])
    assert (c[..., CENSUS.col("in_riders")] == 0).all() and (c[..., CENSUS.col("in_future")] == 0).all()
    # ... while its labels are the pre-resolution ones: v3 labels equal the v2 labels on a fallback row.
    v2_flags = RAW[fallback][:, 1176:3000].reshape(-1, 32, 57)[..., 45]
    assert np.array_equal(c[..., CENSUS.col("label_flags")][present], v2_flags[present])


def test_a_directory_of_shards_reads_back_with_its_checksums(tmp_path) -> None:
    rows = RAW[:50]
    rows.tofile(tmp_path / "shard-00000.bin")
    import hashlib
    header = {"layout": RAW_LAYOUT, "rows": 50, "sha256": hashlib.sha256(rows.tobytes()).hexdigest()}
    (tmp_path / "shard-00000.json").write_text(json.dumps(header))
    got = data3.read_shards3([tmp_path], SERVE)
    assert np.array_equal(got, ROWS[:50])
    assert np.array_equal(data3.read_shards3([tmp_path], SERVE, raw=True), rows)
    assert len(data3.read_shards3([tmp_path], SERVE, limit=7)) == 7
    header["sha256"] = "0" * 64
    (tmp_path / "shard-00000.json").write_text(json.dumps(header))
    with pytest.raises(ValueError, match="SHA-256"):
        data3.read_shards3([tmp_path], SERVE)
