"""PyTorch Encoder 11 admission, explicit warmstart and output equality with Encoder 10."""
import json
from pathlib import Path
import tempfile
import unittest
import torch
import model4 as M4
import model5 as M5
from dataset4 import TrajectoryDataset4
from encoder_contract import check_initial_encoder, validate_encoder
from export_onnx4 import make_dummy_inputs
from test_encoder8_contract import FOREST

POSITIONS = Path(__file__).parent / "testdata" / "encoder11_positions.json"


def build(**widths):
    net = M5.PlayerNet5(M5.Config5(d_model=16, n_heads=4, n_layers=1, d_ff=32, relational_revision=2, **widths)).eval()
    net.attach_structure(FOREST)
    return net


def inputs_for(position, entity_width, cand_width):
    """The position's tensors, cut to an encoder's widths; the rest seeded alike."""
    entities, cands = len(position["entity_feat"]), len(position["cand_feat"])
    torch.manual_seed(11)
    values = dict(zip(M4.INPUT_NAMES, make_dummy_inputs(
        16, E=entities, M_edges=max(1, len(position["edges"])), C=cands, P=1, K=2,
        entity_feat_width=M4.ENTITY_FEAT_WIDTH11, cand_feat_width=M4.CAND_FEAT_WIDTH11)))
    values["entity_feat"] = torch.tensor([position["entity_feat"]])[..., :entity_width]
    values["seat_feat"] = torch.tensor([position["seat_feat"]])
    values["global_feat"] = torch.tensor([position["global_feat"]])
    if position["edges"]:
        edges = torch.tensor([position["edges"]])
        values["edge_index"], values["edge_type"] = edges[..., :2].long(), edges[..., 2].long()
    else:
        values["edge_mask"] = torch.zeros_like(values["edge_mask"])
    values["cand_feat"] = torch.tensor([position["cand_feat"]])[..., :cand_width]
    values["cand_entity_idx"] = torch.tensor([position["cand_entity_idx"]], dtype=torch.long)
    values["cand_seat_idx"] = torch.tensor([position["cand_seat_idx"]], dtype=torch.long)
    return [values[name] for name in M4.INPUT_NAMES]


class Encoder11Contract(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        torch.manual_seed(1111)
        self.fixture = json.loads(POSITIONS.read_text())
        self.old = build()
        self.new = build(entity_feat_width=M4.ENTITY_FEAT_WIDTH11, cand_feat_width=M4.CAND_FEAT_WIDTH11)
        self.new.load_state_dict(M5.warmstart_encoder11(self.old.state_dict(), self.new), strict=True)

    def test_widths_are_declared_once_and_archived_configs_do_not_move(self):
        self.assertEqual(self.fixture["entity_feat_width"], M4.ENTITY_FEAT_WIDTH11)
        self.assertEqual(self.fixture["cand_feat_width"], M4.CAND_FEAT_WIDTH11)
        self.assertEqual((M4.ENTITY_FEAT_WIDTH, M4.CAND_FEAT_WIDTH), (128, 48))
        self.assertNotIn("entity_feat_width", M5.Config5().to_dict())
        self.assertNotIn("cand_feat_width", M4.Config4().to_dict())
        wide = M5.Config5(entity_feat_width=169, cand_feat_width=53).to_dict()
        self.assertEqual((wide["entity_feat_width"], wide["cand_feat_width"]), (169, 53))
        for fields in ({"entity_feat_width": 169}, {"cand_feat_width": 53}, {"entity_feat_width": 170}):
            with self.subTest(fields=fields), self.assertRaises(ValueError):
                M5.Config5(**fields)

    def test_native_admission_of_the_encoder_and_the_transfer(self):
        validate_encoder(11, global_feat_width=80)
        with self.assertRaises(ValueError): validate_encoder(12, global_feat_width=80)
        proof = check_initial_encoder(10, 11, explicit_to11=True)
        self.assertEqual((proof["source_encoder_version"], proof["target_encoder_version"]), (10, 11))
        for source, explicit in ((7, True), (10, False), (9, True)):
            with self.subTest(source=source, explicit=explicit), self.assertRaises(ValueError):
                check_initial_encoder(source, 11, explicit_to11=explicit)
        check_initial_encoder(11, 11)

    def test_warmstart_keeps_every_weight_and_zeroes_the_new_columns(self):
        for key, old in self.old.state_dict().items():
            new = self.new.state_dict()[key]
            if key in ("entity_proj.0.weight", "cand_proj.0.weight"):
                torch.testing.assert_close(new[:, :old.shape[1]], old, rtol=0, atol=0)
                self.assertEqual(int(torch.count_nonzero(new[:, old.shape[1]:])), 0, key)
            else:
                torch.testing.assert_close(new, old, rtol=0, atol=0)
        with self.assertRaises(ValueError):
            M5.warmstart_encoder11(self.old.state_dict(), self.old)

    def test_outputs_equal_encoder10_on_encoded_positions(self):
        positions = self.fixture["positions"]
        self.assertGreaterEqual(len(positions), 3)
        for position in positions:
            with self.subTest(position["name"]):
                old = self.old(*inputs_for(position, 128, 48))
                new = self.new(*inputs_for(position, 169, 53))
                self.assertEqual(len(old), len(new))
                for before, after in zip(old, new):
                    torch.testing.assert_close(after, before, rtol=1e-5, atol=1e-5)
                # The columns carry something: this is not equality of two blanks.
                self.assertGreater(float(torch.tensor(position["entity_feat"])[..., 128:].abs().sum()), 0)

    def test_the_new_columns_are_read_once_they_have_weights(self):
        position = next(p for p in self.fixture["positions"] if "removal" in p["name"])
        base = self.new(*inputs_for(position, 169, 53))[1]
        loud = inputs_for(position, 169, 53)
        loud[M4.INPUT_NAMES.index("cand_feat")][..., 48:] += 3.0
        torch.testing.assert_close(self.new(*loud)[1], base, rtol=1e-5, atol=1e-5)
        base.sum().backward()
        for key in ("entity_proj.0.weight", "cand_proj.0.weight"):
            grad = dict(self.new.named_parameters())[key].grad
            self.assertGreater(float(grad[:, {"entity_proj.0.weight": 128, "cand_proj.0.weight": 48}[key]:].abs().sum()), 0, key)
        with torch.no_grad():
            self.new.cand_proj[0].weight[:, 48:] = torch.randn_like(self.new.cand_proj[0].weight[:, 48:])
        self.assertFalse(torch.allclose(self.new(*loud)[1], base.detach(), atol=1e-4))

    def test_a_dataset_declares_the_widths_of_its_encoder(self):
        for version, meta, ok in ((11, {"entity_feat_width": 169, "cand_feat_width": 53}, True),
                                  (11, {"entity_feat_width": 128, "cand_feat_width": 48}, False),
                                  (10, {"entity_feat_width": 128, "cand_feat_width": 48}, True),
                                  (10, {"entity_feat_width": 169, "cand_feat_width": 53}, False)):
            with self.subTest(version=version, meta=meta), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                (root / "meta.json").write_text(json.dumps({"encoder_version": version, "trajectory_version": 2, **meta}))
                if ok:
                    # It gets past the widths and fails at the next file it needs.
                    with self.assertRaises((FileNotFoundError, KeyError)):
                        TrajectoryDataset4(root, encoder_version=version)
                else:
                    with self.assertRaisesRegex(ValueError, "rows are"):
                        TrajectoryDataset4(root, encoder_version=version)


if __name__ == "__main__":
    unittest.main()
