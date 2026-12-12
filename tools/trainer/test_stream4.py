"""`--stream-manifest`: start on the starter shard, stream the rest, one epoch in manifest order (training4.stream)."""
import contextlib
import gzip
import hashlib
import io
import json
import os
import shutil
import tarfile
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest.mock import patch

import torch
from torch.utils.data import DataLoader

import dataset4 as D4
import model4 as M
from training4 import driver, stream as S


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def game_lines(game, length, candidates=2):
    out = []
    for cursor in range(length):
        decision = cursor % 2 == 1 or cursor == length - 1
        last = cursor == length - 1
        out.append({"game_id": game, "seat": 0, "step_cursor": cursor, "is_decision": decision, "is_terminal": last,
                    "head": 0, "outcome": 1.0 if game % 2 else 0.0,
                    "state": {"entity_feat": [], "entity_card_ids": [], "entity_rule_refs": [], "edges": [],
                              "seat_feat": [[0.] * M.SEAT_FEAT_WIDTH] * 8, "global_feat": [0.] * M.GLOBAL_FEAT_WIDTH},
                    "cand_feat": [[0.1 * (game % 3 + k)] * M.CAND_FEAT_WIDTH for k in range(candidates)] if decision else [],
                    "cand_entity_idx": [-1] * (candidates if decision else 0),
                    "cand_rel_seat_idx": [-1] * (candidates if decision else 0),
                    "cand_rule_refs": [[] for _ in range(candidates if decision else 0)],
                    "pairs": [], "target": {"single_idx": (game + cursor) % candidates if decision else 0, "scalar_norm": 0.0}})
    return "".join(json.dumps(line) + "\n" for line in out).encode()


def tar_of(path, members):
    """`members`: archive name -> bytes."""
    with tarfile.open(path, "w") as tar:
        for name, data in sorted(members.items()):
            info = tarfile.TarInfo(name)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))


def entry(path, **extra):
    return {"file": Path(path).name, "size": Path(path).stat().st_size, "sha256": sha(path), **extra}


def make_stream(root, shards=((1, 2, 3), (4, 5), (6, 7, 8), (9, 10)), val=(11, 12), plan=False):
    """A stream directory as `cargo tools stream-pack` writes it (same names and manifest fields), games = `shards`' ids."""
    from test_structure4 import small_forest
    from model4.structure import structure_digest
    root = Path(root)
    root.mkdir(parents=True, exist_ok=True)
    forest = small_forest()
    meta = {"encoder_version": M.ENCODER_VERSION, "trajectory_version": M.TRAJECTORY_VERSION, "sampling_version": M.SAMPLING_VERSION,
            "cards": [M.UNKNOWN_CARD], "train_shards": [], "val_shards": [], "structure_sha256": structure_digest(forest)}
    import numpy as np
    common = {"meta.json": json.dumps(meta).encode(), "card_structure.json": json.dumps(forest).encode()}
    for table in ("card_dsl.bin", "card_dsl_back.bin", "token_dsl.bin"):
        common[table] = np.zeros((1, M.CARD_DSL_WIDTH), dtype=np.float32).tobytes()
    ids = [g for s in shards for g in s] + list(val)
    if plan:
        common["plan.json"] = json.dumps({"version": 1, "classes": ["a", "b"], "unknown_index": 2, "games": {
            str(g): {"pilots": [g % 2], "scale": 0.5 + 0.25 * (g % 3), "split": "val" if g in val else "train"} for g in ids}}).encode()
    tar_of(root / "common.tar", common)
    manifest = {"version": 1, "seed": 1, "common": entry(root / "common.tar"), "train": []}

    def pack(split, games, name):
        members = {}
        for g in games:
            members[f"{split}/game-{g:06d}.jsonl.gz"] = gzip.compress(game_lines(g, 3 + g % 4))
            members[f"ready/game-{g:06d}.json"] = json.dumps({"game_id": g, "split": split, "deal": {"format": "standard"}}).encode()
        tar_of(root / name, members)
        return entry(root / name, games=len(games), frames=sum(3 + g % 4 for g in games))

    for index, games in enumerate(shards):
        manifest["train"].append({**pack("train", games, f"train-{index:03d}.tar"), "index": index})
    manifest["val"] = pack("val", val, "val.tar")
    (root / "manifest.json").write_text(json.dumps(manifest))
    return manifest


def flags(out, stream, *extra):
    return ["train5", "--stream-manifest", str(stream), "--out", str(out), "--architecture", "v5", "--d-model", "16", "--layers", "1",
            "--heads", "4", "--d-ff", "32", "--batch-size", "2", "--unroll", "2", "--num-workers", "0", "--epochs", "1",
            "--validation-every", "100000", "--validation-batch-size", "2", "--lr", "1e-2", "--seed", "5", "--precision", "fp32",
            "--stream-poll", "0.05", *extra]


def run(out, stream, *extra):
    original = D4.TrajectoryDataset4
    opened = []

    def dataset(*args, **kwargs):
        result = original(*args, **kwargs)
        opened.append(result)
        return result

    printed = io.StringIO()
    with patch("sys.argv", flags(out, stream, *extra)), patch.object(D4, "TrajectoryDataset4", side_effect=dataset), \
            contextlib.redirect_stdout(printed):
        try:
            driver.main("v5")
        finally:
            for d in opened:
                d.store.close()
    return printed.getvalue()


def weights(out, name="last.pt"):
    return torch.load(Path(out) / name, weights_only=False)


def same_state(a, b):
    return all(torch.equal(a["state_dict"][k], b["state_dict"][k]) for k in a["state_dict"])


class StreamTests(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def stream(self, name="s", **kw):
        make_stream(self.tmp / name, **kw)
        return self.tmp / name

    def test_all_present_two_runs_are_identical_and_consume_every_shard_once(self):
        a, b = self.stream("a"), self.stream("b")
        log = run(self.tmp / "oa", a)
        run(self.tmp / "ob", b)
        la, lb = weights(self.tmp / "oa"), weights(self.tmp / "ob")
        self.assertTrue(same_state(la, lb))
        self.assertEqual(la["step_num"], lb["step_num"])
        self.assertGreater(la["step_num"], 4)
        self.assertEqual(la["epoch"], 2)
        self.assertIsNone(la["stream"])
        self.assertIn("[stream] 4 shards", log)
        self.assertNotIn("waiting for", log)

    def test_one_shard_equals_the_plain_path(self):
        ids = list(range(1, 9))
        stream = self.stream("one", shards=(tuple(ids),), val=(11, 12))
        run(self.tmp / "o1", stream)
        # The same games as one ordinary dataset.
        plain = self.tmp / "plain"
        with tarfile.open(stream / "common.tar") as t:
            t.extractall(plain)
        for split, tarname in (("train", "train-000.tar"), ("val", "val.tar")):
            with tarfile.open(stream / tarname) as t:
                t.extractall(plain)
        meta = json.loads((plain / "meta.json").read_text())
        meta["train_shards"] = sorted(p.name for p in (plain / "train").iterdir())
        meta["val_shards"] = sorted(p.name for p in (plain / "val").iterdir())
        (plain / "meta.json").write_text(json.dumps(meta))
        argv = flags(self.tmp / "op", stream)
        i = argv.index("--stream-manifest")
        argv[i:i + 2] = ["--data", str(plain)]
        with patch("sys.argv", argv), contextlib.redirect_stdout(io.StringIO()):
            driver.main("v5")
        self.assertTrue(same_state(weights(self.tmp / "o1"), weights(self.tmp / "op")))

    def test_many_shards_see_the_same_data_as_the_plain_path(self):
        stream = self.stream("many")
        seen = []
        shards = S.Shards(stream, torch.device("cpu"), poll=0.01)
        shards.release = lambda k: None  # keep the unpacked shards for the count below
        opener = S.Opener(shards.work, M.ENCODER_VERSION, 2, M.MAX_ENTITIES, None)
        sampler = S.StreamSampler(shards, opener, 2, 5)
        total = 0
        for batch in sampler:
            seen += [(i >> 32, i & S.PAD) for i in batch if (i & S.PAD) != S.PAD]
        for k in range(4):
            ds = opener(k)
            total += len(ds)
            ds.store.close()
        self.assertEqual(len(seen), total)
        self.assertEqual(len(set(seen)), total, "every segment exactly once")
        self.assertEqual([k for k, _ in seen], sorted(k for k, _ in seen), "shards in manifest order")

    def test_delayed_shards_wait_with_keepalive_and_change_nothing(self):
        ready = self.stream("ready")
        run(self.tmp / "or", ready)
        slow = self.tmp / "slow"
        full = self.stream("full")
        slow.mkdir()
        for name in ("manifest.json", "common.tar", "val.tar", "train-000.tar"):
            shutil.copy(full / name, slow / name)

        def deliver():
            for k in (1, 2, 3):
                time.sleep(0.8)
                shutil.copy(full / f"train-{k:03d}.tar", slow / f".train-{k:03d}.tar.part")
                os.replace(slow / f".train-{k:03d}.tar.part", slow / f"train-{k:03d}.tar")

        thread = threading.Thread(target=deliver)
        thread.start()
        log = run(self.tmp / "os", slow)
        thread.join()
        self.assertIn("[stream] waiting for train-001.tar", log)
        self.assertIn("train-003.tar arrived after", log)
        self.assertTrue(same_state(weights(self.tmp / "or"), weights(self.tmp / "os")), "arrival time must not change the result")

    def test_a_shard_that_never_comes_fails(self):
        stream = self.stream("gone")
        (stream / "train-002.tar").unlink()
        with self.assertRaisesRegex(S.StreamError, "did not arrive"):
            run(self.tmp / "o", stream, "--stream-wait-timeout", "0.3")

    def test_a_corrupt_shard_fails_loudly(self):
        stream = self.stream("bad")
        data = bytearray((stream / "train-002.tar").read_bytes())
        data[len(data) // 2] ^= 0xFF
        (stream / "train-002.tar").write_bytes(bytes(data))
        with self.assertRaisesRegex(S.StreamError, "sha256"):
            run(self.tmp / "o", stream)

    def test_a_truncated_shard_fails_loudly(self):
        stream = self.stream("short")
        data = (stream / "train-001.tar").read_bytes()
        (stream / "train-001.tar").write_bytes(data[:-512])
        with self.assertRaisesRegex(S.StreamError, "bytes"):
            run(self.tmp / "o", stream)

    def test_a_wrong_manifest_version_fails(self):
        stream = self.stream("v")
        manifest = json.loads((stream / "manifest.json").read_text())
        manifest["version"] = 9
        (stream / "manifest.json").write_text(json.dumps(manifest))
        with self.assertRaises(S.StreamError):
            run(self.tmp / "o", stream)

    def test_resume_in_the_middle_of_a_shard_continues_exactly(self):
        stream = self.stream("r")
        run(self.tmp / "full", stream)
        total = weights(self.tmp / "full")["step_num"]
        for cut in (2, total // 2, total - 1):
            out = self.tmp / f"cut{cut}"
            run(out, stream, "--max-steps", str(cut), "--checkpoint-every", "1")
            saved = weights(out)
            self.assertEqual(saved["step_num"], cut)
            self.assertIsNotNone(saved["stream"])
            self.assertEqual(saved["stream"]["manifest"], sha(stream / "manifest.json"))
            run(out, stream, "--resume", str(out / "last.pt"))
            self.assertEqual(weights(out)["step_num"], total, cut)
            self.assertTrue(same_state(weights(out), weights(self.tmp / "full")), f"resume after {cut} steps differs")

    def test_resume_on_a_fresh_runtime_needs_only_the_later_shards(self):
        stream = self.stream("fresh")
        out = self.tmp / "o"
        run(out, stream, "--max-steps", "9", "--checkpoint-every", "1")
        position = weights(out)["stream"]
        self.assertGreaterEqual(position["shard"], 2)
        for k in range(1, position["shard"]):
            (stream / f"train-{k:03d}.tar").unlink()  # shards already consumed are not needed again (the starter is: structure, estimate)
        shutil.rmtree(stream / ".work")
        run(out, stream, "--resume", str(out / "last.pt"))
        self.assertIsNone(weights(out)["stream"])

    def test_the_plan_of_the_pack_attaches_to_every_shard(self):
        import model5 as V5
        from test_structure4 import small_forest
        stream = self.stream("plan", plan=True)
        forest = small_forest()
        old = V5.PlayerNet5(V5.Config5(d_model=16, n_heads=4, n_layers=1, d_ff=32, relational_revision=2))
        old.attach_structure(forest)
        source = self.tmp / "source.pt"
        torch.save(dict(model_version=5, encoder_version=7, architecture=V5.architecture_for_config(old.cfg), config=old.cfg.to_dict(),
                        structure=forest, state_dict=old.state_dict(), trajectory_version=2, sampling_version=2), source)
        run(self.tmp / "o", stream, "--pilot-plan", "stream", "--pilot-lr", "1e-3", "--init", str(source))
        saved = weights(self.tmp / "o")
        self.assertEqual(saved["config"]["pilot_classes"], ["a", "b"])
        self.assertGreater(saved["step_num"], 4)

    def test_workers_open_the_shards_themselves(self):
        stream = self.stream("w")
        shards = S.Shards(stream, torch.device("cpu"), poll=0.01)
        opener = S.Opener(shards.work, M.ENCODER_VERSION, 2, M.MAX_ENTITIES, None)
        first = opener(0) if shards.train_dir(0) else None
        dataset = S.StreamDataset(opener, shards.fingerprint, first.structure, len(first))
        first.store.close()
        sampler = S.StreamSampler(shards, opener, 2, 5)
        seen = 0
        loader = DataLoader(dataset, batch_sampler=sampler, collate_fn=D4.collate_trajectories, num_workers=2)
        for batch in loader:
            self.assertTrue(torch.isfinite(batch["entity_feat"]).all())
            seen += int((batch["segment_index"] >= 0).sum())
        self.assertGreater(seen, 8)

    def test_options_that_need_the_whole_set_are_refused(self):
        stream = self.stream("o")
        with patch("sys.argv", flags(self.tmp / "o", stream, "--max-shards", "1")), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit):
                driver.main("v5")
        with patch("sys.argv", flags(self.tmp / "o", stream)[:-2] + ["--epochs", "2"]), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit):
                driver.main("v5")


class FetcherTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.src = self.tmp / "drive"
        self.manifest = make_stream(self.src)
        self.logs = []

    def fetcher(self, rclone):
        import stream_fetch
        return stream_fetch.Fetcher(str(self.src), self.tmp / "local", retries=2, use_rclone=rclone, log=self.logs.append)

    def test_start_then_rest_deliver_verified_files_in_order_without_partials(self):
        for rclone in (False, True):
            if rclone and not shutil.which("rclone"):
                continue
            shutil.rmtree(self.tmp / "local", ignore_errors=True)
            f = self.fetcher(rclone)
            f.start()
            names = sorted(p.name for p in (self.tmp / "local").iterdir() if not p.name.startswith("."))
            self.assertEqual(names, ["common.tar", "fetch-status.json", "manifest.json", "train-000.tar", "val.tar"])
            f.rest()
            self.assertTrue((self.tmp / "local/train-003.tar").exists())
            self.assertFalse([p for p in (self.tmp / "local").iterdir() if p.name.endswith(".part")])
            self.assertEqual(sha(self.tmp / "local/train-002.tar"), self.manifest["train"][2]["sha256"])
            self.assertTrue(json.loads((self.tmp / "local/fetch-status.json").read_text())["done"])

    def test_a_corrupt_source_is_never_put_in_place(self):
        data = bytearray((self.src / "train-001.tar").read_bytes())
        data[100] ^= 1
        (self.src / "train-001.tar").write_bytes(bytes(data))
        f = self.fetcher(False)
        f.start()
        with self.assertRaises(OSError):
            f.rest()
        self.assertFalse((self.tmp / "local/train-001.tar").exists())
        self.assertFalse((self.tmp / "local/.train-001.tar.part").exists())
        self.assertTrue(any("sha256 mismatch" in line for line in self.logs))

    def test_a_shard_not_yet_uploaded_is_waited_for_and_then_fetched(self):
        import stream_fetch
        late = self.src / "train-002.tar"
        held = self.tmp / "held.tar"
        late.rename(held)
        polls = []

        def sleep(seconds):
            polls.append(seconds)
            if len(polls) == 3:
                held.rename(late)

        f = self.fetcher(False)
        f.poll_secs = 60
        f.start()
        with patch.object(stream_fetch.time, "sleep", sleep):
            f.fetch("train-002.tar", self.manifest["train"][2]["size"], self.manifest["train"][2]["sha256"])
        self.assertEqual(polls, [60, 60, 60])
        self.assertTrue((self.tmp / "local/train-002.tar").exists())

    def test_waiting_for_an_upload_gives_up_after_the_limit(self):
        import stream_fetch
        f = self.fetcher(False)
        f.wait_secs, f.poll_secs = 0, 0
        with patch.object(stream_fetch.time, "sleep", lambda _: None), self.assertRaises(OSError):
            f.fetch("train-009.tar", 1, None)

    def test_files_already_there_are_not_fetched_again(self):
        f = self.fetcher(False)
        f.start()
        self.assertEqual(f.fetch("train-000.tar"), 0.0)


if __name__ == "__main__":
    unittest.main()
