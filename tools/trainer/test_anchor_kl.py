"""`--anchor-kl` (training4.anchor), the value/auxiliary weights and the fit's `--precision`.

Unit tests of the anchored set and its KL on synthetic outputs; driver runs on CPU with a tiny net and a faked
dataset (the helpers of `test_long_menus`, whose optimizer is replaced by a recorder that keeps the step's loss
and every gradient).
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

import dataset4 as D4
from training4 import anchor, driver, long_menus, validation_device
from test_long_menus import LIMIT, arguments, menu_fixture, run

HOUSE, FORCED, EXTERNAL = 1, 2, 4


def synthetic(b=8, u=3, c=5, p=3, seed=5):
    """Outputs of a student and of r1 and the batch they are read against: every lane one source, one head."""
    g = torch.Generator().manual_seed(seed)
    rnd = lambda *shape: torch.randn(*shape, generator=g)
    head = torch.arange(b)[:, None].expand(b, u) % 4
    batch = dict(step_valid=torch.ones(b, u, dtype=torch.bool), is_decision=torch.ones(b, u, dtype=torch.bool), head=head,
                 loss_weight=torch.zeros(b, u), source_kind=torch.tensor([0, 3, 1, 2, 4, 0, 3, 1])[:b, None].expand(b, u).clone(),
                 cand_mask=torch.ones(b, u, c, dtype=torch.bool), pair_mask=torch.ones(b, u, p, dtype=torch.bool),
                 cand_free_mask=torch.ones(b, u, c), pair_free_mask=torch.ones(b, u, p))
    batch["cand_mask"][:, :, 3:] = False
    plans = [SimpleNamespace(heads=(True,) * 4) for _ in range(u)]

    def outputs(scale):
        return [(None, rnd(b, c) * scale, rnd(b, p) * scale, torch.rand(b, generator=g), rnd(b))
                for _ in range(u)]
    student = [tuple(None if x is None else x.clone().requires_grad_() for x in frame) for frame in outputs(1.)]
    return student, outputs(1.), batch, plans


class AnchoredSet(unittest.TestCase):
    def test_only_the_net_seats_unweighted_genuine_decisions_are_anchored(self):
        student, ref, batch, plans = synthetic()
        batch["loss_weight"][5] = 1.            # lane 5: a net decision with a positive policy weight
        sums, counts, stats = anchor.anchor_terms(student, ref, batch, plans)
        total = anchor.anchor_value(sums, counts)
        total.backward()
        # Lanes 0 (net, single), 1 (search, subset), 6 (search, pair), 3 (forced, scalar -> never) ...
        taken = {0, 1, 6}
        for t, frame in enumerate(student):
            for tensor in frame[1:]:
                if tensor.grad is None:
                    continue
                rows = {int(i) for i in tensor.grad.reshape(tensor.shape[0], -1).abs().sum(-1).nonzero()}
                self.assertLessEqual(rows, taken, (t, rows))
        # By hand: the single row of lane 0 is KL(softmax(ref) || softmax(student)) over its 3 options.
        manual = 0.
        for frame, rframe in zip(student, ref):
            s, r = frame[1][0, :3].detach(), rframe[1][0, :3]
            manual += float((F.softmax(r, -1) * (F.log_softmax(r, -1) - F.log_softmax(s, -1))).sum())
        self.assertAlmostEqual(float(sums[0]), manual, places=5)
        self.assertEqual(float(counts[0]), 3.)     # lane 0 only: lane 4 is external
        # Seen and left out by source: lane 2 (House pair) and lane 4 (External single); the Forced lane is
        # a scalar one, whose rows are not counted as skipped.
        self.assertEqual(stats[-3:].tolist(), [3., 0., 3.])

    def test_house_forced_and_external_frames_contribute_neither_value_nor_gradient(self):
        student, ref, batch, plans = synthetic()
        batch["source_kind"][:] = HOUSE
        sums, counts, stats = anchor.anchor_terms(student, ref, batch, plans)
        self.assertEqual(float(sums.sum()), 0.)
        self.assertEqual(float(counts.sum()), 0.)
        self.assertGreater(float(stats[8]), 0, "House decisions are seen and skipped")
        anchor.anchor_value(sums, counts).backward()
        for frame in student:
            for tensor in frame[1:4]:
                self.assertTrue(tensor.grad is None or not bool(tensor.grad.any()))
        for code in (FORCED, EXTERNAL):
            batch["source_kind"][:] = code
            self.assertEqual(float(anchor.anchor_terms(student, ref, batch, plans)[1].sum()), 0.)

    def test_a_positive_weight_or_one_option_takes_a_decision_out(self):
        student, ref, batch, plans = synthetic()
        batch["source_kind"][:] = 0
        batch["head"][:] = 0
        everyone = anchor.anchor_terms(student, ref, batch, plans)[1]
        self.assertEqual(float(everyone[0]), 8. * 3)
        batch["loss_weight"][:4] = 2.
        self.assertEqual(float(anchor.anchor_terms(student, ref, batch, plans)[1][0]), 4. * 3)
        batch["cand_mask"][4:, :, 1:] = False        # a single legal option is no choice
        self.assertEqual(float(anchor.anchor_terms(student, ref, batch, plans)[1][0]), 0.)

    def test_a_student_equal_to_r1_has_no_kl_and_no_gradient(self):
        student, _, batch, plans = synthetic()
        ref = [tuple(None if x is None else x.detach().clone() for x in frame) for frame in student]
        sums, counts, _ = anchor.anchor_terms(student, ref, batch, plans)
        self.assertAlmostEqual(float(anchor.anchor_value(sums, counts).detach()), 0., places=7)
        self.assertGreater(float(counts.sum()), 0)

    def test_the_kl_is_the_distillation_losss(self):
        from training4 import distill
        torch.manual_seed(3)
        s, r = torch.randn(6, 5), torch.randn(6, 5)
        mask = torch.rand(6, 5) > .3
        mask[:, 0] = True
        log_s, log_r = distill.log_policies(s, r, mask)
        expect = torch.where(mask, log_r.exp() * (log_r - log_s), 0.).sum(-1)
        self.assertTrue(torch.equal(distill.categorical_kl(log_s, log_r, mask), expect))


def with_sources(batch, sources):
    batch["source_kind"] = torch.as_tensor(sources, dtype=torch.long)[:, None].expand_as(batch["head"]).clone()
    batch["loss_weight"][:] = 0.
    return batch


class DriverAnchor(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(2)
        torch.manual_seed(31)
        # Whole and split steps are compared in fp32 on the CPU: bf16 autocast rounds them apart (the same
        # reason `test_long_menus` fails on a GPU host).
        self.enterContext(patch.object(torch.cuda, "is_available", return_value=False))

    def go(self, batch, *extra, record=True, name="run", root=None):
        out = {} if record else None
        with contextlib.ExitStack() as stack:
            temporary = Path(root or stack.enter_context(tempfile.TemporaryDirectory()))
            log = io.StringIO()
            with patch("sys.stdout", log) if False else contextlib.nullcontext():
                run(arguments(temporary / name, *extra), batch, out)
        return out

    def source(self, root):
        """A saved net to be --init: a short plain run."""
        run(arguments(root / "source"), menu_fixture(long_lanes=()))
        return str(root / "source")

    def test_at_step_one_the_student_is_r1_and_the_anchor_is_zero_then_grows(self):
        batch = with_sources(menu_fixture(long_lanes=()), [0, 3, 0, 0])
        with tempfile.TemporaryDirectory() as temporary:
            init = self.source(Path(temporary))
            captured = []
            real = anchor.AnchorReference.loss

            def spy(self, *a, **k):
                value = real(self, *a, **k)
                captured.append(float(value))
                return value
            with patch.object(anchor.AnchorReference, "loss", spy):
                for extra in ([], ["--board-chunk", "2", "--decision-chunk", "2"]):
                    captured.clear()
                    record = {}
                    run(arguments(Path(temporary) / ("a" + "".join(extra)), "--init", init, "--anchor-kl", "1.0",
                                  "--loss-version", "5", *extra), batch, record)
                    self.assertEqual(len(captured), 1)
                    self.assertAlmostEqual(captured[0], 0., places=6, msg=str(extra))

    def test_the_anchor_adds_its_kl_and_only_at_anchored_rows(self):
        """Loss with the anchor = loss without + W * KL; with the student off r1, house lanes get no gradient."""
        batch = with_sources(menu_fixture(long_lanes=()), [1, 1, 1, 1])
        with tempfile.TemporaryDirectory() as temporary:
            init = self.source(Path(temporary))
            plain, anchored = {}, {}
            common = ["--init", init, "--loss-version", "5", "--value-weight", "0", "--auxiliary-weight", "0"]
            run(arguments(Path(temporary) / "p", *common), batch, plain)
            run(arguments(Path(temporary) / "q", *common, "--anchor-kl", "3.0"), batch, anchored)
            self.assertEqual(plain["loss"], anchored["loss"], "every decision is a house one: nothing is anchored")
            for name, grad in plain["grads"].items():
                self.assertTrue(torch.equal(grad, anchored["grads"][name]), name)

    def test_a_split_step_with_the_anchor_is_the_whole_step_with_it(self):
        """r1 is moved off the student so the KL is not zero; the split step then has the whole step's anchor
        value and (within the rounding of split steps, `test_long_menus`) its gradients."""
        sources = [0, 3, 0, 3]
        original = anchor.AnchorReference.__init__

        def moved(self, *args, **kw):
            original(self, *args, **kw)
            generator = torch.Generator().manual_seed(9)
            with torch.no_grad():
                for parameter in self.net.parameters():
                    parameter.add_(.05 * torch.randn(parameter.shape, generator=generator).to(parameter.device))

        values = []
        real = anchor.AnchorReference.loss

        def spy(self, *a, **k):
            value = real(self, *a, **k)
            values.append(float(value.detach()))
            return value
        with tempfile.TemporaryDirectory() as temporary, patch.object(anchor.AnchorReference, "__init__", moved), \
                patch.object(anchor.AnchorReference, "loss", spy):
            init = self.source(Path(temporary))
            for extra in ([], ["--board-chunk", "2", "--decision-chunk", "2"], ["--freeze-value-head"]):
                for long_lane in (0, 1, (1, 3)):
                    batch = with_sources(menu_fixture(long_lane), sources)
                    records = {}
                    for name, limit in (("whole", "0"), ("split", str(LIMIT))):
                        records[name] = {}
                        values.clear()
                        with patch.object(driver, "split_step", wraps=driver.split_step) as spy_split:
                            run(arguments(Path(temporary) / f"{name}{long_lane}{''.join(extra)}", "--init", init,
                                          "--anchor-kl", "2.0", "--loss-version", "5", "--long-menu-candidates", limit,
                                          *extra), batch, records[name])
                        self.assertEqual(spy_split.call_count, int(name == "split"), (extra, long_lane, "split ran"))
                        records[name]["anchor"] = values[-1]
                    with self.subTest(extra=extra, long_lane=long_lane):
                        whole, split = records["whole"], records["split"]
                        self.assertGreater(whole["anchor"], 1e-4, "the reference is off the student")
                        self.assertAlmostEqual(whole["anchor"], split["anchor"], places=5)
                        self.assertAlmostEqual(whole["loss"], split["loss"], places=3)
                        self.assertEqual(whole["grads"].keys(), split["grads"].keys())
                        for name, grad in whole["grads"].items():
                            torch.testing.assert_close(split["grads"][name], grad, atol=2e-4, rtol=5e-3, msg=name)

    def test_the_anchor_is_no_blocker_and_frozen_value_heads_are_none(self):
        self.assertEqual(long_menus.blockers(distillation=False, windows=False, passive_window=False, think_loss=False,
                                             reference_execution=False), [])
        # --freeze-value-head alone no longer counts as "frozen weights" (driver passes the other frozen ones).
        batch = with_sources(menu_fixture(1), [0, 0, 0, 0])
        with tempfile.TemporaryDirectory() as temporary:
            with patch.object(driver, "split_step", wraps=driver.split_step) as spy:
                run(arguments(Path(temporary) / "x", "--freeze-value-head", "--long-menu-candidates", str(LIMIT)),
                    batch, {})
            self.assertEqual(spy.call_count, 1)
            with patch.object(driver, "split_step", wraps=driver.split_step) as spy:
                run(arguments(Path(temporary) / "y", "--init", self.source(Path(temporary)), "--train-policy-head-only",
                              "--long-menu-candidates", str(LIMIT)), batch, {})
            self.assertEqual(spy.call_count, 0, "another frozen weight still stops the split")

    def test_the_reference_stream_resets_per_lane_and_is_saved_with_the_checkpoint(self):
        batch = with_sources(menu_fixture(long_lanes=()), [0, 3, 0, 0])
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            init = self.source(root)
            run(arguments(root / "a", "--init", init, "--anchor-kl", "1.0"), batch)
            saved = torch.load(root / "a" / "last.pt", map_location="cpu", weights_only=False)
            self.assertEqual(saved["anchor_kl"], 1.0)
            self.assertEqual(tuple(saved["anchor_kl_h"].shape), tuple(saved["h"].shape))
            self.assertNotIn("precision", saved)
            self.assertNotIn("loss_weights", saved)

    def test_the_options_bind_into_the_resume_identity_both_ways(self):
        batch = with_sources(menu_fixture(long_lanes=()), [0, 3, 0, 0])
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            init = self.source(root)
            base = ["--init", init, "--anchor-kl", "1.0", "--loss-version", "5", "--precision", "fp32", "--freeze-value-head",
                    "--value-weight", "0", "--auxiliary-weight", "0"]
            run(arguments(root / "r", *base), batch)
            last = str(root / "r" / "last.pt")
            saved = torch.load(last, map_location="cpu", weights_only=False)
            self.assertEqual((saved["precision"], saved["loss_weights"]), ("fp32", dict(value=0., auxiliary=0.)))

            def resume(*flags):
                argv = arguments(root / "r", *flags, "--resume", last)
                argv[argv.index("--max-steps") + 1] = "2"
                run(argv, batch)
            resume(*base)
            for changed in (["--anchor-kl", "0.5"], ["--precision", "bf16"], ["--value-weight", "0.5"],
                            ["--auxiliary-weight", "0.25"]):
                flags = base + changed
                with self.subTest(changed=changed), self.assertRaisesRegex(ValueError, "Resume"):
                    resume(*flags)
            for dropped in ("--anchor-kl", "--precision"):
                flags = list(base)
                at = flags.index(dropped)
                del flags[at:at + 2]
                with self.subTest(dropped=dropped), contextlib.redirect_stderr(io.StringIO()):
                    with self.assertRaises((ValueError, SystemExit)):
                        resume(*flags)

    def test_an_old_checkpoint_without_the_new_fields_resumes_as_bf16_without_anchor(self):
        batch = with_sources(menu_fixture(long_lanes=()), [0, 3, 0, 0])
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            run(arguments(root / "o"), batch)
            last = root / "o" / "last.pt"
            saved = torch.load(last, map_location="cpu", weights_only=False)
            for key in ("anchor_kl", "precision", "loss_weights"):
                self.assertNotIn(key, saved)
            argv = arguments(root / "o", "--resume", str(last))
            argv[argv.index("--max-steps") + 1] = "2"
            run(argv, batch)
            argv = arguments(root / "o", "--precision", "fp32", "--resume", str(last))
            argv[argv.index("--max-steps") + 1] = "3"
            with self.assertRaisesRegex(ValueError, "Resume precision differs"):
                run(argv, batch)

    def test_options_need_their_company(self):
        def refused(*flags):
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                run(arguments("/tmp/never", *flags), menu_fixture(long_lanes=()))
        refused("--anchor-kl", "1.0")                                       # needs --init
        refused("--value-weight", "0")                                      # needs loss 5
        refused("--auxiliary-weight", "-1", "--loss-version", "5")
        refused("--detach-value-input")                                     # loss 4 cannot enable it (native)


class Isolation(unittest.TestCase):
    """With the value and auxiliary terms off nothing but the policy reaches the trunk and the policy heads."""

    def setUp(self):
        torch.set_num_threads(2)
        torch.manual_seed(31)
        self.enterContext(patch.object(torch.cuda, "is_available", return_value=False))

    def grads(self, batch, *extra):
        with tempfile.TemporaryDirectory() as temporary:
            record = {}
            # Outcome weighting scales the policy loss by the outcome (the policy's own use of it): off, so that the
            # outcome target reaches the loss through the value term alone.
            run(arguments(Path(temporary) / "x", "--loss-version", "5", "--outcome-weighting-off", *extra), batch, record)
            return record["grads"]

    def perturbed(self):
        batch = with_sources(menu_fixture(long_lanes=()), [0, 0, 0, 0])
        batch["loss_weight"][:] = 1.
        other = copy.deepcopy(batch)
        other["outcome"] = (other["outcome"] + .37) % 1.
        other["aux_target"] = other["aux_target"] + 1.3
        return batch, other

    def assert_same(self, a, b, allowed=()):
        self.assertEqual(sorted(a), sorted(b))
        for name in a:
            if not name.startswith(allowed):
                self.assertTrue(torch.equal(a[name], b[name]), name)

    def test_with_both_readouts_cut_the_value_and_auxiliary_targets_move_no_gradient(self):
        batch, other = self.perturbed()
        flags = ["--freeze-value-head", "--detach-value-input", "--detach-aux-input"]
        first, second = self.grads(batch, *flags), self.grads(other, *flags)
        self.assert_same(first, second)
        self.assertFalse([n for n in first if n.startswith(("seat_value_head.", "aux_head."))], "frozen: no gradient")
        self.assertTrue(any(n.startswith("trunk_layers.") for n in first), "the policy still trains the trunk")

    def test_with_both_weights_at_zero_the_same_and_the_readouts_get_no_gradient(self):
        batch, other = self.perturbed()
        flags = ["--value-weight", "0", "--auxiliary-weight", "0"]
        first, second = self.grads(batch, *flags), self.grads(other, *flags)
        self.assert_same(first, second)
        self.assertFalse([n for n in first if n.startswith(("seat_value_head.", "aux_head."))])
        full = self.grads(batch)
        self.assertTrue(any(n.startswith("seat_value_head.") for n in full), "by default the value head trains")

    def test_freeze_and_detach_the_value_alone_leave_the_auxiliary_leak_into_the_trunk(self):
        """--freeze-value-head freezes aux_head's weights, not the gradient through it: the auxiliary term needs
        --detach-aux-input or weight 0 as well."""
        batch, other = self.perturbed()
        flags = ["--freeze-value-head", "--detach-value-input"]
        first, second = self.grads(batch, *flags), self.grads(other, *flags)
        moved = [n for n in first if n in second and not torch.equal(first[n], second[n])]
        self.assertTrue(moved and all(not n.startswith(("seat_value_head.", "aux_head.")) for n in moved), moved)
        # ... and closing it with the weight alone is enough.
        closed = ["--freeze-value-head", "--detach-value-input", "--auxiliary-weight", "0"]
        self.assert_same(self.grads(batch, *closed), self.grads(other, *closed))

    def test_the_value_target_moves_the_trunk_by_default(self):
        batch, other = self.perturbed()
        first, second = self.grads(batch), self.grads(other)
        self.assertTrue(any(not torch.equal(first[n], second[n]) for n in first if n.startswith("trunk_layers.")))


def fixed_batches():
    batch = menu_fixture(long_lanes=(1, 3))
    lanes = [{key: value[i].numpy() for key, value in batch.items()} for i in range(batch["step_valid"].shape[0])]
    return D4.collate_trajectories(lanes), D4.collate_trajectories(lanes, LIMIT), lanes


class FixedLoader:
    def __init__(self, *batches):
        self.batches = batches
        self.dataset = SimpleNamespace(unroll_len=4)

    def __len__(self):
        return len(self.batches)

    def __iter__(self):
        return iter(self.batches)


class ValidationNarrow(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(2)
        torch.manual_seed(31)

    def test_expanded_batches_are_the_unlimited_collations_entry_for_entry(self):
        whole, compact, _ = fixed_batches()
        self.assertIn("long_lane", compact)
        loader = long_menus.Expanded(FixedLoader(compact))
        self.assertEqual((len(loader), loader.dataset.unroll_len), (1, 4))
        (expanded,) = list(loader)
        self.assertEqual(sorted(expanded), sorted(whole))
        for key in whole:
            self.assertTrue(torch.equal(expanded[key], whole[key]), key)

    def test_validation_metrics_are_bit_identical_through_the_narrow_collation(self):
        import model5
        whole, compact, _ = fixed_batches()
        net = model5.PlayerNet5(model5.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64))
        device = torch.device("cpu")
        for chunk in (1, 2):
            net.decision_chunk = chunk
            board = 2 if chunk > 1 else 1
            direct = validation_device.evaluate_device(net, FixedLoader(whole), device, 2, board_chunk=board)
            narrow = validation_device.evaluate_device(net, long_menus.Expanded(FixedLoader(compact)), device, 2,
                                                       board_chunk=board)
            self.assertEqual(direct, narrow, chunk)


@unittest.skipUnless(torch.cuda.is_available(), "autocast is a CUDA matter here")
class Precision(unittest.TestCase):
    def test_fp32_turns_autocast_off_in_validation_and_bf16_keeps_it(self):
        import model5
        net = model5.PlayerNet5(model5.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64)).cuda()
        whole, _, _ = fixed_batches()
        seen = []
        net.register_forward_hook(lambda module, inputs, output: seen.append(torch.is_autocast_enabled()))
        loader = FixedLoader(whole)
        for flag, expected in ((False, False), (True, True), (None, True)):
            seen.clear()
            validation_device.evaluate_device(net, loader, torch.device("cuda"), 2, use_bf16=flag)
            self.assertTrue(seen and set(seen) == {expected}, (flag, set(seen)))


if __name__ == "__main__":
    unittest.main()
