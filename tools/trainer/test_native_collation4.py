"""Native collation (`trajectory_cache4 collate` through `dataset4.collated_batches` with
`native_collation`): the batches of the Python path, bit for bit (keys and their order, dtypes,
shapes and bytes), on frames that exercise every rule of the encoder and the padding; the same
policy targets, target cache and driver run; refusals where the Python path reads frames the
service does not."""
import gzip
import io
import json
import os
import random
import struct
import tempfile
import unittest
import zlib
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import numpy as np
import torch

import dataset4 as D
import model4 as M
from model4.structure import structure_digest
from policy_training4.targets import prepare_policy_targets
from test_critic_prefit4 import small_net, write_collection
from test_policy_training4 import assert_state_equal
from test_structure4 import small_forest
from trajectory_store4 import BST4_MAGIC, pack_step_bst4
from value_calibration4.checkpoint import file_digest

ROOTS = {"a": 3, "b": 5}
CARDS = [10, 20, 30, M.UNKNOWN_CARD]
TOKENS = 5


def assert_same_batch(test, python, native):
    test.assertEqual(list(python), list(native))
    for name, left in python.items():
        right = native[name]
        test.assertEqual((left.dtype, tuple(left.shape)), (right.dtype, tuple(right.shape)), name)
        test.assertEqual(left.contiguous().numpy().tobytes(), right.contiguous().numpy().tobytes(), name)


def write_meta(root, shards, **extra):
    forest = dict(small_forest(), roots=ROOTS)
    meta = {"encoder_version": M.ENCODER_VERSION, "trajectory_version": M.TRAJECTORY_VERSION,
            "sampling_version": M.SAMPLING_VERSION, "cards": CARDS, "train_shards": shards, "val_shards": [],
            "structure_sha256": structure_digest(forest), **extra}
    (root / "card_structure.json").write_text(json.dumps(forest))
    (root / "meta.json").write_text(json.dumps(meta))
    generator = np.random.default_rng(5)
    for table, rows in (("card_dsl.bin", len(CARDS)), ("card_dsl_back.bin", len(CARDS)), ("token_dsl.bin", TOKENS)):
        generator.standard_normal((rows, M.CARD_DSL_WIDTH), dtype=np.float32).tofile(root / table)


def references(rng, count):
    return [[{"key": rng.choice("ab"), "role": rng.randint(1, 7)} for _ in range(rng.randrange(0, 4))]
            for _ in range(count)]


def floats(rng, *shape):
    if len(shape) == 1:
        return [rng.uniform(-2, 2) for _ in range(shape[0])]
    return [floats(rng, *shape[1:]) for _ in range(shape[0])]


def mask(rng, length):
    return [rng.randint(0, 1) for _ in range(length)]


def rich_step(rng, game, seat, cursor, last, won):
    """A frame with every kind of content: cards by front and back face, tokens inside and outside
    the table, rule columns of several widths, edges and pairs off the represented entities, empty
    and full menus, every head with masks shorter and longer than its menu, passive frames."""
    decision = last or rng.random() < .55
    head = rng.choice((0, 0, 0, 1, 2, 3)) if decision else rng.randrange(0, 4)
    entities = rng.randrange(0, 7)
    cands = rng.randrange(1, 9) if decision else rng.choice((0, 0, 1, 3))
    pairs = rng.randrange(0, 6)
    net = decision and rng.random() < .8
    menu = pairs if head == 2 else cands
    return {
        "game_id": game, "seat": seat, "step_cursor": cursor, "turn": cursor // 3,
        "pending_kind": rng.randrange(0, 12), "is_decision": decision, "is_terminal": last, "head": head,
        "loss_weight": rng.uniform(0, 1), "outcome": won,
        "aux": {"turns_remaining_norm": rng.uniform(0, 1), "my_final_life_norm": rng.uniform(-1, 1),
                "opp_min_final_life_norm": rng.uniform(-1, 1), "next_life_delta_norm": rng.uniform(-1, 1)},
        "provenance": {"source": "Net" if net else rng.choice(("House", "Forced")), "has_logprob": net,
                       "behavior_logprob": -rng.uniform(0, 3) if net else 0.0, "temperature": .7 if net else 0.0,
                       "thinking_steps": rng.choice((1, 2)) if net else 0},
        "state": {"entity_feat": floats(rng, entities, M.ENTITY_FEAT_WIDTH),
                  "entity_card_ids": [rng.choice(CARDS) for _ in range(entities)],
                  "entity_face_ids": [rng.choice((0, 1, 2)) for _ in range(entities)],
                  "entity_token_ids": [rng.randrange(0, TOKENS + 2) for _ in range(entities)],
                  "entity_rule_refs": references(rng, entities),
                  "seat_feat": floats(rng, 8, M.SEAT_FEAT_WIDTH), "global_feat": floats(rng, M.GLOBAL_FEAT_WIDTH),
                  "edges": [[rng.randrange(-2, M.RECURRENT_SLOTS + entities + 3),
                             rng.randrange(-2, M.RECURRENT_SLOTS + entities + 3), rng.randrange(0, 14)]
                            for _ in range(rng.randrange(0, 9))]},
        "cand_feat": floats(rng, cands, M.CAND_FEAT_WIDTH),
        "cand_entity_idx": [rng.randrange(-2, entities + 2) for _ in range(cands)],
        "cand_rel_seat_idx": [rng.randrange(-1, 4) for _ in range(cands)],
        "cand_card_id": [rng.choice(CARDS) for _ in range(cands)],
        "cand_face_id": [rng.choice((0, 1, 255, 255)) for _ in range(cands)],
        "cand_rule_refs": references(rng, cands),
        "pairs": [[rng.randrange(-1, entities + 2), rng.randrange(-1, entities + 2)] for _ in range(pairs)],
        "target": {"single_idx": rng.randrange(cands) if decision and head == 0 else rng.randrange(-2, 4),
                   "scalar_norm": rng.uniform(-1, 1),
                   "multi_mask": mask(rng, rng.randrange(0, menu + 3)),
                   "free_mask": mask(rng, rng.randrange(0, menu + 3))},
    }


def write_rich(root, seed=11):
    """Six games of two seats, histories of 1 to 13 frames, every frame `rich_step`."""
    (root / "train").mkdir(parents=True)
    write_meta(root, ["steps.jsonl.gz"])
    rng = random.Random(seed)
    with gzip.open(root / "train" / "steps.jsonl.gz", "wt") as stream:
        for game in range(6):
            for seat in range(2):
                length = rng.randrange(1, 14)
                for cursor in range(length):
                    stream.write(json.dumps(rich_step(rng, game, seat, cursor, cursor == length - 1,
                                                      float((game + seat) % 2))) + "\n")
    return root


def write_bs4s(path, frames):
    """A BS4S shard of packed BST4 frames: `(game, seat, cursor, decision, terminal, bytes)`."""
    payload, index = b"", b""
    for game, seat, cursor, decision, terminal, raw in frames:
        blob = zlib.compress(raw)
        index += struct.pack("<IIQQII", game, seat, cursor, len(payload), len(blob), int(decision) | int(terminal) << 1)
        payload += blob
    path.write_bytes(b"BS4S\x01\x00\x00\x00" + payload + index + struct.pack("<QQ", 8 + len(payload), len(frames))
                     + b"BS4S_END")


def write_explored(root):
    """Exploration records: decisions whose layer's answer was played carry ln μ in the reserved
    word, one without a behaviour probability carries none, every other frame μ = π."""
    (root / "train").mkdir(parents=True)
    write_meta(root, ["explored.bs4s"], behavior_mixture={"version": 1, "contract": "rule_proposal_mixture_v1"})
    rng = random.Random(3)
    frames = []
    for game in range(3):
        length = 2 + game * 3
        for cursor in range(length):
            last = cursor == length - 1
            step = rich_step(rng, game, 0, cursor, last, float(game % 2))
            raw = bytearray(pack_step_bst4(step, ROOTS))
            flags = struct.unpack_from("<I", raw, 24)[0]
            if step["is_decision"] and cursor % 3 == 0:
                # Explored, the rule's answer played: MIXTURE | RULE_DIFFERS | RULE_PLAYED, proposer 2.
                struct.pack_into("<I", raw, 24, flags | 8 | 32 | 64 | 2 << 8)
                struct.pack_into("<f", raw, 40, -rng.uniform(0, 2))
            elif step["is_decision"] and cursor % 3 == 1:
                # Explored, without a behaviour probability: MIXTURE | NO_PROBABILITY, no π.
                struct.pack_into("<I", raw, 24, (flags & ~4) | 8 | 1 << 16)
            frames.append((game, 0, cursor, step["is_decision"], last, bytes(raw)))
    write_bs4s(root / "train" / "explored.bs4s", frames)
    return root


class NativeCollation(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))

    def dataset(self, data, unroll, native):
        dataset = D.TrajectoryDataset4(data, unroll_len=unroll)
        self.addCleanup(dataset.store.close)
        dataset.native_collation = 2 if native else 0
        return dataset

    def assert_same_plans(self, data, unroll, plans, prepare=None):
        python, native = self.dataset(data, unroll, False), self.dataset(data, unroll, True)
        for dataset in (python, native):
            if prepare is not None:
                prepare(dataset)
        for batches in plans(python):
            expected = list(D.collated_batches(python, batches))
            # Not one batch of the native pass is the Python collation's.
            with patch.object(D, "collate_trajectories", side_effect=AssertionError("Python collation ran")):
                found = list(D.collated_batches(native, batches))
            self.assertEqual([indices for indices, _ in expected], [indices for indices, _ in found])
            for (_, left), (_, right) in zip(expected, found):
                assert_same_batch(self, left, right)
        return python, native

    def test_rich_frames_collate_bit_for_bit(self):
        data = write_rich(self.root / "rich")
        probe = self.dataset(data, 4, False)
        self.assertTrue(all(probe.store.read_raw(row)[:4] == BST4_MAGIC for row in range(len(probe.store.index))))

        def plans(dataset):
            segments = [segment for history in dataset.trajectories for segment in history]
            yield from (list(D.StatefulBatchSampler4(dataset, lanes, shuffle=False)) for lanes in (1, 2, 3, 5, 12))
            yield list(D.StatefulBatchSampler4(dataset, 4, shuffle=True, seed=3))
            # Exhausted lanes first and last; one segment twice.
            yield [[-1, segments[3], segments[1]], [segments[5], -1, segments[5]], [-1, -1, segments[0]]]
        for unroll in (1, 4, 16):
            self.assert_same_plans(data, unroll, plans)

    def test_exploration_records_collate_bit_for_bit(self):
        data = write_explored(self.root / "explored")

        def plans(dataset):
            yield from (list(D.StatefulBatchSampler4(dataset, lanes, shuffle=False)) for lanes in (1, 2, 3))
        python, _ = self.assert_same_plans(data, 3, plans)
        batch = D.collate_trajectories([python[index] for index in range(len(python))])
        self.assertTrue(bool(batch["has_behavior_mixture"].any()))
        self.assertTrue(bool((batch["behavior_mixture_logprob"] != batch["behavior_logprob"]).any()))

    def test_the_policy_targets_and_their_cache_are_the_same(self):
        net = small_net(814)
        data, _, _ = write_collection(self.root, net)
        results = []
        for native in (False, True):
            dataset = self.dataset(data, 3, native)
            with redirect_stdout(io.StringIO()):
                audit = prepare_policy_targets(net, dataset, torch.device("cpu"), batch_size=2, board_chunk=0,
                                               thinking_steps=2)
            self.addCleanup(dataset._policy_targets_directory.cleanup)
            results.append((audit, {name: np.array(array) for name, array in dataset.ppo_cache.items()}, dataset))
        (audit, cache, python), (native_audit, native_cache, native) = results
        self.assertEqual(audit, native_audit)
        for name in cache:
            np.testing.assert_array_equal(cache[name], native_cache[name], err_msg=name)
        # Batches with the target cache's rows, exhausted lanes among them.
        for lanes in (2, 4):
            batches = list(D.StatefulBatchSampler4(python, lanes, shuffle=False))
            self.assertTrue(any(-1 in batch for batch in batches))
            for (_, left), (_, right) in zip(D.collated_batches(python, batches), D.collated_batches(native, batches)):
                self.assertIn("advantages", left)
                assert_same_batch(self, left, right)

    def test_a_driver_run_with_native_collation_is_the_python_run(self):
        from recurrent_ppo4.driver import main
        net = small_net(814)
        data, source, admission = write_collection(self.root, net)

        def run(output, collation):
            args = ['train_rl4', '--init', str(source), '--rollout-data', str(data),
                    '--admission', str(admission), '--out', str(output), '--batch-size', '2', '--unroll', '3',
                    '--device', 'cpu', '--episode-batch', '3', '--audit-every', '2', '--max-steps', '3',
                    '--target-kl', '1', '--critic-prefit-steps', '3', '--critic-prefit-same-data',
                    '--loader-workers', '0', '--collation', collation, '--collation-threads', '2']
            with patch('sys.argv', args), redirect_stdout(io.StringIO()), \
                    patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                    patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
                main()
            return torch.load(output / 'net.pt', weights_only=False)

        python, native = run(self.root / 'python', 'python'), run(self.root / 'native', 'native')
        self.assertEqual(python['full_ppo_progress']['accepted'], 3)
        assert_state_equal(self, native['state_dict'], python['state_dict'])
        assert_state_equal(self, native['optimizer'], python['optimizer'])
        self.assertEqual(native['full_ppo_progress'], python['full_ppo_progress'])
        self.assertEqual(native['full_ppo_contract'], python['full_ppo_contract'])

    def test_frames_the_python_path_refuses_are_refused(self):
        rng = random.Random(1)
        (self.root / "outside" / "train").mkdir(parents=True)
        write_meta(self.root / "outside", ["steps.jsonl.gz"])
        step = rich_step(rng, 0, 0, 0, True, 1.0)
        step.update(head=0, is_decision=True)
        step["target"]["single_idx"] = len(step["cand_feat"])
        with gzip.open(self.root / "outside" / "train" / "steps.jsonl.gz", "wt") as stream:
            stream.write(json.dumps(step) + "\n")
        for native in (False, True):
            with self.assertRaisesRegex(ValueError, "outside the represented candidate set"):
                list(D.collated_batches(self.dataset(self.root / "outside", 2, native), [[0]]))

    def test_frames_it_does_not_read_are_refused_by_name(self):
        data = write_rich(self.root / "json")
        # A row the native packer cannot pack stays JSON in the cache.
        with gzip.open(data / "train" / "steps.jsonl.gz", "rt") as stream:
            rows = [json.loads(line) for line in stream]
        rows[0]["pairs"] = [[0, 0, 0]]
        with gzip.open(data / "train" / "steps.jsonl.gz", "wt") as stream:
            stream.writelines(json.dumps(row) + "\n" for row in rows)
        dataset = self.dataset(data, 4, True)
        self.assertNotEqual(dataset.store.read_raw(0)[:4], BST4_MAGIC)
        with self.assertRaisesRegex(ValueError, "BST4 frames only"):
            list(D.collated_batches(dataset, [[0]]))

        class Encoding(D.TrajectoryDataset4):
            def __getitem__(self, index):
                return super().__getitem__(index)
        own = Encoding(write_rich(self.root / "own"), unroll_len=4)
        self.addCleanup(own.store.close)
        own.native_collation = 2
        with self.assertRaisesRegex(ValueError, "encodes its own frames"):
            list(D.collated_batches(own, [[0]]))

    def test_a_service_killed_in_a_pass_stops_the_pass_by_name(self):
        import signal
        import subprocess
        import trajectory_store4.collation as C
        dataset = self.dataset(write_rich(self.root / "rich"), 2, True)
        services, start = [], C.CollationService.__init__

        def record(service, *args, **kwargs):
            start(service, *args, **kwargs)
            services.append(service)
        batches = list(D.StatefulBatchSampler4(dataset, 2, shuffle=False))
        self.assertGreater(len(batches), 3)
        with patch.object(C.CollationService, "__init__", record):
            passes = D.collated_batches(dataset, batches)
            next(passes)
            services[0].process.send_signal(signal.SIGKILL)
            with self.assertRaisesRegex(ValueError, "collate: killed by SIGKILL"):
                list(passes)
        self.assertFalse(os.path.exists(services[0].directory))
        # A full /dev/shm kills a service writing through a mapping with SIGBUS (Rust's runtime
        # survives a SIGBUS sent by another process, so a process that does not stands in).
        services[0].process = subprocess.Popen(["sleep", "60"], stdin=subprocess.PIPE, stderr=subprocess.PIPE)
        services[0].process.send_signal(signal.SIGBUS)
        error = services[0]._failure()
        services[0].process.stderr.close()
        self.assertEqual(str(error), f"{services[0].executable} collate: killed by SIGBUS: the file system of "
                                     f"{services[0].directory} ran out of space for a batch")

    def test_an_abandoned_pass_stops_its_service_and_removes_its_batches(self):
        import trajectory_store4.collation as C
        data = write_rich(self.root / "rich")
        dataset = self.dataset(data, 2, True)
        made = []

        def directory():
            made.append(tempfile.mkdtemp(dir=self.root))
            return made[-1]
        batches = list(D.StatefulBatchSampler4(dataset, 2, shuffle=False))
        with patch.object(C, "batch_directory", directory):
            passes = D.collated_batches(dataset, batches)
            _, first = next(passes)
            passes.close()
        self.assertFalse(os.path.exists(made[0]))
        # The mapped batch outlives its unlinked file.
        self.assertEqual(int(first["segment_index"][0]), batches[0][0])

    @unittest.skipUnless(os.environ.get("BAYLEE_NATIVE_COLLATION_SAMPLE"),
                         "set BAYLEE_NATIVE_COLLATION_SAMPLE to a converted collection to compare it")
    def test_a_converted_collection_collates_bit_for_bit(self):
        data = Path(os.environ["BAYLEE_NATIVE_COLLATION_SAMPLE"])
        encoder = json.loads((data / "meta.json").read_text())["encoder_version"]
        python = D.TrajectoryDataset4(data, unroll_len=32, encoder_version=encoder)
        native = D.TrajectoryDataset4(data, unroll_len=32, encoder_version=encoder)
        for dataset in (python, native):
            self.addCleanup(dataset.store.close)
        native.native_collation = 4
        for lanes in (1, 8, 32, 128):
            batches = list(D.StatefulBatchSampler4(python, lanes, shuffle=False))
            for (_, left), (_, right) in zip(D.collated_batches(python, batches), D.collated_batches(native, batches)):
                assert_same_batch(self, left, right)


if __name__ == "__main__":
    unittest.main()
