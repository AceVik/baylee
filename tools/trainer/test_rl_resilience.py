"""RL resilience: whole-episode PPO resumes bit for bit from any checkpoint (mid-window, on a gate, mid-epoch,
after a stop request), quarantines failing groups, and rolls back once on persistent non-finite losses."""
import copy
import io
import types
import unittest
import unittest.mock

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
        # Each epoch is two groups and closes with a gate: steps 1, 3 and 5 stop mid-epoch and mid-window.
        self.assertEqual(windows, [1, 3, 5])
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
