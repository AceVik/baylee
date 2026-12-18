"""Compare an old-format RL pre-pass dump (G1: zstd'd raw memmaps) with a chunked pass cache (G1b).

Row mapping. G1's `advantages|returns|behavior_lp` are float32 (n,U), `actor_mask` bool (n,U), row = the
dataset's original segment id (`policy_training4/targets.py`, `cache[name][idx]` for `idx` in the batch's
`segment_index`; rows of teacher histories stay zero). A G1b chunk `c-<first>-<end>.npz.zst` holds the rows of
batches [first, end) as `ids` (the same segment ids) beside one array per name, so
`g1b[name][chunk['ids']] = chunk[name]` rebuilds G1's layout; no batch order or `selection.json` is involved.
Chunk advantages are raw (outcome - value); G1's are normalized ((raw - mean) / std on the actor mask), as are
those of G1b's `final` chunk once `done.json` exists. Without `final` the raw advantages are fitted to G1's by
an affine map (slope = std, intercept = mean) over the covered decisions.

    python rl_cache_compare.py --g1 DIR_WITH_ZST --g1b DIR_WITH_targets_CHUNKS --work SCRATCH
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import shutil
import subprocess
from collections import Counter
from pathlib import Path

import numpy as np

NAMES = ('advantages', 'returns', 'behavior_lp', 'actor_mask')
MIN_FREE_BYTES = 95 << 30


def _zstd_decode(path: Path) -> bytes:
    done = subprocess.run(['zstd', '-q', '-d', '-c', str(path)], capture_output=True)
    if done.returncode:
        raise OSError('zstd: ' + done.stderr.decode(errors='replace').strip())
    return done.stdout


def load_g1(directory: Path, work: Path, width: int = 32) -> dict:
    """G1's four arrays as read-only memmaps of the decompressed `<name>.zst` (kept in `work`)."""
    work.mkdir(parents=True, exist_ok=True)
    out = {}
    for name in NAMES:
        raw = work / name
        if not raw.is_file():
            need = 1 << 30
            if shutil.disk_usage(work).free < need:
                raise OSError('not enough space in the work directory')
            with open(raw, 'wb') as stream:
                subprocess.run(['zstd', '-q', '-d', '-c', str(directory / f'{name}.zst')], stdout=stream, check=True)
        dtype = np.bool_ if name == 'actor_mask' else np.float32
        out[name] = np.memmap(raw, mode='r', dtype=dtype).reshape(-1, width)
    if len({len(a) for a in out.values()}) != 1:
        raise ValueError('G1 arrays differ in row count')
    return out


def read_chunk(directory: Path, name: str, check_sha: str | None = None) -> dict:
    path = directory / f'{name}.npz.zst'
    if check_sha and hashlib.sha256(path.read_bytes()).hexdigest() != check_sha:
        raise ValueError(f'{path}: sha256 differs from its record')
    with np.load(io.BytesIO(_zstd_decode(path)), allow_pickle=False) as data:
        return {key: data[key] for key in data.files}


def assemble_g1b(directory: Path, n: int, width: int = 32):
    """(arrays, covered row mask, source of advantages 'final'|'raw', ids selected or None)."""
    arrays = {name: np.zeros((n, width), dtype=np.bool_ if name == 'actor_mask' else np.float32) for name in NAMES}
    covered = np.zeros(n, dtype=bool)
    infos = sorted(directory.glob('c-*.json'))
    end = 0
    chunks = 0
    for info in infos:
        record = json.loads(info.read_text())
        if record['first'] != end:
            break   # a gap: the contiguous prefix only
        rows = read_chunk(directory, info.stem, record.get('sha256'))
        ids = rows['ids']
        if ids.size and (ids.max() >= n or ids.min() < 0):
            raise ValueError(f'{info.name}: row id outside G1 ({ids.max()} >= {n})')
        if covered[ids].any():
            raise ValueError(f'{info.name}: a row is written twice')
        covered[ids] = True
        for name in NAMES:
            arrays[name][ids] = rows[name]
        end, chunks = record['end'], chunks + 1
    source = 'raw'
    done = directory / 'done.json'
    if done.is_file():
        final = read_chunk(directory, 'final')
        arrays['advantages'][final['ids']] = final['advantages']
        source = 'final'
    selected = None
    if (directory / 'selection.json').is_file():
        selected = np.unique(np.fromiter((s for h in json.loads((directory / 'selection.json').read_text())['selected']
                                          for s in h), dtype=np.int64))
    return arrays, covered, source, dict(chunks=chunks, batches_end=end, done=done.is_file()), selected


def row_signatures(returns, lp, mask, rows):
    return [hashlib.blake2b(returns[r].tobytes() + lp[r].tobytes() + mask[r].tobytes(), digest_size=12).digest()
            for r in rows]


def compare(g1: dict, g1b: dict, covered: np.ndarray, source: str, selected=None) -> dict:
    n = len(g1['returns'])
    rows = np.flatnonzero(covered)
    report = dict(g1_rows=n, g1b_rows_covered=int(covered.sum()), advantage_source_of_g1b=source)
    if not len(rows):
        return dict(report, note='no G1b rows yet')
    mask_g1 = np.asarray(g1['actor_mask'])
    report['g1_masked_decisions_in_covered_rows'] = int(mask_g1[rows].sum())
    report['g1_masked_decisions_total'] = int(mask_g1.sum())
    outside = np.flatnonzero(~covered)
    # A finished pass leaves exactly the teacher rows uncovered, and G1 has nothing there.
    report['g1_uncovered_rows_with_decisions'] = int(mask_g1[outside].any(axis=1).sum())
    if selected is not None:
        report['selected_rows'] = int(len(selected))
        report['g1_masked_rows_missing_from_selection'] = int(len(np.setdiff1d(np.flatnonzero(mask_g1.any(axis=1)), selected)))
    for name in ('actor_mask', 'returns', 'behavior_lp'):
        a, b = np.asarray(g1[name])[rows], g1b[name][rows]
        equal = a == b
        report[name] = dict(exact_equal_fraction=float(equal.mean()),
                            max_abs_error=float(np.abs(a.astype(np.float64) - b.astype(np.float64)).max()),
                            rows_differing=int((~equal).any(axis=1).sum()))
    a, b = np.asarray(g1['advantages'])[rows], g1b['advantages'][rows]
    m = mask_g1[rows] & g1b['actor_mask'][rows]
    adv = dict(decisions=int(m.sum()))
    if source == 'final':
        adv.update(exact_equal_fraction=float((a[m] == b[m]).mean()) if m.any() else None,
                   max_abs_error=float(np.abs(a[m].astype(np.float64) - b[m].astype(np.float64)).max()) if m.any() else 0.)
    elif m.sum() >= 2:
        # g1 = (raw - mean) / std  <=>  raw = std * g1 + mean
        slope, intercept = np.polyfit(a[m].astype(np.float64), b[m].astype(np.float64), 1)
        residual = np.abs(slope * a[m] + intercept - b[m])
        adv.update(fitted_std=float(slope), fitted_mean=float(intercept), max_abs_residual_raw_units=float(residual.max()),
                   max_abs_residual_normalized_units=float(residual.max() / slope) if slope else None)
    report['advantages'] = adv
    exact = all(report[k]['exact_equal_fraction'] == 1.0 for k in ('actor_mask', 'returns', 'behavior_lp'))
    report['rows_identical_by_id'] = bool(exact)
    if not exact:
        # Another numbering of the same content? Match decision-bearing rows by content, as multisets.
        sig_g1b = Counter(row_signatures(g1b['returns'], g1b['behavior_lp'], g1b['actor_mask'],
                                         [r for r in rows if g1b['actor_mask'][r].any()]))
        sig_g1 = Counter(row_signatures(g1['returns'], g1['behavior_lp'], g1['actor_mask'],
                                        [r for r in np.flatnonzero(mask_g1.any(axis=1))]))
        hits = sum(min(count, sig_g1[key]) for key, count in sig_g1b.items())
        total = sum(sig_g1b.values())
        report['permutation_match'] = dict(g1b_decision_rows=total, matched_by_content=hits,
                                           fraction=hits / total if total else None,
                                           note='rows matched by (returns, behavior_lp, actor_mask) content, any numbering')
    return report


def run(g1_dir: Path, g1b_dir: Path, work: Path) -> dict:
    g1 = load_g1(g1_dir, work)
    arrays, covered, source, progress, selected = assemble_g1b(g1b_dir, len(g1['returns']))
    return dict(progress, **compare(g1, arrays, covered, source, selected))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    parser.add_argument('--g1', type=Path, required=True, help='directory with advantages.zst returns.zst behavior_lp.zst actor_mask.zst')
    parser.add_argument('--g1b', type=Path, required=True, help='the cache key directory\'s targets/ (chunks, selection.json)')
    parser.add_argument('--work', type=Path, required=True, help='scratch directory for the decompressed G1 arrays')
    args = parser.parse_args()
    free = shutil.disk_usage('/home').free
    if free < MIN_FREE_BYTES:
        raise SystemExit(f'only {free >> 30} GiB free on /home')
    print(json.dumps(run(args.g1, args.g1b, args.work), indent=1, sort_keys=True))


if __name__ == '__main__':
    main()
