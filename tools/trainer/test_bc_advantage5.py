"""`train5 --bc-advantage-weights`: rate files, the weights, the effective sample, the pre-probe and the
dataset's frame weights."""
import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import numpy as np

import dataset4 as D
from critic5 import rates as R
from test_critic_prefit4 import small_net, write_collection
from training4 import advantage_weights as A
from training4.cli import parse_args

CLASSES = ['baylee', 'house', 'llm:t@low']


def rate_file(path, sources, frames, classes=CLASSES, critic='c' * 64):
    """`frames`: rows of (source, game, seat, cursor, own, decision, covered, forced, advantage)."""
    rows = list(zip(*frames))
    names = ('source', 'game', 'seat', 'cursor', 'own', 'decision', 'covered', 'forced', 'advantage')
    arrays = {name: np.array(column) for name, column in zip(names, rows)}
    n = len(frames)
    arrays['source'], arrays['own'] = arrays['source'].astype(np.uint16), arrays['own'].astype(np.uint16)
    arrays['game'], arrays['cursor'] = arrays['game'].astype(np.uint64), arrays['cursor'].astype(np.uint64)
    arrays['seat'] = arrays['seat'].astype(np.uint8)
    for name in ('decision', 'covered', 'forced'):
        arrays[name] = arrays[name].astype(np.uint8)
    arrays['advantage'] = arrays['advantage'].astype(np.float32)
    arrays['v'] = np.full(n, .5, np.float32)
    arrays['v_offset'] = arrays['v'].copy()
    arrays['q'] = np.where(arrays['covered'] == 1, .5 + arrays['advantage'], np.nan).astype(np.float32)
    arrays['q_offset'] = arrays['q'].copy()
    R.write(path, arrays, dict(kind=R.KIND, critic_sha256=critic, fold='A', classes=classes, sources=sources,
                               offsets_applied={}))


def source(name, fingerprint=None):
    return dict(path=f'/data/{name}', fingerprint=fingerprint or name * 8)


class Weights(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))

    def file(self, name='a.npz', frames=None, sources=None):
        path = self.root / name
        rate_file(path, sources or [source('x')], frames or [
            #  src game seat cursor own dec cov forced advantage
            (0, 1, 0, 1, 0, 1, 1, 0, .0),      # baylee, judged, A = 0        -> exp(0) = 1
            (0, 1, 0, 3, 0, 1, 1, 0, .03),     # judged, A = beta             -> e
            (0, 1, 0, 5, 0, 1, 1, 0, .30),     # judged, huge                 -> clip
            (0, 1, 0, 7, 0, 1, 1, 0, -.30),    # judged, very negative        -> ~0
            (0, 2, 0, 1, 1, 1, 1, 0, .30),     # the house's seat             -> 0
            (0, 2, 0, 2, 2, 1, 0, 1, .0),      # forced                       -> 0
            (0, 2, 0, 3, 2, 1, 0, 0, .0),      # a subset decision: not judged -> other weight
            (0, 2, 0, 4, 2, 0, 0, 0, .0)])     # not a decision               -> 1
        return A.Rates([path])

    def test_exponential_weights_clipped_zero_for_house_and_forced_and_one_for_the_rest(self):
        w, judged = A.weights(self.file(), beta=.03)
        self.assertEqual(judged.tolist(), [True] * 4 + [False] * 4)
        np.testing.assert_allclose(w, [1., np.e, 5., np.exp(-10), 0., 0., 1., 1.], rtol=1e-5)
        other, _ = A.weights(self.file(), beta=.03, other_weight=.5)
        self.assertEqual(other[6], .5)
        self.assertEqual(other[7], 1.)

    def test_threshold_mode_is_one_above_x_and_zero_below(self):
        w, _ = A.weights(self.file(), threshold=.01)
        self.assertEqual(w.tolist(), [0., 1., 1., 0., 0., 0., 1., 1.])

    def test_effective_sample_fraction(self):
        self.assertAlmostEqual(A.effective_fraction([1, 1, 1, 1]), 1.)
        self.assertAlmostEqual(A.effective_fraction([1, 0, 0, 0]), .25)
        self.assertAlmostEqual(A.effective_fraction([2, 1]), 9 / 10)
        self.assertEqual(A.effective_fraction([]), 0.)

    def test_files_of_two_folds_join_and_a_frame_rated_twice_is_refused(self):
        first = self.file('a.npz', frames=[(0, 1, 0, 1, 0, 1, 1, 0, .0)])
        second = self.file('b.npz', frames=[(0, 2, 0, 1, 0, 1, 1, 0, .03)])
        both = A.Rates([self.root / 'a.npz', self.root / 'b.npz'])
        self.assertEqual(len(both), 2)
        self.assertEqual(len(first) + len(second), 2)
        # The same source under another path or run: one source by its fingerprint and path.
        self.assertEqual(len(both.sources), 1)
        self.file('c.npz', frames=[(0, 1, 0, 1, 0, 1, 1, 0, .1)])
        with self.assertRaisesRegex(ValueError, 'overlap'):
            A.Rates([self.root / 'a.npz', self.root / 'c.npz'])
        self.file('d.npz', frames=[(0, 1, 0, 1, 0, 1, 1, 0, .1)], sources=[source('y')])
        self.assertEqual(len(A.Rates([self.root / 'a.npz', self.root / 'd.npz']).sources), 2)

    def test_the_probe_reports_each_source_and_pilot_class_and_flags_an_unfiltered_one(self):
        rows = [(0, 1, 0, 1 + 2 * i, 0, 1, 1, 0, .0 if i < 19 else .1) for i in range(20)]       # 5 % above beta
        rows += [(1, 1, 0, 1 + 2 * i, 2, 1, 1, 0, .1 if i % 2 else -.1) for i in range(20)]     # all above
        self.file('p.npz', frames=rows, sources=[source('x'), source('y')])
        report = A.probe(A.Rates([self.root / 'p.npz']), beta=.03)
        x, y = report['sources']['/data/x'], report['sources']['/data/y']
        self.assertEqual((x['judged'], y['judged']), (20, 20))
        self.assertAlmostEqual(x['share_abs_advantage_above_beta'], .05)
        self.assertFalse(x['filters'])
        self.assertTrue(y['filters'])
        self.assertEqual(set(x['by_pilot_class']), {'baylee'})
        self.assertEqual(set(y['by_pilot_class']), {'llm:t@low'})
        self.assertIn('UNFILTERED', A.probe_text(report))
        self.assertEqual(report['mode'], 'exp')
        self.assertEqual(A.probe(A.Rates([self.root / 'p.npz']), threshold=.05)['mode'], 'threshold')

    def test_the_cli_reads_the_options_and_the_probe_needs_its_files(self):
        argv = ['train5', '--data', '/x', '--out', '/y', '--bc-advantage-weights', 'a.npz',
                '--bc-advantage-weights', 'b.npz', '--bc-advantage-beta', '.05', '--bc-advantage-threshold', '.01']
        with patch('sys.argv', argv):
            args = parse_args('v5')[0]
        self.assertEqual((args.bc_advantage_weights, args.bc_advantage_beta, args.bc_advantage_threshold,
                          args.bc_advantage_clip, args.bc_advantage_min_ess), (['a.npz', 'b.npz'], .05, .01, 5., .3))
        with patch('sys.argv', ['train5', '--data', '/x', '--out', '/y', '--bc-advantage-probe']), \
                redirect_stderr(io.StringIO()) as error, self.assertRaises(SystemExit):
            parse_args('v5')
        self.assertIn('reads --bc-advantage-weights', error.getvalue())

    def test_train5_probe_only_reports(self):
        from training4.driver import main
        self.file('probe.npz')
        out = self.root / 'probe.json'
        printed = io.StringIO()
        with patch('sys.argv', ['train5', '--data', '/nowhere', '--out', str(self.root / 'never'),
                                '--bc-advantage-weights', str(self.root / 'probe.npz'), '--bc-advantage-probe',
                                '--bc-advantage-probe-out', str(out)]), redirect_stdout(printed):
            main('v5')
        self.assertIn('judged decisions', printed.getvalue())
        self.assertEqual(json.loads(out.read_text())['sources']['/data/x']['judged'], 4)
        self.assertFalse((self.root / 'never').exists())


class OnDataset(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.directory = tempfile.TemporaryDirectory()
        cls.root = Path(cls.directory.name)
        cls.data, _, _ = write_collection(cls.root, small_net(814))

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def dataset(self):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        return dataset

    def rating(self, dataset, advantage, drop=None, fingerprint=None, house_games=()):
        """A rate file of every frame of `dataset`: decisions are covered; `advantage(row)` rates them."""
        index = dataset.store.index
        frames = []
        for row in range(len(index)):
            game, seat, cursor = int(index['game'][row]), int(index['seat'][row]), int(index['cursor'][row])
            decision = bool(index['flags'][row] & 1)
            if drop is not None and (game, cursor) == drop:
                continue
            frames.append((0, game, seat, cursor, 1 if game in house_games else 0, int(decision), int(decision), 0,
                           advantage(row) if decision else 0.))
        path = self.root / f'rates-{len(list(self.root.iterdir()))}.npz'
        rate_file(path, [dict(path=str(self.data), fingerprint=fingerprint or dataset.fingerprint)], frames)
        return path

    def test_every_frames_policy_weight_is_scaled_by_its_rated_advantage(self):
        dataset = self.dataset()
        plain = [dataset[number] for number in range(len(dataset))]
        decisions = np.flatnonzero(np.asarray(dataset.store.index['flags']) & 1)
        self.assertGreater(len(decisions), 4)
        advantage = lambda row: .03 * (1 if row % 4 else -1) * .5    # alternately above and below zero
        path = self.rating(dataset, advantage, house_games=(1,))
        weighted = A.AdvantageWeights([path], min_ess=.3)
        report = weighted.apply(dataset)
        self.assertGreater(report['judged'], 0)
        self.assertGreater(report['zero_weight_decisions'], 0)        # game 1 is the house's
        index = dataset.store.index
        for number, base in enumerate(plain):
            now = dataset[number]
            rows = np.asarray(dataset.segments[number])
            expected = np.ones(len(base['loss_weight']), np.float32)
            for place, row in enumerate(rows):
                if index['flags'][row] & 1:
                    expected[place] = 0. if int(index['game'][row]) == 1 else float(np.exp(advantage(row) / .03))
            np.testing.assert_allclose(now['loss_weight'], base['loss_weight'] * expected, rtol=1e-5)
            # Everything else of the frame is untouched.
            np.testing.assert_array_equal(now['single_idx'], base['single_idx'])
        self.assertEqual(weighted.contract()['kind'], 'bc_advantage_weights_v1')
        self.assertTrue(D.native_collation_refusal(dataset))

    def test_rows_no_trajectory_reads_need_no_rating(self):
        dataset = self.dataset()
        index = dataset.store.index
        row = int(np.flatnonzero(np.asarray(index['flags']) & 1)[0])
        key = (int(index['game'][row]), int(index['cursor'][row]))
        path = self.rating(dataset, lambda r: 0., drop=key)
        with self.assertRaisesRegex(ValueError, 'no rating'):
            A.AdvantageWeights([path]).apply(self.dataset())
        trimmed = self.dataset()
        trimmed.segments = [segment for segment in trimmed.segments if row not in np.asarray(segment).tolist()]
        A.AdvantageWeights([path]).apply(trimmed)

    def test_a_decision_without_a_rating_a_foreign_dataset_and_a_thin_sample_are_refused(self):
        dataset = self.dataset()
        decisions = np.flatnonzero(np.asarray(dataset.store.index['flags']) & 1)
        row = int(decisions[0])
        key = (int(dataset.store.index['game'][row]), int(dataset.store.index['cursor'][row]))
        with self.assertRaisesRegex(ValueError, 'no rating'):
            A.AdvantageWeights([self.rating(dataset, lambda r: 0., drop=key)]).apply(dataset)
        with self.assertRaisesRegex(ValueError, 'not this dataset'):
            A.AdvantageWeights([self.rating(dataset, lambda r: 0., fingerprint='f' * 16)]).apply(dataset)
        self.assertIsNone(getattr(dataset, 'advantage_row_weights', None))
        # The same ids under another fingerprint join only on request.
        A.AdvantageWeights([self.rating(dataset, lambda r: 0., fingerprint='f' * 16)], any_dataset=True).apply(dataset)
        thin = self.dataset()
        with self.assertRaisesRegex(ValueError, 'effective sample'):
            A.AdvantageWeights([self.rating(thin, lambda r: .09 if r % 2 else -.3)], beta=.01).apply(thin)


if __name__ == '__main__':
    unittest.main()
