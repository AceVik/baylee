"""CPU checks against the seven synthetic comparisons reconstructed by Rust."""

import json
from pathlib import Path
import unittest

import torch

from deck_edit_rank import DeckEditRankProjection


FIXTURE = (Path(__file__).resolve().parents[2] / "crates/baylee-train/src/bin/deck_lab"
           / "matches/plan_probe/alignment/relations/corpus/lord/swaps/coverage/rank/fixture.json")
CASES = ("ranger_kudro", "kudro_ranger", "opposing", "tie", "one_sided", "masked", "no_partner")


def inputs(cases):
    # Unknown partner counts and excluded slots are coverage metadata only.
    rows = [[cases[key][axis] for axis in DeckEditRankProjection.axes] for key in CASES]
    counts = torch.tensor([[[r[c] for c in DeckEditRankProjection.columns] for r in row]
                           for row in rows], dtype=torch.float32)
    known = torch.tensor([[r["known"] for r in row] for row in rows], dtype=torch.bool)
    return counts, known


class DeckEditRankTests(unittest.TestCase):
    def setUp(self):
        fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        self.assertEqual(fixture["schema"], "deck_plan_subtype_rank_v1")
        self.cases = fixture["cases"]
        self.assertEqual(set(self.cases), set(CASES))
        self.counts, self.known = inputs(self.cases)
        rng = torch.get_rng_state()
        self.layer = DeckEditRankProjection()
        self.assertTrue(torch.equal(torch.get_rng_state(), rng))

    def test_exact_zero_start_and_raw_contrasts(self):
        self.assertEqual(self.layer.axes, ("outgoing", "incoming"))
        self.assertEqual(self.layer.columns, ("gained", "lost", "unchanged"))
        self.assertEqual(self.counts.shape, (7, 2, 3))
        masks = [[True, True]] * 4 + [[True, False]] + [[False, False]] * 2
        self.assertEqual(self.known.tolist(), masks)
        raw = self.layer.masked_counts(self.counts, self.known)
        self.assertEqual(raw[2, 1].tolist(), [1, 1, 0])
        self.assertEqual(raw[3, 1].tolist(), [0, 0, 1])
        self.assertTrue(torch.equal(raw[0], raw[1][..., [1, 0, 2]]))
        out = self.layer(self.counts, self.known)
        self.assertTrue(torch.equal(out, torch.zeros(7, 2)))
        self.assertFalse(out.signbit().any().item())
        grad, = torch.autograd.grad(out[0].sum(), self.layer.weight)
        self.assertEqual(grad.tolist(), [[2, 4, 2], [-1, -1, -2]])

    def test_controlled_weights_reversal_and_independent_gradients(self):
        with torch.no_grad():
            self.layer.weight.copy_(torch.tensor([[2., 3., 5.], [7., 11., 13.]]))
        out = self.layer(self.counts, self.known)
        self.assertEqual(out.tolist(), [[26, -44], [-26, 44], [0, 0], [0, 0],
                                       [5, 0], [0, 0], [0, 0]])
        reverse = self.layer(self.counts[..., [1, 0, 2]], self.known)
        self.assertTrue(torch.equal(reverse, -out))
        for i, key in enumerate(CASES):
            with self.subTest(case=key):
                row = slice(i, i + 1)
                single = self.layer(self.counts[row], self.known[row])
                self.assertTrue(torch.equal(single, out[row]))
        for axis, expected in enumerate(([[2, 4, 2], [0, 0, 0]], [[0, 0, 0], [-1, -1, -2]])):
            grad, = torch.autograd.grad(out[0, axis], self.layer.weight, retain_graph=True)
            self.assertEqual(grad.tolist(), expected)
        for case in self.cases.values():
            case["excluded"] += 500
            for axis in self.layer.axes:
                case[axis]["unknown"] += 500
        self.assertTrue(torch.equal(self.layer(*inputs(self.cases)), out))

    def test_rust_projection_values_and_full_weight_jacobian(self):
        reference = json.loads(FIXTURE.with_name("projection.json").read_text(encoding="utf-8"))
        self.assertEqual(reference["schema"], "deck_plan_subtype_projection_v1")
        self.assertEqual(set(reference["cases"]), set(CASES))
        self.assertEqual(reference["weights"], [[2, 3, 5], [7, 11, 13]])
        counts = self.counts.masked_fill(~self.known.unsqueeze(-1), float("nan"))
        for field in ("zero", "output"):
            if field == "output":
                with torch.no_grad():
                    self.layer.weight.copy_(torch.tensor(reference["weights"]))
            outputs = self.layer(counts, self.known)
            for i, key in enumerate(CASES):
                with self.subTest(case=key, weights=field):
                    case = reference["cases"][key]
                    self.assertEqual(outputs[i].tolist(), case[field])
                    for axis in range(2):
                        grad, = torch.autograd.grad(outputs[i, axis], self.layer.weight,
                                                    retain_graph=True)
                        self.assertEqual(grad[axis].tolist(), case["gradients"][axis])
                        self.assertEqual(grad[1 - axis].count_nonzero().item(), 0)

    def test_masked_nan_cannot_change_values_or_derivatives(self):
        with torch.no_grad():
            self.layer.weight.fill_(1)
        upstream = torch.arange(1, 15, dtype=torch.float32).reshape(7, 2)

        def evaluate(counts):
            counts.requires_grad_()
            out = self.layer(counts, self.known)
            dx, dw = torch.autograd.grad(out, (counts, self.layer.weight), upstream)
            self.assertEqual(dx[~self.known].count_nonzero().item(), 0)
            return out, dx, dw

        clean = evaluate(self.counts.clone())
        poisoned = evaluate(self.counts.masked_fill(~self.known.unsqueeze(-1), float("nan")))
        for left, right in zip(clean, poisoned, strict=True):
            self.assertTrue(torch.isfinite(right).all().item())
            self.assertTrue(torch.equal(left, right))

    def test_empty_batch_and_invalid_inputs(self):
        x, mask = self.counts, self.known
        empty = self.layer(x[:0], mask[:0])
        self.assertEqual(empty.shape, (0, 2))
        grad, = torch.autograd.grad(empty.sum(), self.layer.weight)
        self.assertEqual(grad.count_nonzero().item(), 0)
        for bad in (x[0], x[:, :1], x[..., :2], torch.zeros(7, 2, 4), x.long(),
                    torch.full_like(x, float("nan")), -x, x * 1e30, x.double() * 1e100):
            with self.subTest(shape=bad.shape), self.assertRaises(ValueError):
                self.layer(bad, mask)
        for bad in (mask[0], mask[:, :1], mask[:1], mask.unsqueeze(-1), mask.float()):
            with self.subTest(shape=bad.shape), self.assertRaises(ValueError):
                self.layer(x, bad)


if __name__ == "__main__":
    unittest.main()
