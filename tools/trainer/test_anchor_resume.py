"""B16: an anchored run (`--anchor-l2` with `--init`) resumes, toward the same init weights.

Uses the faked-dataset driver runs of `test_long_menus`.
"""
import contextlib
import io
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import torch

from training4 import rules_only
from test_long_menus import arguments, run
from test_training_execution4 import batch_fixture


class AnchoredResume(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(2)
        torch.manual_seed(77)

    def test_an_anchored_run_resumes_toward_its_init_weights(self):
        batch = batch_fixture(b=4, u=4)
        batch["is_new_traj"] = torch.ones(4, dtype=torch.bool)
        anchors = []

        class Recording(rules_only.ParameterAnchor):
            def __init__(self, *args, **kw):
                super().__init__(*args, **kw)
                anchors.append([start.clone() for _, start in self.pairs])

        with tempfile.TemporaryDirectory() as temporary, patch.object(rules_only, "ParameterAnchor", Recording):
            root = Path(temporary)
            run(arguments(root / "source"), batch)
            init = ["--init", str(root / "source"), "--anchor-l2", "0.5", "--loss-version", "5"]
            run(arguments(root / "anchored", *init), batch)
            first = torch.load(root / "anchored" / "last.pt", map_location="cpu", weights_only=False)
            self.assertEqual(first["anchor_l2"], 0.5)
            self.assertIn("anchor_init_sha256", first)
            source = torch.load(root / "source" / "net.pt", map_location="cpu", weights_only=False)["state_dict"]
            # The first update moved the weights; the resumed run must anchor to the init weights, not to them.
            self.assertFalse(all(torch.equal(first["state_dict"][k], v) for k, v in source.items()))
            resume = arguments(root / "anchored", *init) + ["--resume", str(root / "anchored" / "last.pt")]
            resume[resume.index("--max-steps") + 1] = "2"
            run(resume, batch)
            resumed = torch.load(root / "anchored" / "last.pt", map_location="cpu", weights_only=False)
            self.assertEqual(resumed["step_num"], 2)
            self.assertEqual(len(anchors), 2)

            self.assertEqual(len(anchors[0]), len(anchors[1]))
            for before, after in zip(*anchors):
                self.assertTrue(torch.equal(before, after), "the resumed anchor is the init weights")

    def test_a_resume_with_another_anchor_is_refused(self):
        batch = batch_fixture(b=4, u=4)
        batch["is_new_traj"] = torch.ones(4, dtype=torch.bool)
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            run(arguments(root / "source"), batch)
            run(arguments(root / "other", "--seed", "5"), batch)
            base = ["--init", str(root / "source"), "--anchor-l2", "0.5", "--loss-version", "5"]
            run(arguments(root / "anchored", *base), batch)
            last = str(root / "anchored" / "last.pt")

            def resume(*flags):
                argv = arguments(root / "anchored", *flags, "--resume", last)
                argv[argv.index("--max-steps") + 1] = "2"
                run(argv, batch)

            with self.assertRaisesRegex(ValueError, "Resume anchor differs"):
                resume("--init", str(root / "source"), "--anchor-l2", "0.25", "--loss-version", "5")
            with self.assertRaisesRegex(ValueError, "Resume anchor differs"):
                resume("--init", str(root / "other"), "--anchor-l2", "0.5", "--loss-version", "5")
            with self.assertRaisesRegex(ValueError, "Resume anchor differs"):
                resume("--loss-version", "5")
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                resume("--init", str(root / "source"), "--loss-version", "5")
            resume(*base)


if __name__ == "__main__":
    unittest.main()
