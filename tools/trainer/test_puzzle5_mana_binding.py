"""Metadata-only tests of the PyTorch pair reader. No model or game inputs."""
import json
from pathlib import Path
import tempfile
import unittest

from train_puzzle5 import read_pairs


def export():
    # Cross-language vector from puzzle4's mana_binding::digest. The first
    # two menus share their pair indices but only the first has a witness.
    rows = []
    for n, tag in enumerate("abc"):
        rows.append({
            "position_sha256": ("d" if n < 2 else "f") * 64, "decision_sha256": tag * 64,
            "split": "fit" if n < 2 else "dev", "prefix_len": 7 if n == 0 else 0,
            "preferred": 1, "rejected": 0, "baseline": 2, "kind": "Priority",
            "tensors": {
                "cand_scalar": {"dtype": "f32", "dims": [1, 3], "data": [0.1, -0.0, 1e-9]},
                "cand_mask": {"dtype": "bool", "dims": [1, 3], "data": [True, True, True]},
                "cand_entity_idx": {"dtype": "i64", "dims": [1, 3], "data": [n, -1, 4]},
            },
        })
    rows[0]["mana_waste"] = {"turn": 2, "units": 1, "tap": 0, "pass": 1, "milli": 2}
    return {
        "source_sha256": "e" * 64, "contract": "sol_choice_v1", "rows": rows,
        "mana_contract": "sol_expired_tap_v1",
        "mana_binding_sha256": "da09260757e6e08076617c615da326796d10ce1fde245dca5ff6c23816baa019",
    }


class ManaBindingTest(unittest.TestCase):
    def read(self, data, treatment=True):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "pairs.json"
            path.write_text(json.dumps(data))
            return read_pairs(path, data["source_sha256"], require_binding=treatment)[0]

    def test_only_the_witnessed_decision_receives_the_debit(self):
        data = export()
        self.assertEqual(self.read(data), data["rows"])
        first, second, _ = data["rows"]
        second["mana_waste"] = first.pop("mana_waste")
        with self.assertRaisesRegex(ValueError, "no longer matches"):
            self.read(data)
        with self.assertRaisesRegex(ValueError, "no longer matches"):
            self.read(data, treatment=False)

    def test_inputs_stay_with_their_own_decisions(self):
        data = export()
        first, second, _ = data["rows"]
        first["tensors"], second["tensors"] = second["tensors"], first["tensors"]
        with self.assertRaisesRegex(ValueError, "no longer matches"):
            self.read(data)
        second["tensors"] = first["tensors"]
        second["position_sha256"] = "9" * 64
        second["decision_sha256"] = "8" * 64
        with self.assertRaisesRegex(ValueError, "repeated neural inputs"):
            self.read(data)

    def test_legacy_rows_are_readable_but_cannot_start_a_new_penalty_fit(self):
        data = export()
        del data["mana_binding_sha256"]
        self.assertEqual(self.read(data, treatment=False), data["rows"])
        with self.assertRaisesRegex(ValueError, "fresh bound"):
            self.read(data)

    def test_dev_and_budget_checks_still_apply(self):
        data = export()
        first, _, dev = data["rows"]
        first["mana_waste"]["milli"] = 3
        with self.assertRaisesRegex(ValueError, "mana budget"):
            self.read(data)
        first["mana_waste"]["milli"] = 2
        dev["mana_waste"] = first.pop("mana_waste")
        with self.assertRaisesRegex(ValueError, "fit-only"):
            self.read(data)
