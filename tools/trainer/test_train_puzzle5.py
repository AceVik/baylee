"""Tests for isolated timing and choice training. No real puzzles or solutions."""
from contextlib import redirect_stdout
import hashlib
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import torch

from model5.deliberation import Deliberation, G3_DEPTHS
from train_puzzle5 import (Case, ChoiceCase, CONTRACT, MULTI_CONTRACT, CHOICE_CONTRACT,
                           INPUT_NAMES, MANA_CONTRACT, cache_case, mana_loss, mana_targets, metrics,
                           read_pairs, recompose, run, train, validate_mana)


class ManaPenalty(unittest.TestCase):
    """Scalar logits and synthetic menus only. No optimizer or game corpus."""

    def setUp(self):
        self.tap = ChoiceCase("a", "fit", 0, 2, (), "d1", 1, "Priority", 2, True)
        self.proof = {"tap": 2, "pass": 0, "units": 1, "turn": 1, "milli": 2}
        self.row = dict(position_sha256="a"*64, split="fit", decision_sha256="1"*64,
                        prefix_len=1, preferred=0, rejected=2, baseline=2, kind="Priority",
                        tensors=dict(cand_mask=dict(dtype="bool", dims=[1, 3], data=[True]*3)),
                        mana_waste=self.proof)

    def test_only_the_wasted_tap_receives_the_extra_gradient(self):
        # pass, useful tap, expired tap, spell
        z = torch.tensor([1., 1., 1., 2.], requires_grad=True)
        loss = mana_loss(self.tap, z)
        torch.testing.assert_close(loss, torch.tensor(0.001))
        (gradient,) = torch.autograd.grad(loss, z)
        torch.testing.assert_close(gradient, torch.tensor([0., 0., 0.0005, 0.]))
        for score in (-1000., 1000.):
            loss = mana_loss(self.tap, torch.tensor([1., 1., score, 2.]))
            self.assertTrue(0.0 <= loss <= 0.002)

    def test_cannot_charge_a_skipped_tap_or_a_control(self):
        other = ChoiceCase("b", "fit", 2, 0, (), "d2", 0, "Priority")
        self.assertEqual(mana_targets([other, self.tap]), [1])
        self.tap.tap_reachable = False
        with self.assertRaisesRegex(ValueError, "no verified"):
            mana_targets([other, self.tap])
        other.split = "dev"
        with self.assertRaisesRegex(ValueError, "fit choices"):
            mana_targets([other])

    def test_only_shortlisted_taps_reach_deliberation(self):
        class Fixture(torch.nn.Module):
            def __init__(self):
                super().__init__()
                self.deliberation = Deliberation(8, 8, 2, 11, 2, budgeted=True).eval()

            def forward(self, *inputs):
                return None, self.deliberation(*inputs, depth=torch.tensor([3]), limit=3)

        net = Fixture()
        block = net.deliberation
        for score, included in ((-3., False), (2., True)):
            args = (torch.zeros(1, 3, 8), torch.tensor([[1., 0., score]]),
                    torch.ones(1, 3, dtype=torch.bool), torch.zeros(1, 4, 8),
                    torch.zeros(1, 4, dtype=torch.bool))
            row = dict(self.row, baseline=2 if included else 0)
            with patch("train_puzzle5.inputs_for", return_value=args):
                case = cache_case(net, row, "cpu", CHOICE_CONTRACT)
            self.assertIs(case.tap_reachable, included)
            self.assertFalse(block.collect)
            self.assertIsNone(block.trace)
            for depth in G3_DEPTHS:
                penalty = mana_loss(case, case.logits(block, depth))
                (grad,) = torch.autograd.grad(penalty, block.correction.bias)
                self.assertEqual(grad.item() > 0, included)

    def test_evidence_tied_to_the_exact_fit_choice(self):
        dev = dict(self.row, split="dev", position_sha256="b"*64, decision_sha256="2"*64)
        del dev["mana_waste"]
        data = dict(contract=CHOICE_CONTRACT, source_sha256="s", mana_contract=MANA_CONTRACT,
                    rows=[self.row, dev])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "pairs.json"
            path.write_text(json.dumps(data))
            self.assertEqual(read_pairs(path, "s")[0], data["rows"])
            for change in (dict(tap=1), {"pass": 2}, dict(units=True), dict(units=2),
                           dict(milli=3), dict(turn=0)):
                self.row["mana_waste"] = dict(self.proof, **change)
                path.write_text(json.dumps(data))
                with self.assertRaises(ValueError):
                    read_pairs(path, "s")
            self.row["mana_waste"] = self.proof
            with self.assertRaises(ValueError):
                validate_mana(dict(data, mana_contract=None))
            dev["mana_waste"] = self.proof
            with self.assertRaises(ValueError):
                validate_mana(data)

    def test_cap_uses_actual_turn_and_prefix_order(self):
        rows = [dict(self.row, prefix_len=i, mana_waste=dict(self.proof, milli=2 if i < 10 else 0))
                for i in reversed(range(11))]
        data = dict(contract=CHOICE_CONTRACT, mana_contract=MANA_CONTRACT, rows=rows)
        validate_mana(data)
        rows[0]["mana_waste"]["milli"] = 2
        with self.assertRaisesRegex(ValueError, "budget"):
            validate_mana(data)
        rows[0]["mana_waste"]["turn"] = 2
        validate_mana(data)


class ChoiceTraining(unittest.TestCase):
    def test_choice_admission_covers_late_windows_and_disjoint_menus(self):
        menu = dict(dtype="bool", dims=[1, 4], data=[True, False, True, True])
        fit = dict(position_sha256="a"*64, split="fit", decision_sha256="1"*64,
                   prefix_len=8, preferred=0, rejected=2, baseline=3, tensors=dict(cand_mask=menu))
        later = dict(fit, decision_sha256="2"*64, prefix_len=10, kind="activate")
        dev = dict(fit, position_sha256="b"*64, split="dev", decision_sha256="3"*64)
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "pairs.json"

            def load(rows):
                path.write_text(json.dumps(dict(contract=CHOICE_CONTRACT, source_sha256="source",
                                                rows=rows, skipped=[])))
                return read_pairs(path, "source")[0]

            self.assertEqual(load([fit, later, dev]), [fit, later, dev])
            for rows in ([], [fit], [dev], [fit, dict(dev, position_sha256="a"*64)],
                         [fit, dict(dev, decision_sha256="1"*64)],
                         [fit, dict(later, prefix_len=8), dev]):
                with self.assertRaises(ValueError):
                    load(rows)
            for invalid in (dict(preferred=2), dict(baseline=1), dict(preferred=1), dict(rejected=-1),
                            dict(preferred=4), dict(rejected=False), dict(baseline=2.0),
                            dict(decision_sha256="bad"), dict(prefix_len=-1), dict(prefix_len=True),
                            dict(prefer_pass=False), dict(kind=3)):
                with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                    load([dict(fit, **invalid), dev])

    def test_choice_margin_and_full_legal_top_are_distinct(self):
        torch.manual_seed(109)
        block = Deliberation(16, 16, 2, 11, 4, budgeted=True).eval()
        inputs = (torch.randn(1, 4, 16), torch.tensor([[2., 10., 3., 1.]]),
                  torch.tensor([[True, False, True, True]]), torch.randn(1, 10, 16),
                  torch.zeros(1, 10, dtype=torch.bool))
        fit = ChoiceCase("a", "fit", 0, 3, inputs, "d1", 2, "activate")
        dev = ChoiceCase("b", "dev", 2, 0, inputs, "d2", 7)
        results = metrics(block, [fit, dev])
        row = results["fit"]["3"]["rows"][0]
        self.assertEqual((row["top"], row["correct"], row["margin"]), (2, False, 1.))
        self.assertEqual((row["preferred"], row["rejected"], row["kind"]), (0, 3, "activate"))
        self.assertNotIn("prefer_pass", row)
        self.assertEqual(results["dev"]["3"]["accuracy"], 1.)
        torch.testing.assert_close(fit.log_policy(inputs[1][0]), torch.tensor([2., 3., 1.]).log_softmax(0))

    def test_choice_fit_delta_and_export_checkpoint(self):
        from attach_thinking5 import attach_g3
        from export_onnx4 import export_graph, load_export_checkpoint
        from test_g3 import inputs, source

        torch.manual_seed(107)
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            init = base / "net.pt"
            torch.save(attach_g3(source(), width=32, candidates=4), init)
            _, net, _ = load_export_checkpoint(init)
            net.rules = net.rules.freeze()
            rows = []
            types = {torch.bool: "bool", torch.int64: "i64", torch.float32: "f32"}
            for i, split in enumerate(("fit", "dev")):
                args = inputs(net.cfg, 3)
                tensors = {name: dict(dtype=types[t.dtype], dims=list(t.shape), data=t.flatten().tolist())
                           for name, t in zip(INPUT_NAMES, args, strict=True)}
                with torch.no_grad():
                    top = net(*args)[1][0].argmax().item()
                rows.append(dict(position_sha256=f"{i:064x}", decision_sha256=f"{i+2:064x}",
                                 split=split, prefix_len=4, baseline=top, tensors=tensors,
                                 preferred=(top+1) % 7, rejected=top))
            pairs = base / "pairs.json"
            pairs.write_text(json.dumps(dict(contract=CHOICE_CONTRACT, rows=rows,
                                             source_sha256=hashlib.sha256(init.read_bytes()).hexdigest())))
            trial = base / "trial"
            opts = SimpleNamespace(init=base, pairs=pairs, device="cpu", cycles=1, lr=0.00005,
                                   out=trial, apply_delta=None, trust_kl=0.25)
            with redirect_stdout(io.StringIO()):
                run(opts)
            report = json.loads((trial / "report.json").read_text())
            self.assertEqual(report["optimizer_updates"], len(G3_DEPTHS))
            self.assertEqual(report["initial"]["fit"]["3"]["correct"], 0)
            self.assertEqual(report["updates"][0]["kl"], 0.)
            self.assertGreater(report["updates"][-1]["kl"], 0.)
            opts.out = base / "restored"
            opts.apply_delta = trial / "delta.pt"
            run(opts)
            rebuilt, candidate, _ = load_export_checkpoint(opts.out / "net.pt")
            self.assertEqual(rebuilt["sol_choice"]["contract"], CHOICE_CONTRACT)
            self.assertNotIn("sol_timing", rebuilt)
            with torch.no_grad():
                logits = export_graph(candidate, False)(*args)[1][0]
            row = report["final"]["dev"]["3"]["rows"][0]
            self.assertEqual(logits.argmax().item(), row["top"])
            self.assertAlmostEqual((logits[row["preferred"]] - logits[row["rejected"]]).item(),
                                   row["margin"], places=5)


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
