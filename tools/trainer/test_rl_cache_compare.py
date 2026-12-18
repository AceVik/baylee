"""rl_cache_compare on a synthetic tiny cache: same content, renumbered content, other content."""
import io
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

import numpy as np

import rl_cache_compare as C

N, U = 6, 32


def zst(data: bytes, path: Path):
    path.write_bytes(subprocess.run(['zstd', '-q', '-c'], input=data, capture_output=True, check=True).stdout)


def make_truth(rng):
    mask = rng.random((N, U)) < .3
    mask[[0, 3]] = False   # teacher rows
    raw = np.where(mask, rng.normal(size=(N, U)), 0).astype(np.float32)
    return dict(actor_mask=mask, returns=np.repeat(rng.integers(0, 2, (N, 1)), U, 1).astype(np.float32),
                behavior_lp=np.where(mask, -rng.random((N, U)), 0).astype(np.float32), raw=raw)


def write_g1(directory: Path, t):
    mean, std = float(t['raw'][t['actor_mask']].mean()), float(t['raw'][t['actor_mask']].std())
    norm = np.where(t['actor_mask'], (t['raw'] - mean) / std, 0).astype(np.float32)
    for name, array in dict(advantages=norm, returns=t['returns'], behavior_lp=t['behavior_lp'], actor_mask=t['actor_mask']).items():
        zst(array.tobytes(), directory / f'{name}.zst')


def write_g1b(directory: Path, t, ids_per_chunk, perm=None):
    directory.mkdir()
    end = 0
    for ids in ids_per_chunk:
        ids = np.asarray(ids)
        src = ids if perm is None else perm[ids]   # chunk row `id` carries the content of G1 row `src`
        stream = io.BytesIO()
        np.savez(stream, ids=ids, advantages=t['raw'][src], returns=t['returns'][src],
                 behavior_lp=t['behavior_lp'][src], actor_mask=t['actor_mask'][src])
        name = f'c-{end:08d}-{end + 1:08d}'
        zst(stream.getvalue(), directory / f'{name}.npz.zst')
        (directory / f'{name}.json').write_text(json.dumps(dict(first=end, end=end + 1)))
        end += 1


class Compare(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.t = make_truth(np.random.default_rng(1))
        (self.root / 'g1').mkdir()
        write_g1(self.root / 'g1', self.t)

    def tearDown(self):
        self.tmp.cleanup()

    def run_compare(self, **kw):
        write_g1b(self.root / 'g1b', self.t, [[1, 2], [0, 4, 5]], **kw)
        return C.run(self.root / 'g1', self.root / 'g1b', self.root / 'work')

    def test_same_content_partial_is_identical_with_affine_advantages(self):
        report = self.run_compare()
        self.assertEqual(report['g1b_rows_covered'], 5)
        for name in ('actor_mask', 'returns', 'behavior_lp'):
            self.assertEqual(report[name]['exact_equal_fraction'], 1.0)
        self.assertTrue(report['rows_identical_by_id'])
        self.assertLess(report['advantages']['max_abs_residual_normalized_units'], 1e-4)
        self.assertEqual(report['g1_uncovered_rows_with_decisions'], 0)

    def test_renumbered_rows_are_found_by_content(self):
        report = self.run_compare(perm=np.array([0, 2, 1, 3, 5, 4]))
        self.assertFalse(report['rows_identical_by_id'])
        self.assertEqual(report['permutation_match']['fraction'], 1.0)

    def test_other_content_is_not_matched(self):
        self.t['behavior_lp'] = self.t['behavior_lp'] - np.float32(.5) * self.t['actor_mask']
        write_g1(self.root / 'g1', self.t)   # G1 is rewritten, then G1b diverges from it
        other = {k: v.copy() for k, v in self.t.items()}
        other['behavior_lp'] = other['behavior_lp'] + np.float32(.25) * other['actor_mask']
        write_g1b(self.root / 'g1b', other, [[1, 2], [0, 4, 5]])
        report = C.run(self.root / 'g1', self.root / 'g1b', self.root / 'work')
        self.assertFalse(report['rows_identical_by_id'])
        self.assertGreater(report['behavior_lp']['max_abs_error'], .2)
        self.assertLess(report['permutation_match']['fraction'], 1.0)


if __name__ == '__main__':
    unittest.main()
