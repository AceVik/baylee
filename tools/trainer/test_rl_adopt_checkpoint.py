"""rl_adopt_checkpoint: an old checkpoint (no dataset_identity) is adopted into a reconverted collection of the same
content and resumes bit for bit; anything else is refused."""
import copy
import json
import os
import shutil
import types
import unittest
from unittest.mock import patch

import torch

import rl_adopt_checkpoint as A
import test_rl_resilience as R
from recurrent_ppo4 import episodes as E
from recurrent_ppo4 import preempt

PASSING = dict(done=True, advantage_source_of_g1b='final', rows_identical_by_id=True,
               actor_mask=dict(exact_equal_fraction=1.0), returns=dict(exact_equal_fraction=1.0),
               behavior_lp=dict(exact_equal_fraction=1.0), g1_uncovered_rows_with_decisions=0,
               g1_masked_rows_missing_from_selection=0, advantages=dict(max_abs_error=0.0), g1_rows=10)


class Report(unittest.TestCase):
    def test_only_a_complete_exact_report_passes(self):
        A.check_report(PASSING)
        for change in (dict(done=False), dict(advantage_source_of_g1b='raw'), dict(rows_identical_by_id=False),
                       dict(returns=dict(exact_equal_fraction=.999)), dict(behavior_lp=dict(exact_equal_fraction=.5)),
                       dict(g1_uncovered_rows_with_decisions=1), dict(g1_masked_rows_missing_from_selection=2),
                       dict(advantages=dict(max_abs_error=1e-5)), dict(advantages={})):
            with self.assertRaises(A.Refused, msg=str(change)):
                A.check_report(dict(PASSING, **change))


class Groups(unittest.TestCase):
    def test_the_recorded_steps_must_replay_on_the_new_selection_order(self):
        selected = [[i, i + 100] for i in range(10)]
        counts = {idx: (idx * 7) % 5 for history in selected for idx in history}
        groups = E.episode_groups(types.SimpleNamespace(trajectories=selected), 3, 5, 0)
        updates = [dict(epoch=0, group=g, histories=len(h), decisions=sum(counts[i] for t in h for i in t))
                   for g, h in enumerate(groups)]
        self.assertEqual(A.check_group_order(updates, selected, 3, 5, counts.__getitem__), len(groups))
        with self.assertRaises(A.Refused):
            A.check_group_order(updates, selected[::-1], 3, 5, counts.__getitem__)
        with self.assertRaises(A.Refused):
            A.check_group_order(updates, selected, 3, 6, counts.__getitem__)


class Adopt(R.DriverFixture):
    def setUp(self):
        super().setUp()
        self.digest = patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=__import__('value_calibration4.checkpoint', fromlist=['x']).file_digest)
        self.digest.start()
        self.addCleanup(self.digest.stop)

    def convert(self, name, stamp):
        import dataset4 as D
        data = self.root / name
        shutil.copytree(self.data, data, copy_function=shutil.copy)
        (data / 'collection.json').write_text(json.dumps(dict(dataset_files={'meta.json': 'x', 'shard': 'y'})))
        for shard in data.iterdir():
            os.utime(shard, (stamp, stamp))
        dataset = D.TrajectoryDataset4(data, unroll_len=3)
        admission = json.loads(self.admission.read_text())
        admission['dataset_fingerprint'] = dataset.fingerprint
        dataset.store.close()
        path = self.root / f'{name}.admission.json'
        path.write_text(json.dumps(admission))
        return data, path

    def on(self, convert):
        return ('--rollout-data', str(convert[0]), '--admission', str(convert[1]))

    def old_checkpoint(self, a):
        """What 503c56ac0a wrote at a gate: a contract without dataset_identity."""
        real, calls = E.episode_step, []

        def step(*args, **kw):
            calls.append(1)
            if len(calls) == 5:
                preempt.request()
            return real(*args, **kw)

        out = self.root / 'old-run'
        self.run_main(out, *self.on(a), expect_exit=preempt.EXIT_PREEMPTED, patches=[patch.object(E, 'episode_step', step)])
        saved = torch.load(out / 'last.pt', weights_only=False)
        self.assertEqual((saved['full_ppo_progress']['attempts'], saved.get('episode_window')), (4, None))
        del saved['full_ppo_contract']['dataset_identity']
        path = self.root / 'old-last.pt'
        torch.save(saved, path)
        return path

    def test_an_old_checkpoint_is_adopted_resumes_bit_for_bit_and_is_refused_when_anything_else_differs(self):
        full = self.reference()
        a, b = self.convert('adopt-a', 1e9), self.convert('adopt-b', 1e9 + 5000)
        old = self.old_checkpoint(a)
        self.run_main(self.root / 'ref-b', *self.on(b), '--max-steps', '1')
        reference = self.root / 'ref-b' / 'net.pt'
        report = self.root / 'report.json'
        report.write_text(json.dumps(PASSING))
        out = self.root / 'adopted'
        info = A.adopt(old, reference, b[1], report, out, dataset_dir=b[0], source_net=self.source, now=0)
        stamped = torch.load(out / 'last.pt', weights_only=False)
        self.assertEqual(stamped['adoption']['source_sha256'], A.sha256_file(old))
        self.assertEqual(stamped['full_ppo_progress']['adoption'], stamped['adoption'])
        self.assertEqual(stamped['adoption']['differed']['contract'], ['admission', 'dataset_fingerprint', 'dataset_identity'])
        self.assertTrue(stamped['adoption']['data_recomputed'])
        self.assertEqual(json.loads((out / 'last.json').read_text())['sha256'], info['sha256'])
        self.assertEqual(info['attempts'], 4)
        # the trainer takes it on the new collection and ends with the uninterrupted run's net
        self.same(self.run_main(out, *self.on(b), resume=True), full)

        # refusals: nothing is written
        ref = torch.load(reference, weights_only=False)['full_ppo_contract']

        def refused(**kw):
            args = dict(old=old, reference=reference, admission=b[1], report=report, out=self.root / 'no')
            args.update(kw)
            with self.assertRaises(A.Refused):
                A.adopt(args['old'], args['reference'], args['admission'], args['report'], args['out'])
            self.assertFalse((self.root / 'no').exists())

        for field, value in (('seed', 1), ('lr', 1.), ('unroll', 4), ('source_checkpoint_sha256', 'x'), ('encoder_version', 1),
                             ('critic_checkpoint_sha256', 'c'), ('torch_version', '0'), ('batch_size', 9)):
            other = self.root / f'ref-{field}.json'
            other.write_text(json.dumps(dict(ref, **{field: value})))
            refused(reference=other)
        admission = copy.deepcopy(ref['admission'])
        admission['admitted_learner_histories'] = admission['admitted_learner_histories'][:-1]
        other = self.root / 'ref-admission.json'
        other.write_text(json.dumps(dict(ref, admission=admission)))
        (self.root / 'other.admission.json').write_text(json.dumps(admission))
        refused(reference=other, admission=self.root / 'other.admission.json')
        refused(admission=a[1])   # not the reference's admission
        failing = self.root / 'failing.json'
        failing.write_text(json.dumps(dict(PASSING, returns=dict(exact_equal_fraction=.9))))
        refused(report=failing)
        refused(old=reference)   # an old checkpoint that already carries dataset_identity: nothing to adopt
        mid = torch.load(old, weights_only=False)
        mid['episode_window'] = dict(pending=[], audited=None, gate_due=False)
        torch.save(mid, self.root / 'mid.pt')
        refused(old=self.root / 'mid.pt')


if __name__ == '__main__':
    unittest.main()
