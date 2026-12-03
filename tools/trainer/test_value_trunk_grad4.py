"""`--value-trunk-grad off`: the value loss trains `seat_value_head` alone; the policy gradient,
every forward output and the default run are unchanged."""
import copy
import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import torch

import dataset4 as D
from policy_training4.targets import prepare_policy_targets
from recurrent_ppo4.episodes import group_terms
from recurrent_ppo4.forward import episode_prefixes
from recurrent_ppo4.probe import gradient_probe
from test_critic_prefit4 import small_net, write_collection
from value_calibration4.checkpoint import file_digest


class ValueTrunkGradient(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.device = torch.device('cpu')
        self.net = small_net(814)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data, self.source, self.admission = write_collection(self.root, self.net)
        self.dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(self.dataset.store.close)
        prepare_policy_targets(self.net, self.dataset, self.device, batch_size=2, board_chunk=0)
        self.addCleanup(self.dataset._policy_targets_directory.cleanup)
        self.prefixes = episode_prefixes(self.dataset)

    def gradients(self, net, term):
        """Per parameter, the gradient of the collection's policy (0) or value (2) sum, or None."""
        named = list(net.named_parameters())
        sums = [None] * len(named)
        histories = [tuple(history) for history in self.dataset.trajectories]
        for terms in group_terms(net, self.dataset, histories, self.prefixes, self.device, 2):
            if terms[term] is None:
                continue
            grads = torch.autograd.grad(terms[term], [p for _, p in named], allow_unused=True)
            sums = [g if s is None else s if g is None else s + g for s, g in zip(sums, grads)]
        return {name: total for (name, _), total in zip(named, sums)}

    def test_off_leaves_the_value_gradient_on_the_head_alone_and_the_policy_gradient_as_it_was(self):
        cut = copy.deepcopy(self.net)
        cut.detach_value_input = True
        value = self.gradients(cut, 2)
        for name, gradient in value.items():
            if name.startswith('seat_value_head.'):
                self.assertGreater(float(gradient.abs().sum()), 0, name)
            else:
                self.assertTrue(gradient is None or not bool(gradient.any()), name)
        full = self.gradients(self.net, 2)
        self.assertTrue(any(gradient is not None and bool(gradient.any())
                            for name, gradient in full.items() if name.startswith('trunk_layers.')))
        for name, gradient in full.items():
            if name.startswith('seat_value_head.'):
                torch.testing.assert_close(value[name], gradient, rtol=0, atol=0)
        policy, kept = self.gradients(cut, 0), self.gradients(self.net, 0)
        for name, gradient in kept.items():
            self.assertEqual(gradient is None, policy[name] is None, name)
            if gradient is not None:
                torch.testing.assert_close(policy[name], gradient, rtol=0, atol=0, msg=name)
        report = gradient_probe(cut, self.dataset, self.prefixes, self.device, 2)
        self.assertEqual((report['value_trunk_grad'], report['value_norm']['trunk']), ('off', 0.))

    def test_driver_binds_off_only_when_set(self):
        from recurrent_ppo4.driver import main

        def run(output, *extra):
            args = ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.data),
                    '--admission', str(self.admission), '--out', str(output), '--batch-size', '2', '--unroll', '3',
                    '--device', 'cpu', '--episode-batch', '3', '--max-steps', '1', '--target-kl', '1', *extra]
            with patch('sys.argv', args), redirect_stdout(io.StringIO()), \
                    patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                    patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
                main()
            return torch.load(output / 'net.pt', weights_only=False)

        default, off = run(self.root / 'default'), run(self.root / 'off', '--value-trunk-grad', 'off')
        self.assertNotIn('value_trunk_grad', default['full_ppo_contract'])
        self.assertEqual(off['full_ppo_contract'].pop('value_trunk_grad'), 'off')
        self.assertEqual(off['full_ppo_contract'], default['full_ppo_contract'])
        self.assertEqual(off['full_ppo_progress']['accepted'], 1)
        moved = [name for name, value in off['state_dict'].items()
                 if not torch.equal(value, default['state_dict'][name])]
        self.assertTrue(moved)
        with self.assertRaisesRegex(ValueError, 'experiment contract differs'):
            run(self.root / 'off', '--max-steps', '2', '--resume', str(self.root / 'off/last.pt'))


if __name__ == '__main__':
    unittest.main()
