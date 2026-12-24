"""Private E11 diagnostic. The two-spell reference alone fixes the direction."""

import json
import os
from pathlib import Path
import sys
from typing import NamedTuple
import unittest

import onnxruntime as ort
import torch

import model4 as M4
import test_deck_plan_frozen as frozen
from cast_relation4 import SubtypeBonusProjection
from dataset4 import padded_stack


ORDERS = ("012", "120", "201", "102", "021", "210")
CONTRASTS = ("ranger_minus_druid", "ranger_minus_jackal", "druid_minus_jackal")
STEP = 1 / 64
MASKS = ("both", "archdruid", "kudro", "neither")


class Sample(NamedTuple):
    key: str
    inputs: dict
    counts: list
    ids: list[int]
    logits: torch.Tensor
    gradients: torch.Tensor
    perturbed: tuple[torch.Tensor, ...]


def margins(logits, indices):
    ranger, druid, jackal = logits[indices].unbind()
    return torch.stack((ranger - druid, ranger - jackal, druid - jackal))


@unittest.skipUnless(os.getenv("BAYLEE_DECK_FROZEN_ROOT"), "requires a sealed Rust fixture")
class SubtypeTransferTests(unittest.TestCase):
    def test_e11_transfer(self):
        self._compare("deck_plan_subtype_transfer_v1", "warrior")

    def test_e11_switch(self):
        self._compare("deck_plan_subtype_switch_v1", "kudro")

    def test_e11_dual(self):
        self._compare("deck_plan_subtype_dual_v1", "dual")

    def test_e11_masks(self):
        self._compare("deck_plan_subtype_masks_v1", "dual", masks=True)

    def _compare(self, schema, second_partner, *, masks=False):
        ort.disable_telemetry_events()
        torch.set_num_threads(1)
        root = Path(os.environ["BAYLEE_DECK_FROZEN_ROOT"])
        self.assertTrue(root.is_absolute())
        payload = json.load(sys.stdin)
        self.assertEqual(set(payload), {"schema", "reference", "cases"})
        self.assertEqual(payload["schema"], schema)
        partners = ("dual",) if second_partner == "dual" else ("archdruid", second_partner)
        keys = [f"{partner}_{order}" for partner in partners for order in ORDERS]
        self.assertEqual(set(payload["cases"]), set(keys))
        self.helpers = frozen.FrozenDeckPlanTests()
        self.net = self.helpers._load_player(root)
        options = ort.SessionOptions()
        options.intra_op_num_threads = 1
        self.session = ort.InferenceSession(str(root / "graphs" / "model.k2.onnx"), options,
                                            providers=["CPUExecutionProvider"])

        reference = self._sample("reference", payload["reference"])
        # Reference casts are Bear, Elf. Freeze the Elf minus Bear direction
        # before computing any three-spell logits or gradients.
        direction = reference.gradients[0, :, 1].detach().clone()
        self.assertGreater(direction.norm().item(), 0)
        if masks:
            groups = [self._masked_samples(key, payload["cases"][key], direction) for key in keys]
            gradients = []
            for name, samples in zip(MASKS, zip(*groups, strict=True), strict=True):
                print(f"batch_mask={name}", flush=True)
                gradients.append(self._batch(reference, samples, direction))
            self._check_additivity("batch", *gradients)
        else:
            samples = [self._sample(key, payload["cases"][key], direction) for key in keys]
            self._batch(reference, samples, direction)
        self.assertTrue(all(p.grad is None for p in self.net.parameters()))

    def _masked_samples(self, key, case, direction):
        # The same frozen inputs, including both battlefield objects and the
        # entire legal menu, are reused for every auxiliary count mask.
        inputs = self.helpers._inputs(case["tensors"])
        ids = self._check_rows(key, case, inputs)
        both = case["lord_counts"]
        expected = [[None] * len(both) for _ in range(3)]
        for link in case["links"]:
            column = case["sources"].index(link["partner"])
            expected[column][link["candidate"]] = [1, int(link["subtype_bonus"])]
        self.assertEqual(case["mask_counts"], expected)
        baseline = self.net(*(inputs[name] for name in M4.INPUT_NAMES))
        error = self.helpers._check_export(self.session, inputs, baseline)
        rows = [self._score(f"{key} mask={name}", inputs, ids, counts, direction, baseline, error)
                for name, counts in zip(MASKS, [both, *case["mask_counts"]], strict=True)]
        self._check_additivity(key, *(row.gradients for row in rows))
        return rows

    def _check_additivity(self, key, both, archdruid, kudro, neither):
        # At zero the upstream derivative is shared. Only the linear weight
        # gradients must add, not the perturbed logits of the pooled menu.
        self.assertEqual(neither.count_nonzero().item(), 0, key)
        combined = archdruid + kudro
        torch.testing.assert_close(both, combined, rtol=1e-5, atol=1e-7)
        print(f"case={key} additivity_error={(both - combined).abs().max().item():.8g}",
              flush=True)

    def _check_rows(self, key, case, inputs):
        reference = key == "reference"
        # Expected shared types and actual bonus recipients in fixed cast
        # order. Woodland Druid shares Druid with Archdruid but only gets
        # the Human bonus from Kudro. The reference order is Bear, Elf.
        source = key.split("_")[0]
        vanilla = source == "warrior"
        size = 2 if reference else 3
        casts = case["casts"]
        self.assertEqual(len(casts), size)
        candidates = [c["candidate"] for c in casts]
        entities = [c["entity"] for c in casts]
        for indices in (candidates, entities):
            self.assertTrue(all(type(i) is int and i >= 0 for i in indices))
            self.assertEqual(len(set(indices)), size)
        if not reference:
            order = sorted(range(size), key=entities.__getitem__)
            self.assertEqual("".join(map(str, order)), key.split("_")[1])
        mask = inputs["cand_mask"][0]
        n = int(mask.sum())
        self.assertGreater(n, size)  # passing priority is still in the pooled menu
        self.assertTrue(mask[:n].all().item())
        self.assertTrue(mask[candidates].all().item())
        self.assertEqual(inputs["cand_entity_idx"][0, candidates].tolist(), entities)
        frame = case["frame"]["entities"]
        known = torch.tensor([row is not None for row in frame], dtype=torch.bool)
        self.assertEqual(known.shape, inputs["entity_mask"][0].shape)
        self.assertFalse((known & ~inputs["entity_mask"][0]).any().item())
        self.assertTrue(known[entities].all().item())
        known[entities] = False
        if source == "dual":
            self._check_dual_links(case, known, candidates, n)
            return candidates
        shared_ids, recipient = {
            "reference": ({1}, 1),
            "archdruid": ({0, 1}, 0),
            "warrior": ({0}, None),
            "kudro": ({1}, 1),
        }[source]
        self.assertEqual(known.sum().item(), 1)
        partner = known.nonzero().item()
        links = case["links"]
        self.assertEqual(len(links), size)
        self.assertEqual({link["candidate"] for link in links}, set(candidates))
        counts, mana, bonus = ([None] * n for _ in range(3))
        for link in links:
            idx = link["candidate"]
            spell = candidates.index(idx)
            shared = spell in shared_ids
            hit = spell == recipient
            self.assertEqual(link["partner"], partner)
            self.assertEqual(link["copies"], 1)
            self.assertIs(link["shared_type"], shared)
            self.assertIs(link["entry_counter"], False if vanilla else None)
            self.assertIs(link["mana_cast_counter"], False if vanilla else None)
            self.assertIs(link["subtype_bonus"], hit)
            counts[idx] = [1, int(shared), int(vanilla), 0]
            mana[idx] = [1, 0] if vanilla else None
            bonus[idx] = [1, int(hit)]
        self.assertEqual(case["counts"], counts)
        self.assertEqual(case["mana_counts"], mana)
        self.assertEqual(case["lord_counts"], bonus)
        self.assertEqual(case["artifact_counts"], [None] * n)
        return candidates

    def _check_dual_links(self, case, known, candidates, n):
        # Source identity comes from the Rust object rows, never from link
        # order. A swapped recipient would leave both positive totals intact.
        sources = case["sources"]
        self.assertEqual(len(sources), 2)
        self.assertTrue(all(type(i) is int and i >= 0 for i in sources))
        self.assertNotEqual(*sources)
        self.assertEqual(sorted(sources), known.nonzero().flatten().tolist())
        links = case["links"]
        self.assertEqual(len(links), 6)
        pairs = {(link["candidate"], link["partner"]): link for link in links}
        self.assertEqual(set(pairs), {(i, j) for i in candidates for j in sources})
        counts, bonus = [None] * n, [None] * n
        for spell, idx in enumerate(candidates):
            # Columns are Archdruid and Kudro. Woodland Druid shares a
            # subtype with each, but only Kudro grants it the bonus.
            shared = ((True, False), (True, True), (False, False))[spell]
            for column, partner in enumerate(sources):
                link = pairs[idx, partner]
                self.assertEqual(link["copies"], 1)
                self.assertIs(link["shared_type"], shared[column])
                self.assertIsNone(link["entry_counter"])
                self.assertIsNone(link["mana_cast_counter"])
                self.assertIs(link["subtype_bonus"], spell == column)
            counts[idx] = [2, sum(shared), 0, 0]
            bonus[idx] = [2, int(spell < 2)]
        self.assertEqual(case["counts"], counts)
        self.assertEqual(case["lord_counts"], bonus)
        self.assertEqual(case["mana_counts"], [None] * n)
        self.assertEqual(case["artifact_counts"], [None] * n)

    def _sample(self, key, case, direction=None):
        inputs = self.helpers._inputs(case["tensors"])
        ids = self._check_rows(key, case, inputs)
        baseline = self.net(*(inputs[name] for name in M4.INPUT_NAMES))
        error = self.helpers._check_export(self.session, inputs, baseline)
        return self._score(key, inputs, ids, case["lord_counts"], direction, baseline, error)

    def _score(self, key, inputs, ids, counts, direction, baseline, error):
        logits, layer, projected, x, score = self.helpers._score_casts(
            self.net, inputs, [counts], SubtypeBonusProjection)
        self.assertTrue(torch.equal(logits.view(torch.int32), baseline[1].view(torch.int32)))
        self.assertTrue(torch.isfinite(logits).all().item())
        if direction is None:
            values = (logits[0, ids[1]] - logits[0, ids[0]]).reshape(1)
        else:
            values = margins(logits[0], ids)
        known = torch.tensor([counts[idx] is not None for idx in ids], dtype=torch.bool)
        # Unobserved counts carry NaNs. Zero their rows before the independent
        # gradient calculation, including the all-unknown negative control.
        clean = x[0, ids].masked_fill(~known[:, None], 0)
        gradients = []
        for i, value in enumerate(values):
            grad, signal = torch.autograd.grad(value, (layer.weight, projected),
                                               retain_graph=i + 1 < len(values))
            self.assertTrue(torch.isfinite(grad).all().item())
            torch.testing.assert_close(grad, signal[0, ids].T @ clean, rtol=1e-5, atol=1e-8)
            gradients.append(grad)
        grads = torch.stack(gradients)
        print(f"case={key} max_onnx_error={error:.8g}", flush=True)
        perturbed = ()
        if direction is not None:
            with torch.no_grad():
                layer.weight[:, 1].copy_(STEP * direction)
                plus, _ = score()
                layer.weight.neg_()
                minus, _ = score()
                layer.weight.zero_()
                perturbed = (plus[0], minus[0])
                for result in (plus, minus):
                    self.assertTrue(torch.isfinite(result).all().item())
                    if key.startswith("warrior_") or not known.any().item():
                        self.assertTrue(torch.equal(result, logits))
                        self.assertEqual(grads[:, :, 1].count_nonzero().item(), 0)
                response = (margins(plus[0], ids) - margins(minus[0], ids)) / (2 * STEP)
                predicted = grads[:, :, 1] @ direction
                # Whole-menu pooling can affect even the two unmatched spells.
                # Report every sign, including zero and adverse responses.
                for i, name in enumerate(CONTRASTS):
                    print(f"case={key} contrast={name} baseline={values[i].item():.8g} "
                          f"directional={response[i].item():.8g} "
                          f"predicted={predicted[i].item():.8g}", flush=True)
                self.assertTrue(torch.isfinite(predicted).all().item())
                self.assertTrue(torch.isfinite(response).all().item())
                torch.testing.assert_close(response, predicted, rtol=0.005, atol=0.0005,
                                           msg=lambda message: f"{key}: {message}")
        return Sample(key, inputs, counts, ids, logits.detach()[0], grads, perturbed)

    def _batch(self, reference, samples, direction):
        # The shorter reference supplies padding and never enters the transfer sum.
        rows = [reference, *samples]
        inputs = {name: torch.from_numpy(padded_stack([row.inputs[name][0].numpy() for row in rows]))
                  for name in M4.INPUT_NAMES}
        missing = ~inputs["cand_mask"]
        self.assertTrue(missing.any().item())
        expected = torch.stack([row.gradients for row in samples]).sum(0)
        batch_gradients = []
        for sentinel in (0, -1):
            for name in ("cand_entity_idx", "cand_seat_idx"):
                inputs[name][missing] = sentinel
            logits, layer, _, _, score = self.helpers._score_casts(
                self.net, inputs, [row.counts for row in rows], SubtypeBonusProjection)
            mask = inputs["cand_mask"][:, :logits.size(1)]
            self.assertTrue((logits[~mask] < -1e8).all().item())
            for i, row in enumerate(rows):
                ref = row.logits
                active = row.inputs["cand_mask"][0, :ref.numel()]
                torch.testing.assert_close(logits[i, mask[i]], ref[active], rtol=1e-5, atol=2e-5)
            totals = torch.stack([margins(logits[i], row.ids)
                                  for i, row in enumerate(samples, 1)]).sum(0)
            gradients = []
            for i, total in enumerate(totals):
                grad, = torch.autograd.grad(total, layer.weight, retain_graph=i + 1 < len(totals))
                gradients.append(grad)
                torch.testing.assert_close(grad, expected[i], rtol=1e-4, atol=1e-7)
                print(f"sentinel={sentinel} contrast={CONTRASTS[i]} "
                      f"gradient_error={(grad - expected[i]).abs().max().item():.8g}", flush=True)
            batch_gradients.append(torch.stack(gradients))
            with torch.no_grad():
                for index, step in enumerate((STEP, -STEP)):
                    layer.weight[:, 1].copy_(step * direction)
                    result, _ = score()
                    self.assertTrue(torch.isfinite(result).all().item())
                    self.assertTrue(torch.equal(result[~mask], logits[~mask]))
                    for i, row in enumerate(samples, 1):
                        with self.subTest(case=row.key, padding=sentinel, step=step):
                            ref = row.perturbed[index]
                            active = row.inputs["cand_mask"][0, :ref.numel()]
                            torch.testing.assert_close(result[i, mask[i]], ref[active],
                                                       rtol=1e-5, atol=2e-5)
                            if row.key.startswith("warrior_") or all(c is None for c in row.counts):
                                self.assertTrue(torch.equal(result[i], logits[i]))
                layer.weight.zero_()
        return torch.stack(batch_gradients)
