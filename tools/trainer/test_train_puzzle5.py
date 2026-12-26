"""Tests for the isolated timing probe. No real puzzles or solutions."""
import json
from pathlib import Path
import tempfile
import unittest

import torch

from model5.deliberation import Deliberation, G3_DEPTHS
from train_puzzle5 import Case, CONTRACT, read_pairs, recompose, train


class PuzzleTraining(unittest.TestCase):
    def test_only_matching_deliberation_weights_can_be_restored(self):
        net = torch.nn.Module()
        net.trunk = torch.nn.Linear(2, 2)
        net.deliberation = torch.nn.Linear(2, 2)
        base = dict(config={}, state_dict=net.state_dict(), val_metrics={"old": True})
        original = net.trunk.weight.detach().clone()
        delta = {f"deliberation.{k}": t + 1 for k, t in net.deliberation.state_dict().items()}
        trial = dict(contract=CONTRACT, source_sha256="base", pairs_sha256="pairs", config={},
                     delta=delta, optimizer_updates=4, step_num=4)
        with self.assertRaisesRegex(ValueError, "does not match"):
            recompose(base, net, trial, "wrong", "pairs")
        with self.assertRaisesRegex(ValueError, "block only"):
            recompose(base, net, dict(trial, delta=net.state_dict()), "base", "pairs")
        candidate = recompose(base, net, trial, "base", "pairs")
        self.assertNotIn("val_metrics", candidate)
        self.assertTrue(candidate["pilot_weights_only"])
        self.assertTrue(torch.equal(original, net.trunk.weight))
        self.assertTrue(torch.equal(net.deliberation.weight, delta["deliberation.weight"]))

    def test_splits_need_disjoint_tasks_and_opposite_timings(self):
        rows = [dict(position_sha256=f"{i:064x}", split="fit" if i < 2 else "dev",
                     prefer_pass=bool(i % 2)) for i in range(4)]
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "pairs.json"

            def load(cases):
                path.write_text(json.dumps(dict(contract=CONTRACT, source_sha256="trial", rows=cases)))
                return read_pairs(path, "trial")[0]

            self.assertEqual(load(rows), rows)
            with self.assertRaisesRegex(ValueError, "both pass and tap"):
                load(rows[:3])
            with self.assertRaisesRegex(ValueError, "repeated"):
                load([*rows, rows[1]])
            with self.assertRaisesRegex(ValueError, "different SHA"):
                read_pairs(path, "unrelated")

    def test_updates_cover_all_budgets_and_exclude_dev(self):
        torch.manual_seed(319)
        block = Deliberation(16, 16, 2, 11, 3, budgeted=True).eval()
        inputs = (torch.randn(1, 3, 16), torch.tensor([[2., 3., 5.]]),
                  torch.ones(1, 3, dtype=torch.bool), torch.randn(1, 10, 16),
                  torch.zeros(1, 10, dtype=torch.bool))
        fit = Case("a", "fit", True, 0, [1], inputs)
        dev = Case("b", "dev", False, 0, [1], inputs)
        # A third, untested action remains visible but has no outcome label.
        self.assertEqual(fit.margin(inputs[1][0]).item(), -1.)
        self.assertEqual(dev.margin(inputs[1][0]).item(), 1.)
        with self.assertRaisesRegex(ValueError, "fit positions only"):
            train(block, [fit, dev], 1, 0.00005)
        before = block.correction.weight.detach().clone()
        history = train(block, [fit], 1, 0.00005)
        self.assertEqual(tuple(row["depth"] for row in history), G3_DEPTHS)
        self.assertFalse(torch.equal(block.correction.weight, before))
