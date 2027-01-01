"""Check G3 report assembly from scalar metadata, without model or tensor operations."""
import unittest
from unittest.mock import patch

import train_puzzle5 as trainer


class MetricBatchTest(unittest.TestCase):
    def test_partial_batch_preserves_position_weights_order_and_depths(self):
        size = trainer.METRIC_BATCH_SIZE
        big = 2**53 + 1
        first = trainer.ChoiceCase("a", "fit", big, 0, (), "first", 0)
        rest = [trainer.ChoiceCase("b", "fit", 1, 0, (), str(i), i) for i in range(size)]
        other = trainer.Case("c", "dev", False, 0, [1, 2], (), "other", 0)
        # Position b crosses the batch boundary. Only its last decision is correct.
        first_batch = ([True] * size, [big] + [0] * (size - 1), [2.0] + [0.0] * (size - 1))
        tail = ([True], [1], [-float(size)])
        dev = ([True], [2], [0.125])
        depths = (3, 5, 7, 11)
        with patch.object(trainer, "_metric_values",
                          side_effect=[first_batch, tail] * len(depths) + [dev] * len(depths)) as read:
            results = trainer.metrics(None, [first, other, *rest])
        self.assertEqual([(len(call.args[1]), call.args[2]) for call in read.call_args_list],
                         [(n, k) for k in depths for n in (size, 1)] + [(1, k) for k in depths])
        for depth in map(str, depths):
            fit = results["fit"][depth]
            self.assertEqual((fit["positions"], fit["count"], fit["correct"]), (2, size + 1, 2))
            self.assertEqual(fit["accuracy"], 0.5 + 0.5 / size)
            self.assertEqual(fit["margin"], 0.5)
            self.assertEqual([row["decision_sha256"] for row in fit["rows"]],
                             ["first"] + [str(i) for i in range(size)])
            self.assertEqual(fit["rows"][0]["top"], big)
            self.assertEqual(fit["rows"][-1]["prefix_len"], size - 1)
            self.assertEqual(results["dev"][depth]["correct"], 1)
            self.assertEqual(results["dev"][depth]["margin"], 0.125)

    def test_rounding_across_batches_and_empty_split(self):
        cases = [trainer.ChoiceCase(str(i), "fit", 1, 0, (), str(i), 0) for i in range(3)]
        values = [([True, True], [1, 1], [2.0**60, 1.0]), ([True], [0], [-(2.0**60)])]
        with patch.object(trainer, "METRIC_BATCH_SIZE", 2), \
                patch.object(trainer, "_metric_values", side_effect=values * 4):
            results = trainer.metrics(None, cases)
        # A sum of batch totals would lose the middle term.
        self.assertEqual(results["fit"]["11"]["margin"], 1 / 3)
        self.assertEqual(results["dev"]["11"]["rows"], [])

    def test_first_invalid_position_in_later_batch_stops_reporting(self):
        size = trainer.METRIC_BATCH_SIZE
        cases = [trainer.ChoiceCase(str(i), "fit", 1, 0, (), str(i), 0) for i in range(size + 2)]
        values = [([True] * size, [1] * size, [0.0] * size), ([False, False], [0, 0], [0.0, 0.0])]
        with patch.object(trainer, "_metric_values", side_effect=values) as read:
            with self.assertRaisesRegex(ValueError, f"^nonfinite scores for {size}$"):
                trainer.metrics(None, cases)
        self.assertEqual(read.call_count, 2)

    def test_incomplete_column_cannot_silently_drop_a_decision(self):
        case = trainer.ChoiceCase("a", "fit", 1, 0, (), "first", 0)
        with patch.object(trainer, "_metric_values", return_value=([True], [1], [])):
            with self.assertRaisesRegex(ValueError, "zip"):
                trainer.metrics(None, [case])
