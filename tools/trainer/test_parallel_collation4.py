"""Forked loader workers (`dataset4.collated_batches`): the same batches, the same audit, the same
run as the serial path, bitwise; and the K2 check without a second encoding pass."""
import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import numpy as np
import torch

import dataset4 as D
from policy_training4.targets import prepare_policy_targets
from test_critic_prefit4 import small_net, write_collection
from test_policy_training4 import assert_state_equal
from value_calibration4.checkpoint import file_digest


class ParallelCollation(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.device = torch.device('cpu')
        self.net = small_net(814)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data, self.source, self.admission = write_collection(self.root, self.net)

    def dataset(self, workers):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        dataset.collate_workers = workers
        return dataset

    def test_workers_collate_the_same_batches_in_the_same_order(self):
        serial, forked = self.dataset(0), self.dataset(3)
        batches = list(D.StatefulBatchSampler4(serial, 2, shuffle=False))
        pairs = list(zip(D.collated_batches(serial, batches), D.collated_batches(forked, batches)))
        self.assertEqual(len(pairs), len(batches))
        for (indices, left), (same, right) in pairs:
            self.assertEqual(indices, same)
            self.assertEqual(left.keys(), right.keys())
            for name in left:
                self.assertEqual(left[name].dtype, right[name].dtype, name)
                self.assertTrue(torch.equal(left[name], right[name]), name)

    def test_the_audit_is_the_same_with_workers(self):
        results = []
        for workers in (0, 3):
            dataset = self.dataset(workers)
            audit = prepare_policy_targets(self.net, dataset, self.device, batch_size=2, board_chunk=0, thinking_steps=2)
            self.addCleanup(dataset._policy_targets_directory.cleanup)
            results.append((audit, {name: np.array(array) for name, array in dataset.ppo_cache.items()}))
        (audit, cache), (forked_audit, forked_cache) = results
        self.assertEqual(audit, forked_audit)
        for name in cache:
            np.testing.assert_array_equal(cache[name], forked_cache[name], err_msg=name)

    def test_the_audit_refuses_a_certified_decision_at_another_depth(self):
        read = D.TrajectoryDataset4.__getitem__

        def deeper(dataset, index):
            row = read(dataset, index)
            row['thinking_steps'] = np.where(row['thinking_steps'] == 2, 3, row['thinking_steps'])
            return row
        with patch.object(D.TrajectoryDataset4, '__getitem__', deeper), \
                self.assertRaisesRegex(ValueError, 'differs from fixed K2'):
            prepare_policy_targets(self.net, self.dataset(0), self.device, batch_size=2, board_chunk=0, thinking_steps=2)

    def test_automatic_workers_fit_the_cores_shared_memory_and_available_memory(self):
        from recurrent_ppo4.driver import loader_workers
        gib = 2 ** 30
        self.assertEqual(loader_workers(-1, 12, 32, 32, 64 * gib, 64 * gib), 10)
        self.assertEqual(loader_workers(5, 12, 32, 32, 0, 0), 5)
        # A 32 x 32 batch is at most 0.5 GiB: 0.8 of 4 GiB of /dev/shm holds 6 in flight, 2 of them the parent's.
        self.assertEqual(loader_workers(-1, 12, 32, 32, 4 * gib, 64 * gib), 4)
        # Typically 0.25 GiB: a worker takes 1.25 GiB of memory, and 0.5 GiB more sits in /dev/shm for the
        # parent; 0.6 of 8 GiB keeps 3.
        self.assertEqual(loader_workers(-1, 12, 32, 32, 64 * gib, 8 * gib), 3)
        # The L4's 128-lane audit (25.5 GiB of /dev/shm, 46.2 GiB available) had 3; memory now keeps 7.
        self.assertEqual(loader_workers(-1, 12, 128, 32, int(25.5 * gib), int(46.2 * gib)), 7)
        self.assertEqual(loader_workers(-1, 12, 32, 32, 0, 64 * gib), 0)
        self.assertEqual(loader_workers(-1, 1, 2, 3, 64 * gib, 64 * gib), 0)

    def test_a_driver_run_with_workers_is_the_serial_run(self):
        from recurrent_ppo4.driver import main

        def run(output, workers):
            args = ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.data),
                    '--admission', str(self.admission), '--out', str(output), '--batch-size', '2', '--unroll', '3',
                    '--device', 'cpu', '--episode-batch', '3', '--audit-every', '2', '--max-steps', '3',
                    '--target-kl', '1', '--critic-prefit-steps', '3', '--critic-prefit-same-data',
                    '--loader-workers', str(workers)]
            with patch('sys.argv', args), redirect_stdout(io.StringIO()), \
                    patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                    patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
                main()
            return torch.load(output / 'net.pt', weights_only=False)

        serial, forked = run(self.root / 'serial', 0), run(self.root / 'forked', 3)
        self.assertEqual(serial['full_ppo_progress']['accepted'], 3)
        assert_state_equal(self, forked['state_dict'], serial['state_dict'])
        assert_state_equal(self, forked['optimizer'], serial['optimizer'])
        self.assertEqual(forked['full_ppo_progress'], serial['full_ppo_progress'])
        self.assertEqual(forked['full_ppo_contract'], serial['full_ppo_contract'])


if __name__ == '__main__':
    unittest.main()
