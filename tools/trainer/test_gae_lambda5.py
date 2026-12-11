"""GAE with lambda below 1: the reverse GAE itself, `prepare_policy_targets(gae_lambda=...)` and the
PPO driver's refusal unless a critic whose drift gate passed is named."""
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
from recurrent_ppo4.collection import stream_collection_batches
from recurrent_ppo4.forward import episode_prefixes
from policy_training4.targets import lambda_advantages, prepare_policy_targets
from recurrent_ppo4.critic_gate import read_gate_report
from recurrent_ppo4.driver import compute_reverse_gae
from recurrent_ppo4.driver import main as ppo
from test_critic_prefit4 import save_net, small_net, write_collection
from test_structure4 import small_forest
from value_calibration4.checkpoint import file_digest

CPU = torch.device('cpu')


class ReverseGae(unittest.TestCase):
    values = [.2, .5, .4, .7]
    outcome = 1.

    def gae(self, lam):
        values = torch.tensor([self.values])
        terminal = torch.tensor([[False, False, False, True]])
        outcomes = torch.full((1, 4), self.outcome)
        return compute_reverse_gae(values, outcomes, torch.ones(1, 4, dtype=torch.bool), terminal, 1., lam)

    def test_lambda_one_is_the_monte_carlo_advantage_and_zero_the_one_step_error(self):
        advantage, returns = self.gae(1.)
        np.testing.assert_allclose(advantage[0].numpy(), [self.outcome - v for v in self.values], atol=1e-6)
        np.testing.assert_allclose(returns[0].numpy(), [self.outcome] * 4, atol=1e-6)
        advantage, _ = self.gae(0.)
        np.testing.assert_allclose(advantage[0].numpy(), [.3, -.1, .3, .3], atol=1e-6)

    def test_an_intermediate_lambda_decays_the_later_errors(self):
        lam = .5
        deltas = [.3, -.1, .3, .3]
        expected = [sum(lam ** k * deltas[t + k] for k in range(4 - t)) for t in range(4)]
        np.testing.assert_allclose(self.gae(lam)[0][0].numpy(), expected, atol=1e-6)
        # The numpy version `prepare_policy_targets` uses is the same recursion.
        np.testing.assert_allclose(lambda_advantages(self.values, self.outcome, lam), expected, atol=1e-6)
        np.testing.assert_allclose(lambda_advantages(self.values, self.outcome, 1.),
                                   [self.outcome - v for v in self.values], atol=1e-6)

    def test_lambda_095_matches_a_hand_computed_example(self):
        # deltas .3, -.1, .3, .3 (terminal: outcome - v). A3 = .3; A2 = .3 + .95*.3 = .585;
        # A1 = -.1 + .95*.585 = .45575; A0 = .3 + .95*.45575 = .7329625. Returns = v + A.
        advantage, returns = self.gae(.95)
        np.testing.assert_allclose(advantage[0].numpy(), [.7329625, .45575, .585, .3], atol=1e-6)
        np.testing.assert_allclose(returns[0].numpy(), [.9329625, .95575, .985, 1.], atol=1e-6)
        np.testing.assert_allclose(lambda_advantages(self.values, self.outcome, .95),
                                   [.7329625, .45575, .585, .3], atol=1e-6)


class Targets(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.net = small_net(814)
        self.data, self.source, self.admission = write_collection(self.root, self.net)
        self.critic = small_net(99)
        self.critic.attach_structure(small_forest())

    def dataset(self):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        return dataset

    def test_lambda_below_one_needs_a_critic_and_changes_the_advantages_only(self):
        with self.assertRaisesRegex(ValueError, 'needs a separately trained critic'):
            prepare_policy_targets(self.net, self.dataset(), CPU, batch_size=2, board_chunk=0, gae_lambda=.9)
        with self.assertRaisesRegex(ValueError, 'lambda must be in'):
            prepare_policy_targets(self.net, self.dataset(), CPU, batch_size=2, board_chunk=0,
                                   critic=self.critic, gae_lambda=0.)
        one, bootstrapped = self.dataset(), self.dataset()
        first = prepare_policy_targets(self.net, one, CPU, batch_size=2, board_chunk=0, critic=self.critic)
        second = prepare_policy_targets(self.net, bootstrapped, CPU, batch_size=2, board_chunk=0, critic=self.critic,
                                        gae_lambda=.5)
        self.assertNotIn('gae_lambda', first)
        self.assertEqual(second['gae_lambda'], .5)
        mask = one.ppo_cache['actor_mask']
        for name in ('actor_mask', 'behavior_lp', 'returns'):
            np.testing.assert_array_equal(bootstrapped.ppo_cache[name], one.ppo_cache[name], err_msg=name)
        self.assertGreater(int(mask.sum()), 2)
        raw_one = one.ppo_cache['advantages'] * first['advantage_std_before_normalization'] \
            + first['advantage_mean_before_normalization']
        raw_two = bootstrapped.ppo_cache['advantages'] * second['advantage_std_before_normalization'] \
            + second['advantage_mean_before_normalization']
        self.assertFalse(np.allclose(raw_one[mask], raw_two[mask]))
        # Each decision's raw advantage is the GAE of its history's critic values.
        values = np.zeros(one.ppo_cache['returns'].shape, dtype=np.float32)
        with torch.no_grad():
            for indices, batch, outputs in stream_collection_batches(
                    self.critic, one, episode_prefixes(one), CPU, 2):
                for lane, index in enumerate(indices):
                    if index >= 0:
                        values[index] = [float(output[4][lane]) for output in outputs]
        self.critic.clear_structure()
        for trajectory in bootstrapped.trajectories:
            sizes = [len(bootstrapped.segments[s]) for s in trajectory]
            flat = np.concatenate([values[s, :n] for s, n in zip(trajectory, sizes)])
            expected = lambda_advantages(flat, float(one.ppo_cache['returns'][trajectory[0], 0]), .5)
            start = 0
            for s, n in zip(trajectory, sizes):
                chosen = mask[s, :n]
                np.testing.assert_allclose(raw_two[s, :n][chosen], expected[start:start + n][chosen], atol=2e-5)
                start += n


class Gate(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.net = small_net(814)
        self.data, self.source, self.admission = write_collection(self.root, self.net)
        self.critic = self.root / 'critic.pt'
        save_net(small_net(99), self.critic, small_forest())

    def report(self, name, passed=True, sha=None, probe=True):
        path = self.root / name
        gates = dict(drift=dict(passed=passed, max_abs_mean_step=.001, threshold=.002))
        if probe is not None:
            gates['gradient_probe'] = dict(passed=probe)
        path.write_text(json.dumps(dict(checkpoint_sha256=sha or file_digest(self.critic), gates=gates)))
        return path

    def probe_output(self, name, cosine):
        path = self.root / name
        path.write_text('[policy-targets] noise\n' + json.dumps(dict(gradient_probe=dict(policy_cosine=dict(
            all=cosine, trunk=cosine)))) + '\n')
        return path

    def run_ppo(self, *extra):
        args = ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.data), '--admission',
                str(self.admission), '--batch-size', '2', '--unroll', '3', '--device', 'cpu', '--episode-batch', '3',
                '--lr', '1e-4', '--target-kl', '1', '--max-steps', '1', '--loader-workers', '0',
                '--out', str(self.root / f'out{len(list(self.root.iterdir()))}'), *extra]
        with patch('sys.argv', args), redirect_stdout(io.StringIO()), \
                patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
            ppo()
        return torch.load(Path(args[args.index('--out') + 1]) / 'net.pt', weights_only=False)['full_ppo_contract']

    def refused(self, *extra):
        with redirect_stderr(io.StringIO()) as error, self.assertRaises(SystemExit):
            self.run_ppo(*extra)
        return error.getvalue()

    def test_the_gate_report_must_name_this_critic_and_a_passed_drift_gate(self):
        sha = file_digest(self.critic)
        self.assertEqual(read_gate_report(self.report('ok.json'), sha)['drift_threshold'], .002)
        with self.assertRaisesRegex(ValueError, 'not the gate report of this critic'):
            read_gate_report(self.report('other.json', sha='0' * 64), sha)
        for bad in (False, None):
            with self.assertRaisesRegex(ValueError, 'did not pass the drift gate'):
                read_gate_report(self.report('bad.json', passed=bad), sha)

    def test_the_gradient_probe_must_have_passed_unless_it_is_the_probe_itself(self):
        sha = file_digest(self.critic)
        for probe in (None, False):
            with self.assertRaisesRegex(ValueError, 'gradient probe is missing or failed'):
                read_gate_report(self.report('p.json', probe=probe), sha)
            self.assertEqual(read_gate_report(self.report('p.json', probe=probe), sha, need_probe=False)['drift_max'], .001)

    def test_merging_the_two_probe_outputs_doubles_or_not(self):
        from critic5.driver import main as critic_main
        sha = file_digest(self.critic)
        one, low = self.probe_output('one.txt', .10), self.probe_output('low.txt', .25)
        path = self.report('m.json', probe=None)
        verdict = critic_main(['--merge-probe', str(path), '--probe-lambda1', str(one), '--probe-lambda-low', str(low)])
        self.assertTrue(verdict['passed'])
        self.assertTrue(json.loads(path.read_text())['gate2_passed'])
        self.assertEqual(read_gate_report(path, sha)['drift_max'], .001)
        weak = self.probe_output('weak.txt', .15)
        path = self.report('n.json', probe=None)
        self.assertFalse(critic_main(['--merge-probe', str(path), '--probe-lambda1', str(one), '--probe-lambda-low',
                                      str(weak)])['passed'])
        self.assertFalse(json.loads(path.read_text())['gate2_passed'])
        with self.assertRaisesRegex(ValueError, 'gradient probe is missing or failed'):
            read_gate_report(path, sha)
        # A negative or zero cosine never passes, whatever the ratio.
        path = self.report('o.json', probe=None)
        self.assertFalse(critic_main(['--merge-probe', str(path), '--probe-lambda1', str(self.probe_output('neg.txt', -.2)),
                                      '--probe-lambda-low', str(self.probe_output('zero.txt', 0.))])['passed'])

    def test_lambda_below_one_is_refused_without_a_critic_with_a_passed_gate(self):
        critic = ('--critic-checkpoint', str(self.critic))
        self.assertIn('--critic-checkpoint and --critic-gate-report', self.refused('--gae-lambda', '.9'))
        self.assertIn('--critic-checkpoint and --critic-gate-report', self.refused('--gae-lambda', '.9', *critic))
        self.assertIn('--critic-checkpoint and --critic-gate-report',
                      self.refused('--gae-lambda', '.9', '--critic-gate-report', str(self.report('a.json'))))
        self.assertIn('did not pass the drift gate', self.refused(
            '--gae-lambda', '.9', *critic, '--critic-gate-report', str(self.report('b.json', passed=False))))
        self.assertIn('not the gate report', self.refused(
            '--gae-lambda', '.9', *critic, '--critic-gate-report', str(self.report('c.json', sha='1' * 64))))
        self.assertIn('belongs to --gae-lambda below 1', self.refused(
            *critic, '--critic-gate-report', str(self.report('d.json'))))
        self.assertIn('must be in (0, 1]', self.refused('--gae-lambda', '1.5'))
        self.assertIn('gamma=1', self.refused('--gamma', '.9'))

    def test_a_passed_gate_lets_lambda_below_one_run_and_the_contract_names_it(self):
        report = self.report('good.json')
        contract = self.run_ppo('--gae-lambda', '.9', '--critic-checkpoint', str(self.critic),
                                '--critic-gate-report', str(report))
        self.assertEqual(contract['gae_lambda'], .9)
        self.assertEqual(contract['critic_gate_report']['sha256'], read_gate_report(report, file_digest(self.critic))['sha256'])
        self.assertIn('GAE(gamma=1, lambda=0.9)', contract['target'])
        plain = self.run_ppo()
        self.assertNotIn('gae_lambda', plain)
        self.assertEqual(plain['target'], 'complete terminal side outcome; gamma=lambda=1')


if __name__ == '__main__':
    unittest.main()
