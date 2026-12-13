"""Kritiker 2 (W8a, W8): the learner levers' gates and the trainer's stage 1.

Every flag of that work has a test here: `--condition` (and its warm-start check on the CPU),
`--bake-condition`, `--endgame-weight`, `--calibration-share`, `--follow`, `--raw-head` with
`--measure-only`, `--move-head`, `--mixed-target-weight`, `--bench-steps` and `--precision-gate`.
"""
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import numpy as np
import torch

import model4 as M
from critic5 import condition, crossfit, mixed, metrics
from critic5.driver import HEADS_KEY, arguments, interleave, main
from critic5.fit import ENDGAME_CYCLES, TURN_UNIT, endgame_labels, endgame_loss
from critic5.pack import Follower
from recurrent_ppo4.checkpoint import load_policy
from test_critic5_plan6 import two_layer_net, write_markers
from test_critic_prefit4 import GAMES, write_collection
from trajectory_store4 import _native


def named_deal(prefix, game, fold):
    """A deck name `prefix-GAME-N` that puts `game`'s deal in `fold`."""
    return next(name for name in (f'{prefix}-{game}-{number}' for number in range(99))
                if crossfit.fold_of(crossfit.deal_key(None, [name, 'house'])) == fold)


def markers_for(data, prefix='deal', fold='A', **fields):
    """Ready markers whose deals are all fold `fold`'s (so a `--fold` keeps them), with extra marker fields."""
    (data / 'ready').mkdir()
    for game in range(GAMES):
        entry = dict(game_id=game, seated_decks=[named_deal(prefix, game, fold), 'house'],
                     seated_pilots=['baylee', 'house'])
        entry.update({name: value(game) if callable(value) else value for name, value in fields.items()})
        (data / 'ready' / f'game-{game:06d}.json').write_text(json.dumps(entry))


class Condition(unittest.TestCase):
    def test_labels_name_the_house_level_and_the_mode_where_the_marker_has_them(self):
        self.assertEqual(condition.opponent_label('baylee'), 'net')
        self.assertEqual(condition.opponent_label('house'), 'house')
        self.assertEqual(condition.opponent_label('house', 'expert'), 'house:expert')
        self.assertEqual(condition.opponent_label('house', 'nonsense'), 'house')
        self.assertEqual(condition.opponent_label('llm:m@low'), 'llm')
        self.assertEqual(condition.opponent_label('mixed'), 'mixed')
        self.assertEqual(condition.opponent_label('anything'), 'unknown')
        self.assertEqual(condition.mode_label('argmax'), 'argmax')
        self.assertEqual(condition.mode_label(None), 'unknown')
        # One level for all opponents, else none.
        self.assertEqual(condition.seat_level(['expert', None], 1), 'expert')
        self.assertEqual(condition.seat_level([None, 'expert', 'sharp'], 0), None)
        self.assertIsNone(condition.seat_level(None, 0))

    def test_the_hook_adds_the_vector_to_the_seat_summaries_and_a_bake_is_the_same_function(self):
        net = two_layer_net(3)
        width = net.cfg.d_model
        features = torch.randn(2, 8, 2 * width)
        plain = net.seat_value_head(features)
        injection = condition.install(net)
        self.assertIs(condition.install(net), injection)
        # Without a vector the readout is untouched.
        self.assertTrue(torch.equal(net.seat_value_head(features), plain))
        vector = torch.randn(2, width)
        injection.vector = vector
        hooked = net.seat_value_head(features)
        injection.vector = None
        self.assertFalse(torch.allclose(hooked, plain))
        # One vector on every frame of every lane, baked: the same values from the plain readout.
        same = vector[:1].expand(2, -1)
        injection.vector = same
        hooked = net.seat_value_head(features)
        injection.vector = None
        baked = two_layer_net(3)
        baked.load_state_dict(condition.bake_state(net.state_dict(), vector[0], width))
        self.assertTrue(torch.allclose(baked.seat_value_head(features), hooked, atol=1e-5))

    def test_tables_start_at_zero_and_the_state_round_trips(self):
        table = condition.Condition(8)
        self.assertEqual(float(table.vector(torch.tensor([3]), torch.tensor([2])).detach().abs().max()), 0.)
        with torch.no_grad():
            table.opponent.weight[3] = 1.
        other = condition.Condition(8)
        other.load(table.state())
        self.assertTrue(torch.equal(other.opponent.weight, table.opponent.weight))
        broken = table.state()
        broken['opponents'] = broken['opponents'][:-1]
        with self.assertRaises(ValueError):
            condition.Condition(8).load(broken)


class Mixed(unittest.TestCase):
    def test_lambda_returns_of_a_hand_example(self):
        values = torch.tensor([.5, .25, .75])
        # lam 1: the outcome everywhere; lam 0: the next frame's value; the last frame is the outcome.
        self.assertTrue(torch.equal(mixed.lambda_returns(values, 1., 1.), torch.ones(3)))
        self.assertTrue(torch.allclose(mixed.lambda_returns(values, 1., 0.), torch.tensor([.25, .75, 1.])))
        # lam .5: G2 = 1; G1 = .5 * .75 + .5 * 1 = .875; G0 = .5 * .25 + .5 * .875 = .5625
        self.assertTrue(torch.allclose(mixed.lambda_returns(values, 1., .5), torch.tensor([.5625, .875, 1.])))
        self.assertTrue(torch.allclose(mixed.mixed_target(torch.tensor([.5]), 1., .5), torch.tensor([.75])))

    def test_the_ema_net_follows_the_net(self):
        net = torch.nn.Linear(2, 1)
        ema = mixed.Ema(net, .5)
        with torch.no_grad():
            net.weight.fill_(2.)
            start = ema.net.weight.clone()
        ema.update(net)
        self.assertTrue(torch.allclose(ema.net.weight, .5 * start + 1.))
        self.assertFalse(any(parameter.requires_grad for parameter in ema.net.parameters()))


class Endgame(unittest.TestCase):
    def batch(self, turns, seats=2):
        seat_feat = torch.zeros(1, len(turns), 8, M.SEAT_FEAT_WIDTH)
        seat_feat[..., :seats, M.SEAT_FEAT_PRESENT] = 1
        global_feat = torch.zeros(1, len(turns), M.GLOBAL_FEAT_WIDTH)
        global_feat[0, :, 0] = torch.tensor(turns, dtype=torch.float32) * TURN_UNIT
        return dict(global_feat=global_feat, seat_feat=seat_feat, step_valid=torch.ones(1, len(turns), dtype=torch.bool))

    def test_a_frame_within_two_turn_cycles_of_the_games_end_is_the_label(self):
        # Two seats: within 2 * 2 turns of the end (turn 10) is the label.
        batch = self.batch([1, 5, 6, 7, 10])
        info = dict(end_turn=torch.tensor([10.]), weight=torch.ones(1))
        label, usable = endgame_labels(batch, info, torch.device('cpu'))
        self.assertEqual(label[0].tolist(), [0., 0., 1., 1., 1.])
        self.assertEqual(ENDGAME_CYCLES, 2)
        self.assertTrue(bool(usable.all()))

    def test_a_game_without_a_known_end_has_no_label_and_no_loss(self):
        batch = self.batch([1, 5])
        info = dict(end_turn=torch.tensor([float('nan')]), weight=torch.ones(1))
        _, usable = endgame_labels(batch, info, torch.device('cpu'))
        self.assertFalse(bool(usable.any()))
        outputs = type('Outputs', (), dict(endgame=torch.zeros(1, 2)))
        total, frames = endgame_loss(outputs, batch, info, torch.device('cpu'))
        self.assertEqual(float(total), 0.)
        self.assertEqual(float(frames), 0.)


class Driver(unittest.TestCase):
    """The flags on a small collection (CPU)."""

    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = cls.root = Path(cls.directory.name)
        cls.data, cls.source, _ = write_collection(root, two_layer_net(7))
        markers_for(cls.data, play_mode=lambda game: 'argmax' if game % 2 else 'sample',
                    pilot_levels=lambda game: [None, 'expert'])
        cls.arguments = ['--init', str(cls.source), '--data', f'{cls.data}=1:4:0', '--deck-hold-out-every', '0',
                         '--holdout-floor', '0', '--hold-by', 'game', '--epochs', '1', '--histories-per-step', '2',
                         '--lanes', '2', '--unroll', '3', '--loader-workers', '0', '--device', 'cpu', '--seed', '3',
                         '--lr-lower', '1e-3', '--lr-upper', '1e-3', '--lr-heads', '1e-3', '--min-cell-frames', '5',
                         '--bootstrap-draws', '20', '--torch-threads', '1', '--fold', 'A']

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def run_main(self, name, *extra, arguments=None):
        out = self.root / name / 'critic.pt'
        printed = io.StringIO()
        with redirect_stdout(printed):
            report = main((self.arguments if arguments is None else arguments) + ['--out', str(out), *extra])
        return report, torch.load(out, map_location='cpu', weights_only=False), printed.getvalue()

    # --- --condition ---------------------------------------------------------------------------------

    def test_the_markers_name_each_historys_opponent_class_and_mode(self):
        report, saved, _ = self.run_main('cond-read', '--max-steps', '1', '--condition', 'on')
        self.assertIsNotNone(report['warm_start'])
        # The house sat opposite at level expert (`pilot_levels`), so the rows are house:expert.
        from critic5.data import open_part
        from critic5 import fit
        import dataset4 as D
        dataset = D.TrajectoryDataset4(self.data, split='train', encoder_version=7, unroll_len=3, max_shards=0)
        self.addCleanup(dataset.store.close)
        from critic5.data import Spec
        part = open_part(Spec(self.data, seats='all'), dataset)
        self.assertEqual({row[0] for row in part.conditions}, {'house:expert'})
        self.assertEqual({row[1] for row in part.conditions}, {'argmax', 'sample'})

    def test_condition_on_passes_the_warm_start_check_trains_the_tables_and_keeps_the_state_dict_strict(self):
        report, saved, printed = self.run_main('cond', '--max-steps', '2', '--condition', 'on', '--lr-heads', '1e-2')
        self.assertLess(report['warm_start']['zero_tables'], 1e-5)
        self.assertGreater(report['warm_start']['moved_tables'], 0.)
        self.assertIn('warm start: zero tables', printed)
        kept = saved[HEADS_KEY]['condition']
        self.assertEqual(kept['opponents'], list(condition.OPPONENTS))
        # The rows of the data's classes moved; the ones it never met stayed at zero.
        self.assertGreater(float(kept['tables']['opponent.weight'][condition.OPPONENTS.index('house:expert')].abs().max()), 0.)
        self.assertEqual(float(kept['tables']['opponent.weight'][condition.OPPONENTS.index('llm')].abs().max()), 0.)
        # `load_policy` reads the state dict strictly, as it does for any critic.
        load_policy(saved, torch.device('cpu'))

    def test_condition_off_adds_nothing_to_the_checkpoint_or_the_report(self):
        report, saved, _ = self.run_main('plain', '--max-steps', '1')
        self.assertIsNone(saved[HEADS_KEY]['condition'])
        self.assertIsNone(saved[HEADS_KEY]['endgame'])
        self.assertIsNone(saved[HEADS_KEY]['platt'])
        self.assertIsNone(report['condition'])

    def test_a_baked_condition_is_the_hooked_net_for_that_class(self):
        report, saved, _ = self.run_main('bake', '--max-steps', '2', '--condition', 'on', '--lr-heads', '1e-2',
                                         '--bake-condition', 'house:expert,sample')
        baked = torch.load(self.root / 'bake' / 'critic.baked.pt', map_location='cpu', weights_only=False)
        self.assertEqual(baked['baked_condition'], 'house:expert,sample')
        tables = saved[HEADS_KEY]['condition']['tables']
        vector = (tables['opponent.weight'][condition.OPPONENTS.index('house:expert')]
                  + tables['mode.weight'][condition.MODES.index('sample')])
        expected = condition.bake_state(saved['state_dict'], vector, saved['state_dict']['seat_value_head.0.weight'].shape[1] // 2)
        self.assertTrue(torch.equal(expected['seat_value_head.0.bias'], baked['state_dict']['seat_value_head.0.bias']))
        self.assertFalse(torch.equal(saved['state_dict']['seat_value_head.0.bias'],
                                     baked['state_dict']['seat_value_head.0.bias']))

    def test_bake_needs_a_condition_and_known_rows(self):
        for bad in (['--bake-condition', 'house,sample'], ['--condition', 'on', '--bake-condition', 'x,sample'],
                    ['--condition', 'on', '--bake-condition', 'house,x']):
            with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                arguments(self.arguments + ['--out', 'x'] + bad)

    # --- --endgame-weight ----------------------------------------------------------------------------

    def test_the_endgame_head_trains_and_is_saved_beside_the_heads(self):
        report, saved, printed = self.run_main('endgame', '--max-steps', '2', '--endgame-weight', '.5',
                                               '--log-every', '1')
        self.assertEqual(report['endgame']['weight'], .5)
        self.assertIsNotNone(report['endgame']['last_train_ce'])
        self.assertIn('endgame_ce=', printed)
        self.assertEqual(set(saved[HEADS_KEY]['endgame']), {'weight', 'bias'})
        with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
            arguments(self.arguments + ['--out', 'x', '--endgame-weight', '-1'])

    # --- --calibration-share -------------------------------------------------------------------------

    def test_a_calibration_split_is_held_out_and_carries_the_platt_layer(self):
        report, saved, _ = self.run_main('calibration', '--max-steps', '1', '--calibration-share', '85')
        splits = report['sets'][0]['splits']
        self.assertGreater(splits['calibration']['histories'], 0)
        self.assertGreater(splits['train']['histories'], 0)
        total = sum(entry['histories'] for entry in splits.values())
        self.assertEqual(total, report['sets'][0]['histories'])
        # The layer is Platt per format x seat count, fitted on that split only, and kept in the checkpoint.
        self.assertEqual([level['fields'] for level in saved[HEADS_KEY]['platt']], [list(fields) for fields in metrics.K2_LEVELS])
        reading = report['k2']
        self.assertEqual(set(reading), {'raw', 'platt', 'k1_reading'})
        self.assertIn('per_format', reading['platt'])
        self.assertIn('cells_ok', reading['platt'])
        self.assertIn('ece_le_0_03_per_format', reading['k1_reading']['checks'])
        # The calibration deals are no game hold-out and are not trained on.
        self.assertEqual(report['fold']['fold'], 'A')

    def test_the_share_changes_no_split_where_it_is_zero(self):
        left = self.run_main('share0', '--max-steps', '1')[0]['sets'][0]['splits']
        self.assertNotIn('calibration', left)

    def test_split_functions(self):
        keys = [f'key-{number}' for number in range(400)]
        share = sum(crossfit.calibration_of(key) < 8 for key in keys) / len(keys)
        self.assertTrue(.03 < share < .15, share)
        self.assertEqual(crossfit.calibration_of('a'), crossfit.calibration_of('a'))

    # --- --measure-only --raw-head -------------------------------------------------------------------

    def test_a_plain_nets_own_head_is_measured_as_read_with_k0s_keys(self):
        report_path = self.root / 'k0.json'
        printed = io.StringIO()
        arguments_ = [argument for argument in self.arguments if argument not in ('--fold', 'A')]
        with redirect_stdout(printed):
            report = main(arguments_ + ['--measure-only', '--raw-head', '--report', str(report_path)])
        self.assertTrue(report['raw_head'])
        reading = json.loads(report_path.read_text())['k2']
        self.assertEqual(set(reading['raw']['per_format'][next(iter(reading['raw']['per_format']))]),
                         {'frames', 'ece', 'ev', 'brier', 'value_mean', 'outcome_mean', 'ev_last_third'})
        self.assertIn('cells', reading['platt'])
        with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
            arguments(self.arguments + ['--out', 'x', '--raw-head'])

    def test_a_trained_critic_is_measured_on_its_calibration_split_against_the_base_head(self):
        run, saved, _ = self.run_main('k1', '--max-steps', '1', '--calibration-share', '85')
        report_path = self.root / 'k1.json'
        with redirect_stdout(io.StringIO()):
            report = main(self.arguments + ['--init', str(self.root / 'k1' / 'critic.pt'), '--measure-only',
                                            '--reference', str(self.source), '--calibration-share', '85',
                                            '--report', str(report_path)])
        self.assertEqual(report['calibration_fitted_on'], 'calibration split')
        checks = report['k2']['k1_reading']['checks']
        self.assertIn('brier_gain_over_base_all', checks)
        self.assertIn('brier_gain_over_base_decisions', checks)
        self.assertIn('base policy', report['reference'])

    # --- --move-head, --mixed-target-weight -----------------------------------------------------------

    def test_the_move_head_flag(self):
        report = self.run_main('move-off', '--max-steps', '1', '--move-head', 'off')[0]
        self.assertFalse(report['settings']['advantage_head'])
        legacy = self.run_main('move-legacy', '--max-steps', '1')[0]
        self.assertTrue(legacy['settings']['advantage_head'])
        with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
            arguments(self.arguments + ['--out', 'x', '--move-head', 'fork'])

    def test_the_mixed_target_is_prepared_and_off(self):
        self.assertEqual(arguments(self.arguments + ['--out', 'x']).mixed_target_weight, 0.)
        with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
            arguments(self.arguments + ['--out', 'x', '--mixed-target-weight', '.5'])

    # --- --bench-steps, --precision-gate -------------------------------------------------------------

    def test_bench_steps_reports_the_rates_and_trains_nothing_to_keep(self):
        path = self.root / 'bench.json'
        arguments_ = [argument for argument in self.arguments if argument not in ('--fold', 'A')]
        with redirect_stdout(io.StringIO()):
            report = main(arguments_ + ['--bench-steps', '2', '--bench-warmup', '1', '--report', str(path)])
        for key in ('frames_per_s', 'decisions_per_s', 'seconds_per_step', 'data_wait_fraction', 'lanes', 'precision'):
            self.assertIn(key, report)
        self.assertEqual(report['steps'], 2)
        self.assertEqual(len(report['steps_detail']), 3)
        self.assertGreater(report['frames_per_s'], 0.)
        self.assertEqual(json.loads(path.read_text())['kind'], 'critic5_throughput_v1')

    def test_the_precision_gate_reads_both_gradients_and_follows_the_float32_one(self):
        path = self.root / 'gate.json'
        arguments_ = [argument for argument in self.arguments if argument not in ('--fold', 'A')]
        with redirect_stdout(io.StringIO()):
            report = main(arguments_ + ['--precision-gate', '2', '--report', str(path)])
        self.assertEqual(report['steps'], 2)
        self.assertEqual(report['tolerance'], .10)
        self.assertEqual(report['passed'], report['worst_relative_difference'] <= .10)
        self.assertTrue(all(-1.0001 <= row['cosine'] <= 1.0001 for row in report['steps_detail']))
        with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
            arguments(self.arguments + ['--precision-gate', '2', '--bench-steps', '2'])


MAIN_TREE = os.environ.get('K2_MAIN_TRAINER')


@unittest.skipUnless(MAIN_TREE, 'K2_MAIN_TRAINER names the trainer directory of origin/main')
class IdenticalToMain(unittest.TestCase):
    """With every Kritiker 2 flag off, the fit is origin/main's, bit for bit (float32), on the CPU and, where
    there is one, on the GPU."""

    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        cls.root = Path(cls.directory.name)
        cls.data, cls.source, _ = write_collection(cls.root, two_layer_net(7))
        markers_for(cls.data)

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def arguments(self, device, *extra):
        return ['--init', str(self.source), '--data', f'{self.data}=1:4:0', '--deck-hold-out-every', '0',
                '--holdout-floor', '0', '--hold-by', 'game', '--epochs', '2', '--histories-per-step', '2',
                '--lanes', '2', '--unroll', '3', '--loader-workers', '0', '--device', device, '--seed', '3',
                '--lr-lower', '1e-3', '--lr-upper', '1e-3', '--lr-heads', '1e-3', '--min-cell-frames', '5',
                '--bootstrap-draws', '20', '--torch-threads', '1', '--fold', 'A', *extra]

    def same_as_main(self, device, *extra):
        ours, theirs = self.root / f'ours-{device}.pt', self.root / f'main-{device}.pt'
        with redirect_stdout(io.StringIO()):
            main(self.arguments(device, '--out', str(ours), *extra))
        env = dict(os.environ, PYTHONPATH=MAIN_TREE)
        done = subprocess.run([sys.executable, str(Path(MAIN_TREE) / 'train_critic5.py'),
                               *self.arguments(device, '--out', str(theirs), *extra)], cwd=MAIN_TREE, env=env,
                              capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr[-2000:])
        left = torch.load(ours, map_location='cpu', weights_only=False)
        right = torch.load(theirs, map_location='cpu', weights_only=False)
        self.assertEqual(list(left['state_dict']), list(right['state_dict']))
        for key, value in left['state_dict'].items():
            self.assertTrue(torch.equal(value, right['state_dict'][key]), key)
        for key in ('domain',):
            self.assertTrue(torch.equal(left[HEADS_KEY][key], right[HEADS_KEY][key]), key)
        for key, value in left[HEADS_KEY]['adv_head'].items():
            self.assertTrue(torch.equal(value, right[HEADS_KEY]['adv_head'][key]), key)
        for name, table in left[HEADS_KEY]['pilots']['tables'].items():
            self.assertTrue(torch.equal(table, right[HEADS_KEY]['pilots']['tables'][name]), name)
        self.assertEqual(left['critic5']['after'], right['critic5']['after'])
        self.assertEqual(left['critic5']['epochs'], right['critic5']['epochs'])

    def test_cpu(self):
        self.same_as_main('cpu')

    def test_cpu_with_the_levers_main_has(self):
        self.same_as_main('cpu', '--board-chunk', '2', '--activation-checkpointing', 'off')

    @unittest.skipUnless(torch.cuda.is_available(), 'no GPU')
    def test_gpu(self):
        self.same_as_main('cuda')


class Follow(unittest.TestCase):
    """A pack that arrives in `--follow`'s directory joins the fit at a step boundary."""

    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = cls.root = Path(cls.directory.name)
        (root / 'a').mkdir()
        (root / 'b').mkdir()
        cls.first, cls.source, _ = write_collection(root / 'a', two_layer_net(7), seed=5)
        markers_for(cls.first, prefix='deal')
        cls.block, _, _ = write_collection(root / 'b', two_layer_net(7), seed=11)
        markers_for(cls.block, prefix='block')
        shutil.copy(cls.source, root / 'init.pt')
        cls.settings = ['--init', str(root / 'init.pt'), '--deck-hold-out-every', '0', '--holdout-floor', '0',
                        '--hold-by', 'game', '--epochs', '1', '--histories-per-step', '2', '--lanes', '2',
                        '--unroll', '3', '--loader-workers', '0', '--device', 'cpu', '--seed', '3', '--lr-lower', '1e-3',
                        '--lr-upper', '1e-3', '--lr-heads', '1e-3', '--min-cell-frames', '5', '--bootstrap-draws', '20',
                        '--torch-threads', '1', '--fold', 'A', '--before-cache', str(root / 'cache')]
        # The block's pack: a plan of a whole epoch over its set (all frames of its fit split), packed.
        cls.plan = root / 'plans' / 'block.json'
        with redirect_stdout(io.StringIO()):
            main(cls.settings + ['--data', f'{cls.block}=1:4:0:all', '--max-steps', '0', '--plan-steps', '99',
                                 '--plan-out', str(cls.plan)])
        cls.arrived = root / 'arrived'
        cls.arrived.mkdir()
        _native(['pack-run', '--plan', cls.plan, '--out', cls.arrived / 'block-0001'])

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def run_main(self, name, *extra):
        out = self.root / name / 'critic.pt'
        printed = io.StringIO()
        with redirect_stdout(printed):
            report = main(self.settings + ['--data', f'{self.first}=1:4:0:net', '--out', str(out), *extra])
        return report, torch.load(out, map_location='cpu', weights_only=False), printed.getvalue()

    def test_a_pack_joins_at_the_next_step_boundary_and_its_frames_train(self):
        empty = self.root / 'nothing'
        alone = self.run_main('alone', '--max-steps', '0', '--follow', str(empty))
        self.assertEqual(alone[0]['joins'], [])
        report, saved, printed = self.run_main('joined', '--max-steps', '0', '--follow', str(self.arrived),
                                               '--follow-every', '1')
        self.assertEqual([entry['step'] for entry in report['joins']], [1])
        self.assertIn('joined', printed)
        # A joined pack's long-menu rows come from its own cache, not from a scan of frames its pack does not hold.
        self.assertIn(f'read from {self.arrived / "block-0001" / "cache"}', printed)
        self.assertEqual(len(report['sets']), 2)
        self.assertGreater(report['steps'], alone[0]['steps'])
        # Its hold-outs are measured with the others'.
        self.assertEqual(len(report['other_sets']), 1)

    def test_a_measurement_over_followed_packs_spans_all_their_hold_outs(self):
        self.run_main('trained', '--max-steps', '2')
        critic = self.root / 'trained' / 'critic.pt'
        def measure(*extra):
            path = self.root / f'measure-{len(extra)}.json'
            with redirect_stdout(io.StringIO()):
                main(self.settings + ['--data', f'{self.first}=1:4:0:net', '--init', str(critic), '--measure-only', '--report', str(path), *extra])
            return json.loads(path.read_text())['raw']['summaries']['game_hold_out']['frames']
        # `--init` twice: the later one is the critic.
        alone = measure()
        pooled = measure('--follow', str(self.arrived))
        self.assertGreater(pooled, alone)

    def test_the_probes_open_the_followed_packs_and_the_tf32_gate_reads_like_the_float32_one(self):
        path = self.root / 'tf32-gate.json'
        with redirect_stdout(io.StringIO()):
            report = main(self.settings + ['--data', f'{self.first}=1:4:0:net', '--follow', str(self.arrived), '--precision-gate', '2',
                                           '--gate-candidate', 'tf32', '--report', str(path)])
        self.assertEqual((report['candidate'], report['steps'], report['passed']), ('tf32', 2, True))   # on the CPU TF32 is float32
        self.assertEqual(report['worst_loss_relative_difference'], 0.)
        self.assertIn('norm_tf32', report['steps_detail'][0])
        bench = self.root / 'bench-follow.json'
        with redirect_stdout(io.StringIO()):
            main(self.settings + ['--data', f'{self.first}=1:4:0:net', '--follow', str(self.arrived), '--bench-steps', '1', '--bench-warmup', '1',
                                  '--report', str(bench)])
        self.assertEqual(json.loads(bench.read_text())['steps'], 1)

    def test_a_resumed_fit_joins_the_packs_it_had_and_ends_where_the_whole_one_does(self):
        whole = self.run_main('whole', '--max-steps', '5', '--follow', str(self.arrived), '--follow-every', '1')
        state = self.root / 'state' / 'follow.resume'
        self.run_main('part', '--max-steps', '3', '--follow', str(self.arrived), '--follow-every', '1',
                      '--checkpoint-every', '3', '--checkpoint', str(state))
        saved = torch.load(state, map_location='cpu', weights_only=False)
        self.assertEqual(len(saved['joins']), 1)
        rest = self.run_main('rest', '--max-steps', '5', '--follow', str(self.arrived), '--follow-every', '1',
                             '--resume', str(state))
        self.assertIn('resumed at step=3', rest[2])
        for key, value in whole[1]['state_dict'].items():
            self.assertTrue(torch.equal(value, rest[1]['state_dict'][key]), key)
        self.assertEqual(whole[0]['joins'], rest[0]['joins'])

    def test_a_pack_with_a_gate_deal_in_another_sets_fit_is_refused(self):
        # The same deals in both sets: a deal the first set trains on is the block's calibration or gate.
        same = self.root / 'same'
        same.mkdir()
        data, _, _ = write_collection(same, two_layer_net(7), seed=13)
        markers_for(data, prefix='deal')
        plan = self.root / 'plans' / 'same.json'
        with redirect_stdout(io.StringIO()):
            main(self.settings + ['--data', f'{data}=1:3:0:all', '--max-steps', '0', '--plan-steps', '99',
                                  '--plan-out', str(plan)])
        arrived = self.root / 'arrived-same'
        arrived.mkdir()
        _native(['pack-run', '--plan', plan, '--out', arrived / 'block-0001'])
        with self.assertRaisesRegex(ValueError, 'gate deal must never train'):
            self.run_main('leak', '--max-steps', '0', '--follow', str(arrived), '--follow-every', '1')

    def test_a_join_delays_the_old_order_and_never_reorders_it(self):
        order = np.array([5, 3, 9, 1, 7, 2, 8])
        merged = interleave(order, 2, np.array([10, 11, 12]), np.random.default_rng(4))
        self.assertEqual(merged[:2].tolist(), [5, 3])
        self.assertEqual(sorted(merged.tolist()), sorted(order.tolist() + [10, 11, 12]))
        self.assertEqual([value for value in merged.tolist() if value < 10], order.tolist())
        again = interleave(order, 2, np.array([10, 11, 12]), np.random.default_rng(4))
        self.assertEqual(merged.tolist(), again.tolist())

    def test_follow_data_gives_the_pack_other_hold_outs(self):
        report, _, _ = self.run_main('override', '--max-steps', '0', '--follow', str(self.arrived), '--follow-every', '1',
                                     '--follow-data', '1.0:0:0:all')
        self.assertEqual(report['sets'][1]['hold'], 0)
        self.assertEqual(report['sets'][1]['domain'], 0)

    def test_the_follower_sees_a_pack_only_once_its_manifest_is_there(self):
        watched = self.root / 'watched'
        (watched / 'half').mkdir(parents=True)
        follower = Follower(watched)
        self.assertEqual(follower.poll(), [])
        (watched / 'half' / 'pack.json').write_text('{}')
        self.assertEqual([path.name for path in follower.poll()], ['half'])
        follower.take(watched / 'half')
        self.assertEqual(follower.poll(), [])
        self.assertEqual(Follower(self.root / 'absent').poll(), [])

    def test_follow_refuses_what_it_cannot_do(self):
        for bad in (['--pack', 'x'], ['--rate-out', 'x.npz'], ['--deck-hold-out-every', '4']):
            with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                arguments(self.settings + ['--data', f'{self.first}=1:4:0', '--out', 'x', '--follow', 'y', *bad])


if __name__ == '__main__':
    unittest.main()
