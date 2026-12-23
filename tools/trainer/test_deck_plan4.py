"""CPU PyTorch tests only. A gradient test provides no gameplay evidence."""

import json
import os
import unittest
from pathlib import Path

import torch
from torch.nn import functional as F
from torch.nn.utils.rnn import pad_sequence

import model5
from deck_plan4 import DeckPlanProjection
from export_onnx4 import make_dummy_inputs
from model4.config import RECURRENT_SLOTS


class DeckPlanTests(unittest.TestCase):
    def setUp(self):
        torch.manual_seed(512)
        torch.set_num_threads(1)

    def test_masking_and_known_zero(self):
        layer = DeckPlanProjection(8)
        board = torch.randn(2, RECURRENT_SLOTS + 3, 8)
        padding = torch.zeros(board.shape[:2], dtype=torch.bool)
        padding[:, -1] = True
        known = torch.tensor([[True, False, True], [False, True, True]])
        x = torch.zeros(2, 3, 4)
        x[~known | padding[:, RECURRENT_SLOTS:]] = float("nan")
        with torch.no_grad():
            layer.weight.fill_(1)
        out, pad = layer((board, padding), x, known)
        self.assertIs(pad, padding)
        expected = board.clone()
        expected[0, RECURRENT_SLOTS] += 1
        expected[1, RECURRENT_SLOTS + 1] += 1
        self.assertTrue(torch.equal(out, expected))
        out.sum().backward()
        self.assertTrue(torch.isfinite(layer.weight.grad).all())
        self.assertTrue(torch.equal(layer.weight.grad[:, -1], torch.full((8,), 2.0)))

    def test_no_broadcasting_across_games_or_entities(self):
        layer = DeckPlanProjection(8)
        board = torch.randn(2, RECURRENT_SLOTS + 3, 8)
        pad = torch.zeros(board.shape[:2], dtype=torch.bool)
        for dims in [(1, 3, 4), (2, 1, 4), (2, 3, 3)]:
            with self.assertRaises(ValueError):
                layer((board, pad), torch.zeros(dims), torch.ones(2, 3, dtype=torch.bool))
        with self.assertRaises(ValueError):
            layer((board, pad), torch.zeros(2, 3, 4), torch.ones(1, 3, dtype=torch.bool))

    def _check_entity_frame(self, frame, registered, identity, zero):
        rows = frame["entities"]
        self.assertTrue(rows)
        self.assertTrue(all(tuple(row) in registered for row in rows if row is not None))
        known = torch.tensor([[row is not None for row in rows]])
        values = torch.tensor([[row if row is not None else [float("nan")] * 4
                                for row in rows]], dtype=torch.float32)
        board = torch.randn(1, RECURRENT_SLOTS + len(rows), 5)
        pad = torch.zeros(board.shape[:2], dtype=torch.bool)
        unchanged, mask = zero((board, pad), values, known)
        self.assertIs(mask, pad)
        self.assertTrue(torch.equal(unchanged, board))
        actual, mask = identity((torch.zeros_like(board), pad), values, known)
        self.assertIs(mask, pad)
        expected = torch.zeros_like(board)
        expected[:, RECURRENT_SLOTS:, :4] = values.masked_fill(~known.unsqueeze(-1), 0)
        expected[:, RECURRENT_SLOTS:, 4] = known.float()
        self.assertTrue(torch.equal(actual, expected))
        return bool(known.any())

    def test_fully_masked_and_known_zero_frames(self):
        identity = DeckPlanProjection(5)
        zero = DeckPlanProjection(5)
        with torch.no_grad():
            identity.weight.copy_(torch.eye(5))
        self.assertFalse(self._check_entity_frame({"entities": [None]}, set(), identity, zero))
        frame = {"entities": [None, [0.] * 4, None]}
        self.assertTrue(self._check_entity_frame(frame, {(0.,) * 4}, identity, zero))

    @torch.enable_grad()
    def _check_padded_batch(self, frames):
        sizes = [len(rows) for rows in frames]
        xs = [torch.tensor([row if row is not None else [float("nan")] * 4 for row in rows],
                           dtype=torch.float64) for rows in frames]
        masks = [torch.tensor([row is not None for row in rows]) for rows in frames]
        x = pad_sequence(xs, batch_first=True, padding_value=float("nan")).requires_grad_()
        # Deliberately mark padding as known. The board mask must override it.
        known = pad_sequence(masks, batch_first=True, padding_value=True)
        lengths = torch.tensor(sizes) + RECURRENT_SLOTS
        pad = torch.arange(max(sizes) + RECURRENT_SLOTS) >= lengths[:, None]
        visible = known & ~pad[:, RECURRENT_SLOTS:]
        board = torch.randn(*pad.shape, 7, dtype=x.dtype)
        upstream = torch.randn_like(board)
        layer = DeckPlanProjection(7).double()
        with torch.no_grad():
            self.assertTrue(torch.equal(layer((board, pad), x, known)[0], board))
            layer.weight.normal_()
        out, mask = layer((board, pad), x, known)
        self.assertIs(mask, pad)
        dx, dw = torch.autograd.grad(out, (x, layer.weight), upstream)
        for value in (out, dx, dw):
            self.assertTrue(torch.isfinite(value).all())
        self.assertTrue(torch.equal(out[:, :RECURRENT_SLOTS], board[:, :RECURRENT_SLOTS]))
        self.assertTrue(torch.equal(out[:, RECURRENT_SLOTS:][~visible],
                                    board[:, RECURRENT_SLOTS:][~visible]))
        self.assertEqual(torch.count_nonzero(dx[~visible]).item(), 0)
        signal = upstream[:, RECURRENT_SLOTS:][visible]
        torch.testing.assert_close(dw[:, -1], signal.sum(0))
        torch.testing.assert_close(dw[:, :4], signal.T @ x.detach()[visible])
        torch.testing.assert_close(dx[visible], signal @ layer.weight.detach()[:, :4])

        summed = torch.zeros_like(dw)
        for i, size in enumerate(sizes):
            pos = (slice(i, i + 1), slice(0, RECURRENT_SLOTS + size))
            features = xs[i].unsqueeze(0).requires_grad_()
            single, _ = layer((board[pos], pad[pos]), features, masks[i].unsqueeze(0))
            grad, weight_grad = torch.autograd.grad(single, (features, layer.weight), upstream[pos])
            torch.testing.assert_close(single, out[pos])
            torch.testing.assert_close(grad[0], dx[i, :size])
            summed += weight_grad
        torch.testing.assert_close(dw, summed)

    def test_padding_preserves_outputs_and_gradients(self):
        self._check_padded_batch([[None], [[0.] * 4, None], [None, [1., 2., 3., 4.], None]])

    def _check_trace(self, path, probe, registered, identity, zero):
        self.assertEqual(probe["trace"]["file"], path.name)
        seen = eligible = 0
        batch = []
        with path.open() as trace:
            self.assertEqual(json.loads(next(trace))["schema"], "deck_plan_trace_v1")
            for line in trace:
                frame = json.loads(line)["frame"]
                with self.subTest(file=path.name, row=seen):
                    if self._check_entity_frame(frame, registered, identity, zero):
                        if eligible == 0:
                            self.assertEqual(frame, probe["first_entity_match"])
                        eligible += 1
                seen += 1
                batch.append(frame["entities"])
                if len(batch) == 16:
                    self._check_padded_batch(batch)
                    batch.clear()
        if batch:
            self._check_padded_batch(batch)
        self.assertEqual(seen, probe["neural_decisions"])
        self.assertEqual(eligible, probe["with_entity_input"])

    @unittest.skipUnless(os.getenv("BAYLEE_DECK_PLAN_REPORT"), "needs a neural deck_lab probe")
    @torch.no_grad()
    def test_rust_decision_rows_project_in_place(self):
        report = Path(os.environ["BAYLEE_DECK_PLAN_REPORT"])
        trial = json.loads(report.read_text())
        self.assertEqual(trial["schema"], "deck_lab_v1")
        self.assertFalse(trial["plan_probe"]["affects_policy"])
        comparison = trial["comparison"]
        self.assertEqual(comparison["unclean_games"], 0)
        self.assertEqual(comparison["pilot"], "strict_raw_k2")
        self.assertTrue(comparison["tables"])
        layer = DeckPlanProjection(5)
        layer.weight.copy_(torch.eye(5))
        zero = DeckPlanProjection(5)
        traced = trial["plan_probe"].get("trace_requested", False)
        for key in ("base", "challenger", "control"):
            plan = trial["plan_probe"][key]
            if key == "control" and plan is None:
                self.assertNotIn("control", comparison)
                continue
            self.assertEqual(plan["schema"], "own_deck_plan_v1")
            self.assertEqual(tuple(plan["axes"]), layer.axes)
            registered = {tuple(card["features"]) for card in plan["spells"]}
            matched = 0
            for index, table in enumerate(comparison["tables"]):
                games = table[key + "_by_seat"]
                self.assertEqual(len(games), 2)
                for seat, game in enumerate(games):
                    probe = game["plan_probe"]
                    self.assertLessEqual(probe["with_entity_input"], probe["neural_decisions"])
                    first = probe["first_entity_match"]
                    self.assertEqual(first is not None, probe["with_entity_input"] > 0)
                    if first is not None:
                        self.assertTrue(self._check_entity_frame(first, registered, layer, zero))
                        matched += 1
                    if traced:
                        name = f"plan-{index}-{key}-{seat}.jsonl"
                        self._check_trace(report.with_name(name), probe, registered, layer, zero)
            self.assertGreater(matched, 0)

    def test_frozen_player_parity_and_policy_gradient(self):
        cfg = model5.Config5(d_model=32, n_layers=1, n_heads=4, d_ff=64,
                             structure_width=16, relational_width=16, relational_revision=2,
                             candidate_context_revision=3)
        net = model5.PlayerNet5(cfg).eval().requires_grad_(False)
        args = list(make_dummy_inputs(32, E=5, M_edges=3, C=4, P=2))
        args[9][0] = torch.arange(4)
        board = net.encode_board(*args[:8], args[15])
        features = torch.randn(1, 5, 4)
        known = torch.tensor([[True, True, False, False, False]])
        rng = torch.get_rng_state()
        layer = DeckPlanProjection(cfg.d_model)
        self.assertTrue(torch.equal(rng, torch.get_rng_state()))

        def conditioned():
            return net.forward_with_seat_logits(*args, encoded_board=layer(board, features, known))

        for k in (0, 1, 2, 4):
            args[-1].fill_(k)
            for before, after in zip(net.forward_with_seat_logits(*args), conditioned(), strict=True):
                self.assertTrue(torch.equal(before, after))
        args[-1].fill_(2)
        target = torch.tensor([1])
        loss = F.cross_entropy(conditioned()[1], target)
        loss.backward()
        self.assertTrue(torch.isfinite(layer.weight.grad).all())
        self.assertGreater(layer.weight.grad[:, :4].abs().max().item(), 0)
        self.assertTrue(all(p.grad is None for p in net.parameters()))
        torch.optim.SGD(layer.parameters(), lr=0.1).step()
        self.assertLess(F.cross_entropy(conditioned()[1], target).item(), loss.item())
        known.zero_()
        self.assertTrue(torch.equal(net.forward_with_seat_logits(*args)[1], conditioned()[1]))


if __name__ == "__main__":
    unittest.main()
