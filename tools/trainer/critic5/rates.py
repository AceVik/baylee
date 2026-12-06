"""Rate mode: a critic's per-frame V and Q for the other fold's histories, in a file the BC weighting reads.

`rates.npz` (no pickles) holds one row per valid frame, keyed `(source, game, seat, cursor)`:

- `source` (u2) indexes `meta['sources']`, each `{path, fingerprint}` of a rated dataset;
- `game` (u8), `seat` (u1), `cursor` (u8): the frame's `store.index` identity;
- `v` (f4) the side's win probability, `q` (f4) the played candidate's, NaN where the decision is not
  covered; `advantage` (f4) = `q - v`, both WITHOUT the pilot offsets (heads calibrated for Baylee's
  seat); `v_offset`, `q_offset` (f4) the same with this history's offsets;
- `decision`, `covered`, `forced` (u1) and `own` (u2, index into `meta['classes']`): the frame's
  seat's pilot class.

`meta` is a JSON string: `kind` `critic5_rates_v1`, the critic's SHA-256 and `fold` (rated: the
other one), the vocabulary, the sources and whether offsets are applied (`advantage` never is).
"""
import json

import numpy as np

from . import fit as F

KIND = 'critic5_rates_v1'
COLUMNS = ('source', 'game', 'seat', 'cursor', 'v', 'q', 'advantage', 'v_offset', 'q_offset', 'decision',
           'covered', 'forced', 'own')


def frame_rows(mixture):
    """`(part, rows)`: a function from global segment and step to the part's store row."""
    flat = []
    for part in mixture.parts:
        lengths = [len(segment) for segment in part.dataset.segments]
        flat.append((np.concatenate([[0], np.cumsum(lengths)]), np.concatenate(
            [np.asarray(segment, dtype=np.int64) for segment in part.dataset.segments])))

    def rows(segments, steps):
        out = np.zeros(len(segments), dtype=np.int64)
        which = np.array([mixture.part_of(int(segment)) for segment in segments])
        for number in np.unique(which):
            take = which == number
            local = segments[take] - mixture.offsets[number]
            out[take] = flat[number][1][flat[number][0][local] + steps[take]]
        return out, which
    return rows


def rate(net, heads, mixture, histories, prefixes, device, lanes, weights, critic_sha256, fold):
    """The rate file's arrays and meta for `histories`."""
    frames = F.collect(net, mixture, histories, prefixes, device, lanes, heads=heads, weights=weights)
    if frames is None:
        raise ValueError('Nothing to rate')
    rows, which = frame_rows(mixture)(frames['segment'].astype(np.int64), frames['step'].astype(np.int64))
    out = dict(source=which.astype(np.uint16), v=1 / (1 + np.exp(-frames['side_logit'])),
               v_offset=1 / (1 + np.exp(-(frames['side_logit'] + frames['value_offset']))),
               decision=frames['decision'].astype(np.uint8), covered=frames['covered'].astype(np.uint8),
               forced=frames['forced'].astype(np.uint8), own=frames['own'].astype(np.uint16))
    # `v` is the side's value from the seat logits (the same number as the net's own head).
    q = frames['q']
    out['q'] = q.astype(np.float32)
    out['advantage'] = (q - out['v']).astype(np.float32)
    with np.errstate(invalid='ignore'):
        clipped = np.clip(q, 1e-7, 1 - 1e-7)
        out['q_offset'] = (1 / (1 + np.exp(-(np.log(clipped / (1 - clipped)) + frames['q_offset'])))).astype(np.float32)
    out['v'] = out['v'].astype(np.float32)
    out['v_offset'] = out['v_offset'].astype(np.float32)
    index = [part.dataset.store.index for part in mixture.parts]
    game, seat, cursor = (np.zeros(len(rows), dtype=np.uint64) for _ in range(3))
    for number in np.unique(which):
        take = which == number
        game[take] = index[number]['game'][rows[take]]
        seat[take] = index[number]['seat'][rows[take]]
        cursor[take] = index[number]['cursor'][rows[take]]
    out.update(game=game, seat=seat.astype(np.uint8), cursor=cursor)
    meta = dict(kind=KIND, critic_sha256=critic_sha256, fold=fold, classes=list(heads.pilots.vocabulary.classes),
                offsets_applied=dict(v=False, q=False, advantage=False, v_offset=True, q_offset=True),
                sources=[dict(path=str(part.spec.path), fingerprint=part.dataset.fingerprint) for part in mixture.parts])
    return out, meta


def write(path, arrays, meta):
    np.savez(path, meta=np.array(json.dumps(meta, sort_keys=True)), **arrays)
