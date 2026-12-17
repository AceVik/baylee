"""RL resilience: whole-episode PPO resumes bit for bit from any checkpoint (mid-window, on a gate, mid-epoch,
after a stop request), quarantines failing groups, and rolls back once on persistent non-finite losses."""
import copy
import io
import types
import unittest
import unittest.mock
from pathlib import Path

import numpy as np
import torch

import model5 as M
from checkpoint4 import rng_state, restore_rng
from recurrent_ppo4 import episodes as E
from recurrent_ppo4 import preempt
from recurrent_ppo4.forward import episode_prefixes
from recurrent_ppo4.optimization import source_readouts
from test_episode_ppo4 import CachedEpisodes, fresh_progress
from test_policy_training4 import assert_state_equal


def settings(**overrides):
    values = dict(episode_batch=1, audit_every=3, epochs=3, max_steps=6, seed=7, batch_size=2, clip_eps=.2, beta_kl=.02,
                  target_kl=1., uncertified_target_kl=None, checkpoint_every=1, max_quarantine_fraction=.5,
                  nonfinite_patience=2)
    values.update(overrides)
    return types.SimpleNamespace(**values)


def make_net():
    torch.manual_seed(814)
    return M.PlayerNet5(M.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64, relational_revision=2,
                                  candidate_context_revision=2)).eval()


class Run:
    """One episode_steps run whose every save goes through torch.save, as the driver's does."""

    def __init__(self, test, net, data, args, payload=None):
        self.test, self.net, self.data, self.args = test, net, data, args
        self.prefixes = episode_prefixes(data)
        self.optimizer = torch.optim.AdamW(net.parameters(), lr=1e-3)
        self.source = source_readouts(net, data, self.prefixes, torch.device('cpu'), 2)
        self.initial = copy.deepcopy(net.state_dict())
        self.progress, self.window = fresh_progress(), None
        self.saves = []
        if payload is not None:
            saved = torch.load(io.BytesIO(payload), weights_only=False)
            net.load_state_dict(saved['state'])
            self.optimizer.load_state_dict(saved['optimizer'])
            restore_rng(saved['rng'])
            self.progress, self.window = dict(saved['progress']), saved['window']

    def save(self, window=None):
        stream = io.BytesIO()
        torch.save(dict(state=self.net.state_dict(), optimizer=self.optimizer.state_dict(), rng=rng_state(),
                        progress=self.progress, window=window), stream)
        self.saves.append((self.progress['attempts'], window is not None, stream.getvalue()))

    def __call__(self):
        E.episode_steps(self.net, self.optimizer, self.data, self.prefixes, torch.device('cpu'), self.args,
                        self.progress, self.source, self.save, initial=self.initial, resume=self.window)
        return self


class ResumeEquivalence(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        preempt.reset()
        self.addCleanup(preempt.reset)

    def fixture(self):
        net = make_net()
        return net, CachedEpisodes(net)

    def resumed(self, payload, args, source_net_state):
        net = make_net()
        net.load_state_dict(source_net_state)
        data = CachedEpisodes(make_net())
        run = Run(self, net, data, args, payload)
        # the source readouts and initial weights are those of the run's start, not the checkpoint's
        run.source = self.reference_source
        run.initial = source_net_state
        return run()

    def assert_same_run(self, left, right):
        assert_state_equal(self, left.net.state_dict(), right.net.state_dict())
        assert_state_equal(self, left.optimizer.state_dict(), right.optimizer.state_dict())
        self.assertEqual(left.progress, right.progress)

    def reference(self, args):
        net, data = self.fixture()
        start = copy.deepcopy(net.state_dict())
        run = Run(self, net, data, args)
        self.reference_source = run.source
        return run(), start

    def test_every_checkpoint_resumes_to_the_uninterrupted_run_bit_for_bit(self):
        args = settings()
        full, start = self.reference(args)
        self.assertEqual(full.progress['attempts'], 6)
        windows = [attempts for attempts, window, _ in full.saves if window]
        # Each epoch is two groups and closes with a gate: steps 1, 3 and 5 stop mid-epoch and mid-window,
        # steps 2, 4 and 6 are the windows saved with their gate due, before it runs.
        self.assertEqual(windows, [1, 2, 3, 4, 5, 6])
        self.assertGreaterEqual(len(full.saves), 8)
        for attempts, window, payload in full.saves:
            with self.subTest(attempts=attempts, window=window):
                again = self.resumed(payload, args, start)
                self.assert_same_run(again, full)

    def test_a_stop_request_inside_a_step_or_a_gate_saves_and_resumes_exactly(self):
        args = settings(checkpoint_every=0)
        full, start = self.reference(args)
        for where in ('step', 'gate'):
            for at in (2, 3, 5):
                with self.subTest(where=where, at=at):
                    preempt.reset()
                    net, data = self.fixture()
                    run = Run(self, net, data, args)
                    run.source, calls = self.reference_source, dict(step=0, gate=0)
                    real_step, real_gate = E.episode_step, E.collection_divergence

                    def step(*a, **k):
                        calls['step'] += 1
                        if where == 'step' and calls['step'] == at:
                            preempt.request()
                        return real_step(*a, **k)

                    def gate(*a, **k):
                        calls['gate'] += 1
                        if where == 'gate' and calls['gate'] == (1 if at < 4 else 2):
                            preempt.request()
                        return real_gate(*a, **k)

                    with unittest.mock.patch.object(E, 'episode_step', step), \
                         unittest.mock.patch.object(E, 'collection_divergence', gate), \
                         self.assertRaises(preempt.Preempted):
                        run()
                    preempt.reset()
                    attempts, _, payload = run.saves[-1]
                    if where == 'step':
                        self.assertEqual(attempts, at - 1)
                    again = self.resumed(payload, args, start)
                    self.assert_same_run(again, full)

    def test_a_stop_request_right_after_the_optimizer_step_does_not_apply_the_group_twice(self):
        args = settings(checkpoint_every=0)
        full, start = self.reference(args)
        for at in (2, 3, 5):
            with self.subTest(at=at):
                preempt.reset()
                net, data = self.fixture()
                run = Run(self, net, data, args)
                run.source, calls, real = self.reference_source, [], run.optimizer.step

                def step(*a, **k):
                    result = real(*a, **k)
                    calls.append(1)
                    if len(calls) == at:
                        preempt.request()
                    return result

                run.optimizer.step = step
                with self.assertRaises(preempt.Preempted):
                    run()
                preempt.reset()
                attempts, _, payload = run.saves[-1]
                self.assertEqual(attempts, at)   # the stepped weights come with the advanced cursor
                self.assert_same_run(self.resumed(payload, args, start), full)

    def test_a_due_gate_saves_its_window_first_and_a_resume_with_the_gate_due_reruns_it(self):
        args = settings(checkpoint_every=0)
        full, start = self.reference(args)
        net, data = self.fixture()
        run = Run(self, net, data, args)
        run.source, before, real = self.reference_source, [], E.collection_divergence

        def gate(*a, **k):
            before.append((run.progress['attempts'], run.saves[-1][0], run.saves[-1][1]))
            return real(*a, **k)

        with unittest.mock.patch.object(E, 'collection_divergence', gate):
            run()
        self.assertEqual(len(before), 3)
        for attempts, saved, window in before:
            self.assertEqual((attempts, window), (saved, True))
        due = [payload for _, window, payload in run.saves if window and torch.load(
            io.BytesIO(payload), weights_only=False)['window']['gate_due']]
        self.assertEqual(len(due), 3)   # one write per gate, none again for a state saved already
        for payload in due:
            again = self.resumed(payload, args, start)
            self.assertFalse(again.saves[0][1])   # its first save is the gate's gated state
            self.assert_same_run(again, full)

    def test_a_gate_that_fails_after_a_resume_restores_the_gated_state_of_before_the_stop(self):
        args = settings(target_kl=1e-3)
        full, start = self.reference(args)
        self.assertTrue(full.progress['terminal'])
        rejected = [u for u in full.progress['updates'] if u.get('reason') == 'collection_behavior_kl_rejected']
        self.assertTrue(rejected)
        for attempts, window, payload in full.saves:
            if window:
                with self.subTest(attempts=attempts):
                    self.assert_same_run(self.resumed(payload, args, start), full)


class Quarantine(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        preempt.reset()

    def test_a_failing_group_is_skipped_counted_and_the_run_goes_on(self):
        net = make_net()
        data = CachedEpisodes(net)
        run = Run(self, net, data, settings(max_quarantine_fraction=.2))
        real, calls = E.episode_step, []

        def step(net, optimizer, dataset, histories, *a, **k):
            calls.append(histories)
            if len(calls) == 2:
                raise ValueError('collate: dataset 0, segment 3, frame at 4096: malformed frame')
            return real(net, optimizer, dataset, histories, *a, **k)

        with unittest.mock.patch.object(E, 'episode_step', step):
            run()
        health = run.progress['health']
        self.assertEqual(len(health['quarantined']), 1)
        self.assertEqual(health['quarantined'][0]['quarantined'], 'data')
        self.assertIn('malformed frame', health['quarantined'][0]['reason'])
        self.assertEqual(run.progress['attempts'], 6)
        self.assertEqual(run.progress['accepted'], 5)
        self.assertFalse(run.progress['terminal'])

    def test_more_failing_groups_than_the_limit_stop_the_run_loudly(self):
        net = make_net()
        data = CachedEpisodes(net)
        run = Run(self, net, data, settings(max_quarantine_fraction=.1))

        def step(*a, **k):
            raise ValueError('malformed frame')

        with unittest.mock.patch.object(E, 'episode_step', step), \
             self.assertRaisesRegex(E.QuarantineExceeded, 'quarantined'):
            run()

    def test_the_machine_s_errors_are_not_quarantined(self):
        net = make_net()
        run = Run(self, net, CachedEpisodes(net), settings())

        def step(*a, **k):
            raise RuntimeError('CUDA error: an illegal memory access was encountered')

        with unittest.mock.patch.object(E, 'episode_step', step), self.assertRaisesRegex(RuntimeError, 'CUDA'):
            run()

    def test_an_unknown_runtime_error_is_a_bug_and_stops_the_run(self):
        net = make_net()
        run = Run(self, net, CachedEpisodes(net), settings())

        def step(*a, **k):
            raise RuntimeError('mat1 and mat2 shapes cannot be multiplied')

        self.assertFalse(E.data_error(RuntimeError('anything')))
        self.assertTrue(E.data_error(OSError('read')) and E.data_error(EOFError()))
        with unittest.mock.patch.object(E, 'episode_step', step), self.assertRaisesRegex(RuntimeError, 'shapes'):
            run()

    def test_persistent_nonfinite_losses_roll_back_once_then_fail(self):
        net = make_net()
        data = CachedEpisodes(net)
        run = Run(self, net, data, settings(nonfinite_patience=2, max_quarantine_fraction=.9, audit_every=10))
        real, calls, good = E.episode_step, [], {}

        def step(*a, **k):
            calls.append(1)
            if len(calls) == 2:
                good['state'] = copy.deepcopy(run.net.state_dict())
            if len(calls) in (3, 4):
                # a step that blew the weights up: its own loss is finite, the next ones are not
                with torch.no_grad():
                    next(run.net.parameters()).fill_(float('nan'))
                raise FloatingPointError('Nonfinite PPO loss')
            return real(*a, **k)

        with unittest.mock.patch.object(E, 'episode_step', step):
            run()
        health = run.progress['health']
        self.assertEqual(health['rollbacks'], 1)
        self.assertTrue(all(bool(torch.isfinite(p).all()) for p in run.net.parameters()))
        self.assertEqual([q['quarantined'] for q in health['quarantined']], ['nonfinite', 'nonfinite'])

        net = make_net()
        run = Run(self, net, CachedEpisodes(net), settings(nonfinite_patience=2, max_quarantine_fraction=.9))

        def always(*a, **k):
            raise RuntimeError('The total norm of order 2.0 for gradients from `parameters` is non-finite')

        with unittest.mock.patch.object(E, 'episode_step', always), \
             self.assertRaisesRegex(E.NonfiniteLoss, 'after the rollback'):
            run()


if __name__ == '__main__':
    unittest.main()


@unittest.skipUnless(__import__('os').environ.get('RL_COLLATION_BENCH'), 'RL_COLLATION_BENCH names no converted collection')
class CollationScaling(unittest.TestCase):
    """No assertion on speed: records the native service's requests for the first `RL_COLLATION_BATCHES`
    (default 200) batches of `RL_COLLATION_LANES` (default 32) lanes of the collection `RL_COLLATION_BENCH`,
    as the passes schedule them, then replays them with `trajectory_cache4 collate --discard` at each
    thread count of `RL_COLLATION_THREADS` (default 1,2,4,8,14) and prints frames a second, CPU seconds
    and the cores used (CPU / wall). `RL_COLLATION_BIN` (paths, colon separated) compares binaries."""

    def test_frames_a_second_by_threads(self):
        import json
        import os
        import shutil
        import subprocess
        import tempfile
        import time
        from pathlib import Path
        import dataset4 as D
        from sampler4 import StatefulBatchSampler4
        from trajectory_store4 import _executable
        from trajectory_store4.collation import CollationService
        env = os.environ
        dataset = D.TrajectoryDataset4(Path(env['RL_COLLATION_BENCH']), split='train', encoder_version=11, unroll_len=32,
                                       max_shards=0)
        self.addCleanup(dataset.store.close)
        lanes, count = int(env.get('RL_COLLATION_LANES', 32)), int(env.get('RL_COLLATION_BATCHES', 200))
        batches = []
        for indices in StatefulBatchSampler4(dataset, lanes, shuffle=False):
            batches.append(list(indices))
            if len(batches) == count:
                break
        with tempfile.TemporaryDirectory() as scratch:
            record = Path(scratch) / 'requests.jsonl'
            service = CollationService([(dataset.store, dataset.data_dir)], D.native_collation_config(dataset), 4,
                                       record=record)
            try:
                for number, indices in enumerate(batches):
                    service.request(number, [None if s == -1 else D.native_lane(dataset, s) for s in indices])
                    service.receive()
            finally:
                service.close()
            rows = []
            for number, binary in enumerate((env.get('RL_COLLATION_BIN') or _executable()).split(':')):
                for threads in map(int, env.get('RL_COLLATION_THREADS', '1,2,4,8,14').split(',')):
                    # where the trainer's service writes: /dev/shm
                    out = Path(tempfile.mkdtemp(prefix=f'collate-bench-{number}-{threads}-', dir='/dev/shm'))
                    self.addCleanup(shutil.rmtree, out, True)
                    started = time.monotonic()
                    with open(record, 'rb') as requests:
                        result = subprocess.run([binary, 'collate', '--out-dir', str(out), '--threads', str(threads),
                                                 '--discard'], stdin=requests, capture_output=True, check=True)
                    totals = json.loads(result.stdout.decode().strip().splitlines()[-1])
                    rows.append(dict(binary=Path(binary).parent.name + '/' + Path(binary).name, threads=threads,
                                     lanes=lanes, batches=totals['batches'], frames=totals['frames'],
                                     frames_per_second=round(totals['frames_per_second']),
                                     seconds_per_batch=round(totals['wall_seconds'] / max(1, totals['batches']), 4),
                                     cores_used=round(totals['cpu_seconds'] / max(1e-9, totals['wall_seconds']), 2),
                                     decode_seconds=round(totals['wall_seconds_decode'], 2),
                                     fill_seconds=round(totals['wall_seconds_fill'], 2),
                                     process_seconds=round(time.monotonic() - started, 2)))
                    print('[collation-scaling] ' + json.dumps(rows[-1], sort_keys=True), flush=True)


def disk_collection(root, net, lengths=(6, 5, 7, 6, 8, 5)):
    """A converted collection of `len(lengths)` learner histories (seat 0 of each game) whose recorded
    probabilities are `net`'s, its source checkpoint and the admission receipt of all of them."""
    import gzip
    import json
    import dataset4 as D
    from test_recurrent4 import write_dataset
    from test_structure4 import small_forest
    from value_calibration4.checkpoint import file_digest
    from policy_math4 import action_logprob_and_kl
    from policy_training4.targets import ACTION_PROBABILITY_CONTRACT
    from recurrent_ppo4.forward import advance
    data = root / 'data'
    data.mkdir()
    write_dataset(data, list(lengths), candidates=3)
    forest = small_forest()
    net.attach_structure(forest)
    with gzip.open(data / 'train/steps.jsonl.gz', 'rt') as stream:
        rows = [json.loads(line) for line in stream]
    generator = torch.Generator().manual_seed(3)
    for row in rows:
        cursor = row['step_cursor']
        decision = cursor % 2 == 1
        row['is_decision'] = decision
        row['outcome'] = float(row['game_id'] % 2)
        row['state'].update(entity_feat=torch.randn(2, M.ENTITY_FEAT_WIDTH, generator=generator).tolist(),
                            entity_card_ids=[M.UNKNOWN_CARD] * 2, entity_rule_refs=[[], []], edges=[[9, 10, 0], [10, 9, 1]],
                            global_feat=torch.randn(M.GLOBAL_FEAT_WIDTH, generator=generator).tolist())
        row.update(cand_feat=torch.randn(3, M.CAND_FEAT_WIDTH, generator=generator).tolist(), cand_entity_idx=[0, 1, -1],
                   cand_rel_seat_idx=[-1] * 3, cand_rule_refs=[[], [], []], target={'single_idx': cursor % 3, 'scalar_norm': 0.},
                   provenance={'source': 'Net', 'has_logprob': decision, 'behavior_logprob': 0., 'temperature': .7,
                               'thinking_steps': 2 if decision else 0})

    def write_rows():
        with gzip.open(data / 'train/steps.jsonl.gz', 'wt') as stream:
            for row in rows:
                stream.write(json.dumps(row) + '\n')

    write_rows()
    meta = json.loads((data / 'meta.json').read_text())
    meta['policy_provenance_version'] = 2
    meta['action_probability_contract'] = ACTION_PROBABILITY_CONTRACT
    (data / 'meta.json').write_text(json.dumps(meta))
    dataset = D.TrajectoryDataset4(data, unroll_len=3)
    bykey = {(row['game_id'], row['seat'], row['step_cursor']): row for row in rows}
    net.eval()
    with torch.no_grad():
        net.clear_structure()
        net.prepare_structure()
        for trajectory in dataset.trajectories:
            h = torch.zeros(1, 9, 32)
            for index in trajectory:
                host = D.collate_trajectories([dataset[index]])
                outputs, h = advance(net, host, h, torch.device('cpu'))
                for t, record in enumerate(dataset.segments[index]):
                    lp, _ = action_logprob_and_kl(*outputs[t][1:4], *outputs[t][1:4], host, t)
                    key = dataset.store.index[int(record)]
                    row = bykey[(int(key['game']), int(key['seat']), int(key['cursor']))]
                    if row['provenance']['has_logprob']:
                        row['provenance']['behavior_logprob'] = float(lp[0])
    net.clear_structure()
    dataset.store.close()
    write_rows()
    dataset = D.TrajectoryDataset4(data, unroll_len=3)
    fingerprint, histories = dataset.fingerprint, len(dataset.trajectories)
    decisions = sum(int(row['is_decision']) for row in rows)
    dataset.store.close()
    source = root / 'source.pt'
    torch.save(dict(config=net.cfg.to_dict(), model_version=5, model_family='v5',
                    architecture=M.architecture_for_config(net.cfg), encoder_version=7,
                    trajectory_version=M.TRAJECTORY_VERSION, sampling_version=M.SAMPLING_VERSION,
                    full_ppo_contract={'version': 1}, structure=forest, state_dict=net.state_dict()), source)
    admission = root / 'admission.json'
    admission.write_text(json.dumps(dict(
        version=1, admitted=True, source_checkpoint_sha256=file_digest(source), dataset_fingerprint=fingerprint,
        collection_contract=dict(mode='raw', actor_role='learner', precision='float32', thinking_steps=2, temperature=.7,
                                 action_probability_contract=ACTION_PROBABILITY_CONTRACT),
        admitted_learner_histories=[dict(game_id=game, seat=0) for game in range(len(lengths))],
        completed_games=len(lengths), learner_histories=histories, decisions=decisions)))
    return data, source, admission


class DriverFixture(unittest.TestCase):
    """The trainer itself (`recurrent_ppo4.driver.main`) on a collection on disk: a run stopped by a
    stop request mid-window, mid-pass, or whose cache is corrupt or wrong ends with the net of the
    uninterrupted run, bit for bit."""

    @classmethod
    def setUpClass(cls):
        import tempfile
        from pathlib import Path
        torch.set_num_threads(1)
        cls.temporary = tempfile.TemporaryDirectory()
        cls.root = Path(cls.temporary.name)
        cls.data, cls.source, cls.admission = disk_collection(cls.root, make_net())

    @classmethod
    def tearDownClass(cls):
        cls.temporary.cleanup()

    def setUp(self):
        preempt.reset()
        self.addCleanup(preempt.reset)

    def run_main(self, out, *extra, resume=False, cache=None, expect_exit=None, patches=()):
        import contextlib
        import signal
        from contextlib import redirect_stdout
        from unittest.mock import patch
        from value_calibration4.checkpoint import file_digest
        from recurrent_ppo4.driver import main
        args = ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.data), '--admission', str(self.admission),
                '--out', str(out), '--batch-size', '1', '--unroll', '3', '--device', 'cpu', '--collation', 'python',
                '--loader-workers', '0', '--episode-batch', '1', '--audit-every', '4', '--audit-batch-size', '2',
                '--epochs', '2', '--max-steps', '10', '--checkpoint-every', '1', '--lr', '1e-3', '--target-kl', '1',
                *extra]
        if resume:
            args += ['--resume', str(out / 'last.pt')]
        if cache is not None:
            args += ['--cache-dir', str(cache), '--cache-flush-seconds', '0', '--cache-verify-histories', '6']
        printed = io.StringIO()
        previous = signal.getsignal(signal.SIGTERM)
        self.addCleanup(signal.signal, signal.SIGTERM, previous)
        with contextlib.ExitStack() as stack:
            stack.enter_context(patch('sys.argv', args))
            stack.enter_context(redirect_stdout(printed))
            stack.enter_context(patch('recurrent_ppo4.checkpoint.native_verify_admission'))
            stack.enter_context(patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest))
            for item in patches:
                stack.enter_context(item)
            if expect_exit is None:
                main()
            else:
                with self.assertRaises(SystemExit) as stopped:
                    main()
                self.assertEqual(stopped.exception.code, expect_exit)
        self.log = printed.getvalue()
        return torch.load(out / 'net.pt', weights_only=False) if expect_exit is None else None

    def same(self, left, right):
        assert_state_equal(self, left['state_dict'], right['state_dict'])
        assert_state_equal(self, left['optimizer'], right['optimizer'])
        drop = lambda progress: {k: v for k, v in progress.items() if k != 'health'}
        self.assertEqual(drop(left['full_ppo_progress'])['attempts'], drop(right['full_ppo_progress'])['attempts'])
        self.assertEqual(left['full_ppo_progress']['updates'], right['full_ppo_progress']['updates'])

    def reference(self):
        if not hasattr(type(self), 'uninterrupted'):
            type(self).uninterrupted = self.run_main(self.root / 'reference')
        return type(self).uninterrupted



class DriverResilience(DriverFixture):
    def test_a_stop_request_mid_window_resumes_to_the_uninterrupted_net(self):
        from unittest.mock import patch
        full = self.reference()
        self.assertEqual(full['full_ppo_progress']['attempts'], 10)
        real, calls = E.episode_step, []

        def step(*a, **k):
            calls.append(1)
            if len(calls) == 6:
                preempt.request()
            return real(*a, **k)

        out = self.root / 'stopped'
        self.run_main(out, expect_exit=preempt.EXIT_PREEMPTED, patches=[patch.object(E, 'episode_step', step)])
        import json
        info = json.loads((out / 'last.json').read_text())
        self.assertEqual((info['attempts'], info['pending']), (5, 1))
        self.assertTrue((out / 'last.prev.pt').is_file())
        self.same(self.run_main(out, resume=True), full)
        result = json.loads((out / 'result.json').read_text())
        self.assertEqual((result['final_gate'], result['last_gate_accepted'], result['attempts']), ('accepted', True, 10))

    def test_a_checkpoint_resumes_on_a_reconverted_collection_of_the_same_content(self):
        import json
        import os
        import shutil
        import dataset4 as D
        from unittest.mock import patch
        from recurrent_ppo4.checkpoint import contract_matches
        full = self.reference()
        converts = []
        for name in ('convert-a', 'convert-b'):
            data = self.root / name
            shutil.copytree(self.data, data, copy_function=shutil.copy)
            (data / 'collection.json').write_text(json.dumps(dict(dataset_files={'meta.json': 'x', 'shard': 'y'})))
            for shard in data.iterdir():
                os.utime(shard, (1e9 + 1000 * len(converts), 1e9 + 1000 * len(converts)))
            dataset = D.TrajectoryDataset4(data, unroll_len=3)
            admission = json.loads(self.admission.read_text())
            admission['dataset_fingerprint'] = dataset.fingerprint
            dataset.store.close()
            (self.root / f'{name}.admission.json').write_text(json.dumps(admission))
            converts.append((data, self.root / f'{name}.admission.json', dataset.fingerprint))
        self.assertNotEqual(converts[0][2], converts[1][2])
        real, calls = E.episode_step, []

        def step(*a, **k):
            calls.append(1)
            if len(calls) == 6:
                preempt.request()
            return real(*a, **k)

        def on(convert):
            return ('--rollout-data', str(convert[0]), '--admission', str(convert[1]))

        out = self.root / 'reconverted'
        self.run_main(out, *on(converts[0]), expect_exit=preempt.EXIT_PREEMPTED, patches=[patch.object(E, 'episode_step', step)])
        self.same(self.run_main(out, *on(converts[1]), resume=True), full)
        saved = torch.load(out / 'net.pt', weights_only=False)['full_ppo_contract']
        self.assertEqual(saved['dataset_identity'], dict(files=saved['dataset_identity']['files']))
        # other content, or an old checkpoint without the field and another fingerprint, still refuses
        self.assertFalse(contract_matches(dict(saved, dataset_identity=dict(files='other')), saved | dict(dataset_fingerprint='z')))
        self.assertFalse(contract_matches({k: v for k, v in saved.items() if k != 'dataset_identity'},
                                          saved | dict(dataset_fingerprint='z')))
        self.assertTrue(contract_matches({k: v for k, v in saved.items() if k != 'dataset_identity'}, saved))

    def test_the_cache_is_written_loaded_verified_and_a_corrupt_or_wrong_one_is_recomputed(self):
        import json
        full = self.reference()
        cache = self.root / 'cache'
        self.same(self.run_main(self.root / 'cached-1', cache=cache), full)
        self.assertIn('[cache] targets computed', self.log)
        keys = [p for p in cache.iterdir() if p.is_dir()]
        self.assertEqual(len(keys), 1)
        self.assertTrue((keys[0] / 'targets/done.json').is_file() and (keys[0] / 'source/done.json').is_file())
        self.same(self.run_main(self.root / 'cached-2', cache=cache), full)
        self.assertIn('[cache] targets verified', self.log)
        self.assertIn('[cache] source verified', self.log)
        # A flipped byte: the chunk's sha256 refuses it, the passes are computed again.
        final = keys[0] / 'targets/final.npz.zst'
        blob = bytearray(final.read_bytes())
        blob[-5] ^= 0xFF
        final.write_bytes(bytes(blob))
        self.same(self.run_main(self.root / 'cached-3', cache=cache), full)
        self.assertIn('"rejected"', self.log)
        self.assertIn('[cache] targets computed', self.log)
        # Wrong values under a valid sha256: the replay of the sample refuses them.
        from recurrent_ppo4 import passcache
        record = json.loads((keys[0] / 'targets/done.json').read_text())
        arrays = passcache.read_chunk(keys[0] / 'targets', record['final'])
        arrays['advantages'] = arrays['advantages'] + .25
        fixed = passcache.write_chunk(keys[0] / 'targets', 'final', arrays, dict(final=True))
        passcache.write_json(keys[0] / 'targets/done.json', dict(record, final=fixed))
        self.same(self.run_main(self.root / 'cached-4', cache=cache), full)
        self.assertIn('differ from their replay', self.log)
        self.assertIn('[cache] targets computed', self.log)
        # The key names its inputs: another audit lane count is another cache.
        self.run_main(self.root / 'cached-5', '--max-steps', '1', cache=cache)
        self.assertEqual(len([p for p in cache.iterdir() if p.is_dir() and 'rejected' not in p.name]), 1)

    def test_a_pass_stopped_midway_resumes_at_its_last_chunk(self):
        from unittest.mock import patch
        import policy_training4.targets as T
        import recurrent_ppo4.optimization as O
        full = self.reference()
        for where in ('targets', 'source'):
            with self.subTest(where=where):
                preempt.reset()
                cache = self.root / f'cache-{where}'
                if where == 'targets':
                    real, calls = T.encode_boards, []

                    def hook(*a, **k):
                        calls.append(1)
                        if len(calls) == 3:
                            preempt.request()
                        return real(*a, **k)
                    patches = [patch.object(T, 'encode_boards', hook)]
                else:
                    real, calls = O.stream_collection_batches, []

                    def hook(*a, **k):
                        for number, item in enumerate(real(*a, **k)):
                            if number == 2:
                                preempt.request()
                            yield item
                    patches = [patch.object(O, 'stream_collection_batches', hook)]
                out = self.root / f'pass-{where}'
                self.run_main(out, cache=cache, expect_exit=preempt.EXIT_PREEMPTED, patches=patches)
                self.same(self.run_main(self.root / f'pass-{where}-again', cache=cache), full)
                self.assertIn(f'resumed from', self.log)

    def test_a_refused_batch_quarantines_its_histories_and_the_run_goes_on(self):
        import json
        from unittest.mock import patch
        import dataset4 as D
        real = D.collate_trajectories
        calls = []

        def collate(rows):
            calls.append(1)
            if len(calls) == 2:
                raise ValueError('Categorical target outside menu')
            return real(rows)

        out = self.root / 'quarantine'
        self.run_main(out, '--max-quarantine-fraction', '.4', patches=[patch.object(D, 'collate_trajectories', collate)])
        self.assertIn('[policy-targets] quarantined', self.log)
        self.assertIn('"quarantine"', self.log)
        result = json.loads((out / 'result.json').read_text())
        self.assertEqual(result['final_gate'], 'accepted')
        calls.clear()
        with self.assertRaisesRegex(Exception, 'quarantine limit'):
            self.run_main(self.root / 'quarantine-2', '--max-quarantine-fraction', '.01',
                          patches=[patch.object(D, 'collate_trajectories', collate)])


    def test_a_probability_mismatch_stays_a_hard_error_in_the_tolerant_pass(self):
        from unittest.mock import patch
        from policy_training4 import targets as T
        real = T.action_logprob_and_kl

        def shifted(lp, *a, **k):
            out = real(lp, *a, **k)
            return out[0] + 1., out[1]

        self.assertTrue(T._pass_data_error(OSError('read')) and T._pass_data_error(EOFError()))
        self.assertFalse(any(T._pass_data_error(e) for e in (ValueError('Frozen behavior probability mismatch'),
                                                              RuntimeError('x'), FloatingPointError('x'))))
        with self.assertRaisesRegex(Exception, 'Frozen behavior probability mismatch'):
            self.run_main(self.root / 'mismatch', '--max-quarantine-fraction', '.9',
                          patches=[patch.object(T, 'action_logprob_and_kl', shifted)])


class TolerantNativeStream(unittest.TestCase):
    """`collated_batches(..., tolerant=True)` over the native service: a refused batch is a
    `BatchFailure`, a service that ended is restarted at the next batch."""

    def test_refused_and_dead_service_batches_fail_alone(self):
        from unittest.mock import patch
        import dataset4 as D
        from trajectory_store4 import collation as C
        started, plan = [], {1: 'refuse', 3: 'die'}

        class Service:
            def __init__(self, *a, **k):
                started.append(self)
                self.queue = []

            def request(self, number, lanes):
                self.queue.append(number)

            def receive(self):
                number = self.queue.pop(0)
                if plan.get(number) == 'refuse':
                    raise C.BatchRefused(number, 'frame outside the represented candidate set')
                if plan.get(number) == 'die':
                    plan.pop(number)
                    raise ValueError('trajectory_cache4 collate: killed by SIGKILL')
                return C.Batch({'number': torch.tensor(number)})

            def alive(self):
                return True

            def close(self):
                pass

        dataset = types.SimpleNamespace(store=None, data_dir=None)
        batches = [[0], [1], [2], [3], [4], [5]]
        with patch.object(D, 'native_collation_refusal', lambda d: None), \
             patch.object(D, 'native_collation_config', lambda d: {}), \
             patch.object(D, 'native_lane', lambda d, s: {'index': s}), \
             patch.object(C, 'CollationService', Service):
            out = list(D._native_collated_batches(dataset, batches, 2, tolerant=True))
            with self.assertRaises(C.BatchRefused):
                plan[1] = 'refuse'
                list(D._native_collated_batches(dataset, batches, 2))
        kinds = ['fail' if isinstance(b, D.BatchFailure) else int(b['number']) for _, b in out]
        self.assertEqual(kinds, [0, 'fail', 2, 'fail', 4, 5])
        self.assertEqual(len(started), 3)   # the tolerant stream restarted once; the strict one started its own


class LegacyImport(DriverFixture):
    """The pre-pass memmaps of the trainer before the cache (G1's, `colab:rl/cache/g1-503c56ac0a/`)
    are imported when their manifest names this run's inputs, verified, and train the same net."""

    def legacy(self, flags='--device cpu --thinking-steps 2 --pilot-class x --unroll 3 --gae-lambda 1.0 --audit-batch-size 2'):
        import hashlib
        import json
        import dataset4 as D
        from policy_training4.admission import select_learner_histories
        from policy_training4.targets import prepare_policy_targets
        from recurrent_ppo4.checkpoint import load_policy
        from value_calibration4.checkpoint import file_digest
        legacy = self.root / 'legacy'
        legacy.mkdir()
        (self.data / 'collection.json').write_text('{}')
        saved = torch.load(self.source, weights_only=False)
        net = load_policy(saved, torch.device('cpu'))
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        select_learner_histories(dataset, self.admission, file_digest(self.source))
        prepare_policy_targets(net, dataset, 'cpu', batch_size=2, board_chunk=0, thinking_steps=2)
        self.addCleanup(dataset._policy_targets_directory.cleanup)
        files = []
        for name in ('advantages', 'returns', 'behavior_lp', 'actor_mask'):
            raw = np.asarray(dataset.ppo_cache[name]).tobytes()
            (legacy / name).write_bytes(raw)
            files.append(dict(name=name, raw_sha256=hashlib.sha256(raw).hexdigest()))
        digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
        (legacy / 'MANIFEST.json').write_text(json.dumps(dict(
            run='fixture', fit_cmdline='python -u train_rl4.py ' + flags, files=files,
            inputs=[dict(file='base/net.pt', sha256=file_digest(self.source)),
                    dict(file='dataset/collection.json', sha256=digest(self.data / 'collection.json')),
                    dict(file='dataset/meta.json', sha256=digest(self.data / 'meta.json'))])))
        return legacy

    def test_a_legacy_pre_pass_trains_the_same_net_and_another_runs_is_refused(self):
        full = self.reference()
        legacy = self.legacy()
        cache = self.root / 'cache-legacy'
        with self.assertRaisesRegex(ValueError, 'pilot-class'):
            self.run_main(self.root / 'legacy-refused', '--cache-import', str(legacy), cache=cache)
        (legacy / 'MANIFEST.json').write_text((legacy / 'MANIFEST.json').read_text().replace('--pilot-class x ', ''))
        self.same(self.run_main(self.root / 'legacy-1', '--cache-import', str(legacy), cache=cache), full)
        self.assertIn('[cache] imported', self.log)
        self.assertIn('fitted_normalization', self.log)


class KernelCheckpointPush(unittest.TestCase):
    """rl_g1_kernel's pusher and resume against a fake Drive: each new checkpoint goes up once (with the one
    before kept), a recreated VM takes the newest verified one, and does not push it back."""

    def setUp(self):
        import json
        import shutil
        import subprocess
        import tempfile
        import rl_g1_kernel as K
        self.K, self.json = K, json
        self.root = Path(tempfile.mkdtemp(prefix='kernel-push-'))
        self.addCleanup(shutil.rmtree, self.root, True)
        drive = self.root / 'drive'
        self.calls = []

        def local(path):
            return drive / path.split(':', 1)[1] if path.startswith('colab:') else Path(path)

        def rc(command, *args, check=True, timeout=None):
            self.calls.append((command, *args))
            out, code = '', 0
            if command in ('copyto', 'moveto'):
                src, dst = local(args[0]), local(args[1])
                if src.exists():
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    (shutil.copyfile if command == 'copyto' else os.replace)(src, dst)
                else:
                    code = 3
            elif command == 'cat':
                code = 0 if local(args[0]).exists() else 3
                out = local(args[0]).read_text() if not code else ''
            elif command == 'lsf':
                out = local(args[0]).name if local(args[0]).exists() else ''
            if check and code:
                raise RuntimeError(f'rclone {command} failed')
            return subprocess.CompletedProcess([command], code, out, '')

        import os
        self.os = os
        self.W = self.root / 'work'
        for name, value in dict(rc=rc, W=str(self.W), FIT=str(self.W / 'fit'), REMOTE='colab:run',
                                say=lambda *a: None, TEST={}).items():
            patcher = unittest.mock.patch.object(K, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)
        self.drive = drive / 'run' / 'fit'

    def save(self, attempts, body):
        """What the trainer's publish_checkpoint leaves: last.pt and last.json (the one before as last.prev.*)."""
        fit = self.W / 'fit'
        fit.mkdir(parents=True, exist_ok=True)
        if (fit / 'last.pt').exists():
            self.os.replace(fit / 'last.pt', fit / 'last.prev.pt')
        (fit / 'last.pt').write_bytes(body)
        record = dict(attempts=attempts, pending=1, bytes=len(body), utc=f't{attempts}',
                      inode=(fit / 'last.pt').stat().st_ino)
        (fit / 'last.json').write_text(self.json.dumps(record))

    def pushes(self):
        return sum(1 for call in self.calls if call[0] == 'copyto' and call[1].endswith('.push.pt'))

    def test_checkpoints_go_up_once_and_a_new_vm_resumes_from_the_newest_verified(self):
        K = self.K
        pusher = K.Pusher(None)
        self.save(1, b'one')
        pusher.push_checkpoint()
        pusher.push_checkpoint()
        self.assertEqual(self.pushes(), 1)
        self.save(2, b'two')
        pusher.push_checkpoint()
        self.assertEqual(((self.drive / 'last.pt').read_bytes(), (self.drive / 'last.prev.pt').read_bytes()), (b'two', b'one'))
        self.assertEqual(self.json.loads((self.drive / 'last.json').read_text())['attempts'], 2)
        self.assertFalse((self.drive / 'last.pt.partial').exists())

        import shutil
        shutil.rmtree(self.W)                                   # a recreated VM
        self.assertTrue(K.pull_checkpoint())
        self.assertEqual((self.W / 'fit' / 'last.pt').read_bytes(), b'two')
        before = self.pushes()
        K.Pusher(None).push_checkpoint()
        self.assertEqual(self.pushes(), before, 'a checkpoint taken from Drive went back up')

        shutil.rmtree(self.W)
        (self.drive / 'last.pt').write_bytes(b'tw0')            # cut off or corrupt: its sha256 differs
        self.assertTrue(K.pull_checkpoint())
        self.assertEqual((self.W / 'fit' / 'last.pt').read_bytes(), b'one')

    def test_a_last_pt_replaced_before_its_last_json_is_not_pushed_under_the_old_record(self):
        K = self.K
        pusher = K.Pusher(None)
        self.save(1, b'one')
        fit = self.W / 'fit'
        (fit / 'last.next.pt').write_bytes(b'two')
        self.os.replace(fit / 'last.next.pt', fit / 'last.pt')    # the trainer renamed last.pt in, last.json is still the old
        pusher.push_checkpoint()
        self.assertEqual(self.pushes(), 0)
        self.assertFalse((fit / '.push.pt').exists())
        self.assertFalse((self.drive / 'last.pt').exists())
        self.save(2, b'two')                                       # last.json caught up
        pusher.push_checkpoint()
        self.assertEqual((self.drive / 'last.pt').read_bytes(), b'two')

    def test_a_checkpoint_written_during_a_push_is_pushed_next(self):
        K = self.K
        pusher = K.Pusher(None)
        self.save(1, b'one')
        real = K.rc

        def rc(command, *args, **kw):
            result = real(command, *args, **kw)
            if command == 'copyto' and args[0].endswith('.push.pt') and not (self.W / 'fit' / 'last.prev.pt').exists():
                self.save(2, b'two')                            # the trainer saved while the upload ran
            return result
        with unittest.mock.patch.object(K, 'rc', rc):
            pusher.push_checkpoint()
            self.assertEqual((self.drive / 'last.pt').read_bytes(), b'one')
            pusher.push_checkpoint()
        self.assertEqual((self.drive / 'last.pt').read_bytes(), b'two')


class PublishCheckpoint(unittest.TestCase):
    def test_last_pt_is_there_at_every_moment_and_the_one_before_is_kept(self):
        import json
        import tempfile
        from recurrent_ppo4 import checkpoint as C
        out = Path(tempfile.mkdtemp(prefix='publish-'))
        self.addCleanup(__import__('shutil').rmtree, out, True)
        progress = lambda n: dict(full_ppo_progress=dict(attempts=n, epoch=0, next_batch=n, accepted=n, terminal=False),
                                  marker=torch.zeros(4) + n)
        C.publish_checkpoint(progress(1), out)
        seen = []
        real_replace = C.os.replace

        def replace(src, dst):
            seen.append((Path(src).name, Path(dst).name, (out / 'last.pt').exists()))
            return real_replace(src, dst)

        with unittest.mock.patch.object(C.os, 'replace', replace):
            record = C.publish_checkpoint(progress(2), out)
        self.assertTrue(all(present for *_, present in seen), seen)
        self.assertIn(('last.next.pt', 'last.pt', True), seen)
        self.assertEqual(torch.load(out / 'last.prev.pt', weights_only=False)['full_ppo_progress']['attempts'], 1)
        self.assertEqual(json.loads((out / 'last.prev.json').read_text())['attempts'], 1)
        self.assertEqual(torch.load(out / 'last.pt', weights_only=False)['full_ppo_progress']['attempts'], 2)
        self.assertEqual(record['inode'], (out / 'last.pt').stat().st_ino)
        self.assertEqual(json.loads((out / 'last.json').read_text())['inode'], record['inode'])
        self.assertNotEqual(record['inode'], (out / 'last.prev.pt').stat().st_ino)


class LegacyManifest(unittest.TestCase):
    """The refusal reads G1's real MANIFEST.json layout (colab:rl/cache/g1-503c56ac0a/, fit_cmdline and
    inputs as written there): every input must match, a missing or different one refuses."""
    G1 = dict(
        fit_cmdline='/opt/rlg1venv/bin/python -u train_rl4.py --init /mnt/work/base --rollout-data /mnt/work/dataset '
                    '--admission /mnt/work/admission.json --out /mnt/work/fit --device cuda --thinking-steps 2 '
                    '--pilot-class terra-low --batch-size 8 --unroll 32 --epochs 1 --max-steps 100000 --lr 1e-5 '
                    '--target-kl 0.02 --value-trunk-grad off --gae-lambda 1.0 --episode-batch 32 --audit-every 125 '
                    '--audit-batch-size 32 --collation native --beta-kl-by-format standard=0.10,highlander=0.02,commander=0.02 '
                    '--seed 31431 --critic-checkpoint /mnt/work/critic/critic.baked.pt ',
        inputs=[dict(file='dataset/collection.json'), dict(file='dataset/meta.json'), dict(file='admission.json'),
                dict(file='train-manifest.json'), dict(file='critic/critic.baked.pt'), dict(file='kit/rl-g1.kit.json'),
                dict(file='base/meta.json'), dict(file='base/net.pt')])

    def test_g1s_manifest_is_accepted_for_its_inputs_and_refused_for_any_other(self):
        import copy
        import hashlib
        import tempfile
        from recurrent_ppo4.passcache import legacy_refusal
        root = Path(tempfile.mkdtemp(prefix='legacy-manifest-'))
        self.addCleanup(__import__('shutil').rmtree, root, True)
        (root / 'dataset').mkdir()
        for name, body in (('dataset/collection.json', b'{"c":1}'), ('dataset/meta.json', b'{"m":1}'), ('admission.json', b'{"a":1}')):
            (root / name).write_bytes(body)
        digest = {'dataset/collection.json': hashlib.sha256(b'{"c":1}').hexdigest(),
                  'dataset/meta.json': hashlib.sha256(b'{"m":1}').hexdigest(),
                  'admission.json': hashlib.sha256(b'{"a":1}').hexdigest(),
                  'critic/critic.baked.pt': 'c' * 64, 'base/net.pt': 'b' * 64}
        manifest = copy.deepcopy(self.G1)
        for entry in manifest['inputs']:
            entry['sha256'] = digest.get(entry['file'], '0' * 64)
        inputs = dict(device='cuda', thinking_steps=2, pilot_class='terra-low', unroll=32, gae_lambda=1.0,
                      audit_lanes=32, behavior_denominator=None)
        refuse = lambda m=manifest, **kw: legacy_refusal(m, dict(inputs, **kw.pop('inputs', {})), kw.pop('source', 'b' * 64),
                                                           kw.pop('critic', 'c' * 64), root / 'dataset', root / 'admission.json')
        self.assertIsNone(refuse())
        self.assertEqual(refuse(source='x' * 64), 'another base checkpoint')
        self.assertEqual(refuse(critic='x' * 64), 'another critic')
        self.assertIn('--gae-lambda', refuse(inputs=dict(gae_lambda=0.95)))
        self.assertIn('--unroll', refuse(inputs=dict(unroll=16)))
        self.assertEqual(refuse(inputs=dict(device='cpu')), 'another device')
        (root / 'dataset' / 'meta.json').write_bytes(b'{"m":1,"elapsed_secs":2}')      # a reconvert
        self.assertEqual(refuse(), 'another dataset meta.json')
        (root / 'dataset' / 'meta.json').write_bytes(b'{"m":1}')
        (root / 'admission.json').write_bytes(b'{"a":2}')
        self.assertEqual(refuse(), 'another admission')
        (root / 'admission.json').write_bytes(b'{"a":1}')
        missing = copy.deepcopy(manifest)
        missing['inputs'] = [e for e in missing['inputs'] if e['file'] != 'dataset/collection.json']
        self.assertEqual(refuse(missing), 'another dataset collection.json')


class StopSignal(unittest.TestCase):
    def test_a_second_signal_does_not_cut_the_save_short(self):
        import signal
        previous = signal.getsignal(signal.SIGTERM)
        self.addCleanup(signal.signal, signal.SIGTERM, previous)
        self.addCleanup(preempt.reset)
        preempt.install()
        with self.assertRaises(preempt.Preempted):
            preempt._handler(signal.SIGTERM, None)
        preempt._handler(signal.SIGTERM, None)                  # the guest's shutdown, while the trainer saves
        self.assertTrue(preempt.requested())


class KernelFinishedFit(KernelCheckpointPush):
    def test_a_finished_fit_pushes_its_log_not_its_last_checkpoint_and_a_stopped_one_its_checkpoint(self):
        K = self.K
        self.save(1, b'one')
        (self.W / 'fit.log').write_text('log')
        (self.W / 'fit' / 'result.json').write_text('{}')
        with K.Pusher(None) as pusher:
            pusher.stop.set()
        self.assertEqual(self.pushes(), 0)
        self.assertTrue((self.drive / 'fit.log.gz').exists())
        (self.W / 'fit' / 'result.json').unlink()
        with self.assertRaises(K.KernelStop):
            with K.Pusher(None) as pusher:
                pusher.stop.set()
                raise K.KernelStop('test')
        self.assertEqual(self.pushes(), 1)
