"""critic5's throughput paths change no number: lane batches collated by the native service and
padded on the device, batches made ahead by one stream over an epoch's steps, the unroll's inputs
and execution hints, the measuring passes' own lanes, the kept "before"
frames, and a run continued from its training state."""
import io
import json
import math
import os
from unittest import mock
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
import model4 as M
from critic5 import feed
from critic5.data import Mixture, Spec, open_part
from critic5.driver import HEADS_KEY, main
from critic5.fit import critic_outputs, frame_k
from recurrent_ppo4.checkpoint import load_policy
from recurrent_ppo4.episodes import lane_schedule
from test_critic5_plan6 import two_layer_net, write_markers
from test_critic_prefit4 import GAMES, write_collection
from trajectory_store4.collation import padded_batch


def same_tensors(case, left, right):
    case.assertEqual(list(left), list(right))
    for name in left:
        case.assertEqual(left[name].dtype, right[name].dtype, name)
        case.assertTrue(torch.equal(left[name], right[name]), name)
    if hasattr(left, 'rows') or hasattr(right, 'rows'):
        same_tensors(case, dict(left.rows), dict(right.rows))


def python_batch(mixture, indices):
    """The batch of the Python collation (`dataset4.collate_trajectories` over each lane's own
    dataset; an exhausted lane is part 0's): what the native service must give, bit for bit."""
    def item(index):
        if index == -1:
            return mixture.parts[0].dataset[-1]
        part = mixture.part_of(index)
        return mixture.parts[part].dataset[index - mixture.offsets[part]]
    return D.collate_trajectories([item(index) for index in indices])


def same_bits(case, python, native):
    """`native` (a compact batch) pads to `python`: keys and their order, types, shapes and bytes."""
    native = padded_batch(native)
    case.assertEqual(list(python), list(native))
    for name, left in python.items():
        right = native[name]
        case.assertEqual((left.dtype, tuple(left.shape)), (right.dtype, tuple(right.shape)), name)
        case.assertEqual(left.contiguous().numpy().tobytes(), right.contiguous().numpy().tobytes(), name)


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

    def dataset(self, threads=1):
        """The collection as a one-part mixture (segment ids are the dataset's own), and the net."""
        saved = torch.load(self.source, map_location='cpu', weights_only=False)
        dataset = D.TrajectoryDataset4(self.data, split='train', encoder_version=saved['encoder_version'],
                                       unroll_len=3, max_shards=0)
        self.addCleanup(dataset.store.close)
        mixture = Mixture([open_part(Spec(self.data, seats='all'), dataset)])
        self.addCleanup(mixture.close)
        mixture.threads = threads
        return mixture, saved

    def test_the_native_batches_pad_to_the_python_collation_bit_for_bit(self):
        for threads in (1, 3):
            mixture, _ = self.dataset(threads)
            histories = [list(history) for history in mixture.parts[0].histories]
            for lanes in (1, 2, 5):
                schedule = lane_schedule(histories, lanes)
                self.assertTrue(lanes == 1 or any(-1 in indices for indices in schedule))
                count = 0
                for indices, batch in mixture.batches(schedule):
                    self.assertTrue(batch.rows)
                    same_bits(self, python_batch(mixture, indices), batch)
                    # Padded frame by frame (a batch too large to hold whole), the same.
                    with mock.patch.object(feed, 'WHOLE_UNROLL_BYTES', 0):
                        apart = feed.Inputs(batch, torch.device('cpu'))
                    whole = feed.Inputs(batch, torch.device('cpu'))
                    self.assertTrue(whole.whole and not apart.whole)
                    for t in range(batch['step_valid'].shape[1]):
                        for left, right in zip(whole.step(t)[0], apart.step(t)[0]):
                            self.assertEqual((left.dtype, left.shape), (right.dtype, right.shape))
                            self.assertTrue(torch.equal(left, right))
                    count += 1
                self.assertEqual(count, len(schedule))

    def test_a_stream_left_early_ends_its_service_and_the_next_gets_its_own(self):
        mixture, _ = self.dataset(2)
        histories = [list(history) for history in mixture.parts[0].histories]
        schedule = lane_schedule(histories, 2)
        self.assertGreater(len(schedule), 2)
        whole = list(mixture.batches(schedule))
        kept = mixture._service
        self.assertIsNotNone(kept)
        stream = mixture.batches(schedule)
        next(stream)
        self.assertIsNone(mixture._service)
        stream.close()
        self.assertIsNone(mixture._service)
        self.assertIsNotNone(kept.process.poll())
        for (indices, batch), (same, again) in zip(whole, mixture.batches(schedule)):
            self.assertEqual(indices, same)
            same_tensors(self, batch, again)
        self.assertIsNot(mixture._service, kept)
        with self.assertRaisesRegex(ValueError, 'names no segment'):
            list(mixture.batches([[len(mixture)]]))
        # A frame the service cannot read is an error that names it, not a wait.
        index = mixture.parts[0].dataset.store.index
        with mock.patch('dataset4.native_lane', return_value=dict(part=0, index=0, new=True,
                                                                  frames=[[int(index['offset'][-1]) + 10**9, 8]])):
            with self.assertRaisesRegex(ValueError, 'outside the frame file'):
                list(mixture.batches(schedule[:1]))

    def test_one_stream_over_the_steps_gives_each_step_its_own_batches_in_order(self):
        for threads in (1, 2):
            dataset, _ = self.dataset(threads)
            histories = [list(history) for history in dataset.parts[0].histories]
            groups = [histories[start:start + 3] for start in range(0, len(histories), 3)]
            self.assertGreater(len(groups), 1)
            for depth in (0, 1, 3):
                # Each step's last history goes apart, in one lane.
                steps = feed.Steps(dataset, [[(group[:-1], 2), (group[-1:], 1)] for group in groups],
                                   torch.device('cpu'), depth)
                try:
                    for group in groups:
                        alone = (list(dataset.batches(lane_schedule(group[:-1], 2)))
                                 + list(dataset.batches(lane_schedule(group[-1:], 1))))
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
        histories = [list(history) for history in dataset.parts[0].histories][:2]
        cpu = torch.device('cpu')
        for _, compact in dataset.batches(lane_schedule(histories, 2)):
            inputs = feed.Inputs(compact, cpu)
            batch = padded_batch(compact)
            self.assertEqual(feed.input_bytes(compact), sum(batch[name].numel() * batch[name].element_size()
                                                            for name in M.INPUT_NAMES[:-2]))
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
                outputs, _ = critic_outputs(net, compact, memory, cpu)
                again, _ = critic_outputs(net, compact, memory, cpu, inputs=inputs)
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

    def test_each_sets_long_menu_rows_are_scanned_once_and_kept_between_runs(self):
        from critic5 import data as C
        mixture, _ = self.dataset()
        dataset = mixture.parts[0].dataset
        histories = [list(history) for history in mixture.parts[0].histories]

        def longest(history):
            return max(dataset.store.read_header(int(row))[C.HEADER_CANDIDATES]
                       for segment in history for row in dataset.segments[segment])

        menus = [longest(history) for history in histories]
        # The limit that parts the histories, where their longest menus differ.
        limit = min(menus) if min(menus) < max(menus) else min(menus) - 1
        expected = [history for history, menu in zip(histories, menus) if menu > limit]
        self.assertTrue(expected)
        cache = self.root / 'long-menus'
        printed = io.StringIO()
        with mock.patch.object(C, 'MENU_LIMIT', limit), mock.patch.object(C, 'MENU_SUSPECT_BYTES', 0), \
                redirect_stdout(printed):
            mixture.long_cache = cache
            others, those = mixture.long_menus(histories)
            self.assertEqual(those, expected)
            self.assertEqual(others, [history for history in histories if history not in expected])
            # Asked again, nothing is read; another run reads the kept rows, not the frames.
            with mock.patch.object(type(dataset.store), 'read_header', side_effect=AssertionError('read again')):
                self.assertEqual(mixture.long_menus(histories[:3])[1], [h for h in histories[:3] if h in expected])
                again, _ = self.dataset()
                again.long_cache = cache
                self.assertEqual(again.long_menus(histories)[1], expected)
            # Frames short on disk are never opened.
            with mock.patch.object(C, 'MENU_SUSPECT_BYTES', 1 << 30):
                self.assertEqual(self.dataset()[0].long_menus(histories)[1], [])
        self.assertRegex(printed.getvalue(), r'long menus: \S+ frames=\d+ opened=\d+ rows=\d+ seconds=')
        self.assertIn('read from', printed.getvalue())
        self.assertIn('opened=0 rows=0', printed.getvalue())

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
        histories = [list(history) for history in dataset.parts[0].histories][:2]
        for _, batch in dataset.batches(lane_schedule(histories, 2)):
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


@unittest.skipUnless(os.environ.get('CRITIC5_REAL_DATA'), 'CRITIC5_REAL_DATA names no converted collections')
class RealData(unittest.TestCase):
    """The native batches of real collections against the Python collation, bit for bit.

    `CRITIC5_REAL_DATA` names converted collections (`DIR:DIR...`) and `CRITIC5_REAL_INIT` the net
    whose encoder they were converted for; `CRITIC5_REAL_HISTORIES` (default 12) histories of each
    are read in 8 lanes, and one history with a name-a-card menu in 2, where a collection has one.
    With `CRITIC5_REAL_RECORD` the service's requests for the 8-lane batches are written there, for
    `trajectory_cache4 collate --discard`. On CUDA the inputs are padded on the device as well."""

    def test_real_batches_pad_to_the_python_collation_on_the_host_and_the_device(self):
        import time
        from critic5.data import Part
        saved = torch.load(Path(os.environ['CRITIC5_REAL_INIT']).expanduser(), map_location='cpu', weights_only=False)
        count = int(os.environ.get('CRITIC5_REAL_HISTORIES', 12))
        rng = np.random.default_rng(5)
        parts, chosen, long = [], [], []
        for path in os.environ['CRITIC5_REAL_DATA'].split(':'):
            dataset = D.TrajectoryDataset4(Path(path), split='train', encoder_version=saved['encoder_version'],
                                           unroll_len=32, max_shards=0)
            self.addCleanup(dataset.store.close)
            # Verified and mapped here, as a run has it before it scans the menus.
            dataset.store.open_for_forked_workers()
            histories = [list(history) for history in dataset.trajectories]
            parts.append(Part(Spec(Path(path), seats='all'), dataset, histories, [], {}, 0))
            chosen.append([histories[number] for number in rng.choice(len(histories), min(count, len(histories)),
                                                                      replace=False)])
            # A history with a frame of a quarter megabyte: a menu that names any card.
            rows = np.flatnonzero(np.asarray(dataset.store.index['length']) > 200_000)[:1]
            long.append([history for history in histories
                         if any(np.isin(rows, dataset.segments[segment]).any() for segment in history)][:1]
                        if len(rows) else [])
        mixture, apart = Mixture(parts), Mixture(parts)
        self.addCleanup(mixture.close)
        self.addCleanup(apart.close)
        mixture.threads = apart.threads = 4
        mixture.record = os.environ.get('CRITIC5_REAL_RECORD')
        offset = lambda part, histories: [[mixture.offsets[part] + segment for segment in history]
                                          for history in histories]
        mixed = [history for part, histories in enumerate(chosen) for history in offset(part, histories)]
        mixed = [mixed[number] for number in rng.permutation(len(mixed))]
        named = [history for part, histories in enumerate(long) for history in offset(part, histories)]
        # The one scan of each set parts the histories as their frames' headers do.
        from critic5 import data as C
        those = mixture.long_menus(mixed + named)[1]
        self.assertEqual(those, [history for history in mixed + named if any(
            parts[mixture.part_of(segment)].dataset.store.read_header(int(row))[C.HEADER_CANDIDATES] > C.MENU_LIMIT
            for segment in history
            for row in parts[mixture.part_of(segment)].dataset.segments[segment - mixture.offsets[mixture.part_of(segment)]])])
        self.assertTrue(all(history in those for history in named))
        if os.environ.get('CRITIC5_REAL_SCAN_ONLY'):
            return
        cuda = torch.cuda.is_available()
        torch.use_deterministic_algorithms(True)
        self.addCleanup(torch.use_deterministic_algorithms, False)
        seen = dict(frames=0, batches=0, python_seconds=0., padded_bytes=0, host_bytes=0, longest_menu=0)
        for source, schedule in ((mixture, lane_schedule(mixed, 8)), (apart, lane_schedule(named, 2))):
            for indices, batch in source.batches(schedule):
                started = time.process_time()
                python = python_batch(mixture, indices)
                seen['python_seconds'] += time.process_time() - started
                same_bits(self, python, batch)
                seen['frames'] += int(batch['step_valid'].sum())
                seen['batches'] += 1
                seen['padded_bytes'] += sum(value.numel() * value.element_size() for value in python.values())
                seen['host_bytes'] += sum(value.numel() * value.element_size()
                                          for value in (*batch.values(), *batch.rows.values()))
                seen['longest_menu'] = max(seen['longest_menu'], int(batch['cand_count'].max()))
                if not cuda:
                    continue
                for limit in (feed.WHOLE_UNROLL_BYTES, 0):
                    with mock.patch.object(feed, 'WHOLE_UNROLL_BYTES', limit):
                        inputs = feed.Inputs(batch, torch.device('cuda'))
                    for t in range(batch['step_valid'].shape[1]):
                        for name, value in zip(M.INPUT_NAMES[:-2], inputs.step(t)[0]):
                            self.assertEqual(value.dtype, python[name].dtype, name)
                            self.assertTrue(torch.equal(value.cpu(), python[name][:, t]), (name, t, limit))
                    del inputs
        self.assertGreater(seen['frames'], 0)
        print('[real] ' + json.dumps(dict(seen, cuda=cuda, long_menu_histories=len(named),
                                          python_frames_per_cpu_second=seen['frames'] / seen['python_seconds'],
                                          padded_bytes_per_frame=seen['padded_bytes'] / seen['frames'],
                                          host_bytes_per_frame=seen['host_bytes'] / seen['frames']), sort_keys=True))

    @unittest.skipUnless(os.environ.get('CRITIC5_REAL_FEED'), 'CRITIC5_REAL_FEED is not set')
    def test_feed_rate_and_device_memory_of_the_native_stream_against_the_forked_loader(self):
        """No assertion on speed: prints the frames a second each path stages on the device (8 lanes,
        `CRITIC5_REAL_FEED` histories of the first collection, 5 workers or threads, two batches
        ahead), their CPU seconds with their children's, and the device memory one batch's inputs
        take compact and padded. Run it under `taskset` to give both the same cores."""
        import resource
        import time
        from critic5.data import Part
        from recurrent_ppo4.forward import FRAME_INPUTS, to_device
        from trajectory_store4.collation import Batch
        saved = torch.load(Path(os.environ['CRITIC5_REAL_INIT']).expanduser(), map_location='cpu', weights_only=False)
        path = Path(os.environ['CRITIC5_REAL_DATA'].split(':')[0])
        dataset = D.TrajectoryDataset4(path, split='train', encoder_version=saved['encoder_version'],
                                       unroll_len=32, max_shards=0)
        self.addCleanup(dataset.store.close)
        dataset.store.open_for_forked_workers()
        histories = [list(history) for history in dataset.trajectories]
        rng = np.random.default_rng(11)
        chosen = [histories[number] for number in rng.choice(len(histories), int(os.environ['CRITIC5_REAL_FEED']),
                                                             replace=False)]
        mixture = Mixture([Part(Spec(path, seats='all'), dataset, histories, [], {}, 0)])
        self.addCleanup(mixture.close)
        mixture.threads = 5
        chosen = mixture.long_menus(chosen)[0]
        schedule = lane_schedule(chosen, 8)
        device = torch.device('cuda' if torch.cuda.is_available() else 'cpu')

        def cpu_seconds():
            own, children = resource.getrusage(resource.RUSAGE_SELF), resource.getrusage(resource.RUSAGE_CHILDREN)
            return own.ru_utime + own.ru_stime + children.ru_utime + children.ru_stime

        def old():
            dataset.collate_workers = 5
            for indices, batch in D.collated_batches(dataset, schedule):
                moved = [to_device(batch[name], device) for name in FRAME_INPUTS]
                yield int(batch['step_valid'].sum()), moved

        def new():
            stream = feed.staged(mixture.batches(schedule), device, 2)
            try:
                for indices, batch, inputs in stream:
                    yield int(batch['step_valid'].sum()), inputs
            finally:
                stream.close()
                mixture.close()

        result = {}
        for name, run in (('forked_loader', old), ('native_stream', new), ('forked_loader_again', old),
                          ('native_stream_again', new)):
            started, cpu, frames = time.monotonic(), cpu_seconds(), 0
            for count, _ in run():
                frames += count
            if device.type == 'cuda':
                torch.cuda.synchronize()
            wall, cpu = time.monotonic() - started, cpu_seconds() - cpu
            result[name] = dict(frames=frames, batches=len(schedule), wall_seconds=round(wall, 2),
                                cpu_seconds=round(cpu, 2), frames_per_second=round(frames / wall),
                                frames_per_cpu_second=round(frames / cpu))
        if device.type == 'cuda':
            peaks = dict(compact=0, padded=0, compact_frame_by_frame=0)
            for indices, batch in mixture.batches(schedule[:12]):
                dense = Batch(padded_batch(batch))
                for kind, source, limit in (('compact', batch, feed.WHOLE_UNROLL_BYTES),
                                            ('padded', dense, feed.WHOLE_UNROLL_BYTES),
                                            ('compact_frame_by_frame', batch, 0)):
                    torch.cuda.synchronize()
                    torch.cuda.reset_peak_memory_stats()
                    base = torch.cuda.memory_allocated()
                    with mock.patch.object(feed, 'WHOLE_UNROLL_BYTES', limit):
                        inputs = feed.Inputs(source, device)
                    for t in range(batch['step_valid'].shape[1] if not limit else 0):
                        inputs.step(t)
                    torch.cuda.synchronize()
                    peaks[kind] = max(peaks[kind], torch.cuda.max_memory_allocated() - base)
                    del inputs
            result['device_peak_bytes_of_one_batch'] = peaks
        print('[feed] ' + json.dumps(result, sort_keys=True))
