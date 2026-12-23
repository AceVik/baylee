"""Direct CPU tests for the offline candidate projection."""

import unittest

import torch

from cast_relation4 import CastRelationProjection, ManaCastProjection, SubtypeBonusProjection


class CastRelationTests(unittest.TestCase):
    def test_zero_start_and_mixed_batch_gradients(self):
        rng = torch.get_rng_state()
        layer = CastRelationProjection(5)
        self.assertTrue(torch.equal(rng, torch.get_rng_state()))
        self.assertEqual(layer.weight.shape, (5, 4))
        hidden = torch.arange(30, dtype=torch.float32).reshape(2, 3, 5)
        known = torch.tensor([[True, False, True], [False, True, True]])
        mask = torch.tensor([[True, True, False], [True, True, True]])
        valid = known & mask
        counts = torch.full((2, 3, 4), float("nan"))
        counts[valid] = torch.tensor([[4., 3., 3., 2.], [2., 0., 2., 0.], [1., 1., 0., 0.]])
        out = layer(hidden, counts, known, mask)
        self.assertTrue(torch.equal(out, hidden))
        upstream = hidden + 1
        grad, = torch.autograd.grad(out, layer.weight, upstream)
        self.assertTrue(torch.equal(grad, upstream[valid].T @ counts[valid]))

        with torch.no_grad():
            layer.weight.copy_(torch.eye(5, 4))
        counts.requires_grad_()
        out = layer(hidden, counts, known, mask)
        expected = hidden.clone()
        expected[..., :4] += counts.detach().masked_fill(~valid.unsqueeze(-1), 0)
        self.assertTrue(torch.equal(out, expected))
        dx, = torch.autograd.grad(out, counts, upstream)
        self.assertTrue(torch.equal(dx, upstream[..., :4] * valid.unsqueeze(-1)))
        for i in range(2):
            row = slice(i, i + 1)
            single = layer(hidden[row], counts[row], known[row], mask[row])
            self.assertTrue(torch.equal(out[row], single))

    def test_mana_known_misses_matches_and_unknowns(self):
        self._check_partner_counts(ManaCastProjection,
                                   ("mana_cast_counter_known", "mana_cast_counter_match"))

    def test_subtype_known_misses_matches_and_unknowns(self):
        self._check_partner_counts(SubtypeBonusProjection,
                                   ("subtype_bonus_known", "subtype_bonus_match"))

    def _check_partner_counts(self, projection, axes):
        rng = torch.get_rng_state()
        layer = projection(3)
        self.assertTrue(torch.equal(rng, torch.get_rng_state()))
        self.assertEqual(layer.axes, axes)
        self.assertEqual(layer.weight.shape, (3, 2))
        hidden = torch.arange(24, dtype=torch.float32).reshape(2, 4, 3)
        # A known miss, an unknown cast, mixed groups, and padding marked
        # known. The other menu has no usable observations on this axis.
        known = torch.tensor([[True, False, True, True], [False, False, False, False]])
        mask = torch.tensor([[True, True, True, False], [True, True, False, False]])
        counts = torch.full((2, 4, 2), float("nan"))
        counts[0, 0] = torch.tensor([3., 0.])
        counts[0, 2] = torch.tensor([5., 2.])
        out = layer(hidden, counts, known, mask)
        self.assertTrue(torch.equal(out, hidden))
        upstream = hidden + 1
        grad, = torch.autograd.grad(out, layer.weight, upstream)
        self.assertTrue(torch.isfinite(grad).all().item())
        miss, mixed = upstream[0, 0], upstream[0, 2]
        self.assertTrue(torch.equal(grad[:, 0], 3 * miss + 5 * mixed))
        self.assertTrue(torch.equal(grad[:, 1], 2 * mixed))

        with torch.no_grad():
            layer.weight.copy_(torch.eye(3, 2))
        counts.requires_grad_()
        out = layer(hidden, counts, known, mask)
        expected = hidden.clone()
        expected[0, 0, 0] += 3
        expected[0, 2, :2] += torch.tensor([5., 2.])
        self.assertTrue(torch.equal(out, expected))
        dx, = torch.autograd.grad(out, counts, upstream)
        self.assertTrue(torch.equal(dx, upstream[..., :2] * (known & mask).unsqueeze(-1)))

    def test_only_the_elf_responds_to_the_bonus_match_column(self):
        # A Druid and an Elf both share a type with the Archdruid. Only the
        # Elf benefits. Repeat both menu orders with a Warrior as control.
        layer = SubtypeBonusProjection(3)
        hidden = torch.arange(24, dtype=torch.float32).reshape(4, 2, 3)
        counts = torch.ones(4, 2, 2)
        counts[..., 1] = torch.tensor([[0, 1], [1, 0], [0, 0], [0, 0]])
        active = torch.ones(4, 2, dtype=torch.bool)
        out = layer(hidden, counts, active, active)
        margin = out[::2, 1] - out[::2, 0] + out[1::2, 0] - out[1::2, 1]
        grad, = torch.autograd.grad(margin.sum(), layer.weight)
        self.assertTrue(torch.equal(grad, torch.tensor([[0., 2.]]).expand(3, 2)))
        with torch.no_grad():
            layer.weight[:, 1].fill_(1)
            delta = layer(hidden, counts, active, active) - hidden
        expected = torch.zeros_like(hidden)
        expected[0, 1] = expected[1, 0] = 1
        self.assertTrue(torch.equal(delta, expected))

    def test_rejects_broadcasting_trimming_and_numeric_masks(self):
        for layer in (CastRelationProjection(5), ManaCastProjection(5), SubtypeBonusProjection(5)):
            with self.subTest(layer=type(layer).__name__):
                self._check_bad_inputs(layer)

    def _check_bad_inputs(self, layer):
        hidden = torch.zeros(2, 3, 5)
        width = len(layer.axes)
        counts = torch.zeros(2, 3, width)
        mask = torch.ones(2, 3, dtype=torch.bool)
        for index, bad in (
            (0, hidden[0]), (0, hidden[..., :4]),
            (1, counts[:1]), (1, counts[:, :1]), (1, counts[..., :-1]),
            (1, torch.zeros(2, 4, width)), (1, torch.zeros(2, 3, width + 1)),
            (2, mask[:1]), (2, mask.float()), (3, mask[:, :1]), (3, mask.long()),
        ):
            args = [hidden, counts, mask, mask]
            args[index] = bad
            with self.subTest(index=index, shape=bad.shape), self.assertRaises(ValueError):
                layer(*args)


if __name__ == "__main__":
    unittest.main()
