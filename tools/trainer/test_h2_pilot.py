"""H2: the pilot table. Warm start equals the source, the class reaches only the viewing seat, an export
can bake one class in, and the plan gives every trajectory its class and weight."""
import json
import types
import unittest

import numpy as np
import torch

import h2_pilots
import model4 as M4
import model5 as M5
from test_encoder11_contract import POSITIONS, inputs_for
from test_encoder8_contract import FOREST

CLASSES = ["llm:a@low", "llm:b@", "llm:c@high"]
WIDTHS = dict(entity_feat_width=M4.ENTITY_FEAT_WIDTH11, cand_feat_width=M4.CAND_FEAT_WIDTH11)


def build(classes=()):
    cfg = M5.Config5(d_model=16, n_heads=4, n_layers=1, d_ff=32, relational_revision=2, pilot_classes=list(classes), **WIDTHS)
    net = M5.PlayerNet5(cfg).eval()
    net.attach_structure(FOREST)
    return net


def batch_inputs(position, rows):
    """`rows` copies of one position, as one batch."""
    inputs = inputs_for(position, 169, 53)
    return [tensor.expand(rows, *tensor.shape[1:]).contiguous() for tensor in inputs]


class PilotTableExtension(unittest.TestCase):
    """terra12b: a net with a table continues it with new classes (rows kept, new rows zero, 'unknown' stays last)."""
    def test_rows_are_kept_new_rows_are_zero_and_unknown_moves(self):
        torch.manual_seed(3)
        old = build(CLASSES[:2]); old.pilot_table.weight.data.normal_()
        new = build(CLASSES + ["house"])
        new.load_state_dict(M5.warmstart_pilot_table_extend(old.state_dict(), new, CLASSES[:2]), strict=True)
        table, source = new.pilot_table.weight, old.pilot_table.weight
        self.assertTrue(torch.equal(table[:2], source[:2]))
        self.assertTrue(torch.equal(table[-1], source[-1]))
        self.assertEqual(int(torch.count_nonzero(table[2:-1])), 0)

    def test_a_source_that_is_not_a_prefix_is_refused(self):
        old = build(["llm:b@", "llm:a@low"])
        with self.assertRaises(ValueError):
            M5.warmstart_pilot_table_extend(old.state_dict(), build(CLASSES), ["llm:b@", "llm:a@low"])


class PilotTable(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        torch.manual_seed(7)
        self.positions = json.loads(POSITIONS.read_text())["positions"]
        self.old = build()
        self.new = build(CLASSES)
        self.new.load_state_dict(M5.warmstart_pilot_table(self.old.state_dict(), self.new), strict=True)

    def test_the_table_has_a_row_per_class_and_unknown_and_starts_at_zero(self):
        self.assertEqual(tuple(self.new.pilot_table.weight.shape), (len(CLASSES) + 1, 16))
        self.assertEqual(int(torch.count_nonzero(self.new.pilot_table.weight)), 0)
        self.assertIsNone(self.old.pilot_table)

    def test_config_carries_the_classes_only_where_there_are_some(self):
        self.assertNotIn("pilot_classes", M5.Config5().to_dict())
        config = self.new.cfg.to_dict()
        self.assertEqual(config["pilot_classes"], CLASSES)
        self.assertEqual(M5.Config5(**config).to_dict(), config)
        with self.assertRaises(ValueError):
            M5.Config5(pilot_classes=["x", "x"])

    def test_warm_start_equals_the_source_on_every_class(self):
        for position in self.positions:
            for pilot in range(len(CLASSES) + 1):
                with self.subTest(position=position["name"], pilot=pilot), torch.no_grad():
                    inputs = batch_inputs(position, 2)
                    before = self.old(*inputs)
                    after = self.new(*inputs, pilot_class=torch.full((2,), pilot, dtype=torch.long))
                    for a, b in zip(after, before):
                        self.assertLessEqual(float((a - b).abs().max()), 1e-5)

    def test_transfer_refuses_a_source_that_differs(self):
        broken = dict(self.old.state_dict())
        broken.pop("seat_rel_emb.weight")
        with self.assertRaises(ValueError):
            M5.warmstart_pilot_table(broken, self.new)
        with self.assertRaises(ValueError):
            M5.warmstart_pilot_table(self.old.state_dict(), self.old)

    def test_the_class_reaches_the_viewing_seat_and_only_it(self):
        with torch.no_grad():
            self.new.pilot_table.weight.copy_(torch.randn_like(self.new.pilot_table.weight))
        position = self.positions[0]
        inputs = batch_inputs(position, 3)
        classes = torch.tensor([0, 1, 3])
        seat_feat = inputs[M4.INPUT_NAMES.index("seat_feat")]
        viewing = seat_feat[:, :, M4.SEAT_FEAT_SELF] > 0.5
        self.assertEqual(int(viewing[0].sum()), 1)
        with torch.no_grad():
            tokens = self.new.pilot_vector(seat_feat, classes)
            for row, cls in enumerate(classes.tolist()):
                expected = self.new.pilot_table.weight[cls]
                torch.testing.assert_close(tokens[row][viewing[row]][0], expected)
                self.assertEqual(float(tokens[row][~viewing[row]].abs().sum()), 0.0)
            # Different classes give different outputs; the same class gives the same.
            out = self.new(*inputs, pilot_class=classes)
            same = self.new(*inputs, pilot_class=torch.zeros(3, dtype=torch.long))
            self.assertGreater(float((out[1][1] - same[1][1]).abs().max()), 1e-6)
            torch.testing.assert_close(out[1][0], same[1][0])

    def test_a_baked_class_equals_the_class_input(self):
        with torch.no_grad():
            self.new.pilot_table.weight.copy_(torch.randn_like(self.new.pilot_table.weight))
        inputs = batch_inputs(self.positions[0], 2)
        with torch.no_grad():
            wanted = self.new(*inputs, pilot_class=torch.full((2,), 2, dtype=torch.long))
            self.new.pilot_constant = self.new.pilot_table.weight[2].detach().clone()
            baked = self.new(*inputs)
            for a, b in zip(baked, wanted):
                self.assertEqual(float((a - b).abs().max()), 0.0)
            with self.assertRaises(ValueError):
                self.new(*inputs, pilot_class=torch.zeros(2, dtype=torch.long))

    def test_it_fails_closed_without_a_class(self):
        with self.assertRaises(ValueError):
            self.new(*batch_inputs(self.positions[0], 1))
        with self.assertRaises(ValueError):
            self.old(*batch_inputs(self.positions[0], 1), pilot_class=torch.zeros(1, dtype=torch.long))


class PilotPlan(unittest.TestCase):
    def dataset(self):
        index = np.zeros(6, dtype=[("game", "<u4"), ("seat", "<u4"), ("cursor", "<u8")])
        index["game"] = [5, 5, 5, 5, 9, 9]
        index["seat"] = [0, 0, 1, 1, 0, 0]
        return types.SimpleNamespace(store=types.SimpleNamespace(index=index),
                                     segments=[np.array([0, 1]), np.array([2, 3]), np.array([4, 5])])

    def plan(self, split="train"):
        return {"version": 1, "classes": CLASSES, "games": {
            "5": {"split": split, "scale": 0.5, "pilots": [3, 1]}, "9": {"split": split, "scale": 2.0, "pilots": [2, 3]}}}

    def test_each_trajectory_gets_its_seats_class_and_its_games_scale(self):
        scale, pilot = h2_pilots.segment_tables(self.dataset(), self.plan(), "train")
        self.assertEqual(pilot.tolist(), [3, 1, 2])
        self.assertEqual(scale.tolist(), [0.5, 0.5, 2.0])

    def test_a_terra12b_plan_scales_each_seat(self):
        plan = self.plan()
        plan["games"]["5"]["seat_scale"] = [0.5, 0.1]
        scale, _ = h2_pilots.segment_tables(self.dataset(), plan, "train")
        self.assertEqual(scale.tolist(), [0.5, 0.10000000149011612, 2.0])

    def test_a_game_the_plan_lacks_or_puts_in_another_split_is_refused(self):
        plan = self.plan()
        del plan["games"]["9"]
        with self.assertRaises(ValueError):
            h2_pilots.segment_tables(self.dataset(), plan, "train")
        with self.assertRaises(ValueError):
            h2_pilots.segment_tables(self.dataset(), self.plan("val"), "train")


if __name__ == "__main__":
    unittest.main()
