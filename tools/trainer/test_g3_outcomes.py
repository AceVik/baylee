"""G3 learns from completed paired continuations, with a frozen reference at equal depth."""
import copy
import io
import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import numpy as np
import torch

import model5 as M
from attach_thinking5 import attach_g3
from model4.structure import structure_digest
from test_distill_advantage import advantage_batch, sidecar_rows, split, write_sidecar
from test_g3 import source
from training4 import cli, coarse, distill, distill_probe as probes, driver


def pairs():
    rows = sidecar_rows()
    rows["worlds"], rows["terminal"] = 4, 8
    rows["half_even"] = rows["half_odd"] = rows["mean"]
    return rows


class G3Outcomes(unittest.TestCase):
    def setUp(self):
        torch.manual_seed(187)
        torch.set_num_threads(1)

    def test_pairwise_cannot_mix_independently_split_data_or_imitation_targets(self):
        argv = ["train5", "--init", "source", "--data", "data", "--out", "out", "--encoder-version", "11",
                "--thinking-revision", "3", "--train-thinking-only", "--decision-chunk", "2",
                "--distill-bundle", "--distill-advantage", "pairwise", "--checkpoint-selection", "distill_advantage"]
        for extra in (["--think-supervision"], ["--validation-data", "other"]):
            with self.subTest(extra=extra), patch("sys.argv", argv + extra), patch("sys.stderr", new=io.StringIO()) as err:
                with self.assertRaises(SystemExit):
                    cli.parse_args("v5")
                self.assertIn(extra[0], err.getvalue().split("error:")[-1])

    def test_require_matched_terminal_outcomes(self):
        entry = dict(selection=probes.G3_SELECTION, index_sha256="checked")
        rows = pairs()
        answers = SimpleNamespace(keys=probes.Probes(rows).keys, index=rows)
        probes.Probes(rows, entry).check_g3(entry, answers)
        for field, value in (("terminal", 7), ("stops", 1), ("house_answers", 1), ("half_odd", 0.),
                             ("half_even", -.2), ("se", .04), ("se", np.nan), ("worlds", 32772)):
            changed = rows.copy()
            changed[field][0] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                probes.Probes(changed, entry).check_g3(entry, answers)
        for header, metadata, recorded in (({}, entry, answers), (entry, {}, answers), (entry, entry, None),
                                            (entry, entry, SimpleNamespace(keys=answers.keys[:1]))):
            with self.assertRaises(ValueError):
                probes.Probes(rows, header).check_g3(metadata, recorded)

    def test_pairwise_training_cycles_both_networks_and_only_changes_the_block(self):
        ready = attach_g3(source(), width=32, candidates=4)
        # A nonzero correction makes a K0 reference observably different from the source.
        ready["state_dict"]["deliberation.correction.weight"].normal_(std=.02)
        data = ready["structure"]
        batch = advantage_batch()
        batch["probe_worlds"][0, 2:] = 0
        batch["probe_n_idx"][0, 2:] = -1
        for key, width in (("entity_feat", M.ENTITY_FEAT_WIDTH11), ("cand_feat", M.CAND_FEAT_WIDTH11)):
            batch[key] = torch.nn.functional.pad(batch[key], (0, width - batch[key].shape[-1]))
        rows = pairs()

        class Dataset:
            def __init__(self, *args, split, **kwargs):
                self.structure = SimpleNamespace(data=data, digest=structure_digest(data))
                self.fingerprint, self.data_dir = split, root
                self.meta = {"bundle_distillation": {"contract": distill.CONTRACT, "probe": entry}}
                self.store, self.trajectories, self.segments = ds.store, ds.trajectories, ds.segments

            def __len__(self):
                return 1

        class Sampler:
            VERSION = driver.D4.StatefulBatchSampler4.VERSION

            def __init__(self, *args, **kw):
                self.epoch = self.start_batch = 0

            def __len__(self):
                return 4

        ds = split(rows, [(7, 0, 3), (7, 1, 3)])
        budgets = {True: [], False: []}
        original = M.Deliberation.forward

        def observe(block, *args, **kwargs):
            sequence = budgets[block.correction.weight.requires_grad]
            if not sequence or sequence[-1] != block.steps_override:
                sequence.append(block.steps_override)
            return original(block, *args, **kwargs)

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            torch.save(ready, root / "net.pt")
            directory = root / "bundle-distill"
            directory.mkdir()
            entry = write_sidecar(directory, rows, selection=probes.G3_SELECTION)
            entry["selection"] = probes.G3_SELECTION
            recorded = np.zeros(2, dtype=coarse.INDEX)
            for name in ("game", "cursor", "seat", "n_idx", "r_idx"):
                recorded[name] = rows[name]
            recorded["n_cand"], recorded["offset"] = 4, (0, 4)
            recorded.tofile(directory / "coarse-classes.index.bin")
            np.zeros(8, np.uint8).tofile(directory / "coarse-classes.classes.bin")
            (directory / "coarse-classes.json").write_text(json.dumps(dict(rule=coarse.RULE, rows=2)))
            args = ["train5", "--data", "fake", "--d-model", "32", "--layers", "1", "--heads", "4",
                    "--d-ff", "64", "--batch-size", "1", "--unroll", "6", "--board-chunk", "2",
                    "--decision-chunk", "2", "--max-steps", "4", "--epochs", "1", "--loss-version", "5",
                    "--loss-normalization", "unroll_per_head", "--outcome-weighting-off", "--encoder-version", "11",
                    "--thinking-revision", "3", "--deliberation-width", "32", "--deliberation-candidates", "4",
                    "--train-thinking-only", "--init", str(root), "--out", str(root / "out"), "--distill-bundle",
                    "--distill-advantage", "pairwise", "--checkpoint-selection", "distill_advantage"]
            with patch("sys.argv", args), patch.object(driver.D4, "TrajectoryDataset4", Dataset), \
                    patch.object(driver.D4, "StatefulBatchSampler4", Sampler), \
                    patch.object(driver, "DataLoader", return_value=[copy.deepcopy(batch)]), \
                    patch.object(driver, "prefetch_batches", return_value=[(copy.deepcopy(batch), None) for _ in range(4)]), \
                    patch.object(M.Deliberation, "forward", observe):
                driver.main("v5")
            after = torch.load(root / "out" / "last.pt", map_location="cpu", weights_only=False)
            self.assertEqual(after["optimizer_updates"], 4)
            self.assertEqual(after["thinking"]["targets"], probes.G3_SELECTION)
            self.assertEqual(budgets[True], [*M.G3_DEPTHS, 3])
            self.assertEqual(budgets[False], budgets[True])
            changed = {k for k, v in ready["state_dict"].items() if not torch.equal(v, after["state_dict"][k])}
            self.assertIn("deliberation.correction.weight", changed)
            self.assertTrue(all(k.startswith("deliberation.") for k in changed))
