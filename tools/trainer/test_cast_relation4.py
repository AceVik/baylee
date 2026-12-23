"""Direct CPU tests for the offline candidate projection."""

import unittest

import torch

from cast_relation4 import CastRelationProjection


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

    def test_rejects_broadcasting_trimming_and_numeric_masks(self):
        layer = CastRelationProjection(5)
        hidden = torch.zeros(2, 3, 5)
        counts = torch.zeros(2, 3, 4)
        mask = torch.ones(2, 3, dtype=torch.bool)
        for index, bad in (
            (0, hidden[0]), (0, hidden[..., :4]),
            (1, counts[:1]), (1, counts[:, :1]), (1, counts[..., :3]),
            (1, torch.zeros(2, 4, 4)),
            (2, mask[:1]), (2, mask.float()), (3, mask[:, :1]), (3, mask.long()),
        ):
            args = [hidden, counts, mask, mask]
            args[index] = bad
            with self.subTest(index=index, shape=bad.shape), self.assertRaises(ValueError):
                layer(*args)


if __name__ == "__main__":
    unittest.main()
