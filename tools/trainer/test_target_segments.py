"""`--target-segments-only`, `--max-train-games` and the diagnostic's `--max-games` (training4.target_segments).

The driver runs on CPU with a tiny net and a faked dataset (the helpers of `test_long_menus` and
`test_anchor_kl`), over a list of batches that stand for one pass: lanes continue from batch to batch, only
two batches carry a weighted frame.
"""
import contextlib
import copy
import io
import json
import re
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import MagicMock, patch

import numpy as np
import torch

import dataset4 as D4
import diagnose_policy4
from training4 import driver, target_segments
from test_anchor_kl import with_sources
from test_long_menus import METRICS, arguments, fake_dataset, menu_fixture

BATCHES = 7
TARGET_BATCHES = (2, 5)
LANES = 4
#: The run's own flags that matter here (fp32, anchored, value and auxiliary readouts cut).
FIT = ["--loss-version", "5", "--outcome-weighting-off", "--value-weight", "0", "--auxiliary-weight", "0",
       "--freeze-value-head", "--detach-value-input", "--detach-aux-input", "--precision", "fp32", "--lr", "1e-2",
       "--anchor-l2", "1e-3", "--anchor-kl", "1.0", "--epochs", "1"]


def pass_batches(count=BATCHES, targets=TARGET_BATCHES):
    """One pass: lanes continue across batches (state matters), inputs differ per batch, a weighted decision
    only in lane 0 of the `targets` batches; the net seat answered every frame."""
    gen = torch.Generator().manual_seed(7)
    batches = []
    for k in range(count):
        batch = with_sources(menu_fixture(long_lanes=()), [0] * LANES)
        batch["head"][:] = 0
        batch["single_idx"][:] = 0
        batch["is_new_traj"] = torch.full((LANES,), k == 0)
        batch["entity_feat"] = batch["entity_feat"] + torch.randn(batch["entity_feat"].shape, generator=gen)
        batch["segment_index"] = torch.arange(LANES) + LANES * k
        if k in targets:
            batch["loss_weight"][0, 2] = 1.
        batches.append(batch)
    return batches


def run(argv, batches, source=None):
    """`driver.main` on the faked dataset over `batches`; returns (stdout, the training dataset, the sampler)."""
    Dataset, Sampler = fake_dataset()
    seen = {}

    class Data(Dataset):
        def __init__(self, *args, split, **kw):
            super().__init__(*args, split=split, **kw)
            if split == "train":
                seen["train"] = self
                if source is not None:
                    self.trajectories, self.segments, self.store = ([list(t) for t in source.trajectories],
                                                                    source.segments, source.store)

    class Samples(Sampler):
        def __init__(self, *args, **kw):
            super().__init__(*args, **kw)
            seen.setdefault("samplers", []).append(self)

        def plan(self):
            return {}

    def stream(loader, device, depth):
        start = max(s.start_batch for s in seen["samplers"])  # the validation sampler stays at 0
        return iter([(copy.deepcopy(b), None) for b in batches[start:]])

    log = io.StringIO()
    with contextlib.ExitStack() as stack:
        for item in (patch("sys.argv", argv), patch.object(driver.D4, "TrajectoryDataset4", Data),
                     patch.object(driver.D4, "StatefulBatchSampler4", Samples),
                     patch.object(target_segments, "TargetSegmentSampler", Samples),
                     patch.object(driver, "DataLoader", return_value=[]),
                     patch.object(driver, "prefetch_batches", side_effect=stream),
                     patch.object(driver, "evaluate_device", return_value=METRICS),
                     patch.object(driver.torch, "set_num_threads"), patch.object(torch.cuda, "is_available", return_value=False),
                     contextlib.redirect_stdout(log)):
            stack.enter_context(item)
        driver.main("v5")
    return log.getvalue(), seen.get("train"), seen["samplers"]


def saved(out):
    return torch.load(Path(out) / "last.pt", map_location="cpu", weights_only=False)


class TargetSegmentRun(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(2)
        torch.manual_seed(31)

    def init(self, root):
        run(arguments(root / "source", "--epochs", "1"), [menu_fixture(long_lanes=())])
        return str(root / "source")

    def fit(self, root, name, *extra):
        argv = arguments(root / name, "--init", str(root / "source"), *FIT, "--max-steps", "100", *extra)
        return argv, run(argv, pass_batches())

    def test_a_pass_trains_as_full_games_would_with_the_updates_of_passive_steps_zeroed(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            self.init(root)
            # Reference: every batch is an ordinary training step, but a step without a target takes no update.
            weighted = iter(k in TARGET_BATCHES for k in range(BATCHES))
            real = driver.update_parameters

            def zeroed(*args, **kw):
                return real(*args, **kw) if next(weighted) else False
            with patch.object(driver, "update_parameters", side_effect=zeroed):
                self.fit(root, "reference")
            with patch.object(driver, "update_parameters", wraps=real) as spy:
                text, _, _ = self.fit(root, "target", "--target-segments-only")[1]
            reference, target = saved(root / "reference"), saved(root / "target")
            self.assertEqual(spy.call_count, len(TARGET_BATCHES), "the optimizer is only reached by gradient steps")
            self.assertEqual((reference["optimizer_updates"], target["optimizer_updates"]), (2, 2))
            self.assertEqual((reference["step_num"], target["step_num"]), (BATCHES, len(TARGET_BATCHES)))
            source = torch.load(root / "source" / "net.pt", map_location="cpu", weights_only=False)["state_dict"]
            moved = 0
            for name, value in target["state_dict"].items():
                torch.testing.assert_close(value, reference["state_dict"][name], rtol=1e-5, atol=1e-6, msg=name)
                moved += int(not torch.equal(value, source[name]))
            self.assertGreater(moved, 0, "the pass moved the net")
            line = re.search(r"\[target-segments\] epoch=1 step=2 (\{.*\})", text)
            counts = json.loads(line.group(1))
            self.assertEqual(counts, dict(gradient_steps=2, target_segments=2, anchor_only_segments=2 * (LANES - 1),
                                          passive_segments=(BATCHES - 2) * LANES, passive_batches=BATCHES - 2))

    def test_the_carried_memory_of_passive_steps_is_the_full_games(self):
        """A state the gradient step enters with is the one an ordinary step chain leaves: here with the
        optimizer cut, every batch's entering memory (net and anchor reference) compared across both runs."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            self.init(root)
            entering = {"full": [], "passive": []}
            real = driver.update_parameters

            def spy_step(loss, *args, **kw):
                return False
            from training4 import anchor
            original = anchor.AnchorReference.frames

            def watch(kind):
                def frames(self, host, *a, **k):
                    entering[kind].append(None if self.hidden is None else self.hidden.clone())
                    return original(self, host, *a, **k)
                return frames
            for kind, extra in (("full", []), ("passive", ["--target-segments-only"])):
                with patch.object(anchor.AnchorReference, "frames", watch(kind)), \
                        patch.object(driver, "update_parameters", side_effect=spy_step):
                    self.fit(root, kind, *extra)
            self.assertEqual(len(entering["full"]), BATCHES)
            self.assertEqual(len(entering["passive"]), BATCHES, "passive steps advance the reference's stream too")
            for full, passive in zip(entering["full"], entering["passive"]):
                if full is None:
                    self.assertIsNone(passive)
                else:
                    torch.testing.assert_close(passive, full, rtol=0, atol=0)

    def test_max_steps_and_checkpoints_count_gradient_steps_and_resume_continues_the_pass(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            self.init(root)
            self.fit(root, "whole", "--target-segments-only")
            argv, (text, _, _) = self.fit(root, "split", "--target-segments-only", "--max-steps", "1")
            half = saved(root / "split")
            self.assertEqual((half["step_num"], half["next_batch"], half["epoch"]), (1, TARGET_BATCHES[0] + 1, 1),
                             "one gradient step, after two passive batches")
            argv = arguments(root / "split", "--init", str(root / "source"), *FIT, "--max-steps", "100",
                             "--target-segments-only", "--resume", str(root / "split" / "last.pt"))
            run(argv, pass_batches())
            whole, split = saved(root / "whole"), saved(root / "split")
            self.assertEqual((split["step_num"], split["optimizer_updates"]), (2, 2))
            for name, value in whole["state_dict"].items():
                torch.testing.assert_close(split["state_dict"][name], value, rtol=1e-5, atol=1e-6, msg=name)

    def test_the_option_binds_into_the_resume_identity_both_ways(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            self.init(root)
            self.fit(root, "a", "--target-segments-only", "--max-steps", "1")
            def resume(name, *flags):
                return arguments(root / name, "--init", str(root / "source"), *FIT, "--max-steps", "2", *flags,
                                 "--resume", str(root / name / "last.pt"))
            with self.assertRaisesRegex(ValueError, "target_segments_only"):
                run(resume("a"), pass_batches())
            self.fit(root, "b", "--max-steps", "1")
            with self.assertRaisesRegex(ValueError, "target_segments_only"):
                run(resume("b", "--target-segments-only"), pass_batches())

    def test_unsupported_combinations_refuse_at_start_up(self):
        for flags in (["--dropout", "0.1"], ["--thinking-curriculum"], ["--passive-grad-window", "4"],
                      ["--window-burn-in", "2"]):
            err = io.StringIO()
            with self.assertRaises(SystemExit, msg=str(flags)), contextlib.redirect_stderr(err):
                run(arguments("/tmp/never", "--target-segments-only", *flags), pass_batches())
            if flags[0] in ("--dropout", "--thinking-curriculum"):
                self.assertIn("--target-segments-only is not combined with", err.getvalue())

    def test_a_long_menu_batch_step_is_passive_through_its_parts_too(self):
        """The passive pass reads long-menu lanes apart as a training step would; the memory is the whole one."""
        batch = menu_fixture(long_lanes=2)
        from training4 import long_menus
        import model4 as M
        net = M.PlayerNet4(M.Config4(d_model=32, n_heads=4, n_layers=1, d_ff=64)).eval()
        options = dict(device=torch.device("cpu"), bf16=False, board_chunk=1, decision_chunk=1, prune_heads=False,
                       depth_schedule=driver.DepthSchedule(), step_num=0)
        hidden = torch.zeros(4, M.RECURRENT_SLOTS, 32)
        whole = target_segments.passive_memory(net, M, batch, hidden, None, anchor=None, **options)
        parts = long_menus.lane_parts(batch, 8, 1)
        self.assertIsNotNone(parts)
        split = target_segments.passive_memory(net, M, batch, hidden, parts, anchor=None, **options)
        self.assertFalse(whole.requires_grad or split.requires_grad)
        torch.testing.assert_close(split, whole, rtol=1e-5, atol=1e-5)
        self.assertTrue(whole.abs().sum() > 0)


class Selection(unittest.TestCase):
    def games(self, seats=2, games=5, segments=3):
        """Trajectories in the dataset's order (game, seat); the store's game ids are not 0..n."""
        segment_rows, trajectories, ids = [], [], []
        for game in range(games):
            for seat in range(seats):
                trajectory = []
                for _ in range(segments + game % 2):
                    trajectory.append(len(segment_rows))
                    segment_rows.append(np.array([len(segment_rows)]))
                    ids.append(100 + 7 * game)
                trajectories.append(trajectory)
        index = np.zeros(len(segment_rows), dtype=[("game", "<u4"), ("flags", "<u4")])
        index["game"] = ids
        return SimpleNamespace(segments=segment_rows, trajectories=trajectories, store=SimpleNamespace(index=index,
                               close=lambda: None), structure=SimpleNamespace(digest="d"), fingerprint="f")

    def test_limit_games_keeps_the_first_games_with_both_seats(self):
        data = self.games()
        self.assertEqual(D4.limit_games(data, 2), 2)
        self.assertEqual(len(data.trajectories), 4)
        self.assertEqual({int(data.store.index["game"][data.segments[t[0]][0]]) for t in data.trajectories}, {100, 107})
        data = self.games()
        self.assertEqual(D4.limit_games(data, 0), 5)
        self.assertEqual(len(data.trajectories), 10)
        data = self.games()
        self.assertEqual(D4.limit_games(data, 99), 5, "more than there are keeps all")

    def test_trainer_and_diagnostic_read_the_same_games(self):
        source = self.games()
        _, trained, _ = run(arguments(Path(tempfile.mkdtemp()) / "t", "--max-train-games", "3", "--epochs", "1"),
                            pass_batches(1), source=source)
        self.assertEqual(len(trained.trajectories), 6)

        class Stop(Exception):
            pass
        diagnostic = self.games()
        with tempfile.TemporaryDirectory() as temporary:
            checkpoint = Path(temporary) / "net.pt"
            checkpoint.write_bytes(b"x")
            net = MagicMock()
            net.rules.digest = "d"
            with patch.object(diagnose_policy4, "DiagnosticDataset", return_value=diagnostic), \
                    patch.object(diagnose_policy4, "load_export_checkpoint", return_value=({"encoder_version": 11}, net, None)), \
                    patch.object(diagnose_policy4, "Provenance", side_effect=Stop), \
                    patch("sys.argv", ["diagnose", "--model", str(checkpoint), "--data", temporary, "--out",
                                       str(Path(temporary) / "r.json"), "--device", "cpu", "--max-games", "3"]):
                with self.assertRaises(Stop):
                    diagnose_policy4.main()
        self.assertEqual(diagnostic.trajectories, trained.trajectories)
        self.assertEqual(len(diagnostic.trajectories), 6)

    def test_the_diagnostic_records_the_limit_in_its_header(self):
        source = Path(diagnose_policy4.__file__).read_text()
        self.assertIn("max_games=args.max_games,games_read=games_read", source)


class SamplerPlan(unittest.TestCase):
    def dataset(self):
        data = Selection().games(games=6, segments=4)
        data.store.index["flags"][:] = 1
        return data

    def test_targets_are_read_from_the_headers_of_decision_frames(self):
        data = self.dataset()
        weights = {row: 0. for row in range(len(data.segments))}
        weights[1] = weights[5] = 0.5
        data.store.index["flags"][5] = 0  # not a decision
        data.store.read_header = lambda row: (0,) * 13 + (weights[row],)
        found = target_segments.row_targets(data)
        self.assertEqual(np.flatnonzero(found).tolist(), [1])

    def test_a_game_is_cut_after_its_last_target_and_a_game_without_one_is_dropped(self):
        data = self.dataset()
        targets = np.zeros(len(data.segments), dtype=bool)
        first, second = data.trajectories[0], data.trajectories[2]
        targets[[first[1], first[2], second[0]]] = True
        sampler = target_segments.TargetSegmentSampler(data, batch_size=2, seed=3, targets=targets)
        self.assertEqual(sampler.cut[0], first[:3])
        self.assertEqual(sampler.cut[2], second[:1])
        self.assertTrue(all(not cut for i, cut in enumerate(sampler.cut) if i not in (0, 2)))
        plan = sampler.plan()
        self.assertEqual((plan["trajectories"], plan["segments"], plan["target_segments"]), (2, 4, 3))
        kept = {s for batch in sampler._build_batches(advance_epoch=False) for s in batch if s >= 0}
        self.assertEqual(kept, {*first[:3], *second[:1]})
        # each lane walks its games' segments in order; the last segment of every game is a target one
        for epoch in (0, 1):
            sampler.epoch = epoch
            batches = list(iter(sampler))
            lane_streams = [[b[lane] for b in batches if b[lane] >= 0] for lane in range(2)]
            self.assertEqual(sorted(s for lane in lane_streams for s in lane), sorted([*first[:3], *second[:1]]))
        sampler.epoch = 0
        again = target_segments.TargetSegmentSampler(data, batch_size=2, seed=3, targets=targets)
        self.assertEqual(list(iter(sampler)), list(iter(again)), "deterministic under the seed")

    def test_the_default_sampler_is_unchanged(self):
        data = self.dataset()
        from sampler4 import StatefulBatchSampler4
        batches = StatefulBatchSampler4(data, 2, seed=5)._build_batches(advance_epoch=False)
        self.assertEqual(sorted(s for b in batches for s in b if s >= 0), sorted(s for t in data.trajectories for s in t))

    def test_lane_counts(self):
        batch = pass_batches(3)[2]
        batch["segment_index"][3] = -1
        self.assertEqual(target_segments.lane_counts(batch), (1, 2))
        batch["loss_weight"][:] = 0.
        self.assertEqual(target_segments.lane_counts(batch), (0, 3))
        batch["loss_weight"][1, 2] = 1.
        batch["is_decision"][1, 2] = False
        self.assertEqual(target_segments.lane_counts(batch)[0], 0, "a weight on a non-decision frame is no target")


if __name__ == "__main__":
    unittest.main()
