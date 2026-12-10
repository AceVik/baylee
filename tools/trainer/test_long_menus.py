"""B15: a step reads its long-menu lanes apart (`training4.long_menus`).

The real driver runs on CPU with a tiny net and a faked dataset (as `test_loss_driver_integration`).
Its optimizer is replaced by a recorder that backpropagates the step's loss and keeps the loss and
every gradient, so split and whole steps compare on gradients (an Adam step moves every weight by
the learning rate whatever the gradient, which would hide a wrong one).
"""
import contextlib
import copy
import io
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import torch
import torch.nn.functional as F

import model4 as M
from model4.structure import structure_digest
from training4 import driver, long_menus
from test_training_execution4 import batch_fixture

LONG = 12
LIMIT = 8


def menu_fixture(long_lanes=1, b=4, u=4):
    """`batch_fixture` with a menu of 12 candidates in the frames of `long_lanes` (a lane or lanes) and 7
    or fewer elsewhere."""
    batch = batch_fixture(b=b, u=u)
    batch["is_new_traj"] = torch.ones(b, dtype=torch.bool)
    for long_lane in [long_lanes] if isinstance(long_lanes, int) else long_lanes:
        add_long_menu(batch, long_lane)
    return batch


def add_long_menu(batch, long_lane):
    u = batch["step_valid"].shape[1]
    width = 7  # the fixture's own menus
    if batch["cand_mask"].shape[2] < LONG:
        for key in [key for key, value in batch.items() if key.startswith("cand_") and value.ndim >= 3]:
            batch[key] = F.pad(batch[key], (0, 0) * (batch[key].ndim - 3) + (0, LONG - width))
    for t in range(1, u):
        batch["cand_mask"][long_lane, t, :LONG] = True
        batch["cand_free_mask"][long_lane, t, :LONG] = 1.
        batch["cand_feat"][long_lane, t, width:LONG] = torch.randn(LONG - width, batch["cand_feat"].shape[-1])
    batch["head"][long_lane] = 1
    batch["cand_target_mask"][long_lane, :, 3] = 1.


def fake_dataset():
    forest = M.PlayerNet4(M.Config4(d_model=32, n_heads=4, n_layers=1, d_ff=64)).rules.data

    class Dataset:
        def __init__(self, *args, split, **kw):
            self.structure = SimpleNamespace(data=forest, digest=structure_digest(forest))
            self.fingerprint = split

        def __len__(self):
            return 1

    class Sampler:
        VERSION = driver.D4.StatefulBatchSampler4.VERSION

        def __init__(self, *args, **kw):
            self.epoch = 0
            self.start_batch = 0

    return Dataset, Sampler


METRICS = dict(val_pol_loss=1., val_mse=1., val_aux_mse=1., val_top1_acc=0.)


def run(argv, batch, record=None):
    """`driver.main` on the faked dataset; `record` (a dict) gets the loss and gradients of the step."""
    Dataset, Sampler = fake_dataset()

    def recorder(loss, net, *args, after_backward=None, **kw):
        loss.backward()
        if after_backward is not None:
            after_backward()
        record["loss"] = float(loss.detach())
        record["grads"] = {name: p.grad.detach().clone() for name, p in net.named_parameters() if p.grad is not None}
        return False

    patches = [patch("sys.argv", argv), patch.object(driver.D4, "TrajectoryDataset4", Dataset),
               patch.object(driver.D4, "StatefulBatchSampler4", Sampler), patch.object(driver, "DataLoader", return_value=[]),
               patch.object(driver, "prefetch_batches", return_value=[(copy.deepcopy(batch), None)]),
               patch.object(driver, "evaluate_device", return_value=METRICS), patch.object(driver.torch, "set_num_threads"),
               contextlib.redirect_stdout(io.StringIO())]
    if record is not None:
        patches.append(patch.object(driver, "update_parameters", side_effect=recorder))
    with contextlib.ExitStack() as stack:
        for item in patches:
            stack.enter_context(item)
        driver.main("v5")


def arguments(out, *extra):
    return ["train5", "--data", "fake", "--out", str(out), "--d-model", "32", "--layers", "1", "--heads", "4",
            "--d-ff", "64", "--batch-size", "4", "--unroll", "4", "--max-steps", "1", "--epochs", "1", *extra]


class LongMenuLanes(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(2)
        torch.manual_seed(31)

    def test_the_lanes_with_a_long_menu_make_their_own_parts(self):
        batch = menu_fixture(long_lanes=2)
        self.assertEqual(long_menus.lane_parts(batch, LIMIT, 2), ([0, 1, 3], [[2]]))
        self.assertIsNone(long_menus.lane_parts(batch, 0, 2), "0 switches it off")
        self.assertIsNone(long_menus.lane_parts(batch, LONG, 2), "a menu at the limit is not long")
        batch = menu_fixture(long_lanes=(0, 1, 2, 3))
        self.assertIsNone(long_menus.lane_parts(batch, LIMIT, 4), "all lanes long and few: nothing to separate")
        self.assertEqual(long_menus.lane_parts(batch, LIMIT, 2), ([], [[0, 1], [2, 3]]))
        self.assertEqual(long_menus.lane_parts(batch, LIMIT, 1), ([], [[0], [1], [2], [3]]))
        part = long_menus.take_lanes(menu_fixture(long_lanes=2), [0, 3])
        self.assertEqual(part["cand_mask"].shape[:3], (2, 4, 7), "the others' padding is trimmed away")

    def split_and_whole(self, extra, long_lane):
        batch = menu_fixture(long_lane)
        with tempfile.TemporaryDirectory() as temporary:
            records = {}
            for name, limit in (("whole", "0"), ("split", str(LIMIT))):
                records[name] = {}
                with patch.object(driver, "split_step", wraps=driver.split_step) as spy:
                    run(arguments(Path(temporary) / name, "--long-menu-candidates", limit, *extra), batch, records[name])
                self.assertEqual(spy.call_count, int(name == "split"))
        return records["whole"], records["split"]

    def test_a_split_step_has_the_loss_and_gradients_of_the_whole_step(self):
        for extra in ([], ["--loss-version", "5"], ["--loss-version", "5", "--loss-normalization", "unroll_per_head"],
                      ["--board-chunk", "2", "--decision-chunk", "2"],
                      ["--board-chunk", "2", "--decision-chunk", "2", "--loss-version", "5"],
                      ["--prune-unused-policy-heads"]):
            for long_lane in (0, 1, 3, (1, 3), (0, 1, 2, 3)):
                with self.subTest(extra=extra, long_lane=long_lane):
                    whole, split = self.split_and_whole(extra, long_lane)
                    self.assertAlmostEqual(whole["loss"], split["loss"], places=5)
                    self.assertEqual(whole["grads"].keys(), split["grads"].keys())
                    for name, grad in whole["grads"].items():
                        torch.testing.assert_close(split["grads"][name], grad, atol=2e-6, rtol=2e-4, msg=name)

    def test_a_step_without_a_long_menu_is_unchanged_bit_for_bit(self):
        batch = menu_fixture(long_lanes=1)
        batch["cand_mask"][1, :, LIMIT:] = False
        with tempfile.TemporaryDirectory() as temporary:
            records = []
            for limit in ("0", str(LIMIT)):
                records.append({})
                with patch.object(driver, "split_step") as spy:
                    run(arguments(Path(temporary) / limit, "--long-menu-candidates", limit), batch, records[-1])
                spy.assert_not_called()
            self.assertEqual(records[0]["loss"], records[1]["loss"])
            for name, grad in records[0]["grads"].items():
                self.assertTrue(torch.equal(grad, records[1]["grads"][name]), name)

    def test_a_batch_collated_with_the_menu_limit_trains_as_the_whole_one_bit_for_bit(self):
        """B17: the loader hands over long lanes apart; the loop splits the step or puts the batch back together."""
        fixture = menu_fixture(long_lanes=(1, 3))
        lanes = [{key: value[i].numpy() for key, value in fixture.items()} for i in range(4)]
        whole = driver.D4.collate_trajectories(lanes)
        compact = driver.D4.collate_trajectories(lanes, LIMIT)
        self.assertEqual(compact["long_lane"].tolist(), [1, 3])
        with tempfile.TemporaryDirectory() as temporary:
            records = {}
            for name, batch, limit in (("whole", whole, "0"), ("whole split", whole, str(LIMIT)),
                                       ("split", compact, str(LIMIT)), ("rejoined", compact, "0")):
                records[name] = {}
                run(arguments(Path(temporary) / name.replace(" ", "-"), "--long-menu-candidates", limit), batch, records[name])
        # Fed apart, a step is the step of the whole batch, bit for bit: split like it, or not split at all.
        for name, same in (("split", "whole split"), ("rejoined", "whole")):
            with self.subTest(name):
                self.assertEqual(records[name]["loss"], records[same]["loss"])
                for key, grad in records[same]["grads"].items():
                    self.assertTrue(torch.equal(records[name]["grads"][key], grad), key)

    def test_a_run_that_cannot_split_says_so_and_runs_whole(self):
        blockers = long_menus.blockers(distillation=True, windows=False, passive_window=False, think_loss=False,
                                       reference_execution=True)
        self.assertEqual(blockers, ["distillation reference", "reference execution"])
        self.assertEqual(long_menus.blockers(distillation=False, windows=False, passive_window=False,
                                             think_loss=False, reference_execution=False), [])
        self.assertEqual(long_menus.blockers(distillation=False, windows=False, passive_window=False, think_loss=False,
                                             reference_execution=False, dropout=True, frozen_weights=True),
                         ["dropout", "frozen weights"])


if __name__ == "__main__":
    unittest.main()
