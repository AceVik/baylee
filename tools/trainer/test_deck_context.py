"""Synthetic masked-slot projection checks against the Rust reference."""

import json
from pathlib import Path
import unittest

import torch

from deck_context import DeckContextProjection


FIXTURE = (Path(__file__).resolve().parents[2] / "crates/baylee-train/src/bin/deck_lab"
           / "matches/plan_probe/alignment/relations/corpus/lord/swaps/coverage/rank"
           / "completion/reconstruction/context/projection/fixture.json")


def doubles(values):
    return torch.tensor(values, dtype=torch.float64, device="cpu")


class DeckContextTests(unittest.TestCase):
    def test_rust_logits_and_all_target_losses_and_gradients(self):
        data = json.loads(FIXTURE.read_text(encoding="utf-8"))
        self.assertEqual(data["schema"], "deck_context_v1")
        self.assertTrue(data["cases"])
        for case in data["cases"]:
            with self.subTest(case=case["name"]):
                layer = DeckContextProjection()
                n = case["options"]
                axes = [case[key] for key in ("outgoing", "incoming")]
                self.assertEqual(len({a["known"] + a["unknown"] for a in axes}), 1)
                known = torch.tensor([a["known"] for a in axes], dtype=torch.int64)
                columns = []
                for a in axes:
                    if a["known"] == 0:
                        self.assertIsNone(a.get("hits"))
                        columns.append([float("nan")] * n)
                    else:
                        self.assertEqual(len(a["hits"]), n)
                        columns.append(a["hits"])
                hits = doubles(columns).T
                self.assertEqual(len(case["expected"]), 2)
                for step, expected in enumerate(case["expected"]):
                    if step:
                        with torch.no_grad():
                            layer.weight.copy_(doubles(case["weights"]))
                    logits = layer(hits, known)
                    if not step:
                        self.assertEqual(logits.tolist(), [0.] * n)
                    torch.testing.assert_close(logits, doubles(expected["logits"]),
                                               atol=1e-12, rtol=1e-12)
                    nll = -torch.log_softmax(logits, dim=0)
                    self.assertEqual(len(expected["losses"]), n)
                    for target, loss in enumerate(expected["losses"]):
                        grad, = torch.autograd.grad(nll[target], layer.weight, retain_graph=True)
                        torch.testing.assert_close(nll[target], doubles(loss["nll"]),
                                                   atol=1e-12, rtol=1e-12)
                        torch.testing.assert_close(grad, doubles(loss["gradient"]),
                                                   atol=1e-12, rtol=1e-12)
                        self.assertEqual(grad[known == 0].count_nonzero().item(), 0)

    def test_masking_and_large_logit_gap(self):
        rng = torch.get_rng_state()
        layer = DeckContextProjection()
        self.assertEqual(list(dict(layer.named_parameters())), ["weight"])
        self.assertEqual(layer.weight.tolist(), [0., 0.])
        with torch.no_grad():
            layer.weight.copy_(doubles([torch.finfo(torch.float64).max, 1000.]))
        hits = doubles([[float("nan"), 2], [float("nan"), 0]]).requires_grad_()
        known = torch.tensor([0, 2])
        logits = layer(hits, known)
        self.assertEqual(logits.tolist(), [1000., 0.])
        self.assertTrue(torch.equal(layer(hits.flip(0), known), logits.flip(0)))
        loss = -torch.log_softmax(logits, dim=0)[1]
        self.assertEqual(loss.item(), 1000.)
        wgrad, hgrad = torch.autograd.grad(loss, (layer.weight, hits))
        self.assertEqual(wgrad.tolist(), [0., 1.])
        self.assertEqual(hgrad[:, 0].tolist(), [0., 0.])
        masked = layer(hits, torch.tensor([0, 0]))
        self.assertEqual(masked.tolist(), [0., 0.])
        for grad in torch.autograd.grad(masked.sum(), (layer.weight, hits)):
            self.assertEqual(grad.count_nonzero().item(), 0)
        self.assertTrue(torch.equal(torch.get_rng_state(), rng))

    def test_invalid_inputs(self):
        layer = DeckContextProjection()
        valid = doubles([[0, 1], [1, 0]])
        known = torch.tensor([1, 1])
        for bad in (valid[:1], valid[:, :1], valid[None], valid.float(), -valid,
                    valid * 2, valid * 0.5, valid * float("nan")):
            with self.assertRaises(ValueError):
                layer(bad, known)
        for bad in (known[:1], known[None], known.double(), -known):
            with self.assertRaises(ValueError):
                layer(valid, bad)
        for value in (float("nan"), torch.finfo(torch.float64).max):
            with torch.no_grad():
                layer.weight.fill_(value)
            with self.assertRaises(ValueError):
                layer(torch.ones_like(valid), known)


if __name__ == "__main__":
    unittest.main()
