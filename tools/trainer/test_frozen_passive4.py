"""Passive observations must retain memory without touching Adam or policy weights."""
import copy
from types import SimpleNamespace
import unittest

import torch
import model4 as M
from test_training_execution4 import batch_fixture
from training4.execution import plan_batch
from training4.device_loss import compute_device_loss
from training4.optimizer_step import has_policy_supervision, policy_update_gate, update_parameters


class FrozenPassiveTest(unittest.TestCase):
    def test_candidate_update_needs_a_weighted_trainable_choice(self):
        batch = {
            "step_valid": torch.tensor([[False, True, True, True, True]]),
            "is_decision": torch.tensor([[True, False, True, True, True]]),
            "loss_weight": torch.tensor([[1.0, 1.0, 0.0, 1.0, 1.0]]),
            "head": torch.tensor([[0, 0, 0, 0, 2]]),
            "cand_mask": torch.tensor([[[True, True], [True, True], [True, True],
                                         [True, False], [True, True]]]),
            "cand_free_mask": torch.zeros(1, 5, 2),
        }
        self.assertFalse(has_policy_supervision(batch))
        batch["loss_weight"][0, 2] = 0.5
        self.assertTrue(has_policy_supervision(batch))
        batch["head"][0, 2] = 1
        self.assertFalse(has_policy_supervision(batch))
        batch["cand_free_mask"][0, 2, 0] = 1.0
        self.assertTrue(has_policy_supervision(batch))

    def test_multihead_gate_requires_weighted_pair_or_scalar_supervision(self):
        args = SimpleNamespace(
            train_policy_head_only=True, train_pair_scalar_heads=True,
            distill_bundle=False, think_loss=None, thinking_revision=1,
        )
        self.assertEqual(policy_update_gate(args), {"policy_update_gate": "weighted_heads_v1"})
        batch = {
            "step_valid": torch.tensor([[True, True, False, True]]),
            "is_decision": torch.tensor([[True, True, True, False]]),
            "loss_weight": torch.tensor([[1.0, 0.0, 1.0, 1.0]]),
            "head": torch.tensor([[2, 3, 3, 3]]),
            "cand_mask": torch.zeros(1, 4, 1, dtype=torch.bool),
            "cand_free_mask": torch.zeros(1, 4, 1),
            "pair_mask": torch.tensor([[[True, False]] * 4]),
            "pair_free_mask": torch.tensor([[[0.0, 1.0]] * 4]),
        }
        self.assertFalse(has_policy_supervision(batch, include_pair_scalar=True))
        batch["pair_free_mask"][0, 0, 0] = 1.0
        self.assertTrue(has_policy_supervision(batch, include_pair_scalar=True))
        self.assertFalse(has_policy_supervision(batch))
        batch["loss_weight"][0, 0] = 0.0
        self.assertFalse(has_policy_supervision(batch, include_pair_scalar=True))
        batch["loss_weight"][0, 1] = 0.5
        self.assertTrue(has_policy_supervision(batch, include_pair_scalar=True))
        self.assertFalse(has_policy_supervision(batch))
        args.train_pair_scalar_heads = False
        self.assertEqual(policy_update_gate(args), {"candidate_update_gate": "weighted_choices_v1"})
        args.distill_bundle = True
        self.assertEqual(policy_update_gate(args), {})

    def test_passive_memory_then_real_update_matches_without_spurious_adam_step(self):
        torch.set_num_threads(1)
        torch.manual_seed(832)
        net = M.PlayerNet4(M.Config4(d_model=32, n_layers=1, n_heads=4, d_ff=64))
        for name, parameter in net.named_parameters():
            parameter.requires_grad_(name.startswith(('cand_proj.', 'cand_ctx_proj.', 'cand_scorer.')))
        optimizer = torch.optim.AdamW([p for p in net.parameters() if p.requires_grad])
        batch = batch_fixture(b=2, u=1)
        batch['is_decision'].zero_()
        batch['head'].zero_()
        batch['step_valid'].fill_(True)
        initial = {n: p.detach().clone() for n, p in net.named_parameters()}
        plan = plan_batch(batch, 0)[0]
        memory = torch.zeros(2, M.RECURRENT_SLOTS, 32)
        output = net(*[batch[n][:, 0] for n in M.INPUT_NAMES[:-2]], memory,
                     torch.zeros(2, dtype=torch.long), execution_hint=plan.hint, policy_heads=plan.heads)
        loss, _ = compute_device_loss(*output[1:], net.aux_head(output[0][:, 0]), batch, 0, plan)
        self.assertFalse(loss.requires_grad)
        self.assertFalse(torch.equal(memory, output[0]))
        def forbidden_mutation():
            self.fail('passive batch reached mutation boundary')
        self.assertFalse(update_parameters(loss, net, optimizer,
                                          SimpleNamespace(before_mutation=forbidden_mutation), None, 1))
        self.assertEqual(len(optimizer.state), 0)
        for n, p in net.named_parameters():
            torch.testing.assert_close(p, initial[n], rtol=0, atol=0)
        reference = copy.deepcopy(net)
        expected_opt = torch.optim.AdamW([p for p in reference.parameters() if p.requires_grad])
        # A following supervised update must have Adam step one and no inherited decay.
        for actual_net, actual_opt in ((net, optimizer), (reference, expected_opt)):
            actual_opt.zero_grad(set_to_none=True)
            supervised = sum(p.square().sum() for p in actual_net.parameters() if p.requires_grad)
            self.assertTrue(update_parameters(supervised, actual_net, actual_opt,
                                             SimpleNamespace(before_mutation=lambda: None), None, 1))
        for left, right in zip(net.parameters(), reference.parameters()):
            torch.testing.assert_close(left, right, rtol=0, atol=0)
        self.assertTrue(all(int(state['step']) == 1 for state in optimizer.state.values()))


if __name__ == '__main__':
    unittest.main()
