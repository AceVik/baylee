"""`--advantage-breakdown`: the audit's decisions by prompt kind and chosen action variant, with
their advantage, chosen probability and certification, read from the audit's own pass."""
import gzip
import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import numpy as np
import torch

import dataset4 as D
from policy_training4.breakdown import AdvantageBreakdown
from policy_training4.targets import prepare_policy_targets
from recurrent_ppo4.collection import stream_collection_batches
from recurrent_ppo4.forward import episode_prefixes
from test_critic_prefit4 import small_net, write_collection
from value_calibration4.checkpoint import file_digest

FORETOLD, TARGETED = 3, 4
# A history without a certified decision is no learner history; these leave one or two certified.
UNCERTIFIED = {(5, 3), (6, 1)}


def menus(row):
    """Priority menus of a pass, a mana ability (odd games; even games an activated ability)
    and a spell (foretold in game 3); game 4 asks for targets; the net answers `UNCERTIFIED` uncertified."""
    game = row['game_id']
    for candidate in row['cand_feat']:
        candidate[:19] = [0.] * 19
    row['cand_feat'][0][0] = 1.
    row['cand_feat'][1][5 if game % 2 else 4] = 1.
    row['cand_feat'][2][3] = 1.
    if game == FORETOLD:
        row['cand_feat'][2][18] = .5
    if game == TARGETED:
        row['pending_kind'] = 8
    if (game, row['step_cursor']) in UNCERTIFIED:
        row['provenance'].update(has_logprob=False, thinking_steps=0)


def group_of(game, cursor):
    """The (kind, variant, menu offers a mana ability) the breakdown should file a decision under."""
    chosen = cursor % 3
    if game == TARGETED:
        return 'ChooseTargets', ('column0', 'column4', 'column3')[chosen], None
    variants = ('PassPriority', 'ActivateManaAbility' if game % 2 else 'ActivateAbility',
                'Foretell' if game == FORETOLD else 'CastSpell')
    return 'Priority', variants[chosen], bool(game % 2)


class AdvantageBreakdownReport(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.device = torch.device('cpu')
        self.net = small_net(814)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data, self.source, self.admission = write_collection(self.root, self.net, edit=menus)
        with gzip.open(self.data / 'train/steps.jsonl.gz', 'rt') as stream:
            self.rows = {(row['game_id'], row['step_cursor']): row for row in map(json.loads, stream)}

    def dataset(self):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        return dataset

    def audit(self, breakdown):
        dataset = self.dataset()
        report = prepare_policy_targets(self.net, dataset, self.device, batch_size=2, board_chunk=0,
                                        breakdown=AdvantageBreakdown(dataset) if breakdown else None)
        self.addCleanup(dataset._policy_targets_directory.cleanup)
        return dataset, report

    def frames(self, dataset):
        """(game, cursor) of every segment step."""
        for segment in (segment for history in dataset.trajectories for segment in history):
            for step, record in enumerate(dataset.segments[segment]):
                key = dataset.store.index[int(record)]
                yield segment, step, (int(key['game']), int(key['cursor']))

    def test_groups_count_advantage_and_probability_of_every_decision(self):
        dataset, audit = self.audit(True)
        values = {}
        with torch.no_grad():
            for indices, _, outputs in stream_collection_batches(
                    self.net, dataset, episode_prefixes(dataset), self.device, 2):
                for lane, index in enumerate(indices):
                    for step, record in enumerate(dataset.segments[index] if index >= 0 else ()):
                        key = dataset.store.index[int(record)]
                        values[int(key['game']), int(key['cursor'])] = float(outputs[step][4][lane])
        self.net.clear_structure()
        expected = {}
        for segment, step, (game, cursor) in self.frames(dataset):
            row = self.rows[game, cursor]
            if not row['is_decision']:
                continue
            group = expected.setdefault(group_of(game, cursor), dict(certified=0, uncertified=0, advantage=0.,
                                                                     probability=0., uncertified_advantage=0.))
            advantage = row['outcome'] - values[game, cursor]
            if row['provenance']['has_logprob']:
                group['certified'] += 1
                group['advantage'] += advantage
                group['probability'] += float(np.exp(dataset.ppo_cache['behavior_lp'][segment, step]))
            else:
                group['uncertified'] += 1
                group['uncertified_advantage'] += advantage
        report = audit['advantage_breakdown']
        found = {(row['kind'], row['variant'], row.get('menu_offers_mana_ability')): row for row in report['groups']}
        self.assertEqual(set(found), set(expected))
        for key, group in expected.items():
            row = found[key]
            self.assertEqual((row['certified'], row['uncertified']), (group['certified'], group['uncertified']), key)
            self.assertAlmostEqual(row['advantage_sum'], group['advantage'], places=4, msg=key)
            self.assertAlmostEqual(row['uncertified_advantage_sum'], group['uncertified_advantage'], places=4, msg=key)
            if group['certified']:
                self.assertAlmostEqual(row['chosen_probability_mean'], group['probability'] / group['certified'],
                                       places=3, msg=key)
                self.assertAlmostEqual(row['normalized_advantage_sum'],
                                       (group['advantage'] - group['certified'] * audit['advantage_mean_before_normalization'])
                                       / audit['advantage_std_before_normalization'], places=3, msg=key)
            else:
                self.assertIsNone(row['chosen_probability_mean'])
        self.assertEqual(sum(row['certified'] for row in report['groups']), audit['decisions_checked'])
        # The certified advantages are normalized to mean zero.
        self.assertAlmostEqual(sum(row['normalized_advantage_sum'] for row in report['groups']), 0., places=3)
        priority = {key: group for key, group in expected.items() if key[0] == 'Priority'}
        summary = report['priority']
        self.assertEqual(summary['certified_with_mana_option'], sum(g['certified'] for k, g in priority.items() if k[2]))
        self.assertEqual(summary['uncertified_with_mana_option'],
                         sum(g['uncertified'] for k, g in priority.items() if k[2]))
        self.assertGreater(summary['uncertified_with_mana_option'], 0)
        passes = [g for k, g in priority.items() if k[1] == 'PassPriority']
        self.assertAlmostEqual(summary['certified_pass_share'],
                               sum(g['certified'] for g in passes) / sum(g['certified'] for g in priority.values()))
        self.assertAlmostEqual(summary['pass_advantage_sum'], sum(g['advantage'] for g in passes), places=4)

    def test_the_breakdown_changes_no_target(self):
        (plain, audit), (seen, observed) = self.audit(False), self.audit(True)
        self.assertEqual({key: value for key, value in observed.items() if key != 'advantage_breakdown'}, audit)
        for name, array in plain.ppo_cache.items():
            np.testing.assert_array_equal(seen.ppo_cache[name], array, err_msg=name)

    def test_driver_reports_it_with_the_audit_only(self):
        from recurrent_ppo4.driver import main

        def run(*extra):
            args = ['train_rl4', '--init', str(self.source), '--rollout-data', str(self.data),
                    '--admission', str(self.admission), '--out', str(self.root / 'out'), '--batch-size', '2',
                    '--unroll', '3', '--device', 'cpu', '--loader-workers', '2', *extra]
            printed = io.StringIO()
            with patch('sys.argv', args), redirect_stdout(printed), redirect_stderr(io.StringIO()), \
                    patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                    patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
                main()
            return json.loads(printed.getvalue().strip().splitlines()[-1])

        with self.assertRaises(SystemExit):
            run('--advantage-breakdown')
        self.assertNotIn('advantage_breakdown', run('--audit-only')['probability_replay'])
        report = run('--audit-only', '--advantage-breakdown')['probability_replay']['advantage_breakdown']
        direct = self.audit(True)[1]['advantage_breakdown']
        counts = lambda groups: [(g['kind'], g['variant'], g['certified'], g['uncertified']) for g in groups]
        self.assertEqual(counts(report['groups']), counts(direct['groups']))
        self.assertFalse((self.root / 'out').exists())


if __name__ == '__main__':
    unittest.main()
