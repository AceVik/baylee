"""`train_critic5.py` (`critic5`): a whole network fitted as the PPO critic."""
import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import numpy as np
import torch

import dataset4 as D
from trajectory_store4.collation import Batch
import model4 as M
from critic5 import data as C
from critic5 import metrics
from critic5.driver import main
from critic5.fit import collect, critic_values, frame_k
from policy_training4.targets import prepare_policy_targets, probability_contract
from recurrent_ppo4.checkpoint import load_policy
from test_critic_prefit4 import GAMES, small_net, write_collection
from value_calibration4.checkpoint import file_digest

CPU = torch.device('cpu')


def write_decks(data, decks):
    """convert4's ready markers, with each game's `seated_decks`."""
    (data / 'ready').mkdir()
    for game, seats in decks.items():
        (data / 'ready' / f'game-{game:06d}.json').write_text(json.dumps(dict(game_id=game, seated_decks=seats)))


def part(game_decks, hold=0, seats=None):
    """A part of one history per game, for the split rules alone."""
    games = sorted(game_decks)
    decks = {game: value for game, value in game_decks.items() if value is not None}
    return C.Part(C.Spec(Path(f'set-{hold}'), hold=hold), None, [[game] for game in games], games, decks, 0)


class Rules(unittest.TestCase):
    def test_a_data_spec_is_value_head6s_set_and_whose_histories(self):
        self.assertEqual(C.parse_spec('/d=0.5:8:1:all'), C.Spec(Path('/d'), .5, 8, 1, 'all'))
        self.assertEqual(C.parse_spec('/d'), C.Spec(Path('/d'), 1., 0, 0, 'net'))
        self.assertEqual(C.parse_spec('/d=:8'), C.Spec(Path('/d'), 1., 8, 0, 'net'))
        for bad in ('/d=0', '/d=-1', '/d=1:-8', '/d=1:8:-1', '/d=1:8:0:house', '/d=x', '=1:8'):
            with self.assertRaises(ValueError, msg=bad):
                C.parse_spec(bad)

    def test_a_deck_held_out_takes_every_game_it_sat_in_either_seat(self):
        decks = {game: [f'deck-{game % 3}', 'house'] for game in range(9)}
        decks[5] = ['house', 'deck-1']
        chosen = part(decks, hold=4)
        self.assertEqual(C.assign_splits([chosen], ['deck-1']), {})
        self.assertEqual(dict(zip(chosen.games, chosen.splits)), {
            0: C.GAME_HOLD_OUT, 1: C.DECK_HOLD_OUT, 2: C.TRAIN, 3: C.TRAIN, 4: C.DECK_HOLD_OUT,
            5: C.DECK_HOLD_OUT, 6: C.TRAIN, 7: C.DECK_HOLD_OUT, 8: C.GAME_HOLD_OUT})
        # Without held decks only the game modulus holds out.
        C.assign_splits([chosen], [])
        self.assertEqual([game for game, split in zip(chosen.games, chosen.splits) if split != C.TRAIN], [0, 4, 8])

    def test_held_decks_are_one_in_n_by_key_hash_and_the_named(self):
        decks = {game: [f'deck-{game}', None] for game in range(10)}
        first = C.held_out_decks([part(decks)], 4)
        self.assertEqual(len(first), 3)
        # The choice depends on the keys alone, not on which games or sets hold them.
        again = C.held_out_decks([part({game + 50: seats for game, seats in reversed(decks.items())})], 4)
        self.assertEqual(first, again)
        self.assertEqual(C.held_out_decks([part(decks)], 0, ['deck-x']), ['deck-x'])
        self.assertEqual(set(C.held_out_decks([part(decks)], 4, ['deck-x'])), set(first) | {'deck-x'})

    def test_games_without_seated_decks_are_refused_unless_allowed(self):
        decks = {game: ['deck-1', 'deck-2'] for game in range(4)}
        decks[2] = None
        chosen = part(decks, hold=4)
        with self.assertRaisesRegex(ValueError, 'allow-games-without-decks'):
            C.assign_splits([chosen], ['deck-9'])
        self.assertEqual(C.assign_splits([chosen], ['deck-9'], allow_unknown=True), {'set-4': 1})
        self.assertEqual(chosen.splits, [C.GAME_HOLD_OUT, C.TRAIN, C.TRAIN, C.TRAIN])
        # With no deck held out, nothing can leak.
        self.assertEqual(C.assign_splits([chosen], []), {'set-4': 1})

    def test_thinking_depth_is_the_one_prepare_policy_targets_reads_with(self):
        batch = dict(is_decision=torch.tensor([[True], [True], [True], [False], [True]]),
                     thinking_steps=torch.tensor([[2], [0], [3], [2], [2]]),
                     source_kind=torch.tensor([[0], [0], [1], [0], [4]]))
        self.assertEqual(frame_k(batch, 0, CPU).tolist(), [2, 1, 1, 0, 1])

    def test_metrics(self):
        value = np.array([.1, .2, .7, .9, .5, .5])
        outcome = np.array([0., 0., 1., 1., 1., 0.])
        frames = dict(value=value, outcome=outcome, position=np.array([0, 1, 2, 0, 1, 2]),
                      length=np.array([3, 3, 3, 3, 3, 3]), certified=np.array([1, 0, 1, 0, 0, 0], dtype=bool))
        summary = metrics.summary(frames)
        squared = (value - outcome) ** 2
        self.assertAlmostEqual(summary['brier'], squared.mean())
        self.assertAlmostEqual(summary['value_loss'], .5 * squared.mean())
        self.assertAlmostEqual(summary['explained_variance'], 1 - (outcome - value).var() / outcome.var())
        # The last third of a 3-frame history is its frame 2.
        self.assertEqual(summary['last_third_frames'], 2)
        self.assertAlmostEqual(summary['explained_variance_last_third'], 1 - np.var([.3, -.5]) / np.var([1., 0.]))
        self.assertAlmostEqual(summary['explained_variance_certified_decisions'], 1 - np.var([-.1, .3]) / .25)
        # Bins: .1 | .2 | .5 .5 | .7 | .9 -> |.1-0| + |.2-0| + |1-1| + |.7-1| + |.9-1|, over 6 frames.
        self.assertAlmostEqual(summary['calibration_error_10_bins'], (.1 + .2 + 0 + .3 + .1) / 6)
        self.assertIsNone(metrics.explained_variance(np.zeros(3), np.ones(3)))
        fit = dict(summary, value_loss=.1)
        game = dict(summary, value_loss=.101, explained_variance=.6, explained_variance_last_third=.7, brier=.17,
                    calibration_error_10_bins=.02)
        verdict = metrics.step_a(game, dict(explained_variance=.56), fit)
        self.assertTrue(verdict['all_passed'], verdict)
        self.assertAlmostEqual(verdict['checks']['fit_gap_relative']['value'], .01)
        failed = metrics.step_a(dict(game, brier=.18), None, fit)
        self.assertFalse(failed['all_passed'])
        self.assertFalse(failed['checks']['brier']['passed'])
        self.assertIsNone(failed['checks']['deck_explained_variance_below_game']['passed'])


class Training(unittest.TestCase):
    """Two collections: the newest (domain 0, game ids 0 modulo 4 and deck-1's games held out) and
    another the house played in part (domain 1, all seats), whose games all ended in a win; and a
    third without seated decks."""

    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = Path(cls.directory.name)
        for name in 'abc':
            (root / name).mkdir()
        cls.newest, cls.source, cls.admission = write_collection(root / 'a', small_net(814))
        # Converted before ready markers named seated decks.
        cls.bare, cls.bare_source, cls.bare_admission = write_collection(root / 'c', small_net(814), seed=11)
        cls.decks = {game: [f'deck-{game % 3}', 'house'] for game in range(GAMES)}
        write_decks(cls.newest, cls.decks)

        def won(row):
            row['outcome'] = 1.
        cls.other, _, _ = write_collection(root / 'b', small_net(814), seed=9, house_games=(1, 2), edit=won)
        write_decks(cls.other, {game: ['deck-7', 'house'] for game in range(GAMES)})
        cls.out = root / 'critic' / 'net.pt'
        cls.arguments = ['--init', str(cls.source), '--data', f'{cls.newest}=1:4:0',
                         '--data', f'{cls.other}=0.5:0:1:all', '--deck-hold-out-every', '0', '--holdout-floor', '0', '--hold-by', 'game',
                         '--hold-out-deck', 'deck-1', '--epochs', '2', '--histories-per-step', '3', '--lanes', '2',
                         '--unroll', '3', '--lr', '1e-3', '--intercept-lr', '.1', '--loader-workers', '0',
                         '--device', 'cpu', '--seed', '3', '--no-advantage-head']
        with redirect_stdout(io.StringIO()):
            cls.report = main(cls.arguments + ['--out', str(cls.out), '--report', str(root / 'report.json')])
        cls.report_file = root / 'report.json'

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def open(self, path, seats='net'):
        dataset = D.TrajectoryDataset4(path, unroll_len=3)
        self.addCleanup(dataset.store.close)
        return C.open_part(C.Spec(path, seats=seats), dataset)

    def test_net_seats_keep_the_histories_the_net_played(self):
        self.assertEqual(sorted(self.open(self.other).games), [0, 3, 4, 5, 6, 7, 8])
        self.assertEqual(sorted(self.open(self.other, 'all').games), list(range(GAMES)))

    def test_two_datasets_collate_together_as_the_python_collation_of_their_rows(self):
        from test_critic5_speed import python_batch, same_bits, same_tensors
        mixture = C.Mixture([self.open(self.newest), self.open(self.other, 'all')])
        self.addCleanup(mixture.close)
        self.assertEqual(mixture.offsets[1], len(mixture.parts[0].dataset))
        batches = [[0, mixture.offsets[1]], [1, -1], [mixture.offsets[1] + 2, 3], [-1, mixture.offsets[1] + 1]]
        serial = list(mixture.batches(batches))
        self.assertEqual(len(serial), len(batches))
        for indices, batch in serial:
            # Each lane's rows come from its own dataset; an exhausted lane is padded like part 0's.
            same_bits(self, python_batch(mixture, indices), batch)
        mixture.close()
        mixture.threads = 2
        for (indices, one), (same, other) in zip(serial, mixture.batches(batches)):
            self.assertEqual(indices, same)
            same_tensors(self, one, other)

    def test_the_report_splits_and_measures_the_newest_collection(self):
        report = self.report
        newest, other = report['sets']
        # deck-1 sat in games 1, 4 and 7; games 0 and 8 are 0 modulo 4.
        self.assertEqual({name: split['histories'] for name, split in newest['splits'].items()},
                         {C.TRAIN: 4, C.GAME_HOLD_OUT: 2, C.DECK_HOLD_OUT: 3, C.OTHER_FOLD: 0})
        self.assertEqual({name: split['histories'] for name, split in other['splits'].items()},
                         {C.TRAIN: 9, C.GAME_HOLD_OUT: 0, C.DECK_HOLD_OUT: 0, C.OTHER_FOLD: 0})
        self.assertEqual((report['held_out_decks'], report['named_decks_never_seated']), (['deck-1'], []))
        self.assertEqual(report['after']['fit']['frames'], newest['splits'][C.TRAIN]['frames'])
        self.assertEqual(report['after']['game_hold_out']['frames'], newest['splits'][C.GAME_HOLD_OUT]['frames'])
        self.assertEqual(report['after']['deck_hold_out']['frames'], newest['splits'][C.DECK_HOLD_OUT]['frames'])
        self.assertGreater(report['after']['game_hold_out']['certified_decisions'], 0)
        self.assertEqual(report['steps'], 2 * 5)
        self.assertEqual(set(report['step_a']['checks']), set(metrics.STEP_A))
        # The other set always won: its intercept rises; domain 0 has none.
        self.assertEqual(report['intercepts'][0], 0.)
        self.assertGreater(report['intercepts'][1], .5)
        self.assertEqual(json.loads(self.report_file.read_text())['steps'], report['steps'])

    def test_the_checkpoint_is_a_critic_whose_policy_heads_never_moved(self):
        saved = torch.load(self.out, map_location='cpu', weights_only=False)
        source = torch.load(self.source, map_location='cpu', weights_only=False)
        self.assertEqual(saved['critic5']['kind'], self.report['kind'])
        self.assertNotIn('optimizer', saved)
        for key in ('config', 'encoder_version', 'trajectory_version', 'sampling_version', 'structure'):
            self.assertEqual(saved[key], source[key], key)
        critic = load_policy(saved, CPU)
        # What a value read never reaches (policy heads), found by a gradient of its own.
        probe = load_policy(source, CPU)
        dataset = D.TrajectoryDataset4(self.newest, unroll_len=3)
        self.addCleanup(dataset.store.close)
        batch = Batch(D.collate_trajectories([dataset[0], dataset[1]]))
        memory = torch.zeros(2, M.RECURRENT_SLOTS, probe.cfg.d_model)
        self.assertTrue(bool(batch['is_decision'].any()))
        critic_values(probe, batch, memory, CPU)[0].sum().backward()
        probe.clear_structure()
        idle = {name for name, parameter in probe.named_parameters() if parameter.grad is None}
        self.assertTrue(idle)
        moved = {name for name, parameter in critic.named_parameters()
                 if not torch.equal(parameter.detach(), source['state_dict'][name])}
        self.assertEqual(moved & idle, set())
        self.assertTrue(any(name.startswith('seat_value_head.') for name in moved))
        self.assertTrue(any(not name.startswith('seat_value_head.') for name in moved))
        self.assertEqual(self.report['parameters']['untouched'] + self.report['parameters']['trained'],
                         len(list(critic.parameters())))

    def test_its_values_are_the_ones_prepare_policy_targets_reads(self):
        critic = load_policy(torch.load(self.out, map_location='cpu', weights_only=False), CPU)
        policy = load_policy(torch.load(self.source, map_location='cpu', weights_only=False), CPU)
        judged = D.TrajectoryDataset4(self.newest, unroll_len=3)
        self.addCleanup(judged.store.close)
        report = prepare_policy_targets(policy, judged, CPU, batch_size=2, board_chunk=0, critic=critic)
        cache = judged.ppo_cache
        mask = cache['actor_mask']
        raw = cache['advantages'] * report['advantage_std_before_normalization'] \
            + report['advantage_mean_before_normalization']
        mine = self.open(self.newest)
        C.assign_splits([mine], [])
        mixture = C.Mixture([mine])
        frames = collect(critic, mixture, mixture.histories(0), mixture.prefixes(), CPU, 3,
                         probability_contract(judged.meta))
        values = np.full(cache['returns'].shape, np.nan, dtype=np.float32)
        values[frames['segment'], frames['step']] = frames['value']
        self.assertGreater(int(mask.sum()), 0)
        np.testing.assert_allclose(values[mask], (cache['returns'] - raw)[mask], rtol=0, atol=2e-5)
        # The certified frames it marks are the ones PPO trains on.
        marked = np.zeros(mask.shape, dtype=bool)
        marked[frames['segment'], frames['step']] = frames['certified']
        np.testing.assert_array_equal(marked, mask)

    def test_ppo_reads_this_critic_on_a_collection_it_trained_on_only_when_told(self):
        from recurrent_ppo4.driver import main as ppo
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))

        def run(output, data, source, admission, *extra):
            args = ['train_rl4', '--init', str(source), '--rollout-data', str(data), '--admission', str(admission),
                    '--batch-size', '2', '--unroll', '3', '--device', 'cpu', '--episode-batch', '3', '--lr', '1e-4',
                    '--target-kl', '1', '--max-steps', '1', '--loader-workers', '0',
                    '--critic-checkpoint', str(self.out), '--out', str(output), *extra]
            with patch('sys.argv', args), redirect_stdout(io.StringIO()), \
                    patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                    patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
                ppo()
            return torch.load(output / 'net.pt', weights_only=False)['full_ppo_contract']

        newest = (self.newest, self.source, self.admission)
        with self.assertRaisesRegex(ValueError, 'trained on this collection.*--critic-same-collection'):
            run(root / 'refused', *newest)
        self.assertFalse((root / 'refused').exists())
        contract = run(root / 'allowed', *newest, '--critic-same-collection')
        self.assertIs(contract['critic_same_collection'], True)
        self.assertEqual(contract['critic_checkpoint_sha256'], file_digest(self.out))
        # A collection it never trained on needs no flag, and takes none.
        bare = (self.bare, self.bare_source, self.bare_admission)
        with self.assertRaisesRegex(ValueError, 'was not trained on this collection'):
            run(root / 'flagged', *bare, '--critic-same-collection')
        self.assertNotIn('critic_same_collection', run(root / 'other', *bare))
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit), patch(
                'sys.argv', ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.newest),
                             '--admission', str(self.admission), '--out', str(root / 'x'), '--critic-same-collection']):
            ppo()

    def test_hold_outs_the_newest_collection_cannot_measure_or_unmarked_games_are_refused(self):
        with tempfile.TemporaryDirectory() as directory, redirect_stdout(io.StringIO()):
            out = ['--out', str(Path(directory) / 'net.pt')]
            with self.assertRaisesRegex(ValueError, 'no game seated a held-out deck'):
                main([value.replace('deck-1', 'deck-7') for value in self.arguments] + out)
            with self.assertRaisesRegex(ValueError, 'sat in most of its games'):
                main([value.replace('deck-1', 'house') for value in self.arguments] + out)
            # A deck hold-out by default, but no marker names a seated deck: never a silent run without one.
            with self.assertRaisesRegex(ValueError, 'no ready marker names seated decks'):
                main(['--init', str(self.source), '--data', f'{self.bare}=1:4:0', '--unroll', '3',
                      '--loader-workers', '0', '--device', 'cpu', '--holdout-floor', '0', '--hold-by', 'game'] + out)
            bare = ['--data', f'{self.bare}=1:0:1:all']
            with self.assertRaisesRegex(ValueError, 'allow-games-without-decks'):
                main(self.arguments + bare + out)
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                main(['--init', str(self.source), '--data', f'{self.newest}=1:0:0'] + out)
            self.assertFalse(Path(out[1]).exists())


if __name__ == '__main__':
    unittest.main()
