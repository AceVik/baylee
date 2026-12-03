"""Combat distillation (`--distill-combat`): attackers and blockers learn R where N != R, r1 elsewhere."""
import math
import unittest
from types import SimpleNamespace

import torch

import test_distill_stages as stages
from test_house_teacher import house_batch, outputs, student_logits
from training4 import distill as D
from training4.execution import plan_batch

SOFT = math.log1p(math.exp(-1.))   # BCE of a logit 1 toward 1, or -1 toward 0


def run(scope):
    cand, pair, scalar = student_logits()
    cand.requires_grad_()
    pair.requires_grad_()
    reference = outputs(torch.zeros(4, 3, 7), torch.zeros(4, 3, 4), torch.full((4, 3), .25))
    batch = house_batch()
    loss, stats = D.distill_loss(outputs(cand, pair, scalar), reference, batch, plan_batch(batch, 0), scope)
    return loss, stats, cand, pair


def weight(stats, name):
    return stats[len(D.TERMS) + D.TERMS.index(name)].item()


class CombatLoss(unittest.TestCase):
    """The house fixture: lane 2 attackers N != R, N = R, N != R; lane 3 blocks N != R, N = R, then a number."""

    def test_off_every_subset_and_pair_stays_at_r1(self):
        _, stats, _, _ = run(D.Scope(kinds=(0, 5, 6)))
        self.assertEqual((weight(stats, "kl_subset"), weight(stats, "kl_pair")), (12., 8.))
        self.assertEqual((weight(stats, "bce_r_subset"), weight(stats, "bce_r_pair")), (0., 0.))

    def test_on_n_ne_r_learns_r_and_n_eq_r_keeps_the_kl(self):
        scope = D.Scope(kinds=(0, 5, 6), combat=2.)
        loss, stats, cand, pair = run(scope)
        self.assertEqual((weight(stats, "kl_subset"), weight(stats, "bce_r_subset")), (4., 8.))
        self.assertEqual((weight(stats, "kl_pair"), weight(stats, "bce_r_pair")), (4., 4.))
        means = D.term_means(stats)
        # t0 decodes R on all four entries at logit +-1; t2 sits at 0 against R = {1, 2}.
        self.assertAlmostEqual(means["bce_r_subset"], (4 * SOFT + 4 * math.log(2.)) / 8, places=5)
        self.assertAlmostEqual(means["bce_r_pair"], SOFT, places=5)
        expected = (means["ce_r"] or 0.) + sum(means[name] or 0. for name in D.TERMS[D.KL_TERMS]) \
            + 2. * (means["bce_r_subset"] + means["bce_r_pair"])
        self.assertAlmostEqual(loss.item(), expected, places=5)
        loss.backward()
        self.assertLess(cand.grad[2, 2, 1].item(), 0.)      # R's attackers rise
        self.assertGreater(cand.grad[2, 2, 0].item(), 0.)   # the others fall
        self.assertLess(pair.grad[3, 0, 2].item(), 0.)

    def test_only_the_named_kinds_are_taught(self):
        _, stats, _, _ = run(D.Scope(kinds=(0, 6), combat=1.))
        self.assertEqual((weight(stats, "kl_subset"), weight(stats, "bce_r_subset")), (12., 0.))
        self.assertEqual((weight(stats, "kl_pair"), weight(stats, "bce_r_pair")), (4., 4.))

    def test_a_subset_at_another_distilled_kind_keeps_the_kl(self):
        cand, pair, scalar = student_logits()
        reference = outputs(torch.zeros(4, 3, 7), torch.zeros(4, 3, 4), torch.full((4, 3), .25))
        batch = house_batch()
        batch["pending_kind"][2] = 8   # the attackers' rows as a subset at ChooseTargets, N != R at t0 and t2
        _, stats = D.distill_loss(outputs(cand, pair, scalar), reference, batch, plan_batch(batch, 0),
                                  D.Scope(kinds=(0, 5, 6, 8), combat=1.))
        self.assertEqual((weight(stats, "kl_subset"), weight(stats, "bce_r_subset")), (12., 0.))
        self.assertEqual((weight(stats, "kl_pair"), weight(stats, "bce_r_pair")), (4., 4.))

    def test_options_refuse_combat_without_a_combat_kind(self):
        data = [SimpleNamespace(distill_subtypes=("cast",), distill_groups=("race",))]
        self.assertEqual(D.Scope.from_options((0, 5), 1., (), {}, data, combat=1.).combat, 1.)
        for kinds, kwargs in (((0,), dict(combat=1.)), ((5,), dict(combat=-1.)), ((5,), dict(combat=math.nan))):
            with self.subTest(kinds=kinds, kwargs=kwargs), self.assertRaises(ValueError):
                D.Scope.from_options(kinds, 1., (), {}, data, **kwargs)


class CombatOptions(unittest.TestCase):
    parse = stages.DistillOptions.parse

    def test_combat_parses_and_needs_a_combat_kind(self):
        stage = stages.DistillOptions.STAGE_A
        kinds = stage.index("--distill-kinds") + 1
        base = [*stage[:kinds], "0,5,6", *stage[kinds + 1:]]
        self.assertEqual(self.parse(base).distill_combat, 0.)
        self.assertEqual(self.parse([*base, "--distill-combat", "1.5"]).distill_combat, 1.5)
        for bad in ([*stage, "--distill-combat", "1"], [*base, "--distill-combat", "-1"]):
            with self.subTest(bad=bad), self.assertRaises(SystemExit):
                self.parse(bad)


if __name__ == "__main__":
    unittest.main()
