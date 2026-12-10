"""`--new-columns-lr`: exactly the Encoder 11 input columns get an optimizer group of their own."""
import unittest
import torch
import model4 as M4
import model5 as M5
from test_encoder11_contract import build
from training4.new_columns import NEW_COLUMNS, new_columns_l2, with_new_columns

BASE_LR, NEW_LR = 1e-3, 0.25


def warm_started():
    old = build()
    new = build(entity_feat_width=M4.ENTITY_FEAT_WIDTH11, cand_feat_width=M4.CAND_FEAT_WIDTH11)
    new.load_state_dict(M5.warmstart_encoder11(old.state_dict(), new), strict=True)
    return new


def optimizer_for(net, new_lr):
    groups, attach = with_new_columns(net, [dict(params=list(net.parameters()), lr=BASE_LR)], new_lr, 0.)
    optimizer = torch.optim.AdamW(groups, weight_decay=0.)
    attach(optimizer)
    return optimizer


class NewColumnsLr(unittest.TestCase):
    def setUp(self):
        torch.manual_seed(5)
        self.net = warm_started()

    def test_the_group_holds_only_the_added_input_weights(self):
        optimizer = optimizer_for(self.net, NEW_LR)
        main, new = optimizer.param_groups
        self.assertEqual(new["name"], "new_columns")
        self.assertEqual(new["lr"], NEW_LR)
        params = dict(self.net.named_parameters())
        # Every network parameter stays in the main group, once.
        self.assertEqual([id(p) for p in main["params"]], [id(p) for p in params.values()])
        hidden = params["entity_proj.0.weight"].shape[0]
        self.assertEqual(sum(p.numel() for p in new["params"]),
                         hidden * (M4.ENTITY_FEAT_WIDTH11 - M4.ENTITY_FEAT_WIDTH)
                         + params["cand_proj.0.weight"].shape[0] * (M4.CAND_FEAT_WIDTH11 - M4.CAND_FEAT_WIDTH))
        self.assertEqual([tuple(p.shape) for p in new["params"]],
                         [(hidden, 41), (params["cand_proj.0.weight"].shape[0], 5)])
        self.assertTrue(all(id(p) not in {id(q) for q in params.values()} for p in new["params"]))
        # The carriers are the slices past the Encoder 10 widths (zero from the warm start).
        for name, start in NEW_COLUMNS.items():
            self.assertTrue(torch.equal(params[name][:, start:], torch.zeros_like(params[name][:, start:])))
        self.assertEqual(new_columns_l2(self.net), 0.0)

    def test_only_those_columns_learn_at_their_own_rate(self):
        optimizer = optimizer_for(self.net, NEW_LR)
        before = {k: v.detach().clone() for k, v in self.net.state_dict().items()}
        for p in self.net.parameters():
            p.grad = torch.ones_like(p)
        optimizer.step()
        after = self.net.state_dict()
        for name, tensor in before.items():
            moved = (after[name] - tensor).double()
            if name in NEW_COLUMNS:
                start = NEW_COLUMNS[name]
                self.assertTrue(torch.allclose(moved[:, :start], torch.full_like(moved[:, :start], -BASE_LR), atol=1e-6))
                self.assertTrue(torch.allclose(moved[:, start:], torch.full_like(moved[:, start:], -NEW_LR), atol=1e-6))
            elif tensor.is_floating_point() and name in dict(self.net.named_parameters()):
                self.assertTrue(torch.allclose(moved, torch.full_like(moved, -BASE_LR), atol=1e-6), name)
        count = sum(self.net.state_dict()[n][:, s:].numel() for n, s in NEW_COLUMNS.items())
        self.assertAlmostEqual(new_columns_l2(self.net), NEW_LR * count ** .5, places=4)

    def test_a_second_step_keeps_its_own_moments(self):
        optimizer = optimizer_for(self.net, NEW_LR)
        for _ in range(2):
            for p in self.net.parameters():
                p.grad = torch.ones_like(p)
            optimizer.step()
        weight = self.net.state_dict()["cand_proj.0.weight"]
        self.assertTrue(torch.allclose(weight[:, M4.CAND_FEAT_WIDTH:].double(),
                                       torch.full_like(weight[:, M4.CAND_FEAT_WIDTH:].double(), -2 * NEW_LR), atol=1e-5))

    def test_without_the_option_nothing_changes(self):
        groups = [dict(params=list(self.net.parameters()))]
        same, attach = with_new_columns(self.net, groups, None, 0.)
        self.assertIs(same, groups)
        attach(torch.optim.AdamW(same))

    def test_an_encoder_10_network_refuses(self):
        with self.assertRaises(ValueError):
            with_new_columns(build(), [], NEW_LR, 0.)
        with self.assertRaises(ValueError):
            with_new_columns(self.net, [], 0., 0.)


if __name__ == "__main__":
    unittest.main()
