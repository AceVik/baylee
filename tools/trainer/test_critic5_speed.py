"""critic5's throughput paths change no number: batches made ahead by one loader over an epoch's
steps, the unroll's inputs and execution hints, the measuring passes' own lanes, the kept "before"
frames, and a run continued from its training state."""
import io
import math
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
import model4 as M
from critic5 import feed
from critic5.driver import HEADS_KEY, main
from critic5.fit import critic_outputs, frame_k
from recurrent_ppo4.checkpoint import load_policy
from recurrent_ppo4.episodes import lane_schedule
from test_critic5_plan6 import two_layer_net, write_markers
from test_critic_prefit4 import GAMES, write_collection


def same_tensors(case, left, right):
    case.assertEqual(list(left), list(right))
    for name in left:
        case.assertEqual(left[name].dtype, right[name].dtype, name)
        case.assertTrue(torch.equal(left[name], right[name]), name)


def close(case, left, right, tolerance, path='report'):
    """Two reports' numbers agree within `tolerance`; everything else is the same."""
    if isinstance(left, dict):
        case.assertEqual(sorted(left), sorted(right), path)
        for key in left:
            close(case, left[key], right[key], tolerance, f'{path}.{key}')
    elif isinstance(left, (list, tuple)):
        case.assertEqual(len(left), len(right), path)
        for number, (a, b) in enumerate(zip(left, right)):
            close(case, a, b, tolerance, f'{path}[{number}]')
    elif isinstance(left, torch.Tensor):
        case.assertTrue(torch.equal(left, right), path)
    elif isinstance(left, float) and isinstance(right, float):
        case.assertTrue((math.isnan(left) and math.isnan(right)) or abs(left - right) <= tolerance,
                        f'{path}: {left} != {right}')
    else:
        case.assertEqual(left, right, path)


class Speed(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = cls.root = Path(cls.directory.name)
        cls.data, cls.source, _ = write_collection(root, two_layer_net(7))
        write_markers(cls.data, {game: [f'deal-{game}', 'house'] for game in range(GAMES)},
                      lambda game: ['baylee', 'house'])
        cls.arguments = ['--init', str(cls.source), '--data', f'{cls.data}=1:4:0', '--deck-hold-out-every', '0',
                         '--holdout-floor', '0', '--hold-by', 'game', '--epochs', '1', '--histories-per-step', '3',
                         '--lanes', '2', '--unroll', '3', '--loader-workers', '0', '--device', 'cpu', '--seed', '3',
                         '--lr-lower', '1e-3', '--lr-upper', '1e-3', '--lr-heads', '1e-3', '--min-cell-frames', '5',
                         '--bootstrap-draws', '20', '--torch-threads', '1', '--max-steps', '2']
        cls.plain = cls.run_main('plain', '--prefetch-chunks', '0')

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    @classmethod
    def run_main(cls, name, *extra):
        """`(report, saved checkpoint, printed)` of a run into its own directory."""
        out = cls.root / name / 'critic.pt'
        printed = io.StringIO()
        with redirect_stdout(printed):
            report = main(cls.arguments + ['--out', str(out), *extra])
        return report, torch.load(out, map_location='cpu', weights_only=False), printed.getvalue()

    def same_critic(self, left, right):
        for key, value in left[1]['state_dict'].items():
            self.assertTrue(torch.equal(value, right[1]['state_dict'][key]), key)
        self.assertTrue(torch.equal(left[1][HEADS_KEY]['domain'], right[1][HEADS_KEY]['domain']))
        for key, value in left[1][HEADS_KEY]['adv_head'].items():
            self.assertTrue(torch.equal(value, right[1][HEADS_KEY]['adv_head'][key]), key)
        close(self, left[1][HEADS_KEY]['pilots'], right[1][HEADS_KEY]['pilots'], 0., 'pilots')
        self.assertEqual(left[0]['epochs'], right[0]['epochs'])
        self.assertEqual(left[0]['steps'], right[0]['steps'])
        self.assertEqual(left[0]['after'], right[0]['after'])
        self.assertEqual(left[0]['before'], right[0]['before'])

    def dataset(self, workers=0):
        saved = torch.load(self.source, map_location='cpu', weights_only=False)
        dataset = D.TrajectoryDataset4(self.data, split='train', encoder_version=saved['encoder_version'],
                                       unroll_len=3, max_shards=0)
        self.addCleanup(dataset.store.close)
        dataset.collate_workers = workers
        return dataset, saved

    def test_one_stream_over_the_steps_gives_each_step_its_own_batches_in_order(self):
        for workers in (0, 2):
            dataset, _ = self.dataset(workers)
            histories = [list(history) for history in dataset.trajectories]
            groups = [histories[start:start + 3] for start in range(0, len(histories), 3)]
            self.assertGreater(len(groups), 1)
            for depth in (0, 1, 3):
                # Each step's last history goes apart, in one lane.
                steps = feed.Steps(dataset, [[(group[:-1], 2), (group[-1:], 1)] for group in groups],
                                   torch.device('cpu'), depth)
                try:
                    for group in groups:
                        alone = (list(D.collated_batches(dataset, lane_schedule(group[:-1], 2)))
                                 + list(D.collated_batches(dataset, lane_schedule(group[-1:], 1))))
                        ahead = [chunk for part in steps.next_step() for chunk in part]
                        self.assertEqual(len(alone), len(ahead))
                        for (indices, batch), (staged_indices, staged, inputs) in zip(alone, ahead):
                            self.assertEqual(list(indices), list(staged_indices))
                            same_tensors(self, batch, staged)
                            self.assertIsInstance(inputs, feed.Inputs)
                    self.assertEqual(list(steps.stream), [])
                finally:
                    steps.close()

    def test_a_stream_left_early_or_broken_stops_its_thread_and_hands_the_error_over(self):
        def broken():
            yield 1
            raise KeyError('row')

        ahead = feed.Ahead(broken(), lambda item: item, 2)
        self.assertEqual(next(ahead), 1)
        with self.assertRaises(KeyError):
            next(ahead)
        self.assertFalse(ahead.thread.is_alive())
        closed = []

        def endless():
            try:
                while True:
                    yield 0
            finally:
                closed.append(True)

        ahead = feed.Ahead(endless(), lambda item: item, 2)
        next(ahead)
        ahead.close()
        self.assertFalse(ahead.thread.is_alive())
        self.assertEqual(closed, [True])
        self.assertEqual(list(feed.Ahead(iter(()), lambda item: item, 2)), [])

    def test_the_inputs_are_the_frames_and_the_hints_are_what_the_net_finds_itself(self):
        dataset, saved = self.dataset()
        net = load_policy(saved, torch.device('cpu')).eval()
        histories = [list(history) for history in dataset.trajectories][:2]
        cpu = torch.device('cpu')
        for _, batch in D.collated_batches(dataset, lane_schedule(histories, 2)):
            inputs = feed.Inputs(batch, cpu)
            b, unroll = batch['step_valid'].shape
            memory = torch.zeros(b, M.RECURRENT_SLOTS, net.cfg.d_model)
            net.clear_structure()
            net.prepare_structure((batch['entity_rules'], batch['cand_rules']))
            for t in range(unroll):
                frame, k, valid = inputs.step(t)
                self.assertTrue(torch.equal(k, frame_k(batch, t, cpu)))
                self.assertTrue(torch.equal(valid, batch['step_valid'][:, t]))
                for name, value in zip(M.INPUT_NAMES[:-2], frame):
                    self.assertTrue(torch.equal(value, batch[name][:, t]), name)
                with torch.no_grad():
                    hinted = net.forward_with_seat_logits(*frame, memory, k, execution_hint=inputs.hints[t])
                    found = net.forward_with_seat_logits(*frame, memory, k)
                for left, right in zip(hinted, found):
                    self.assertTrue(torch.equal(left, right))
            net.clear_structure()
            with torch.no_grad():
                outputs, _ = critic_outputs(net, batch, memory, cpu)
                again, _ = critic_outputs(net, batch, memory, cpu, inputs=inputs)
            self.assertTrue(torch.equal(outputs.values, again.values))

    def test_batches_made_ahead_train_the_same_critic(self):
        self.assertEqual(self.plain[0]['steps'], 2)
        self.assertEqual(self.plain[0]['settings']['prefetch_chunks'], 0)
        self.same_critic(self.plain, self.run_main('ahead', '--prefetch-chunks', '2'))
        self.same_critic(self.plain, self.run_main('workers', '--prefetch-chunks', '2', '--loader-workers', '2'))

    def test_a_run_continued_from_its_state_after_step_1_is_the_uninterrupted_run(self):
        state = self.root / 'state' / 'one.resume'
        first = self.run_main('first', '--max-steps', '1', '--checkpoint-every', '1', '--checkpoint', str(state))
        self.assertEqual(first[0]['steps'], 1)
        self.assertIn('[critic5] checkpoint step=1', first[2])
        continued = self.run_main('continued', '--resume', str(state))
        self.assertIn('resumed at step=1', continued[2])
        self.same_critic(self.plain, continued)
        self.assertEqual(self.plain[0]['parameters'], continued[0]['parameters'])
        close(self, self.plain[0]['gates'], continued[0]['gates'], 0.)
        # Two epochs, stopped inside the second: the next epoch's order comes from the kept generator.
        whole = self.run_main('whole', '--epochs', '2', '--max-steps', '0')
        self.assertGreater(whole[0]['steps'], whole[0]['epochs'][0]['steps'])
        self.run_main('part', '--epochs', '2', '--max-steps', str(whole[0]['epochs'][0]['steps']),
                      '--checkpoint-every', '1', '--checkpoint', str(state))
        self.same_critic(whole, self.run_main('rest', '--epochs', '2', '--max-steps', '0', '--resume', str(state)))
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, 'another run: lr_heads'):
            main(self.arguments + ['--out', str(self.root / 'x.pt'), '--resume', str(state), '--lr-heads', '2e-3'])

    def test_the_measuring_lanes_change_no_summary_and_no_step(self):
        narrow = self.run_main('narrow', '--measure-lanes', '1')
        self.assertEqual(self.plain[0]['settings']['measure_lanes'], 64)
        for key, value in self.plain[1]['state_dict'].items():
            self.assertTrue(torch.equal(value, narrow[1]['state_dict'][key]), key)
        for name in ('before', 'after'):
            close(self, self.plain[0][name], narrow[0][name], 1e-5, name)

    def test_histories_with_a_long_menu_are_measured_in_the_steps_lanes_with_the_same_summaries(self):
        from unittest import mock
        from critic5 import data as C
        seen = []
        split = C.Mixture.long_menus

        def watched(mixture, histories):
            seen.append(split(mixture, histories))
            return seen[-1]

        with mock.patch.object(C, 'MENU_LIMIT', 2), mock.patch.object(C, 'MENU_SUSPECT_BYTES', 0), \
                mock.patch.object(C.Mixture, 'long_menus', watched):
            narrow = self.run_main('menus')
        self.assertTrue(any(those for _, those in seen))
        for name in ('before', 'after'):
            close(self, self.plain[0][name], narrow[0][name], 1e-5, name)
        with mock.patch.object(C.Mixture, 'long_menus', watched):
            del seen[:]
            self.run_main('menus-none')
        self.assertTrue(seen and all(not those for _, those in seen))

    def test_a_steps_long_menu_histories_go_apart_in_few_lanes_and_train_the_same_up_to_rounding(self):
        from unittest import mock
        from critic5 import data as C
        from critic5 import fit as F
        self.assertEqual(F.step_parts([[1, 2], [3], [4, 5]], 8), [([[1, 2], [3], [4, 5]], 8)])
        self.assertEqual(F.step_parts([[1, 2], [3], [4, 5]], 8, {3}), [([[1, 2], [4, 5]], 8), ([[3]], 2)])
        self.assertEqual(F.step_parts([[1, 2], [3]], 1, {1, 3}), [([[1, 2], [3]], 1)])
        # Every history counts as long here and goes alone: the steps' sums are the same.
        with mock.patch.object(C, 'MENU_LIMIT', 2), mock.patch.object(C, 'MENU_SUSPECT_BYTES', 0), \
                mock.patch.object(F, 'LONG_MENU_LANES', 1):
            apart = self.run_main('apart')
            workers = self.run_main('apart-workers', '--loader-workers', '2')
        self.assertIn('long menus: ', apart[2])
        self.assertNotIn('long menus: 0 of', apart[2])
        self.assertIn('long menus: 0 of', self.plain[2])
        self.same_critic(apart, workers)
        for ours, theirs in zip(apart[0]['epochs'], self.plain[0]['epochs']):
            self.assertAlmostEqual(ours['train_seat_cross_entropy_mean'], theirs['train_seat_cross_entropy_mean'],
                                   delta=1e-5)
            self.assertAlmostEqual(ours['grad_norm_mean'], theirs['grad_norm_mean'], delta=1e-4)
        # Adam turns rounding in a gradient near zero into a fraction of a step: here the value head's
        # last bias, which the seat distribution barely feels. Every other parameter stays close.
        for key, value in self.plain[1]['state_dict'].items():
            if value.is_floating_point():
                self.assertLess(float((value - apart[1]['state_dict'][key]).abs().max()),
                                2e-3 if key == 'seat_value_head.2.bias' else 1e-4, key)

    def test_the_before_frames_are_read_back_by_a_run_over_the_same_reference_and_data(self):
        cache = self.root / 'cache'
        first = self.run_main('cached', '--before-cache', str(cache))
        self.assertNotIn('before: read from', first[2])
        self.assertEqual(len(list(cache.glob('critic5-before-*.npz'))), 1)
        second = self.run_main('cached-again', '--before-cache', str(cache))
        self.assertIn('before: read from', second[2])
        self.same_critic(first, second)
        close(self, first[0]['gates'], second[0]['gates'], 0.)
        # Other splits are other frames.
        other = self.run_main('cached-other', '--before-cache', str(cache), '--measure-lanes', '1')
        self.assertNotIn('before: read from', other[2])
        self.assertEqual(len(list(cache.glob('critic5-before-*.npz'))), 2)
        off = self.run_main('uncached', '--before-cache', 'off')
        self.assertEqual(list((self.root / 'uncached').glob('critic5-before-*')), [])
        self.same_critic(first, off)

    def test_bf16_reads_close_to_fp32_and_trains_float32_weights(self):
        with redirect_stdout(io.StringIO()):
            gap = main(self.arguments + ['--precision-gap', '4', '--measure-lanes', '2'])
        self.assertGreater(gap['frames'], 0)
        self.assertEqual(gap['value']['count'], gap['frames'])
        self.assertGreater(gap['seat_logit']['count'], gap['frames'])
        self.assertLess(gap['value']['abs_max'], 2e-2)
        self.assertLessEqual(gap['value']['abs_mean'], gap['value']['abs_max'])
        half = self.run_main('bf16', '--precision', 'bf16')
        self.assertEqual(half[0]['settings']['precision'], 'bf16')
        self.assertEqual(self.plain[0]['settings']['precision'], 'fp32')
        moved = 0
        for key, value in half[1]['state_dict'].items():
            if value.is_floating_point():
                self.assertEqual(value.dtype, torch.float32, key)
                self.assertTrue(bool(torch.isfinite(value).all()), key)
                moved += not torch.equal(value, self.plain[1]['state_dict'][key])
        self.assertGreater(moved, 0)
        # The same steps, read a little differently.
        for ours, theirs in zip(half[0]['epochs'], self.plain[0]['epochs']):
            self.assertAlmostEqual(ours['train_seat_cross_entropy_mean'], theirs['train_seat_cross_entropy_mean'],
                                   delta=2e-2)

    def test_the_trunk_over_several_frames_at_a_time_reads_and_trains_the_same_up_to_rounding(self):
        dataset, saved = self.dataset()
        net = load_policy(saved, torch.device('cpu')).eval()
        histories = [list(history) for history in dataset.trajectories][:2]
        for _, batch in D.collated_batches(dataset, lane_schedule(histories, 2)):
            memory = torch.zeros(batch['step_valid'].shape[0], M.RECURRENT_SLOTS, net.cfg.d_model)
            with torch.no_grad():
                net.critic_board_rows = 0
                alone, after = critic_outputs(net, batch, memory, torch.device('cpu'))
                net.critic_board_rows = 4
                merged, after_merged = critic_outputs(net, batch, memory, torch.device('cpu'))
            self.assertLess(float((alone.values - merged.values).abs().max()), 1e-5)
            self.assertLess(float((alone.seat_logits - merged.seat_logits).abs().max()), 1e-4)
            self.assertLess(float((after - after_merged).abs().max()), 1e-4)
        chunked = self.run_main('chunked', '--board-chunk', '3')
        self.assertEqual(chunked[0]['settings']['board_chunk'], 3)
        for name in ('before', 'after'):
            close(self, self.plain[0][name], chunked[0][name], 1e-4, name)
        for ours, theirs in zip(chunked[0]['epochs'], self.plain[0]['epochs']):
            self.assertAlmostEqual(ours['train_seat_cross_entropy_mean'], theirs['train_seat_cross_entropy_mean'],
                                   delta=1e-5)
            self.assertAlmostEqual(ours['grad_norm_mean'], theirs['grad_norm_mean'], delta=1e-4)
        # Adam divides a gradient by its own size, so rounding in a near-zero gradient shows as a
        # fraction of a step (two steps of 1e-3 here), never as more.
        for key, value in self.plain[1]['state_dict'].items():
            if value.is_floating_point():
                self.assertLess(float((value - chunked[1]['state_dict'][key]).abs().max()), 5e-4, key)

    def test_kept_activations_give_the_gradients_of_recomputed_ones(self):
        kept = self.run_main('kept', '--activation-checkpointing', 'off')
        self.assertEqual(kept[0]['settings']['activation_checkpointing'], 'off')
        self.assertEqual(self.plain[0]['settings']['activation_checkpointing'], 'on')
        self.same_critic(self.plain, kept)

    def test_this_process_takes_the_threads_it_is_given(self):
        self.assertEqual(torch.get_num_threads(), 1)
        self.assertIn('torch_threads=1', self.plain[2])


if __name__ == '__main__':
    unittest.main()
