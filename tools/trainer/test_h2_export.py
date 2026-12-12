"""H2: `export_onnx4.py --pilot-class` bakes one class in; the graphs keep terra11's inputs and outputs."""
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import numpy as np
import onnxruntime as ort
import torch

import model4 as M4
import model5 as V5
from export_onnx4 import main, make_dummy_inputs
from test_export_models import FOREST

CLASSES = ["llm:gpt-6.1-terra@low", "llm:other@low"]


def checkpoint(net):
    cfg = net.cfg
    return dict(model_version=5, encoder_version=V5.ENCODER_VERSION, trajectory_version=V5.TRAJECTORY_VERSION,
                sampling_version=V5.SAMPLING_VERSION, config=cfg.to_dict(), structure=FOREST,
                state_dict=net.state_dict(), architecture=V5.architecture_for_config(cfg))


def build(classes):
    cfg = V5.Config5(relational_revision=2, d_model=16, structure_width=16, n_heads=2, n_layers=1, d_ff=32,
                     pilot_classes=classes)
    net = V5.PlayerNet5(cfg)
    net.attach_structure(FOREST)
    return net


def export(net, *flags):
    root = tempfile.mkdtemp()
    torch.save(checkpoint(net), Path(root) / "net.pt")
    with patch("sys.argv", ["export_onnx4.py", "--model", root, "--check", "0", "--precision", "float32", *flags]):
        main()
    return Path(root)


class PilotExport(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        torch.manual_seed(5)

    def test_the_baked_class_matches_torch_with_the_class_and_the_io_is_terra11s(self):
        net = build(CLASSES)
        with torch.no_grad():
            net.pilot_table.weight.copy_(torch.randn_like(net.pilot_table.weight))
        plain = build([])
        plain.load_state_dict({k: v for k, v in net.state_dict().items() if not k.startswith("pilot_table.")})
        out = export(net, "--pilot-class", "Terra-Low")
        reference = export(plain)
        meta = json.loads((out / "model.onnx.json").read_text())
        self.assertLessEqual(meta["parity_max_abs_diff"], 1e-4)
        self.assertEqual(meta["pilot_class"], {"name": CLASSES[0], "index": 0, "classes": CLASSES, "baked": True})
        self.assertNotIn("pilot_classes", meta["config"])
        base = json.loads((reference / "model.onnx.json").read_text())
        self.assertEqual(meta["config"], base["config"])
        self.assertEqual(meta["graphs"], base["graphs"])
        net.eval()
        for depth in (0, 2):
            baked = ort.InferenceSession(str(out / f"model.k{depth}.onnx"), providers=["CPUExecutionProvider"])
            blank = ort.InferenceSession(str(reference / f"model.k{depth}.onnx"), providers=["CPUExecutionProvider"])
            self.assertEqual([i.name for i in baked.get_inputs()], [i.name for i in blank.get_inputs()])
            self.assertEqual([o.name for o in baked.get_outputs()], [o.name for o in blank.get_outputs()])
            self.assertEqual(list(M4.INPUT_NAMES), [i.name for i in baked.get_inputs()])
            inputs = make_dummy_inputs(16, E=9, M_edges=3, C=5, P=1, K=depth)
            names = list(M4.INPUT_NAMES)
            seat = inputs[names.index("seat_feat")].clone()
            seat[:, :, M4.SEAT_FEAT_SELF] = 0.0
            seat[:, 0, M4.SEAT_FEAT_SELF] = 1.0
            inputs = [seat if n == "seat_feat" else t for n, t in zip(names, inputs)]
            feed = {n: t.numpy() for n, t in zip(names, inputs)}
            with torch.inference_mode():
                want = net(*inputs, pilot_class=torch.zeros(inputs[0].shape[0], dtype=torch.long))
            got = baked.run(None, feed)
            for a, b in zip(got, want):
                self.assertLessEqual(float(np.abs(a - b.numpy()).max()), 1e-4)
            # The class is in the graph: the table-less net with the same weights answers differently.
            other = blank.run(None, feed)
            self.assertGreater(max(float(np.abs(a - b).max()) for a, b in zip(got, other)), 1e-4)

    def test_a_net_with_a_table_needs_a_listed_class_and_a_net_without_takes_none(self):
        net = build(CLASSES)
        with self.assertRaises(ValueError):
            export(net)
        with self.assertRaises(ValueError):
            export(net, "--pilot-class", "llm:unlisted@low")
        with self.assertRaises(ValueError):
            export(build([]), "--pilot-class", "terra-low")


if __name__ == "__main__":
    unittest.main()
