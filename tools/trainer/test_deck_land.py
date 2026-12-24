"""Synthetic masked basic-land projections against the Rust reference."""

import json
from pathlib import Path
import unittest

import torch

from deck_land import DeckLandProjection


FIXTURE = (Path(__file__).resolve().parents[2] / "crates/baylee-train/src/bin/deck_lab"
           / "matches/plan_probe/alignment/relations/corpus/lord/swaps/coverage/rank"
           / "completion/reconstruction/pips/lands/slot/projection/fixture.json")


def doubles(values):
    return torch.tensor(values, dtype=torch.float64, device="cpu")


def close(actual, expected):
    torch.testing.assert_close(actual, doubles(expected), atol=1e-12, rtol=1e-12)


class DeckLandTests(unittest.TestCase):
    def test_rust_projection(self):
        data = json.loads(FIXTURE.read_text(encoding="utf-8"))
        self.assertEqual(data["schema"], "deck_land_v1")
        self.assertTrue(data["cases"])
        for case in data["cases"]:
            with self.subTest(case=case["name"]):
                layer = DeckLandProjection()
                args = (doubles(case["basics"]), doubles(case["demand"]),
                        torch.tensor(case["menu"], dtype=torch.int64), case["use_demand"])
                rows = layer.rows(*args)
                close(rows, case["rows"])
                if not case["use_demand"]:
                    self.assertEqual(rows[:, 1].count_nonzero().item(), 0)
                self.assertTrue(case["expected"])
                for step in case["expected"]:
                    with torch.no_grad():
                        layer.weight.copy_(doubles(step["weights"]))
                    logits = layer(*args)
                    close(logits, step["logits"])
                    nll = -torch.log_softmax(logits, dim=0)
                    self.assertEqual(len(step["losses"]), len(nll))
                    for target, loss in enumerate(step["losses"]):
                        grad, = torch.autograd.grad(nll[target], layer.weight, retain_graph=True)
                        close(nll[target], loss["nll"])
                        close(grad, loss["gradient"])
                        if not case["use_demand"]:
                            self.assertEqual(grad[1].item(), 0)

    def test_unused_counts_have_zero_gradients(self):
        layer = DeckLandProjection()
        self.assertEqual(list(dict(layer.named_parameters())), ["weight"])
        self.assertEqual(layer.weight.tolist(), [0., 0.])
        with torch.no_grad():
            layer.weight.copy_(doubles([1., -2.]))
        nan = float("nan")
        basics = doubles([nan, 3, 0, nan, 7]).requires_grad_()
        menu = torch.tensor([4, 1, 2])
        for enabled in (False, True):
            demand = doubles([nan, 5, 2, nan, 0, nan] if enabled else [nan] * 6).requires_grad_()
            logits = layer(basics, demand, menu, enabled)
            self.assertTrue(torch.equal(logits.flip(0), layer(basics, demand, menu.flip(0), enabled)))
            gb, gd = torch.autograd.grad(logits[0], (basics, demand))
            self.assertEqual(gb[[0, 3]].tolist(), [0., 0.])
            self.assertEqual(gd[[0, 3, 5]].tolist(), [0., 0., 0.])
            self.assertEqual(gb.count_nonzero().item(), 3)
            self.assertEqual(gd.count_nonzero().item(), 3 if enabled else 0)

    def test_invalid_inputs(self):
        layer = DeckLandProjection()
        basics, demand, menu = doubles(range(5)), doubles(range(6)), torch.tensor([0, 1])
        for bad in (menu[:1], menu[None], menu.float(), -menu, menu + 4, menu * 0):
            with self.assertRaises(ValueError):
                layer(basics, demand, bad, True)
        for bad in (basics[:4], basics.float(), -basics, basics / 2, basics * 2**32):
            with self.assertRaises(ValueError):
                layer(bad, demand, menu, True)
        for bad in (demand[:5], demand.float(), -demand, demand * float("inf")):
            with self.assertRaises(ValueError):
                layer(basics, bad, menu, True)
        with torch.no_grad():
            layer.weight.fill_(float("nan"))
        with self.assertRaises(ValueError):
            layer(basics, demand, menu, False)


if __name__ == "__main__":
    unittest.main()
