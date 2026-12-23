"""Test gradients on public faces. Optional H1 updates live only in memory."""
import copy
import hashlib
import json
import os
from pathlib import Path
import time
import unittest

import torch

from card_stage4 import Probes, Targets, partial_loss, restrict_to_new_tags
from export_onnx4 import load_export_checkpoint
from model4.structure import RuleEncoder
from refresh_structure4 import refresh_encoder
from test_card_stage4 import forest_with_roots, labels_for
from torch_io4 import file_digest


def partial_gradient(rules, probes, targets, rows, train_rows):
    loss = partial_loss(rules, probes, targets, rows, train_rows)
    return torch.autograd.grad(loss, rules.symbol.weight)[0]


class CardStageGradients(unittest.TestCase):
    def setUp(self):
        torch.manual_seed(41)
        torch.set_num_threads(1)

    def example(self):
        data = forest_with_roots()
        known = data["tags"].copy()
        # Both sets use the shared subtree. Only card 10 uses the last
        # operator. Its gradient must stay zero even in the full DAG.
        for name, children in [("shared", [1]), ("train", [7, 7]), ("held", [7])]:
            data["nodes"].append({"tag": len(data["tags"]), "children": children, "bytes": []})
            data["tags"].append(name)
        data["roots"].update({"c/1/0": 8, "c/10/0": 9})
        rules = RuleEncoder(data, 16)
        targets = Targets(labels_for(data), data["roots"], holdout_every=10)
        probes = Probes(rules.width, targets)
        return rules, probes, targets, known

    def test_only_new_training_symbols_receive_gradients(self):
        rules, probes, targets, known = self.example()
        probes.requires_grad_(False)
        rows = (~targets.validation).nonzero().flatten()
        self.assertEqual(targets.card[rows].tolist(), [1, 2, 11])

        def direct(which):
            features = rules.encode_catalog()[targets.node[which]]
            loss = sum(probes.losses(features, targets, which).values())
            return torch.autograd.grad(loss, rules.symbol.weight)[0]

        unmasked = direct(rows)
        self.assertGreater(float(unmasked[:len(known)].norm()), 0)
        # A synthetic positive control rules out a disconnected held-out path.
        self.assertGreater(float(direct(torch.arange(4))[-1].norm()), 0)
        before = rules.symbol.weight.detach().clone()
        new = restrict_to_new_tags(rules, known)
        self.assertEqual([name for name, param in rules.named_parameters() if param.requires_grad],
                         ["symbol.weight"])
        expected = direct(rows)
        self.assertEqual(expected.abs().amax(dim=1).nonzero().flatten().tolist(), [5, 6])
        torch.testing.assert_close(expected, unmasked * new[:, None], rtol=0, atol=0)
        for size in (1, 2, 3):
            actual = sum(partial_gradient(rules, probes, targets, batch, rows)
                         for batch in rows.split(size))
            torch.testing.assert_close(actual, expected, rtol=2e-5, atol=1e-6)
            self.assertIsNone(rules._remap)
        with self.assertRaisesRegex(ValueError, "held-out"):
            partial_gradient(rules, probes, targets, torch.arange(4), rows)
        torch.testing.assert_close(rules.symbol.weight, before, rtol=0, atol=0)

    def test_one_joint_step_matches_the_full_catalog(self):
        rules, probes, targets, known = self.example()
        train = (~targets.validation).nonzero().flatten()
        before = rules.symbol.weight.detach().clone()
        # As in card_stage4 the joint optimizer starts fresh after probe training.
        with torch.no_grad():
            faces = rules.encode_catalog()[targets.node[train]]
        warmup = torch.optim.AdamW(probes.parameters(), lr=1e-3, weight_decay=0.0)
        sum(probes.losses(faces, targets, train).values()).backward()
        torch.nn.utils.clip_grad_norm_(probes.parameters(), 1.0, error_if_nonfinite=True)
        warmup.step()
        warmup.zero_grad(set_to_none=True)

        # Clone before installing hooks. Every branch starts with its own
        # gradient mask, fresh optimizer, and the same random weights.
        def step(encoder, heads, batch_size):
            restrict_to_new_tags(encoder, known)
            parameters = [*heads.parameters(), encoder.symbol.weight]
            optimizer = torch.optim.AdamW(parameters, lr=1e-3, weight_decay=0.0)
            optimizer.zero_grad(set_to_none=True)
            if batch_size is None:
                embedding = encoder.encode_catalog()[targets.node[train]]
                loss = sum(heads.losses(embedding, targets, train).values())
                loss.backward()
                value = loss.detach()
            else:
                value = 0
                for rows in train.split(batch_size):
                    loss = partial_loss(encoder, heads, targets, rows, train)
                    loss.backward()
                    value = value + loss.detach()
            gradients = [p.grad.clone() if p.grad is not None else None for p in parameters]
            norm = torch.nn.utils.clip_grad_norm_(parameters, 1.0, error_if_nonfinite=True)
            self.assertGreater(float(norm), 1.0)
            optimizer.step()
            moved = (encoder.symbol.weight.detach() != before).any(dim=1)
            self.assertEqual(moved.nonzero().flatten().tolist(), [5, 6])
            return value, gradients, norm, [p.detach() for p in parameters]

        reference = step(copy.deepcopy(rules), copy.deepcopy(probes), None)
        for size in (1, 2):
            actual = step(copy.deepcopy(rules), copy.deepcopy(probes), size)
            torch.testing.assert_close(actual, reference, rtol=2e-5, atol=1e-6)


@unittest.skipUnless(os.getenv("BAYLEE_CARD_GRADIENT_DIR"), "requires a trusted local catalog fixture")
class FrozenCardGradients(unittest.TestCase):
    def trusted_fixture(self, require_faces=False):
        torch.set_num_threads(1)
        torch.manual_seed(41)
        directory = Path(os.environ["BAYLEE_CARD_GRADIENT_DIR"])
        checkpoint = Path(os.environ["BAYLEE_DECK_FROZEN_ROOT"]) / "net.pt"
        report_path = directory / "h1-split.json"
        label_path = directory / "current-labels.json"
        report_bytes, label_bytes = report_path.read_bytes(), label_path.read_bytes()
        self.assertEqual(hashlib.sha256(report_bytes).hexdigest(), os.environ["BAYLEE_CARD_SPLIT_SHA256"])
        labels_sha256 = hashlib.sha256(label_bytes).hexdigest()
        self.assertEqual(labels_sha256, os.environ["BAYLEE_CARD_LABELS_SHA256"])
        report, labels = json.loads(report_bytes), json.loads(label_bytes)
        del report_bytes, label_bytes
        split = report["card_stage_coverage"]
        if require_faces:
            self.assertEqual(split["labels_sha256"], labels_sha256)
        self.assertEqual(labels["catalog_sha256"], report["catalog_sha256"])
        # Authenticate the checkpoint independently before invoking the PyTorch loader.
        trusted = os.environ["BAYLEE_DECK_FROZEN_SHA256"]
        self.assertEqual(file_digest(checkpoint), trusted)
        self.addCleanup(lambda: self.assertEqual(file_digest(checkpoint), trusted))
        source, player, _ = load_export_checkpoint(checkpoint)
        self.assertEqual((source["model_version"], source["encoder_version"]), (5, 11))
        old = player.rules
        self.assertEqual(old.digest, report["model_structure_sha256"])
        del player, source
        # Temporary donor initialization only. Never write a refreshed checkpoint.
        data = json.loads((directory / "card_structure.json").read_bytes())
        rules = refresh_encoder(old, data, allow_new_operators=True)
        self.assertEqual(rules.digest, report["catalog_sha256"])
        new = restrict_to_new_tags(rules, old.data["tags"])
        del old
        tags = data["tags"]
        self.assertEqual({tag for tag, flag in zip(tags, new.tolist()) if flag}, set(report["new_tags"]))
        targets = Targets(labels, data["roots"], split["holdout_every"])
        train = (~targets.validation).nonzero().flatten()
        self.assertEqual(len(train), split["train_faces"])
        self.assertEqual(int(targets.validation.sum()), split["validation_faces"])
        probes = Probes(rules.width, targets)
        expected = set(split["train_only"]) | set(split["both"])
        forbidden = set(split["validation_only"]) | set(split["neither"])
        self.assertFalse(expected & forbidden)
        self.assertEqual(expected | forbidden, set(report["new_tags"]))
        allowed = torch.tensor([tag in expected for tag in tags])
        return rules, probes, targets, train, allowed, new, split

    def test_training_gradients_match_rust_face_coverage(self):
        rules, probes, targets, train, allowed, new, _ = self.trusted_fixture()
        initial = rules.symbol.weight.detach().clone()

        def backward(size):
            started = time.perf_counter()
            probes.zero_grad(set_to_none=True)
            total = torch.zeros_like(initial)
            reached = torch.zeros_like(new)
            value = 0.0
            for rows in train.split(size):
                # Check the mask before accumulation, so opposing gradients
                # on separate batches could never hide a forbidden update.
                rules.symbol.weight.grad = None
                loss = partial_loss(rules, probes, targets, rows, train)
                loss.backward()
                value += float(loss.detach())
                gradient = rules.symbol.weight.grad
                self.assertTrue(torch.isfinite(gradient).all())
                self.assertEqual(int(gradient[~allowed].count_nonzero()), 0)
                reached |= gradient.ne(0).any(dim=1)
                total += gradient
            self.assertTrue(torch.isfinite(total).all())
            self.assertTrue(torch.equal(allowed, reached), f"missing batch gradients: {int((allowed & ~reached).sum())}")
            self.assertTrue(torch.equal(allowed, total.ne(0).any(dim=1)))
            heads = {name: p.grad for name, p in probes.named_parameters() if p.grad is not None}
            self.assertIn("mana_value.weight", heads)
            self.assertTrue(all(torch.isfinite(g).all() for g in heads.values()))
            print(f"{size} faces/batch, {time.perf_counter() - started:.2f} s, "
                  f"loss {value:.8g}, symbol gradient norm {float(total.norm()):.8g}", flush=True)
            return value, total, heads

        small = backward(128)
        large = backward(512)
        torch.testing.assert_close(small, large, rtol=2e-5, atol=1e-6)
        torch.testing.assert_close(rules.symbol.weight, initial, rtol=0, atol=0)
        print(f"{len(train)} training faces, {int(allowed.sum())} new symbols reached, "
              f"{int((new & ~allowed).sum())} excluded, max symbol gradient difference "
              f"{float((small[1] - large[1]).abs().max()):.8g}", flush=True)

    @unittest.skipUnless(os.getenv("BAYLEE_CARD_STEP_CHECK") == "1", "opt-in in-memory H1 step")
    def test_one_h1_step_matches_rust_face_coverage(self):
        rules, probes, targets, train, allowed, _, split = self.trusted_fixture(require_faces=True)
        validation = targets.validation
        symbol = rules.symbol.weight
        initial = symbol.detach().clone()
        self.assertTrue(allowed.any())

        def face_mask(key):
            ids = split[key]
            self.assertIsInstance(ids, list)
            self.assertTrue(all(type(i) is int and 0 <= i < len(validation) for i in ids))
            self.assertEqual(len(ids), len(set(ids)))
            mask = torch.zeros_like(validation)
            mask[ids] = True
            return mask

        eligible = face_mask("train_tag_faces")
        held = face_mask("validation_only_tag_faces")
        self.assertFalse(held[train].any())
        self.assertEqual(int(eligible[train].sum()), split["train"]["any_new_tag"]["roots"])
        self.assertEqual(int((eligible | held)[validation].sum()), split["validation"]["any_new_tag"]["roots"])

        @torch.no_grad()
        def embeddings():
            # Use identical batches in label order for every comparison.
            result = []
            for ids in targets.node.split(512):
                rules.clear()
                try:
                    table = rules.encode_active([torch.stack((ids, torch.zeros_like(ids)), dim=1)])
                    positions = rules._remap[ids]
                    self.assertFalse((positions == 0).any())
                    result.append(table[positions])
                finally:
                    rules.clear()
            faces = torch.cat(result)
            self.assertEqual(faces.dtype, torch.float32)
            self.assertTrue(torch.isfinite(faces).all())
            return faces

        def update(heads, steps, joint=False):
            symbol.requires_grad_(joint)
            params = list(heads.parameters()) + ([symbol] if joint else [])
            optimizer = torch.optim.AdamW(params, lr=1e-3, weight_decay=0.0)
            for _ in range(steps):
                optimizer.zero_grad(set_to_none=True)
                value = 0.0
                for rows in train.split(512):
                    loss = partial_loss(rules, heads, targets, rows, train)
                    loss.backward()
                    value += float(loss.detach())
                if joint:
                    self.assertEqual(int(symbol.grad[~allowed].count_nonzero()), 0)
                norm = torch.nn.utils.clip_grad_norm_(params, 1.0, error_if_nonfinite=True)
                optimizer.step()
            optimizer.zero_grad(set_to_none=True)
            return value, float(norm)

        before = embeddings()
        update(probes, 2)
        control = copy.deepcopy(probes)
        control_loss, control_norm = update(control, 1)
        self.assertTrue(torch.equal(symbol, initial))
        self.assertTrue(torch.equal(embeddings().view(torch.int32), before.view(torch.int32)))
        joint_loss, joint_norm = update(probes, 1, joint=True)
        self.assertAlmostEqual(control_loss, joint_loss, places=6)
        changed = (symbol.detach() != initial).any(dim=1)
        self.assertTrue(torch.isfinite(symbol).all())
        self.assertTrue(torch.equal(changed, allowed), f"symbol mismatch: {int((changed ^ allowed).sum())}")
        after = embeddings()
        moved = (after.view(torch.int32) != before.view(torch.int32)).any(dim=1)
        self.assertFalse((moved & ~eligible).any())
        self.assertTrue(moved[train].any())

        # Compare affected training faces only. Include a relative measure
        # so a large component on a high-norm face is interpretable.
        affected = eligible & ~validation
        single = face_mask("train_single_card_tag_faces")
        repeated = face_mask("train_repeated_node_faces")
        self.assertFalse(((single | repeated) & ~affected).any())
        levels = torch.tensor([.5, .95, .99, 1.0], dtype=torch.float64)
        for name, mask in (("affected", affected), ("single-card", single),
                           ("multi-card only", affected & ~single), ("shared node", repeated),
                           ("no shared node", affected & ~repeated)):
            if not mask.any():
                print(f"{name}: 0 training faces", flush=True)
                continue
            start = before[mask].double()
            delta = after[mask].double() - start
            norm = start.norm(dim=1)
            self.assertTrue((norm > 0).all())
            absolute = delta.abs().amax(dim=1)
            relative = delta.norm(dim=1) / norm
            self.assertTrue(torch.isfinite(relative).all())
            print(f"{name}: {len(norm)} training faces, p50/p95/p99/max "
                  f"absolute {torch.quantile(absolute, levels).tolist()}, "
                  f"relative L2 {torch.quantile(relative, levels).tolist()}", flush=True)

        # Compare the fixed branches only after both steps. No validation
        # targets contribute to the updates or determine which branch runs.
        @torch.no_grad()
        def held_loss(heads, faces):
            rows = validation.nonzero().flatten()
            value = sum(heads.losses(faces[rows], targets, rows).values())
            self.assertTrue(torch.isfinite(value))
            return float(value)

        # Clipping the joint gradient can move its probes differently.
        # Read both representations with the same control probes as well.
        baseline = held_loss(control, before)
        same_heads = held_loss(control, after)
        joint = held_loss(probes, after)
        print(f"H1 step: {int(changed.sum())}/{int(allowed.sum())} symbols, train faces {int(moved[train].sum())}/"
              f"{int(eligible[train].sum())}, validation faces {int(moved[validation].sum())}/"
              f"{int(eligible[validation].sum())}, unchanged outside {int((~eligible).sum())}, "
              f"held-only {int((held & ~eligible).sum())}, overlap {int((held & eligible).sum())}, control moved 0, "
              f"pre-step loss {joint_loss:.8g}, gradient norms control/joint {control_norm:.8g}/{joint_norm:.8g}, "
              f"validation loss control/joint {baseline:.9g}/{joint:.9g}, "
              f"fixed control probe loss after {same_heads:.9g} (delta {same_heads - baseline:.9g}), "
              f"max embedding shift {float((after - before).abs().max()):.8g}", flush=True)
