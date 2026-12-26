"""G3 checkpoint transfer, real budget selection, and policy-only PyTorch training."""
import copy
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import numpy as np
import onnxruntime as ort
import torch

import model4 as V4
import model5 as M
from attach_thinking5 import attach_g3
from export_onnx4 import export_graph, export_v4_onnx, load_export_checkpoint, make_dummy_inputs
from test_training_execution4 import batch_fixture


def source():
    cfg = M.Config5(d_model=32, n_layers=1, n_heads=4, d_ff=64, relational_revision=2,
                    entity_feat_width=M.ENTITY_FEAT_WIDTH11, cand_feat_width=M.CAND_FEAT_WIDTH11)
    net = M.PlayerNet5(cfg)
    table = torch.randn(3, cfg.d_model)
    return dict(model_version=5, encoder_version=11, trajectory_version=M.TRAJECTORY_VERSION,
                sampling_version=M.SAMPLING_VERSION, architecture=M.architecture_for_config(cfg),
                structure=net.rules.data, config=dict(cfg.to_dict(), pilot_classes=["house", M.G3_PILOT]),
                state_dict={**net.state_dict(), "pilot_table.weight": table}, optimizer={"stale": True})


def inputs(cfg, depth, b=1):
    return make_dummy_inputs(cfg.d_model, B=b, E=6, M_edges=2, C=7, P=2, K=depth,
                             entity_feat_width=cfg.entity_feat_width, cand_feat_width=cfg.cand_feat_width)


class G3Tests(unittest.TestCase):
    def setUp(self):
        torch.manual_seed(187)
        torch.set_num_threads(1)

    def test_strict_transfer_and_every_budget_preserves_the_original_decision(self):
        src = source()
        with self.assertRaises(ValueError):
            attach_g3({**src, "config": dict(src["config"], pilot_classes=["house"])})
        with self.assertRaises(ValueError):
            attach_g3({**src, "state_dict": dict(src["state_dict"], unexpected=torch.ones(1))})
        ready = attach_g3(src, width=32)
        self.assertNotIn("optimizer", ready)
        self.assertIn("pilot_classes", src["config"])
        self.assertTrue(torch.equal(ready["state_dict"]["fixed_pilot"], src["state_dict"]["pilot_table.weight"][1]))
        cfg = M.Config5(**ready["config"])
        net = M.PlayerNet5(cfg).eval()
        net.load_state_dict(ready["state_dict"], strict=True)
        first = inputs(cfg, 3)
        with torch.no_grad():
            net.deliberation.collect = True
            ref = net(*first)
            for k in M.G3_DEPTHS:
                got = net(*first[:-1], torch.tensor([k]))
                self.assertEqual(net.deliberation.trace["logits"].shape[0], k + 1)
                for a, b in zip(ref, got, strict=True):
                    self.assertTrue(torch.equal(a, b))
            for k in (1, 2, 4, 8, 10, 12):
                with self.assertRaises(ValueError):
                    net(*first[:-1], torch.tensor([k]))

    def test_mixed_rows_and_budget_conditioning_after_learning(self):
        ready = attach_g3(source(), width=32, candidates=4)
        net = M.PlayerNet5(M.Config5(**ready["config"])).eval()
        net.load_state_dict(ready["state_dict"])
        with torch.no_grad():
            net.deliberation.correction.weight.normal_(std=0.1)
            net.deliberation.collect = True
            args = [t.expand(5, *t.shape[1:]) for t in inputs(net.cfg, 3)[:-1]]
            depths = [0, *M.G3_DEPTHS]
            mixed = net(*args, torch.tensor(depths))
            trace = net.deliberation.trace["logits"]
            self.assertFalse(torch.allclose(trace[1, 1], trace[1, 4]))
            self.assertTrue(torch.equal(trace[0, 0], trace[-1, 0]))
            for i, k in enumerate(depths):
                alone = net(*(t[i:i+1] for t in args), torch.tensor([k]))
                for a, b in zip(alone, mixed, strict=True):
                    torch.testing.assert_close(a[0], b[i], atol=2e-5, rtol=2e-5)
            # Budget affects deliberation, never the persistent game history.
            self.assertTrue(torch.equal(mixed[0][1], mixed[0][-1]))

    def test_eleven_step_graph_with_nonzero_corrections(self):
        ready = attach_g3(source(), width=32, candidates=4)
        net = M.PlayerNet5(M.Config5(**ready["config"])).eval()
        net.load_state_dict(ready["state_dict"])
        with tempfile.TemporaryDirectory() as tmp, torch.no_grad():
            net.deliberation.correction.weight.normal_(std=0.1)
            path = Path(tmp) / "model.k11.onnx"
            export_v4_onnx(net, path, thinking_steps=11, fixed_depth=True)
            args = inputs(net.cfg, 11, b=2)
            feed = {n: t.numpy() for n, t in zip(V4.INPUT_NAMES, args, strict=True)}
            session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
            for actual, expected in zip(session.run(None, feed), export_graph(net, False)(*args), strict=True):
                np.testing.assert_allclose(actual, expected.numpy(), atol=1e-4, rtol=1e-4)

    def test_trainer_cycles_depths_and_freezes_the_source(self):
        from training4 import driver
        from model4.structure import structure_digest
        ready = attach_g3(source(), width=32, candidates=4)
        data = ready["structure"]
        batch = batch_fixture(b=4, u=4)
        batch["is_new_traj"] = torch.ones(4, dtype=torch.bool)
        for key, width in (("entity_feat", M.ENTITY_FEAT_WIDTH11), ("cand_feat", M.CAND_FEAT_WIDTH11)):
            batch[key] = torch.nn.functional.pad(batch[key], (0, width - batch[key].shape[-1]))

        class Dataset:
            def __init__(self, *args, split, **kw):
                self.structure = SimpleNamespace(data=data, digest=structure_digest(data))
                self.fingerprint = split

            def __len__(self):
                return 1

        class Sampler:
            VERSION = driver.D4.StatefulBatchSampler4.VERSION

            def __init__(self, *args, **kw):
                self.epoch = self.start_batch = 0

        budgets = []
        def batches(*args, **kwargs):
            for _ in range(4):
                yield copy.deepcopy(batch), None

        original = M.Deliberation.forward
        def observe(block, *args, **kwargs):
            if not budgets or budgets[-1] != block.steps_override:
                budgets.append(block.steps_override)
            return original(block, *args, **kwargs)

        def validate(net, *args, **kw):
            self.assertEqual(net.deliberation.steps_override, 3)
            return dict(val_pol_loss=1., val_mse=1., val_aux_mse=1., val_top1_acc=0.)

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            torch.save(ready, root / "net.pt")
            args = ["train5", "--data", "fake", "--d-model", "32", "--layers", "1", "--heads", "4",
                    "--d-ff", "64", "--batch-size", "4", "--unroll", "4", "--board-chunk", "2",
                    "--decision-chunk", "2", "--max-steps", "4", "--epochs", "1", "--loss-version", "5",
                    "--loss-normalization", "unroll_per_head", "--outcome-weighting-off", "--encoder-version", "11",
                    "--thinking-revision", "3", "--deliberation-width", "32", "--deliberation-candidates", "4",
                    "--train-thinking-only", "--think-supervision", "--init", str(root), "--out", str(root / "out")]
            with patch("sys.argv", args), patch.object(driver.D4, "TrajectoryDataset4", Dataset), \
                    patch.object(driver.D4, "StatefulBatchSampler4", Sampler), \
                    patch.object(driver, "DataLoader", return_value=[]), \
                    patch.object(driver, "prefetch_batches", batches), \
                    patch.object(driver, "evaluate_device", validate), patch.object(M.Deliberation, "forward", observe):
                driver.main("v5")
            after = torch.load(root / "out" / "last.pt", map_location="cpu", weights_only=False)
            self.assertEqual(budgets, list(M.G3_DEPTHS))
            self.assertEqual(after["optimizer_updates"], 4)
            changed = {k for k, v in ready["state_dict"].items() if not torch.equal(v, after["state_dict"][k])}
            self.assertTrue(all(k.startswith("deliberation.") for k in changed))
            for k in ("update.rate.weight", "update.condition.weight", "correction.weight"):
                self.assertIn("deliberation." + k, changed)

    @unittest.skipUnless(os.getenv("BAYLEE_G3_PARITY_DIR"), "requires original G2-C and G3 checkpoints")
    def test_g2_c_original_export(self):
        root = Path(os.environ["BAYLEE_G3_PARITY_DIR"])
        _, net, _ = load_export_checkpoint(root / "g3-c-r1/net.pt")
        net.rules = net.rules.freeze()
        baseline = ort.InferenceSession(str(root / "source-c-r1/model.k2.onnx"), providers=["CPUExecutionProvider"])
        with torch.inference_mode():
            args = inputs(net.cfg, 2, b=2)
            args[3][1, :, V4.SEAT_FEAT_SELF] = 0
            args[3][1, 2, V4.SEAT_FEAT_SELF] = 1
            feed = {n: t.numpy() for n, t in zip(V4.INPUT_NAMES, args, strict=True)}
            ref = baseline.run(list(V4.OUTPUT_NAMES), feed)
            for k in M.G3_DEPTHS:
                actual = export_graph(net, False)(*args[:-1], torch.full((2,), k))
                for want, got in zip(ref, actual[:5], strict=True):
                    np.testing.assert_allclose(got.numpy(), want, atol=1e-4, rtol=1e-4)
