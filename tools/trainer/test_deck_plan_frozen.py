"""Opt-in CPU test for two Rust-packed Encoder 11 decisions. No optimizer or labels."""

import json
import os
from pathlib import Path
import sys
import unittest

import onnxruntime as ort
import torch
from torch.nn import functional as F

import model4 as M4
from deck_plan4 import DeckPlanProjection
from export_onnx4 import export_critic_semantics, load_export_checkpoint
from torch_io4 import file_digest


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
        root = Path(os.environ["BAYLEE_DECK_FROZEN_ROOT"])
        self.assertTrue(root.is_absolute())
        torch.set_num_threads(1)
        cases = json.load(sys.stdin)
        self.assertEqual(cases["schema"], "deck_plan_frozen_v2")
        net = self._load_player(root)
        options = ort.SessionOptions()
        options.intra_op_num_threads = 1
        session = ort.InferenceSession(str(root / "graphs" / "model.k2.onnx"), options,
                                       providers=["CPUExecutionProvider"])
        for key in ("alone", "paired"):
            with self.subTest(case=key):
                self._check_decision(net, session, cases[key], paired=key == "paired")

    def _check_decision(self, net, session, fixture, paired):
        inputs = self._inputs(fixture["tensors"])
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
        if paired:
            self.assertTrue((features[known][:, mechanical] > 0).all().item())
        else:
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
        active = logits[inputs["cand_mask"][:, :logits.size(1)]]
        self.assertGreaterEqual(active.numel(), 2)
        loss = F.cross_entropy(active[None], active.detach().argmin().view(1))
        self.assertTrue(torch.isfinite(loss).item())
        loss.backward()
        self.assertTrue(torch.isfinite(layer.weight.grad).all().item())
        self.assertGreater(layer.weight.grad[:, -1].abs().max().item(), 0)
        if paired:
            self.assertGreater(layer.weight.grad[:, mechanical].abs().max().item(), 0)
        else:
            self.assertEqual(layer.weight.grad[:, :-1].count_nonzero().item(), 0)
        self.assertTrue(all(p.grad is None for p in net.parameters()))

        # A nonzero probe must change exactly the known entity positions.
        with torch.no_grad():
            layer.weight[:, -1].fill_(1)
            changed, mask = layer((board, pad), features, known)
            self.assertIs(mask, pad)
            expected = board.clone()
            expected[:, M4.RECURRENT_SLOTS:] += known.unsqueeze(-1)
            self.assertTrue(torch.equal(changed, expected))
        print(f"paired={paired} max_onnx_error={error:.8g} "
              f"mechanical_grad_norm={layer.weight.grad[:, mechanical].norm().item():.8g} "
              f"known_grad_norm={layer.weight.grad[:, -1].norm().item():.8g}", flush=True)
