"""Shortlist ranks and update bookkeeping only, without a network or tensors."""
import unittest

from train_puzzle5 import Case, ChoiceCase, NEG, fit_plan, mana_targets, position_weights, strictly_outside


def choice(position="first"):
    return ChoiceCase(position, "fit", 0, 1, (), "decision", 0)


class FitPlanTest(unittest.TestCase):
    def test_strict_rank_and_cutoff_ties(self):
        labels = choice().compared()
        self.assertTrue(strictly_outside([1, 2, 4, 3], labels, 2))
        for ranks in ([1, 2, 4, 2], [4, 2, 3, 1], [1, 4, 3, 2]):
            self.assertFalse(strictly_outside(ranks, labels, 2))
        # A tie at the clamp floor also precludes reuse.
        self.assertFalse(strictly_outside([NEG, NEG, NEG, 3], labels, 2))

    def test_padding_and_short_legal_menus(self):
        labels = choice().compared()
        self.assertFalse(strictly_outside([1, 2], labels, 2))
        masked = float("-inf")
        self.assertFalse(strictly_outside([1, 2, masked, 3], labels, 2))
        with self.assertRaisesRegex(ValueError, "missing"):
            strictly_outside([masked, 2, 4, 3], labels, 2)

    def test_timing_checks_every_tap_in_both_directions(self):
        for passing in (False, True):
            labels = Case("timing", "fit", passing, 0, [1, 4], ()).compared()
            self.assertFalse(strictly_outside([1, 2, 5, 3, 4], labels, 2))
            self.assertTrue(strictly_outside([1, 2, 5, 4, 3], labels, 2))

    def test_reuse_keeps_slot_indices_position_weights_and_mana_target(self):
        rows = [choice(), choice(), choice("second")]
        rows[0].fixed_gap = 0  # Zero is a valid constant margin.
        rows[2].fixed_gap = -1
        rows[1].mana_milli = 2
        rows[1].tap_reachable = True
        reuse, counts = fit_plan(rows, 0)
        self.assertEqual(reuse, {0: 0, 2: -1})
        self.assertEqual(counts, dict(decisions=3, fixed_margins=2, reused_per_update=2))
        self.assertEqual(position_weights(rows), [0.25, 0.25, 0.5])
        self.assertEqual(mana_targets(rows), [1])
        reuse, counts = fit_plan(rows, 0.1)
        self.assertEqual(reuse, {})
        self.assertEqual(counts, dict(decisions=3, fixed_margins=2, reused_per_update=0))
        rows[0].mana_milli = 2
        rows[0].tap_reachable = True
        with self.assertRaisesRegex(ValueError, "fixed comparison"):
            mana_targets(rows)

    def test_no_supervised_signal_and_no_dev_leakage(self):
        row = choice()
        row.fixed_gap = 0
        for trust_kl in (0, 0.1):
            with self.assertRaisesRegex(ValueError, "all fit comparisons"):
                fit_plan([row], trust_kl)
        dev = choice("other")
        dev.split = "dev"
        with self.assertRaisesRegex(ValueError, "fit positions only"):
            fit_plan([row, dev], 0)
