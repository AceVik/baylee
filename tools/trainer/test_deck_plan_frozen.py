"""Opt-in CPU test for Rust-packed Encoder 11 decisions. No optimizer or labels."""

import json
import os
from pathlib import Path
import sys
import unittest

import onnxruntime as ort
import torch
from torch.nn import functional as F

import model4 as M4
from cast_relation4 import CastRelationProjection, ManaCastProjection, SubtypeBonusProjection
from dataset4 import padded_stack
from deck_plan4 import DeckPlanProjection
from model4.candidate import score_candidate_hidden
from export_onnx4 import export_critic_semantics, load_export_checkpoint
from torch_io4 import file_digest


CAST_FIELDS = {
    CastRelationProjection: ("counts", "vanguard"),
    ManaCastProjection: ("mana_counts", "lizards"),
    SubtypeBonusProjection: ("lord_counts", "archdruid"),
}


@unittest.skipUnless(os.getenv("BAYLEE_DECK_FROZEN_ROOT"), "requires a sealed Rust fixture")
class FrozenDeckPlanTests(unittest.TestCase):
    def _load_player(self, root):
        source = root / "net.pt"
        meta = json.loads((root / "graphs" / "model.onnx.json").read_text())
        # This seal comes independently from the Rust caller. Never unpickle
        # a checkpoint based on the adjacent metadata alone.
        trusted = os.environ["BAYLEE_DECK_FROZEN_SHA256"]
        self.assertEqual(meta["source_checkpoint_sha256"], trusted)
        self.assertEqual(meta["model_version"], 5)
        self.assertEqual(meta["encoder_version"], 11)
        self.assertEqual(meta["entity_feat_width"], M4.ENTITY_FEAT_WIDTH11)
        self.assertEqual(meta["cand_feat_width"], M4.CAND_FEAT_WIDTH11)
        self.assertEqual(meta["structure_version"], 1)
        self.assertEqual(meta["graphs"]["2"], "model.k2.onnx")
        self.assertEqual(meta.get("precision", "float32"), "float32")
        self.assertNotIn("rule_table_ablation", meta)
        self.assertEqual(file_digest(source), trusted)
        checkpoint, net, _ = load_export_checkpoint(source)
        for key in ("architecture", "model_version", "encoder_version",
                    "trajectory_version", "sampling_version"):
            self.assertEqual(checkpoint[key], meta[key], key)
        self.assertEqual(export_critic_semantics(checkpoint), meta["critic_semantics"])
        self.assertEqual(net.cfg.to_dict(), meta["config"])
        self.assertEqual(net.rules.digest, meta["structure_sha256"])
        del checkpoint
        net.rules = net.rules.freeze()
        return net.eval().requires_grad_(False)

    def _inputs(self, tensors):
        self.assertEqual(set(tensors), set(M4.INPUT_NAMES))
        inputs = {}
        for name in M4.INPUT_NAMES:
            row = tensors[name]
            dtype = ("bool" if name.endswith("_mask") else "i64" if name in {
                "edge_index", "edge_type", "cand_entity_idx", "cand_seat_idx",
                "pair_index", "entity_rules", "cand_rules", "thinking_steps",
            } else "f32")
            self.assertEqual(row["dtype"], dtype, name)
            kind = {"bool": torch.bool, "i64": torch.int64, "f32": torch.float32}[dtype]
            self.assertEqual(row["dims"][0], 1, name)
            tensor = torch.tensor(row["data"], dtype=kind).reshape(row["dims"])
            self.assertTrue(torch.isfinite(tensor).all().item(), name)
            inputs[name] = tensor
        self.assertEqual(inputs["thinking_steps"].item(), 2)
        return inputs

    def _check_export(self, session, inputs, expected):
        feed = {name: tensor.numpy() for name, tensor in inputs.items()}
        outputs = session.run(list(M4.OUTPUT_NAMES), feed)
        worst = 0.0
        for name, array, ref in zip(M4.OUTPUT_NAMES, outputs, expected, strict=True):
            actual = torch.from_numpy(array)
            self.assertTrue(torch.isfinite(actual).all().item(), name)
            # Eager execution trims trailing inactive candidates and pairs.
            if name in ("cand_logits", "pair_logits"):
                self.assertTrue((actual[:, ref.size(1):] < -1e8).all().item(), name)
                actual = actual[:, :ref.size(1)]
            self.assertEqual(actual.shape, ref.shape, name)
            error = (actual - ref).abs().max().item()
            self.assertLessEqual(error, 1e-3, name)
            worst = max(worst, error)
        return worst

    def test_e11_frozen_policy(self):
        # This isolated parity test needs no telemetry. On macOS an outstanding
        # ORT upload can race its logger's teardown after unittest finishes.
        ort.disable_telemetry_events()
        root = Path(os.environ["BAYLEE_DECK_FROZEN_ROOT"])
        self.assertTrue(root.is_absolute())
        torch.set_num_threads(1)
        cases = json.load(sys.stdin)
        self.assertEqual(cases["schema"], "deck_plan_frozen_v12")
        net = self._load_player(root)
        options = ort.SessionOptions()
        options.intra_op_num_threads = 1
        session = ort.InferenceSession(str(root / "graphs" / "model.k2.onnx"), options,
                                       providers=["CPUExecutionProvider"])
        samples = {}
        keys = ("alone", "paired", "mixed", "casts", "elf_casts")
        for key in keys:
            with self.subTest(case=key):
                self.assertEqual(cases[key]["links"], [])
                self.assertTrue(all(row is None for row in cases[key]["counts"]))
                samples[key] = self._check_decision(net, session, cases[key], key)
        if len(samples) == len(keys):
            with self.subTest(case="cast_margin"):
                self._check_cast_margin(net, cases, samples["casts"], samples["elf_casts"])
            self._check_batch(net, session, list(samples.values()))
        margins = self._check_payoff(net, session, cases, samples)
        mana = self._check_paired_casts(net, session, cases, samples, ManaCastProjection)
        if len(samples) == 13 and len(margins) == 4:
            self._check_cast_batch(net, cases, samples, margins)
        if len(samples) == 13 and len(mana) == 4:
            self._check_cast_batch(net, cases, samples, mana, ManaCastProjection)
            self._check_artifact_transfer(net, session, cases, mana["lizards"][2][:, 1])
        bonuses = self._check_paired_casts(net, session, cases, samples, SubtypeBonusProjection)
        self.assertEqual(len(samples), 17)
        self.assertEqual(len(bonuses), 4)
        self._check_cast_batch(net, cases, samples, bonuses, SubtypeBonusProjection)

    def _check_artifact_transfer(self, net, session, cases, direction):
        # Fix the direction on the creature menu before reading any artifacts.
        # Only the match column moves. No artifact gradients enter this probe.
        step = 1 / 64
        delta = step * direction.detach().clone()
        for suffix in ("", "_reversed"):
            for name in ("artifact_lizards", "artifact_willow"):
                key = name + suffix
                with self.subTest(case=key):
                    fixture = cases[key]
                    inputs, _, known, baseline, _, _ = self._check_decision(net, session, fixture, key)
                    a, b, _, _ = self._cast_indices(fixture["casts"], inputs, known)
                    self.assertEqual(fixture["links"], [])
                    n = inputs["cand_mask"].sum().item()
                    self.assertEqual(fixture["counts"], [None] * n)
                    hits = name == "artifact_lizards"
                    expected = [None] * n
                    expected[a], expected[b] = [1, 0], [1, int(hits)]
                    self.assertEqual(fixture["artifact_counts"], expected)
                    with torch.no_grad():
                        before, layer, _, _, score = self._score_casts(
                            net, inputs, [fixture["artifact_counts"]], ManaCastProjection)
                        self.assertTrue(torch.equal(before, baseline[1]))
                        layer.weight[:, 1].copy_(delta)
                        plus, _ = score()
                        layer.weight.neg_()
                        minus, _ = score()
                        self.assertTrue(torch.isfinite(plus).all() and torch.isfinite(minus).all())
                        change = (plus - minus)[0]
                        response = (change[b] - change[a]).item() / (2 * step)
                        if hits:
                            self.assertGreater(response, 0)
                        else:
                            self.assertTrue(torch.equal(plus, before))
                            self.assertTrue(torch.equal(minus, before))
                        print(f"case={key} creature_direction_response={response:.8g}", flush=True)
        self.assertTrue(all(p.grad is None for p in net.parameters()))

    def _cast_indices(self, casts, inputs, known):
        # Rust supplies a fixed spell order independent of the order in hand.
        a, b = [cast["candidate"] for cast in casts]
        i, j = [cast["entity"] for cast in casts]
        self.assertNotEqual(a, b)
        self.assertNotEqual(i, j)
        self.assertGreaterEqual(min(a, b, i, j), 0)
        self.assertTrue(inputs["cand_mask"][0, [a, b]].all().item())
        self.assertEqual(inputs["cand_entity_idx"][0, [a, b]].tolist(), [i, j])
        self.assertTrue(known[0, [i, j]].all().item())
        return a, b, i, j

    def _margin_gradient(self, net, inputs, features, known, a, b, i, j):
        # Use the same signed contrast in every position, independent of
        # the policy's preferred action. Never optimize on these cases.
        args = tuple(inputs[name] for name in M4.INPUT_NAMES)
        encoded = net.encode_board(*args[:8], inputs["entity_rules"])
        layer = DeckPlanProjection(net.cfg.d_model)
        projected = layer(encoded, features, known)
        logits = net(*args, encoded_board=projected)[1]
        grad, signal = torch.autograd.grad(logits[0, b] - logits[0, a],
                                           (layer.weight, projected[0]))
        visible = known & inputs["entity_mask"]
        partner = visible.clone()
        partner[0, [i, j]] = False
        self.assertEqual(partner.sum().item(), 1)
        rows = signal[:, M4.RECURRENT_SLOTS:]
        values = torch.cat((features, known.unsqueeze(-1).float()), dim=-1)
        hand = rows[0, [i, j]].T @ values[0, [i, j]]
        board = rows[partner].T @ values[partner]
        self.assertTrue(torch.isfinite(grad).all().item())
        torch.testing.assert_close(hand + board, grad, rtol=1e-5, atol=1e-8)
        return torch.stack((grad, hand, board))

    def _check_links(self, links, inputs, known, a, b, i, j, vanguard):
        # Independently identify the only visible spell outside the hand.
        partners = known & inputs["entity_mask"]
        partners[0, [i, j]] = False
        self.assertEqual(partners.sum().item(), 1)
        partner = partners[0].nonzero().item()
        self.assertEqual(len(links), 2)
        self.assertEqual({link["candidate"] for link in links}, {a, b})
        for link in links:
            candidate = link["candidate"]
            self.assertTrue(inputs["cand_mask"][0, candidate].item())
            self.assertEqual(link["partner"], partner)
            self.assertEqual(link["copies"], 1)
            self.assertIs(link["shared_type"], candidate == b)
            self.assertIs(link["entry_counter"], vanguard and candidate == b)
            self.assertIs(link["mana_cast_counter"], None if vanguard else False)

    def _score_casts(self, net, inputs, rows, projection=CastRelationProjection):
        args = tuple(inputs[name] for name in M4.INPUT_NAMES)
        board, pad = net.encode_board(*args[:8], inputs["entity_rules"])
        read = {}
        baseline = net.forward_with_seat_logits(*args, encoded_board=(board, pad), readouts=read)
        hidden = read["candidate_hidden"]
        width = hidden.size(1)
        mask = inputs["cand_mask"][:, :width]
        x = hidden.new_full((*mask.shape, len(projection.axes)), float("nan"))
        # Deliberately mark padding as known. Active casts without links
        # (and pass priority) still need the independent known mask.
        known = ~mask
        for n, counts in enumerate(rows):
            self.assertEqual(len(counts), mask[n].sum().item())
            for idx, values in enumerate(counts):
                self.assertTrue(mask[n, idx].item())
                if values is not None:
                    self.assertEqual(len(values), len(projection.axes))
                    known[n, idx] = True
                    x[n, idx] = hidden.new_tensor(values)
        self.assertTrue(torch.isnan(x[~(known & mask)]).all().item())
        layer = projection(hidden.size(-1))
        # All legal options contribute to pooling, even those without links.
        z = torch.cat((read["g_ref"][:, None], read["s_ref"]), dim=1)
        thinking = net.thinking_keys(z, board, pad)

        def score():
            projected = layer(hidden, x, known, mask)
            return score_candidate_hidden(net, projected, mask, thinking,
                                          inputs["thinking_steps"]), projected

        logits, projected = score()
        self.assertTrue(torch.equal(projected, hidden))
        self.assertTrue(torch.equal(logits.view(torch.int32), baseline[1].view(torch.int32)))
        return logits, layer, projected, x, score

    def _check_cast_projection(self, net, inputs, counts, baseline, a, b, vanguard):
        self.assertEqual(counts[a], [1, 0, 1, 0])
        self.assertEqual(counts[b], [1, 1, 1, int(vanguard)])
        self.assertEqual(sum(row is not None for row in counts), 2)
        logits, layer, projected, x, _ = self._score_casts(net, inputs, [counts])
        self.assertTrue(torch.equal(logits.view(torch.int32), baseline[1].view(torch.int32)))
        grad, signal = torch.autograd.grad(logits[0, b] - logits[0, a], (layer.weight, projected))
        self.assertTrue(torch.isfinite(grad).all().item())
        expected = signal[0, [a, b]].T @ x[0, [a, b]]
        torch.testing.assert_close(grad, expected, rtol=1e-5, atol=1e-8)
        self.assertGreater(grad[:, 1].norm().item(), 0)
        self.assertEqual(grad[:, 3].count_nonzero().item() > 0, vanguard)
        print(f"cast_type_grad={grad[:, 1].norm().item():.8g} "
              f"cast_trigger_grad={grad[:, 3].norm().item():.8g}", flush=True)
        return grad

    def _check_cast_batch(self, net, cases, samples, margins, projection=CastRelationProjection):
        rows = [sample[0] for sample in samples.values()]
        inputs = {name: torch.from_numpy(padded_stack([row[name][0].numpy() for row in rows]))
                  for name in M4.INPUT_NAMES}
        field, _ = CAST_FIELDS[projection]
        counts = [cases[key][field] for key in samples]
        missing = ~inputs["cand_mask"]
        self.assertTrue(missing.any().item())
        expected = torch.stack([grad for _, _, grad in margins.values()]).sum(0)
        self.assertGreater(expected.norm().item(), 0)
        for sentinel in (0, -1):
            for name in ("cand_entity_idx", "cand_seat_idx"):
                inputs[name][missing] = sentinel
            logits, layer, _, _, score = self._score_casts(net, inputs, counts, projection)
            mask = inputs["cand_mask"][:, :logits.size(1)]
            self.assertTrue((logits[~mask] < -1e8).all().item())
            contrasts = []
            for n, (key, sample) in enumerate(samples.items()):
                ref = sample[3][1][0]
                active = sample[0]["cand_mask"][0, :ref.numel()]
                torch.testing.assert_close(logits[n, mask[n]], ref[active], rtol=1e-5, atol=2e-5)
                if key in margins:
                    a, b, _ = margins[key]
                    contrasts.append(logits[n, b] - logits[n, a])
            grad, = torch.autograd.grad(torch.stack(contrasts).sum(), layer.weight)
            self.assertTrue(torch.isfinite(grad).all().item())
            torch.testing.assert_close(grad, expected, rtol=1e-4, atol=1e-7)
            rel = (grad - expected).norm() / expected.norm()
            self.assertLess(rel.item(), 1e-4)
            print(f"field={field} cast_batch={len(rows)} sentinel={sentinel} padded={missing.sum().item()} "
                  f"relative_gradient_error={rel.item():.8g}", flush=True)
            self._check_cast_response(samples, margins, logits, layer, score, mask)
        self.assertTrue(all(p.grad is None for p in net.parameters()))

    @torch.no_grad()
    def _check_cast_response(self, samples, margins, before, layer, score, mask):
        # A directional derivative check, not a game label. Use only one menu
        # to set the direction, then score both hand orders and all controls.
        _, source = CAST_FIELDS[type(layer)]
        direction = margins[source][2][:, -1]
        self.assertGreater(direction.norm().item(), 0)
        step = 1 / 64
        layer.weight[:, -1].copy_(step * direction)
        plus, _ = score()
        layer.weight.neg_()
        minus, _ = score()
        layer.weight.zero_()
        for result in (plus, minus):
            self.assertTrue(torch.isfinite(result).all().item())
            self.assertTrue(torch.equal(result[~mask], before[~mask]))
        for n, key in enumerate(samples):
            if key not in (source, source + "_reversed"):
                self.assertTrue(torch.equal(plus[n], before[n]))
                self.assertTrue(torch.equal(minus[n], before[n]))
                continue
            a, b, grad = margins[key]
            delta = plus[n] - minus[n]
            observed = (delta[b] - delta[a]) / (2 * step)
            expected = grad[:, -1] @ direction
            self.assertGreater(expected.item(), 0)
            torch.testing.assert_close(observed, expected, rtol=0.005, atol=0.0005)
            print(f"case={key} directional={observed.item():.8g} "
                  f"predicted={expected.item():.8g}", flush=True)

    def _check_payoff(self, net, session, cases, samples):
        cast_margins = {}
        hand = None
        for suffix in ("", "_reversed"):
            margins = {}
            gradients = {}
            for board in ("vanguard", "willow"):
                key = board + suffix
                with self.subTest(case=key):
                    samples[key] = self._check_decision(net, session, cases[key], key)
                    inputs, features, known, baseline, _, _ = samples[key]
                    a, b, i, j = self._cast_indices(cases[key]["casts"], inputs, known)
                    self._check_links(cases[key]["links"], inputs, known, a, b, i, j,
                                      board == "vanguard")
                    grad = self._check_cast_projection(net, inputs, cases[key]["counts"], baseline,
                                                       a, b, board == "vanguard")
                    cast_margins[key] = (a, b, grad)
                    rows = features[0, [i, j]]
                    if hand is None:
                        hand = rows
                    self.assertTrue(torch.equal(rows, hand))
                    gradients[board] = self._margin_gradient(net, inputs, features, known,
                                                            a, b, i, j)
                    bear, elf = baseline[1][0, [a, b]].tolist()
                    margins[board] = elf - bear
                    print(f"case={key} entities={i},{j} candidates={a},{b} "
                          f"bear={bear:.8g} elf={elf:.8g} "
                          f"elf_minus_bear={margins[board]:.8g}", flush=True)
            if len(margins) == 2:
                delta = margins["vanguard"] - margins["willow"]
                print(f"order={suffix[1:] or 'original'} vanguard_minus_willow={delta:.8g}",
                      flush=True)
                diff = gradients["vanguard"] - gradients["willow"]
                for part, values in zip(("total", "hand", "partner"), diff, strict=True):
                    print(f"order={suffix[1:] or 'original'} part={part} "
                          f"feature_grad_delta={values[:, :-1].norm().item():.8g} "
                          f"known_grad_delta={values[:, -1].norm().item():.8g}", flush=True)

        return cast_margins

    def _check_paired_casts(self, net, session, cases, samples, projection):
        field, source = CAST_FIELDS[projection]
        bonus = projection is SubtypeBonusProjection
        control = "warrior" if bonus else "mana_willow"
        margins = {}
        hand = None
        for suffix in ("", "_reversed"):
            for name in (source, control):
                key = name + suffix
                with self.subTest(case=key):
                    fixture = cases[key]
                    samples[key] = self._check_decision(net, session, fixture, key)
                    inputs, features, known, baseline, _, _ = samples[key]
                    a, b, i, j = self._cast_indices(fixture["casts"], inputs, known)
                    rows = features[0, [i, j]]
                    if hand is None:
                        hand = rows
                    self.assertTrue(torch.equal(rows, hand))
                    partners = known & inputs["entity_mask"]
                    partners[0, [i, j]] = False
                    self.assertEqual(partners.sum().item(), 1)
                    partner = partners[0].nonzero().item()
                    # In each engine fixture only the second identified
                    # spell matches and only with the designated source.
                    positive = name == source
                    expected = [None] * inputs["cand_mask"].sum().item()
                    expected[a], expected[b] = [1, 0], [1, int(positive)]
                    self.assertEqual(fixture[field], expected)
                    logits, layer, projected, x, _ = self._score_casts(
                        net, inputs, [fixture[field]], projection)
                    self.assertTrue(torch.equal(logits.view(torch.int32), baseline[1].view(torch.int32)))
                    grad, signal = torch.autograd.grad(
                        logits[0, b] - logits[0, a], (layer.weight, projected))
                    self.assertTrue(torch.isfinite(grad).all().item())
                    torch.testing.assert_close(grad, signal[0, [a, b]].T @ x[0, [a, b]],
                                               rtol=1e-5, atol=1e-8)
                    self.assertEqual(grad[:, 1].count_nonzero().item() > 0, positive)
                    margins[key] = (a, b, grad)
                    self.assertEqual(len(fixture["links"]), 2)
                    self.assertEqual({link["candidate"] for link in fixture["links"]}, {a, b})
                    for link in fixture["links"]:
                        self.assertEqual(link["partner"], partner)
                        self.assertEqual(link["copies"], 1)
                        second = link["candidate"] == b
                        self.assertIs(link["shared_type"], bonus and second)
                        self.assertIs(link["entry_counter"], None if positive else False)
                        match = "subtype_bonus" if bonus else "mana_cast_counter"
                        other = "mana_cast_counter" if bonus else "subtype_bonus"
                        self.assertIs(link[match], positive and second)
                        self.assertIs(link[other], None if positive else False)
                    first, second = baseline[1][0, [a, b]].tolist()
                    contrast = "elf_minus_bear" if bonus else "spider_minus_courser"
                    axis = "bonus" if bonus else "mana"
                    print(f"case={key} candidates={a},{b} {contrast}={second-first:.8g} "
                          f"{axis}_match_grad={grad[:, 1].norm().item():.8g}", flush=True)
        return margins

    def _check_decision(self, net, session, fixture, case):
        inputs = self._inputs(fixture["tensors"])
        # Reconstruct both independent masks from the link evidence.
        n = inputs["cand_mask"].sum().item()
        for field, axis in (("mana_counts", "mana_cast_counter"), ("lord_counts", "subtype_bonus")):
            rows = [None] * n
            for link in fixture["links"]:
                idx, outcome = link["candidate"], link[axis]
                if outcome is not None:
                    known_copies, matches = rows[idx] or (0, 0)
                    copies = link["copies"]
                    rows[idx] = [known_copies + copies, matches + copies * int(outcome)]
            self.assertEqual(fixture[field], rows)
        if not case.startswith("artifact_"):
            self.assertEqual(fixture["artifact_counts"], [None] * n)
        self.assertEqual(fixture["casts"] is not None, case not in ("alone", "paired", "mixed"))
        rows = fixture["frame"]["entities"]
        known = torch.tensor([[row is not None for row in rows]], dtype=torch.bool)
        self.assertEqual(known.shape, inputs["entity_mask"].shape)
        self.assertTrue(known.any().item())
        self.assertFalse((known & ~inputs["entity_mask"]).any().item())
        features = torch.tensor([[row if row is not None else [float("nan")] * 4
                                  for row in rows]], dtype=torch.float32)
        self.assertTrue(torch.isfinite(features[known]).all().item())
        self.assertTrue((~known).any().item())
        mechanical = DeckPlanProjection.axes.index("mean_mechanical")
        if case == "paired":
            self.assertTrue((features[known][:, mechanical] > 0).all().item())
        elif case == "alone":
            self.assertEqual(features[known].count_nonzero().item(), 0)
        args = tuple(inputs[name] for name in M4.INPUT_NAMES)
        baseline = net(*args)
        error = self._check_export(session, inputs, baseline)
        board, pad = net.encode_board(*args[:8], inputs["entity_rules"])
        self.assertTrue(torch.equal(~pad[:, M4.RECURRENT_SLOTS:], inputs["entity_mask"]))
        layer = DeckPlanProjection(net.cfg.d_model)
        projected = layer((board, pad), features, known)
        self.assertIs(projected[1], pad)
        self.assertTrue(torch.equal(projected[0], board))
        outputs = net(*args, encoded_board=projected)
        for name, before, after in zip(M4.OUTPUT_NAMES, baseline, outputs, strict=True):
            self.assertTrue(torch.isfinite(after).all().item(), name)
            self.assertTrue(torch.equal(before.view(torch.int32), after.view(torch.int32)), name)
        self.assertTrue(torch.equal(outputs[0], inputs["h_in"]))

        # Probe the policy derivative, even for an all-zero spell vector.
        # The fifth column represents a known spell independently of its scores.
        logits = outputs[1]
        choices = inputs["cand_mask"][:, :logits.size(1)]
        active = logits[choices]
        self.assertGreaterEqual(active.numel(), 2)
        target = active.detach().argmin().view(1)
        loss = F.cross_entropy(active[None], target)
        self.assertTrue(torch.isfinite(loss).item())
        grad, signal = torch.autograd.grad(loss, (layer.weight, projected[0]))
        self.assertTrue(torch.isfinite(grad).all().item())
        self.assertGreater(grad[:, -1].abs().max().item(), 0)
        # The static deck score has no mechanical link for the mana cases.
        # Their cast-time evidence lives on candidates, not entity rows.
        if case.startswith(("lizards", "mana_willow")):
            self.assertEqual(features[known][:, mechanical].count_nonzero().item(), 0)
            self.assertEqual(grad[:, mechanical].count_nonzero().item(), 0)
        elif case.startswith("artifact_"):
            slopes = signal[0, M4.RECURRENT_SLOTS:][known[0]]
            expected = slopes.T @ features[known][:, mechanical]
            torch.testing.assert_close(grad[:, mechanical], expected, rtol=1e-5, atol=1e-8)
        elif case == "alone":
            self.assertEqual(grad[:, :-1].count_nonzero().item(), 0)
        else:
            self.assertGreater(grad[:, mechanical].abs().max().item(), 0)

        if case == "mixed":
            # Keep the board, spell mask, menu and target fixed. At zero
            # weights only the derivative for the swapped column may move.
            visible = known[0].nonzero().flatten()
            scores = features[0, visible, mechanical]
            i, j = visible[scores.argmin()], visible[scores.argmax()]
            self.assertGreater(scores.max().item(), scores.min().item())
            swapped = features.clone()
            swapped[0, i, mechanical] = features[0, j, mechanical]
            swapped[0, j, mechanical] = features[0, i, mechanical]
            control = layer((board, pad), swapped, known)
            other = net(*args, encoded_board=control)[1]
            self.assertTrue(torch.equal(logits, other))
            control_loss = F.cross_entropy(other[choices][None], target)
            control_grad, = torch.autograd.grad(control_loss, layer.weight)
            delta = grad - control_grad
            elsewhere = torch.arange(delta.size(1)) != mechanical
            self.assertEqual(delta[:, elsewhere].count_nonzero().item(), 0)
            row_grad = signal[0, M4.RECURRENT_SLOTS:]
            expected = (scores.max() - scores.min()) * (row_grad[j] - row_grad[i])
            self.assertGreater(expected.norm().item(), 0)
            self.assertGreater(delta[:, mechanical].norm().item(), 0)
            torch.testing.assert_close(delta[:, mechanical], expected, atol=1e-10, rtol=1e-4)
            print(f"swap_gradient_delta={delta[:, mechanical].norm().item():.8g}", flush=True)
        self.assertTrue(all(p.grad is None for p in net.parameters()))

        # A nonzero probe must change exactly the known entity positions.
        with torch.no_grad():
            layer.weight[:, -1].fill_(1)
            changed, mask = layer((board, pad), features, known)
            self.assertIs(mask, pad)
            expected = board.clone()
            expected[:, M4.RECURRENT_SLOTS:] += known.unsqueeze(-1)
            self.assertTrue(torch.equal(changed, expected))
        print(f"case={case} max_onnx_error={error:.8g} "
              f"mechanical_grad_norm={grad[:, mechanical].norm().item():.8g} "
              f"known_grad_norm={grad[:, -1].norm().item():.8g}", flush=True)
        return inputs, features, known, baseline, target, grad

    def _check_batch(self, net, session, samples):
        # Training pads indices with zero. The Rust player uses -1 for a
        # missing reference. Both must give the same visible policy.
        rows, features, known, singles, targets, grads = zip(*samples, strict=True)
        inputs = {name: torch.from_numpy(padded_stack([row[name][0].numpy() for row in rows]))
                  for name in M4.INPUT_NAMES}
        padding = ~inputs["entity_mask"]
        missing = ~inputs["cand_mask"]
        self.assertTrue(padding.any().item() and missing.any().item())
        # Challenge the board mask with known=True and NaNs outside the board.
        x = torch.nn.utils.rnn.pad_sequence([f[0] for f in features], batch_first=True,
                                            padding_value=float("nan"))
        mask = torch.nn.utils.rnn.pad_sequence([m[0] for m in known], batch_first=True,
                                               padding_value=True)
        self.assertEqual(x.shape[:2], padding.shape)
        self.assertTrue(torch.isnan(x[padding]).all().item())
        self.assertTrue(mask[padding].all().item())
        layer = DeckPlanProjection(net.cfg.d_model)
        expected = torch.stack(grads).sum(0)
        self.assertGreater(expected.norm().item(), 0)
        for sentinel in (0, -1):
            for name in ("cand_entity_idx", "cand_seat_idx"):
                inputs[name][missing] = sentinel
            args = tuple(inputs[name] for name in M4.INPUT_NAMES)
            baseline = net(*args)
            onnx_error = self._check_export(session, inputs, baseline)
            board, pad = net.encode_board(*args[:8], inputs["entity_rules"])
            self.assertTrue(torch.equal(pad[:, M4.RECURRENT_SLOTS:], padding))
            projected = layer((board, pad), x, mask)
            self.assertTrue(torch.equal(projected[0], board))
            outputs = net(*args, encoded_board=projected)
            self.assertTrue(torch.equal(outputs[0], inputs["h_in"]))
            worst = 0.
            for name, base, out, refs in zip(M4.OUTPUT_NAMES, baseline, outputs,
                                              zip(*singles, strict=True), strict=True):
                self.assertTrue(torch.equal(out.view(torch.int32), base.view(torch.int32)), name)
                self.assertTrue(torch.isfinite(out).all().item(), name)
                if name in ("cand_logits", "pair_logits"):
                    field = "cand_mask" if name == "cand_logits" else "pair_mask"
                    active = inputs[field][:, :out.size(1)]
                    self.assertTrue((out[~active] < -1e8).all().item(), name)
                    out = out[active]
                    ref = torch.cat([v[r[field][:, :v.size(1)]]
                                     for r, v in zip(rows, refs, strict=True)])
                else:
                    ref = torch.cat(refs)
                torch.testing.assert_close(out, ref, rtol=1e-5, atol=2e-5)
                if ref.numel():
                    worst = max(worst, (out - ref).abs().max().item())
            # Use the same fixed per-example targets, without averaging.
            logits = outputs[1]
            losses = [F.cross_entropy(v[m[:v.numel()]][None], target)
                      for v, m, target in zip(logits, inputs["cand_mask"], targets, strict=True)]
            actual, = torch.autograd.grad(torch.stack(losses).sum(), layer.weight)
            self.assertTrue(torch.isfinite(actual).all().item())
            torch.testing.assert_close(actual, expected, rtol=1e-4, atol=1e-7)
            rel = (actual - expected).norm() / expected.norm()
            self.assertLess(rel.item(), 1e-4)
            print(f"batch={len(rows)} sentinel={sentinel} padded_entities={padding.sum().item()} "
                  f"padded_candidates={missing.sum().item()} max_output_error={worst:.8g} "
                  f"max_onnx_error={onnx_error:.8g} relative_gradient_error={rel.item():.8g}",
                  flush=True)
        self.assertTrue(all(p.grad is None for p in net.parameters()))

    @torch.no_grad()
    def _check_cast_margin(self, net, cases, bears, elves):
        inputs, features, known, baseline, _, _ = bears
        elf_inputs, elf_features, elf_known, elf_baseline, _, _ = elves
        self.assertEqual(cases["casts"]["frame"]["turn"], cases["elf_casts"]["frame"]["turn"])
        casts = cases["casts"]["casts"]
        self.assertEqual(casts, cases["elf_casts"]["casts"])
        self.assertTrue(torch.equal(known, elf_known))
        # Compare all 19 inputs, including the recurrent state after the
        # setup actions. The registered deck can only enter via the plan.
        for name in M4.INPUT_NAMES:
            left, right = inputs[name], elf_inputs[name]
            if left.is_floating_point():
                left, right = left.view(torch.int32), right.view(torch.int32)
            self.assertTrue(torch.equal(left, right), name)
        # Each single run already checked its zero projection against this
        # baseline bit for bit. Check equality across the two decks as well.
        for name, left, right in zip(M4.OUTPUT_NAMES, baseline, elf_baseline, strict=True):
            self.assertTrue(torch.equal(left.view(torch.int32), right.view(torch.int32)), name)
        args = tuple(inputs[name] for name in M4.INPUT_NAMES)
        encoded = net.encode_board(*args[:8], inputs["entity_rules"])
        axis = DeckPlanProjection.axes.index("mean_mechanical")
        a, b, i, j = self._cast_indices(casts, inputs, known)
        self.assertGreater(features[0, i, axis].item(), features[0, j, axis].item())
        self.assertLess(elf_features[0, i, axis].item(), elf_features[0, j, axis].item())
        swapped = features.clone()
        swapped[0, [i, j], axis] = features[0, [j, i], axis]
        # A reversed ranking alone would also pass if another feature or
        # another card changed. Compare every row, including masked NaNs.
        torch.testing.assert_close(elf_features, swapped, rtol=0, atol=0, equal_nan=True)

        # A fixed, non-constant direction, independent of weights, outputs
        # and gradients. Only the mechanical column is active.
        probe = DeckPlanProjection(net.cfg.d_model)
        probe.weight[::2, axis] = 1
        probe.weight[1::2, axis] = -1
        original, pad = probe(encoded, features, known)
        control, other_pad = probe(encoded, swapped, known)
        elf_board, elf_pad = probe(encoded, elf_features, elf_known)
        self.assertIs(pad, other_pad)
        self.assertIs(pad, elf_pad)
        changed = (original != control).any(dim=-1)
        expected = torch.zeros_like(changed)
        expected[0, [M4.RECURRENT_SLOTS + i, M4.RECURRENT_SLOTS + j]] = True
        self.assertTrue(torch.equal(changed, expected))
        self.assertTrue(torch.equal(control, elf_board))
        scores = torch.stack([net(*args, encoded_board=(x, pad))[1][0, [a, b]]
                              for x in (original, control, elf_board)])
        self.assertTrue(torch.isfinite(scores).all().item())
        self.assertTrue(torch.equal(scores[1], scores[2]))
        margins = scores[:, 0].double() - scores[:, 1].double()
        for index, label in enumerate(("swapped", "elf_deck"), start=1):
            delta = (margins[0] - margins[index]).item()
            scale = max(1., scores[[0, index]].abs().max().item())
            tolerance = 8 * torch.finfo(scores.dtype).eps * scale
            self.assertGreater(abs(delta), tolerance, label)
            print(f"cast_margin={margins[0].item():.8g} {label}_margin={margins[index].item():.8g} "
                  f"delta={delta:.8g} tolerance={tolerance:.8g}", flush=True)
