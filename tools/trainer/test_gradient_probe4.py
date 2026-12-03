"""Gradient probe (`recurrent_ppo4.probe`): the halves' policy gradients and the value gradient at
the source weights, the same gradient an episode step would take, and nothing moves."""
import copy
import io
import json
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import torch

import dataset4 as D
from policy_training4.targets import prepare_policy_targets
from recurrent_ppo4.episodes import episode_step
from recurrent_ppo4.forward import episode_prefixes
from recurrent_ppo4.probe import HEADS, gradient_probe
from test_critic_prefit4 import small_net, write_collection
from test_policy_training4 import assert_state_equal
from value_calibration4.checkpoint import file_digest


class GradientProbe(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.device = torch.device('cpu')
        self.net = small_net(814)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data, self.source, self.admission = write_collection(self.root, self.net)
        self.net.checkpoint_during_eval = self.net.cfg.activation_checkpointing = True

    def audited(self):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        audit = prepare_policy_targets(self.net, dataset, self.device, batch_size=2, board_chunk=0)
        self.addCleanup(dataset._policy_targets_directory.cleanup)
        return dataset, audit

    def test_the_probe_takes_an_episode_steps_gradient_and_moves_nothing(self):
        dataset, audit = self.audited()
        prefixes = episode_prefixes(dataset)
        state = copy.deepcopy(self.net.state_dict())
        report = gradient_probe(self.net, dataset, prefixes, self.device, 2)
        assert_state_equal(self, self.net.state_dict(), state)
        self.assertTrue(all(parameter.grad is None for parameter in self.net.parameters()))
        self.assertEqual(report['histories'], [5, 4])
        self.assertEqual(sum(report['decisions']), audit['decisions_checked'])
        self.assertEqual(sum(report['frames']), audit['frames'])
        for scope in ('all', 'trunk'):
            self.assertLessEqual(abs(report['policy_cosine'][scope]), 1 + 1e-9)
            self.assertGreater(report['policy_norm'][scope], 0)
            self.assertGreater(report['value_norm'][scope], 0)
        self.assertLess(report['policy_norm']['trunk'], report['policy_norm']['all'])
        self.assertEqual(report['value_trunk_grad'], 'on')
        # The probe's gradient over both halves is the one step over the whole collection.
        twin = copy.deepcopy(self.net)
        step = episode_step(twin, torch.optim.SGD(twin.parameters(), lr=0.), dataset,
                            [tuple(history) for history in dataset.trajectories], prefixes, self.device, 2)
        torch.testing.assert_close(report['step_norm']['all'], step['grad_norm'], rtol=1e-5, atol=0)

    def test_the_trunk_is_everything_outside_the_heads(self):
        names = [name for name, _ in self.net.named_parameters()]
        trunk = [name for name in names if not name.startswith(HEADS)]
        for shared in ('trunk_layers.0.', 'recurrent_cell.', 'thinking_block.', 'h_norm.', 'relational.'):
            self.assertTrue(any(name.startswith(shared) for name in trunk), shared)
        for head in ('seat_value_head.', 'cand_scorer.', 'pair_scorer.', 'scalar_head.'):
            self.assertFalse(any(name.startswith(head) for name in trunk), head)

    def test_driver_prints_the_probe_and_writes_nothing(self):
        from recurrent_ppo4.driver import main
        out = self.root / 'probe'
        args = ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.data),
                '--admission', str(self.admission), '--out', str(out), '--batch-size', '2', '--unroll', '3',
                '--device', 'cpu', '--gradient-probe']
        printed = io.StringIO()
        with patch('sys.argv', args), redirect_stdout(printed), \
                patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
            main()
        report = json.loads(printed.getvalue().strip().splitlines()[-1])
        self.assertEqual(report['gradient_probe']['histories'], [5, 4])
        self.assertIn('probability_replay', report)
        self.assertFalse(out.exists())


if __name__ == '__main__':
    unittest.main()
