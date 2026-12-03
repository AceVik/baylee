"""Whole-episode PPO steps: the same gradient as the segment updates, one step per group, gated."""
import copy
import types
import unittest
import unittest.mock

import numpy as np
import torch

import model5 as M
from recurrent_ppo4 import episodes as E
from recurrent_ppo4.forward import episode_prefixes, segment_outputs
from recurrent_ppo4.optimization import ppo_loss, source_readouts
from test_policy_training4 import assert_state_equal
from test_recurrent_ppo5 import EpisodeDataset


class CachedEpisodes(EpisodeDataset):
    """The fixture with the audited target cache and segment rows `episodes` counts from."""
    def __init__(self, net):
        super().__init__(net)
        for row in self.rows:
            row.setdefault('source_kind', np.zeros_like(row['head']))
        self.ppo_cache = dict(actor_mask=np.stack([row['actor_mask'] for row in self.rows]))
        self.segments = [list(range(int(row['step_valid'].sum()))) for row in self.rows]


def settings(**overrides):
    values = dict(episode_batch=1, audit_every=1, epochs=1, max_steps=8, seed=7, batch_size=2,
                  clip_eps=.2, beta_kl=.02, target_kl=1., uncertified_target_kl=None)
    values.update(overrides)
    return types.SimpleNamespace(**values)


def fresh_progress():
    return dict(epoch=0, next_batch=0, attempts=0, accepted=0, updates=[], terminal=False)


class EpisodePPO(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        torch.manual_seed(814)
        self.device = torch.device('cpu')
        self.net = M.PlayerNet5(M.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64,
                                          relational_revision=2, candidate_context_revision=2)).eval()
        self.data = CachedEpisodes(self.net)
        self.prefixes = episode_prefixes(self.data)

    def test_lanes_keep_each_history_contiguous_and_whole(self):
        histories = [(0, 1, 2), (3,), (4, 5)]
        batches = E.lane_schedule(histories, 2)
        streams = [[batch[lane] for batch in batches if batch[lane] >= 0] for lane in range(2)]
        self.assertEqual(sorted(streams), [[0, 1, 2], [4, 5, 3]])
        self.assertEqual(E.lane_schedule(histories, 1), [[0], [1], [2], [4], [5], [3]])
        self.assertEqual(len(E.lane_schedule(histories, 9)[0]), 3)

    def test_groups_cover_every_history_once_and_reshuffle_by_epoch(self):
        first = E.episode_groups(self.data, 1, 7, 0)
        self.assertEqual(sorted(h for g in first for h in g), [(0, 1), (2, 3)])
        self.assertEqual(first, E.episode_groups(self.data, 1, 7, 0))
        self.assertEqual(len(E.episode_groups(self.data, 5, 7, 0)), 1)
        with self.assertRaises(ValueError):
            E.episode_groups(self.data, 0, 7, 0)

    def test_one_group_step_has_the_gradient_of_one_segment_update_over_the_group(self):
        reference = copy.deepcopy(self.net)
        output = segment_outputs(reference, self.data, [0, 1, 2, 3], self.prefixes, self.device)
        ppo_loss(output).backward()
        torch.nn.utils.clip_grad_norm_(reference.parameters(), 1)
        frozen = torch.optim.SGD(self.net.parameters(), lr=0.)
        record = E.episode_step(self.net, frozen, self.data, [(0, 1), (2, 3)], self.prefixes, self.device, lanes=2)
        self.assertEqual((record['histories'], record['decisions'], record['frames']), (2, 8, 12))
        compared = 0
        for (name, mine), (_, theirs) in zip(self.net.named_parameters(), reference.named_parameters()):
            if theirs.grad is None:
                self.assertTrue(mine.grad is None or not bool(mine.grad.abs().sum()), name)
                continue
            torch.testing.assert_close(mine.grad, theirs.grad, atol=2e-6, rtol=1e-5, msg=name)
            compared += 1
        self.assertGreater(compared, 10)
        # Lane count changes the schedule, never the gradient.
        single = copy.deepcopy(self.net)
        single.zero_grad(set_to_none=True)
        E.episode_step(single, torch.optim.SGD(single.parameters(), lr=0.), self.data, [(0, 1), (2, 3)],
                       self.prefixes, self.device, lanes=1)
        for (name, one), (_, two) in zip(single.named_parameters(), self.net.named_parameters()):
            if two.grad is not None:
                torch.testing.assert_close(one.grad, two.grad, atol=2e-6, rtol=1e-5, msg=name)

    def test_audit_every_two_steps_gates_once_and_keeps_both(self):
        optimizer = torch.optim.AdamW(self.net.parameters(), lr=1e-4)
        source = source_readouts(self.net, self.data, self.prefixes, self.device, 2)
        progress, saves = fresh_progress(), []
        before = copy.deepcopy(self.net.state_dict())
        E.episode_steps(self.net, optimizer, self.data, self.prefixes, self.device,
                        settings(audit_every=2), progress, source, lambda: saves.append(progress['attempts']))
        self.assertEqual((progress['attempts'], progress['accepted'], progress['terminal']), (2, 2, False))
        self.assertEqual([u['accepted'] for u in progress['updates']], [True, True])
        self.assertNotIn('collection_behavior_kl', progress['updates'][0])
        self.assertIn('collection_behavior_kl', progress['updates'][1])
        self.assertEqual(saves, [2, 2])  # the gate, then the epoch's end
        self.assertTrue(any(bool((value != before[key]).any()) for key, value in self.net.state_dict().items()))

    def test_failed_gate_restores_the_last_gated_weights_optimizer_and_stops(self):
        optimizer = torch.optim.AdamW(self.net.parameters(), lr=1e-2)
        source = source_readouts(self.net, self.data, self.prefixes, self.device, 2)
        before, adam = copy.deepcopy(self.net.state_dict()), copy.deepcopy(optimizer.state_dict())
        progress, saves = fresh_progress(), []
        E.episode_steps(self.net, optimizer, self.data, self.prefixes, self.device,
                        settings(audit_every=2, target_kl=1e-12), progress, source,
                        lambda: saves.append(progress['attempts']))
        assert_state_equal(self, self.net.state_dict(), before)
        assert_state_equal(self, optimizer.state_dict(), adam)
        self.assertTrue(progress['terminal'])
        self.assertEqual((progress['attempts'], progress['accepted']), (0, 0))
        self.assertEqual([u['accepted'] for u in progress['updates']], [False, False])
        self.assertEqual(progress['updates'][-1]['reason'], 'collection_behavior_kl_rejected')
        self.assertEqual(saves, [0])

    def test_an_accepted_gate_is_kept_for_the_final_gate_and_a_rollback_restores_the_earlier_one(self):
        optimizer = torch.optim.AdamW(self.net.parameters(), lr=1e-4)
        source = source_readouts(self.net, self.data, self.prefixes, self.device, 2)
        progress = fresh_progress()
        E.episode_steps(self.net, optimizer, self.data, self.prefixes, self.device,
                        settings(audit_every=1), progress, source, lambda: None)
        gate = progress['last_gate']
        self.assertEqual(gate['attempts'], progress['attempts'])
        self.assertEqual(gate['collection_behavior_kl'], progress['updates'][-1]['collection_behavior_kl'])
        self.assertEqual(gate['refused'], [])
        failed = fresh_progress()
        E.episode_steps(self.net, torch.optim.AdamW(self.net.parameters(), lr=1e-2), self.data, self.prefixes,
                        self.device, settings(target_kl=1e-12), failed, source, lambda: None)
        self.assertNotIn('last_gate', failed)

    def test_the_gate_runs_in_audit_lanes_and_measures_the_same_divergence(self):
        source = source_readouts(self.net, self.data, self.prefixes, self.device, 2)
        lanes, real = [], E.collection_divergence

        def spy(net, dataset, prefixes, device, batch_size, drift=None):
            lanes.append(batch_size)
            return real(net, dataset, prefixes, device, batch_size, drift)

        measured = []
        for audit in (1, 0):
            net = copy.deepcopy(self.net)
            progress = fresh_progress()
            with unittest.mock.patch.object(E, 'collection_divergence', spy):
                E.episode_steps(net, torch.optim.AdamW(net.parameters(), lr=1e-4), self.data, self.prefixes,
                                self.device, settings(audit_every=2, audit_batch_size=audit), progress, source,
                                lambda: None)
            measured.append(progress['last_gate']['collection_behavior_kl'])
        # 0 keeps the step lanes (`batch_size` 2); the steps themselves never change.
        self.assertEqual(lanes, [1, 2])
        self.assertGreater(measured[0], 0)
        torch.testing.assert_close(measured[0], measured[1], rtol=1e-4, atol=1e-12)

    def test_tf32_steps_restore_the_matmul_settings(self):
        before = torch.backends.cuda.matmul.allow_tf32, torch.backends.cudnn.allow_tf32
        with E.step_matmul(True):
            self.assertTrue(torch.backends.cuda.matmul.allow_tf32 and torch.backends.cudnn.allow_tf32)
        self.assertEqual((torch.backends.cuda.matmul.allow_tf32, torch.backends.cudnn.allow_tf32), before)
        with E.step_matmul(False):
            self.assertEqual((torch.backends.cuda.matmul.allow_tf32, torch.backends.cudnn.allow_tf32), before)

    def test_max_steps_closes_with_a_gate(self):
        optimizer = torch.optim.AdamW(self.net.parameters(), lr=1e-4)
        source = source_readouts(self.net, self.data, self.prefixes, self.device, 2)
        progress = fresh_progress()
        E.episode_steps(self.net, optimizer, self.data, self.prefixes, self.device,
                        settings(audit_every=4, max_steps=1), progress, source, lambda: None)
        self.assertEqual((progress['attempts'], progress['accepted']), (1, 1))
        self.assertIn('collection_behavior_kl', progress['updates'][0])
        self.assertEqual(progress['next_batch'], 1)


if __name__ == '__main__':
    unittest.main()
