"""Tests for the isolated timing probe. No real puzzles or solutions."""
import json
from pathlib import Path
import tempfile
import unittest

import torch

from model5.deliberation import Deliberation, G3_DEPTHS
from train_puzzle5 import Case, CONTRACT, MULTI_CONTRACT, metrics, read_pairs, recompose, train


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
        with self.assertRaisesRegex(ValueError, "does not match"):
            recompose(base, net, trial, "base", "pairs", MULTI_CONTRACT)
        candidate = recompose(base, net, trial, "base", "pairs")
        self.assertNotIn("val_metrics", candidate)
        self.assertTrue(candidate["pilot_weights_only"])
        self.assertTrue(torch.equal(original, net.trunk.weight))
        self.assertTrue(torch.equal(net.deliberation.weight, delta["deliberation.weight"]))

    def test_v2_restore_checks_contract_and_carries_fit_penalty(self):
        net = torch.nn.Module()
        net.deliberation = torch.nn.Linear(2, 1)
        base = dict(config={}, state_dict={k: v.clone() for k, v in net.state_dict().items()})
        delta = {k: v + 1 for k, v in base["state_dict"].items()}
        trial = dict(contract=MULTI_CONTRACT, source_sha256="base", pairs_sha256="pairs", config={},
                     delta=delta, optimizer_updates=8, step_num=8, trust_kl=0.05)
        with self.assertRaisesRegex(ValueError, "does not match"):
            recompose(base, net, trial, "base", "other", MULTI_CONTRACT)
        with self.assertRaisesRegex(ValueError, "does not match"):
            recompose(base, net, trial, "base", "pairs", CONTRACT)
        candidate = recompose(base, net, trial, "base", "pairs", MULTI_CONTRACT)
        self.assertEqual(candidate["sol_timing"]["contract"], MULTI_CONTRACT)
        self.assertEqual(candidate["sol_timing"]["trust_kl"], 0.05)
        for key, value in delta.items():
            self.assertTrue(torch.equal(net.state_dict()[key], value))
            self.assertTrue(torch.equal(candidate["state_dict"][key], value))
            self.assertFalse(torch.equal(base["state_dict"][key], value))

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

    def test_v2_separates_positions_and_requires_both_directions_at_root(self):
        roots = [dict(position_sha256=f"{i:064x}", split="fit" if i < 2 else "dev",
                      prefer_pass=bool(i % 2), decision_sha256=f"{i+10:064x}", prefix_len=0)
                 for i in range(4)]
        later = dict(roots[0], decision_sha256="a"*64, prefix_len=2, prefer_pass=True)
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "pairs.json"

            def load(rows):
                path.write_text(json.dumps(dict(contract=MULTI_CONTRACT, source_sha256="base", rows=rows)))
                return read_pairs(path, "base")

            rows, _, contract = load([later, *roots])
            self.assertEqual(contract, MULTI_CONTRACT)
            self.assertEqual(rows[0], later)
            with self.assertRaisesRegex(ValueError, "both splits"):
                load([*roots, dict(later, split="dev")])
            with self.assertRaisesRegex(ValueError, "repeated decision"):
                load([*roots, dict(later, decision_sha256=roots[-1]["decision_sha256"])])
            with self.assertRaisesRegex(ValueError, "repeated root"):
                load([*roots, dict(later, prefix_len=0)])
            with self.assertRaisesRegex(ValueError, "repeated decision point"):
                load([*roots, later, dict(later, decision_sha256="b"*64)])
            with self.assertRaisesRegex(ValueError, "needs a root decision"):
                load([*roots, dict(later, position_sha256="c"*64)])
            with self.assertRaisesRegex(ValueError, "at the root"):
                load([roots[0], later, *roots[2:]])
            for key, bad in (("position_sha256", "z"*64), ("decision_sha256", "short"),
                             ("position_sha256", None), ("decision_sha256", None),
                             ("prefix_len", None), ("prefix_len", False), ("prefix_len", -1)):
                invalid = dict(later, **{key: bad})
                if bad is None:
                    del invalid[key]
                with self.subTest(key=key, bad=bad), self.assertRaises(ValueError):
                    load([*roots, invalid])

    def test_position_weighting_in_fit_and_metrics(self):
        torch.manual_seed(321)
        block = Deliberation(16, 16, 2, 11, 3, budgeted=True).eval()

        def case(position, decision, prefix, prefer_pass, scores, split="fit"):
            inputs = (torch.randn(1, 3, 16), torch.tensor([scores]), torch.ones(1, 3, dtype=torch.bool),
                      torch.randn(1, 10, 16), torch.zeros(1, 10, dtype=torch.bool))
            return Case(position, split, prefer_pass, 0, [1], inputs, decision, prefix)

        fit = [case("a", "first", 0, True, [2., 0., -1.]), case("a", "later", 3, False, [2., 0., -1.]),
               case("b", "second", 0, False, [0., 3., -2.])]
        dev = case("c", "third", 0, False, [0., 3., 4.], "dev")
        initial = metrics(block, [*fit, dev])
        for depth in map(str, G3_DEPTHS):
            scores = initial["fit"][depth]
            self.assertEqual((scores["positions"], scores["count"], scores["correct"]), (2, 3, 2))
            self.assertAlmostEqual(scores["accuracy"], 0.75)
            self.assertAlmostEqual(scores["margin"], 1.5)
            row = scores["rows"][1]
            self.assertEqual((row["position_sha256"], row["decision_sha256"], row["prefix_len"]),
                             ("a", "later", 3))
            self.assertEqual(initial["dev"][depth]["accuracy"], 0.)
        with self.assertRaisesRegex(ValueError, "trust-kl"):
            train(block, fit, 1, 0.00005, trust_kl=-0.1)
        history = train(block, fit, 1, 0.00005, trust_kl=0.05)
        expected = torch.nn.functional.softplus(torch.tensor([-2., 2., -3., -3.])).mean()
        self.assertAlmostEqual(history[0]["pairwise"], expected.item(), places=6)
        self.assertAlmostEqual(history[0]["kl"], 0.)
        self.assertGreater(history[-1]["kl"], 0.)
        for step in history:
            self.assertAlmostEqual(step["loss"], step["pairwise"] + 0.05 * step["kl"], places=6)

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
