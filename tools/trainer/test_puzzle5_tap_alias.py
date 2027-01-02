"""Synthetic opening menus and scalar scores for the G3 tap choice contract."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import torch

from model4.config import CAND_FEAT_WIDTH11
from test_puzzle5_mana_binding import export as binding_vector
from train_puzzle5 import (CHOICE_CONTRACT, CONTRACT, G3_DEPTHS, MANA_CONTRACT, MULTI_CONTRACT,
                           TAP_CONTRACT, ChoiceCase, cache_case, mana_binding_digest, mana_loss,
                           metrics, position_weights, read_pairs, strictly_outside, tap_binding_digest)


def opening(split, alias=None):
    # Pass need not be the first candidate. The replay names only one tap.
    passing, direct, indexed = alias or (0, 1, None)
    count = 3 if alias else 2
    flags = [0.] * (count * CAND_FEAT_WIDTH11)
    ids = [0] * count
    ids[passing] = -1
    flags[passing * CAND_FEAT_WIDTH11] = 1.
    flags[direct * CAND_FEAT_WIDTH11 + 5] = 1.
    if alias:
        flags[indexed * CAND_FEAT_WIDTH11 + 4] = 1.
    tensors = {
        "cand_feat": dict(dtype="f32", dims=[1, count, CAND_FEAT_WIDTH11], data=flags),
        "cand_mask": dict(dtype="bool", dims=[1, count], data=[True] * count),
        "cand_entity_idx": dict(dtype="i64", dims=[1, count], data=ids),
        "entity_mask": dict(dtype="bool", dims=[1, 2], data=[True, True]),
    }
    row = dict(position_sha256=("a" if split == "fit" else "b") * 64,
               decision_sha256=("c" if split == "fit" else "d") * 64, split=split, prefix_len=0,
               kind="Priority", preferred=passing, rejected=direct, baseline=direct, tensors=tensors)
    if alias:
        row["tap_alias"] = alias
    return row


def export():
    data = dict(contract=TAP_CONTRACT, source_sha256="e" * 64, skipped=[],
                rows=[opening("fit", [2, 0, 1]), opening("dev")])
    data["tap_binding_sha256"] = tap_binding_digest(mana_binding_digest(data), data["rows"])
    return data


def read(data, penalty=False):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "pairs.json"
        path.write_text(json.dumps(data))
        return read_pairs(path, data["source_sha256"], require_binding=penalty)[0]


class TapBindingTest(unittest.TestCase):
    def test_rust_digest_vector(self):
        # Binding only. This legacy vector isn't a valid set of pinned openings.
        data = binding_vector()
        rows = data["rows"]
        rows[1]["tap_alias"] = rows[2]["tap_alias"] = [1, 0, 2]
        digest = mana_binding_digest(data)
        self.assertEqual(digest, data["mana_binding_sha256"])
        self.assertEqual(tap_binding_digest(digest, rows),
                         "34f24a3e88f970a239f08a66e9cec2198c6871386f2c9fc2e67f53020e599481")

    def test_mixed_openings_with_and_without_mana_evidence(self):
        data = export()
        self.assertEqual(read(data), data["rows"])
        with self.assertRaisesRegex(ValueError, "fresh bound"):
            read(data, penalty=True)
        fit = data["rows"][0]
        fit["mana_waste"] = {"turn": 1, "units": 1, "tap": 0, "pass": 2, "milli": 2}
        data["mana_contract"] = MANA_CONTRACT
        data["mana_binding_sha256"] = mana_binding_digest(data)
        with self.assertRaisesRegex(ValueError, "tap evidence"):
            read(data)
        data["tap_binding_sha256"] = tap_binding_digest(data["mana_binding_sha256"], data["rows"])
        self.assertEqual(read(data, penalty=True), data["rows"])
        fit["mana_waste"]["tap"] = 1
        with self.assertRaisesRegex(ValueError, "exact fit-only"):
            read(data)

    def test_reject_stale_or_misplaced_bindings(self):
        for key in ("preferred", "baseline"):
            data = export()
            data["rows"][0][key] = 1 if key == "baseline" else 0
            if key == "preferred":
                data["rows"][0]["rejected"] = 2
            with self.assertRaisesRegex(ValueError, "tap evidence"):
                read(data)
        data = export()
        data["rows"].reverse()
        with self.assertRaisesRegex(ValueError, "tap evidence"):
            read(data)
        del data["tap_binding_sha256"]
        with self.assertRaisesRegex(ValueError, "tap binding"):
            read(data)
        for contract in (CONTRACT, MULTI_CONTRACT, CHOICE_CONTRACT):
            data = export()
            data["contract"] = contract
            with self.assertRaisesRegex(ValueError, "tap binding"):
                read(data)
            del data["tap_binding_sha256"]
            with self.assertRaisesRegex(ValueError, "unexpected tap evidence"):
                read(data)

    def test_even_rebound_malformed_openings_fail(self):
        for alias in (None, [], [2, 0], [2, 0, 0], [2, False, 1], [2, 0., 1], [2, 0, 3],
                      [2, 1, 0], [0, 2, 1], [2, 0, -1]):
            data = export()
            data["rows"][0]["tap_alias"] = alias
            data["tap_binding_sha256"] = tap_binding_digest(mana_binding_digest(data), data["rows"])
            with self.subTest(alias=alias), self.assertRaises(ValueError):
                read(data)
        for change in (dict(prefix_len=1), dict(kind="ChooseTargets"), dict(preferred=1)):
            data = export()
            data["rows"][0].update(change)
            data["tap_binding_sha256"] = tap_binding_digest(mana_binding_digest(data), data["rows"])
            with self.subTest(change=change), self.assertRaises(ValueError):
                read(data)
        for tensor, index, value in (("cand_mask", 1, False), ("cand_feat", 5, 0.),
                                     ("cand_feat", 46, .2), ("cand_entity_idx", 1, 1),
                                     ("entity_mask", 0, False)):
            data = export()
            data["rows"][0]["tensors"][tensor]["data"][index] = value
            data["tap_binding_sha256"] = tap_binding_digest(mana_binding_digest(data), data["rows"])
            with self.subTest(tensor=tensor, index=index), self.assertRaises(ValueError):
                read(data)

    def test_alias_is_mandatory_only_for_three_actions(self):
        data = export()
        data["rows"][1]["tap_alias"] = [0, 1, 2]
        with self.assertRaisesRegex(ValueError, "opening priority"):
            read(data)
        data["rows"][1] = opening("dev", [0, 1, 2])
        del data["rows"][0]["tap_alias"]
        with self.assertRaisesRegex(ValueError, "opening priority"):
            read(data)
        del data["rows"][1]["tap_alias"]
        with self.assertRaisesRegex(ValueError, "at least one"):
            read(data)


class Scores(torch.nn.Module):
    def forward(self, hidden, scores, *args, **kwargs):
        return scores


class TapMarginTest(unittest.TestCase):
    def setUp(self):
        self.scores = torch.tensor([1., 3., 2.], requires_grad=True)
        self.proposal = (torch.zeros(1), self.scores[None], torch.ones(1, 3, dtype=torch.bool))
        self.passing = ChoiceCase("a", "fit", 2, 0, self.proposal, "c", 0, "Priority",
                                  mana_milli=2, tap_alias=[2, 0, 1])
        self.tapping = ChoiceCase("b", "dev", 0, 2, self.proposal, "d", 0, "Priority",
                                  tap_alias=[2, 0, 1])

    def test_one_comparison_with_the_best_tap_at_every_depth(self):
        self.assertEqual(position_weights([self.passing, self.tapping]), [.5, .5])
        results = metrics(Scores(), [self.passing, self.tapping])
        for depth in map(str, G3_DEPTHS):
            for split, correct, gap in (("fit", False, -1.), ("dev", True, 1.)):
                summary = results[split][depth]
                self.assertEqual((summary["count"], summary["correct"], summary["margin"]),
                                 (1, int(correct), gap))
                row, = summary["rows"]
                self.assertEqual((row["top"], row["tap_alias"]), (1, [2, 0, 1]))
        for case in (self.passing, self.tapping):
            self.assertFalse(strictly_outside([1., 3., 2.], case.compared(), 1))
            torch.testing.assert_close(case.log_policy(self.scores), self.scores.log_softmax(0))

    def test_only_the_witness_gets_the_extra_charge(self):
        gap = self.passing.margin(self.scores)
        gradient, = torch.autograd.grad(gap, self.scores)
        torch.testing.assert_close(gradient, torch.tensor([0., -1., 1.]))
        debit = mana_loss(self.passing, self.scores)
        extra, = torch.autograd.grad(debit, self.scores)
        self.assertEqual(extra.nonzero().flatten().tolist(), [0])
        tied = torch.tensor([2., 2., 2.], requires_grad=True)
        self.assertEqual(self.tapping.margin(tied).item(), 0.)
        gradient, = torch.autograd.grad(self.tapping.margin(tied), tied)
        torch.testing.assert_close(gradient, torch.tensor([.5, .5, -1.]))

    def test_raw_k3_requires_the_exact_index_even_for_aliases(self):
        class Capture(torch.nn.Module):
            def __init__(self):
                super().__init__()
                self.deliberation = Scores()

            def forward(self, *inputs):
                return None, self.deliberation(*inputs)

        row = opening("fit", [2, 0, 1])
        with patch("train_puzzle5.inputs_for", return_value=self.proposal):
            with self.assertRaisesRegex(ValueError, "K3 top differs"):
                cache_case(Capture(), row, "cpu", TAP_CONTRACT)
            row["baseline"] = 1
            case = cache_case(Capture(), row, "cpu", TAP_CONTRACT)
            self.assertEqual(case.compared(), (2, 0, 1))
