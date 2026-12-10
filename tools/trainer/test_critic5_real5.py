"""critic5 against the real marker fields (`seated_pilots`, `seat_outcomes`, `deal`, `value_prefix`), the
hold-out by deal with its floor, pilot and format weights, gate 3d's sanity rows, and the auxiliary
mask of cut records."""
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
from critic5 import crossfit, markers, pilots, sanity
from critic5 import data as C
from critic5.driver import build_heads
from critic5.fit import LaneWeights, format_factors, parse_pilot_weights, pilot_weight
from test_critic_prefit4 import GAMES, small_net, write_collection

FORMATS = {game: 'standard' if game < 4 else 'commander' for game in range(GAMES)}


def real_markers(data, cut=(3,), pilots_of=lambda game: ['baylee', 'house']):
    """Markers as convert4 writes them now: pairs of games share a deal (seed and decks)."""
    (data / 'ready').mkdir(exist_ok=True)
    for game in range(GAMES):
        entry = dict(game_id=game, seated_decks=[f'deal-{game // 2}', 'house'], seated_pilots=pilots_of(game),
                     seat_outcomes=[1.0, 0.0] if game % 3 else [0.0, 1.0],
                     deal=dict(seed=1000 + game // 2, format=FORMATS[game]))
        if game in cut:
            entry['value_prefix'] = dict(kept_decisions=3, total_decisions=9, reason='replay audit: Diverged')
        (data / 'ready' / f'game-{game:06d}.json').write_text(json.dumps(entry))


class Fixture(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        cls.root = Path(cls.directory.name)
        cls.data, _, _ = write_collection(cls.root, small_net(814))
        real_markers(cls.data)

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def part(self, hold=0, domain=0):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        return C.open_part(C.Spec(self.data, 1., hold, domain, 'all'), dataset)


class Fields(Fixture):
    def test_the_marker_fields_reach_the_part(self):
        part = self.part()
        # The deal key is the marker's seed with the seated decks: a pair of games shares one.
        self.assertEqual(part.deal_basis, dict(marker=GAMES, source_seed=0, decks_only=0, none=0))
        keys = dict(zip(part.games, part.deals))
        self.assertEqual(keys[0], keys[1])
        self.assertNotEqual(keys[1], keys[2])
        self.assertEqual(keys[0], crossfit.deal_key(1000, ['deal-0', 'house']))
        # The format is the marker's, with no native tool consulted.
        self.assertEqual(part.formats, FORMATS)
        # seat_outcomes are every seat's target, and the cut record is flagged.
        for game, seat in zip(part.games, part.seats):
            self.assertEqual(part.outcomes[game], {0: 1.0, 1: 0.0} if game % 3 else {0: 0.0, 1: 1.0})
        self.assertEqual({game for game, cut in zip(part.games, part.cut) if cut}, {3})
        self.assertEqual(markers.cut_games(part.dataset)[3]['kept_decisions'], 3)

    def test_markers_without_the_new_fields_still_read(self):
        old = self.root / 'old'
        old.mkdir()
        data, _, _ = write_collection(old, small_net(814))
        (data / 'ready').mkdir()
        for game in range(GAMES):
            (data / 'ready' / f'game-{game:06d}.json').write_text(json.dumps(dict(game_id=game, seated_decks=['a', 'b'])))
        dataset = D.TrajectoryDataset4(data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        part = C.open_part(C.Spec(data, seats='all'), dataset)
        self.assertEqual(part.deal_basis['decks_only'], GAMES)
        self.assertFalse(any(part.cut))
        self.assertEqual(markers.seat_outcomes(dataset), {})
        self.assertEqual(markers.deal_formats(dataset), {})


class HoldOut(Fixture):
    def test_a_deal_hold_out_takes_a_games_twins_with_it(self):
        part = self.part(hold=2)
        C.assign_splits([part], [], True, None, 'deal')
        by_game = dict(zip(part.games, part.splits))
        for pair in range(GAMES // 2):
            self.assertEqual(by_game[2 * pair], by_game[2 * pair + 1])
        self.assertEqual(sum(split == C.GAME_HOLD_OUT for split in part.splits) > 0
                         or sum(split == C.TRAIN for split in part.splits) > 0, True)
        # By game id the twins are split.
        C.assign_splits([part], [], True, None, 'game')
        by_game = dict(zip(part.games, part.splits))
        self.assertNotEqual(by_game[0], by_game[1])

    def test_the_domain_zero_floor_fails_loudly_and_counts_wins_and_losses(self):
        part = self.part(hold=1)
        C.assign_splits([part], [], True, None, 'game')
        counts = C.holdout_floor([part], games=2, per_side=1)
        self.assertEqual(counts['standard']['games'], 4)
        self.assertEqual(counts['commander']['games'], 5)
        self.assertEqual(sum(row['wins'] + row['losses'] for row in counts.values()), GAMES)
        with self.assertRaisesRegex(ValueError, 'under its floor of 300 games with 60 wins and 60 losses'):
            C.holdout_floor([part])
        with self.assertRaisesRegex(ValueError, 'standard: 4 games'):
            C.holdout_floor([part], games=5, per_side=1)
        # Another domain has no floor.
        other = self.part(hold=1, domain=1)
        C.assign_splits([other], [], True, None, 'game')
        self.assertEqual(C.holdout_floor([other]), {})
        # No hold-out at all: the format has no games, which is under the floor.
        none = self.part(hold=0)
        C.assign_splits([none], [], True, None, 'game')
        with self.assertRaisesRegex(ValueError, 'standard: 0 games'):
            C.holdout_floor([none], games=1, per_side=0)


class Weights(Fixture):
    def test_pilot_weights_parse_and_a_family_covers_its_models(self):
        weights = parse_pilot_weights('house=0.3,llm=0.5,human=0.5,unknown=0.5,baylee=1.0')
        self.assertEqual((pilot_weight(weights, 'house'), pilot_weight(weights, 'llm:gpt-6.1-terra@low'),
                          pilot_weight(weights, 'baylee'), pilot_weight(weights, 'mixed')), (.3, .5, 1., 1.))
        self.assertEqual(pilot_weight(parse_pilot_weights('llm=.5,llm:a@low=.9'), 'llm:a@low'), .9)
        self.assertEqual(parse_pilot_weights('plan')['house'], .3)
        self.assertEqual(parse_pilot_weights(''), {})
        for bad in ('house', 'house=-1', 'robot=1', 'llm:=1'):
            with self.assertRaises(ValueError):
                parse_pilot_weights(bad)

    def test_format_factors_give_each_named_format_a_third(self):
        self.assertEqual(format_factors({}), {})
        self.assertEqual(format_factors({'unknown': 7.}), {})
        factors = format_factors({'standard': 10., 'highlander': 5., 'commander': 5.})
        self.assertAlmostEqual(10 * factors['standard'], 20 / 3)
        self.assertAlmostEqual(5 * factors['highlander'], 20 / 3)
        # Two named formats alone split it in half each.
        two = format_factors({'standard': 10., 'commander': 30.})
        self.assertAlmostEqual(10 * two['standard'], 20.)
        self.assertAlmostEqual(30 * two['commander'], 20.)
        # Others share what is left: a third each for the named ones, a third for custom.
        rest = format_factors({'standard': 10., 'commander': 30., 'custom': 20.})
        self.assertAlmostEqual(10 * rest['standard'], 60 / 3)
        self.assertAlmostEqual(20 * rest['custom'], 60 / 3)

    def test_lane_weights_scale_by_pilot_class_and_balance_the_formats(self):
        part = self.part(hold=0)
        C.assign_splits([part], [], True, None, 'game')
        mixture = C.Mixture([part])
        vocabulary = pilots.Vocabulary([name for pair in part.classes for name in pair])
        plain = LaneWeights(mixture, vocabulary)
        self.assertEqual(set(plain.weight.tolist()), {1.})
        scaled = LaneWeights(mixture, vocabulary, parse_pilot_weights('baylee=.5'))
        self.assertEqual(set(scaled.weight.tolist()), {.5})
        balanced = LaneWeights(mixture, vocabulary, None, True)
        shares = {}
        for history, game in zip(mixture.histories(0), part.games):
            shares[FORMATS[game]] = shares.get(FORMATS[game], 0.) + balanced.history_decisions(history)
        self.assertAlmostEqual(shares['standard'], shares['commander'], places=4)
        self.assertEqual(set(balanced.format_factor), {'standard', 'commander'})


class Sanity(Fixture):
    def mixture(self):
        part = self.part(hold=1)            # every game is hold-out: the critic never trained on it
        C.assign_splits([part], [], True, None, 'game')
        return part, C.Mixture([part])

    def test_grading_a_harmful_row_and_a_loop_row(self):
        skipped = {}
        logits = torch.tensor([0., 1., 3., -1e9])
        harmful = dict(kind=sanity.HARMFUL, n_candidates=3, candidates=[2])
        self.assertFalse(sanity.grade(harmful, logits, 3, skipped))               # the harmful one is the best
        self.assertTrue(sanity.grade({**harmful, 'candidates': [1]}, logits, 3, skipped))
        loop = dict(kind=sanity.REPEATED_VIEW, n_candidates=3, candidates=[1, 2], pass_index=0)
        self.assertFalse(sanity.grade(loop, logits, 3, skipped))                  # passing is below the loop
        self.assertTrue(sanity.grade({**loop, 'candidates': [0, 1], 'pass_index': 1}, logits, 3, skipped))
        self.assertTrue(sanity.grade({**loop, 'pass_index': 2}, logits, 3, skipped))   # equal counts
        self.assertIsNone(sanity.grade(harmful, logits, 4, skipped))
        self.assertIsNone(sanity.grade({**loop, 'pass_index': None}, logits, 3, skipped))
        self.assertEqual(skipped, {'menu_size_differs': 1, 'no_pass_candidate': 1})

    def test_rows_are_located_scored_and_the_rest_counted(self):
        part, mixture = self.mixture()
        index = part.dataset.store.index
        net = small_net(814)
        heads = build_heads(pilots.Vocabulary(['baylee', 'house']), 1, net.cfg.d_model, torch.device('cpu'), True)
        flags = np.asarray(index['flags'])
        rows = []
        for game in range(GAMES):
            at = np.flatnonzero((np.asarray(index['game']) == game) & ((flags & 1) == 1))
            segment = next(s for s, r in enumerate(part.dataset.segments) if int(at[0]) in np.asarray(r).tolist())
            step = np.asarray(part.dataset.segments[segment]).tolist().index(int(at[0]))
            menu = int(part.dataset[segment]['cand_mask'][step].sum())
            rows.append(dict(kind=sanity.HARMFUL if game % 2 else sanity.REPEATED_VIEW, game=game,
                             seat=int(index['seat'][at[0]]), step_cursor=int(index['cursor'][at[0]]),
                             n_candidates=menu, candidates=[1], pass_index=0, played_index=0))
        rows.append(dict(rows[0], game=999))                               # a game no data has
        rows.append(dict(rows[1], step_cursor=10 ** 6))                    # a cursor no history has
        targets, skipped = sanity.locate(mixture, rows)
        self.assertEqual(sum(len(v) for v in targets.values()), GAMES)
        self.assertEqual(skipped, {'game_not_in_data': 1, 'cursor_not_in_history': 1})
        report = sanity.score(net, heads, mixture, rows[:GAMES], torch.device('cpu'), 2)
        # A zero-initialised head ranks every candidate alike: index 0 is the best, pass is never below.
        self.assertEqual(report[sanity.REPEATED_VIEW]['share'], 1.0)
        self.assertEqual(report[sanity.HARMFUL]['share'], 1.0)           # candidate 1 is never argmax 0
        self.assertFalse(report[sanity.HARMFUL]['enough_positions'])
        self.assertFalse(report['passed'])                               # 200 positions are missing
        self.assertEqual(report[sanity.REPEATED_VIEW]['scored'], 5)
        # Training rows are not scored.
        for split in range(len(part.splits)):
            part.splits[split] = C.TRAIN
        self.assertEqual(sanity.locate(mixture, rows[:GAMES])[1], {'training_split': GAMES})

    def test_a_row_file_is_read_and_a_foreign_line_refused(self):
        path = self.root / 'rows.jsonl'
        path.write_text(json.dumps(dict(kind=sanity.HARMFUL, game=1, seat=0)) + '\n\n')
        self.assertEqual(len(sanity.read_rows([path])), 1)
        path.write_text(json.dumps(dict(kind='junk')) + '\n')
        with self.assertRaisesRegex(ValueError, 'not an enc11-sanity'):
            sanity.read_rows([path])

    def test_the_head_is_required(self):
        part, mixture = self.mixture()
        heads = build_heads(pilots.Vocabulary(['baylee']), 1, 8, torch.device('cpu'), False)
        with self.assertRaisesRegex(ValueError, 'advantage head'):
            sanity.score(small_net(814), heads, mixture, [], torch.device('cpu'), 2)


class AuxMask(Fixture):
    def test_cut_games_get_no_auxiliary_flag_and_the_loss_ignores_their_auxiliary_error(self):
        from training4.aux_mask import mark_cut_records
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        self.assertEqual(mark_cut_records(dataset), 1)
        self.assertIn('auxiliary masks of cut records', D.native_collation_refusal(dataset))
        index = dataset.store.index
        for number in range(len(dataset)):
            item = dataset[number]
            rows = np.asarray(dataset.segments[number])
            games = {int(index['game'][row]) for row in rows}
            valid = item['step_valid']
            self.assertEqual(bool(item['aux_valid'][valid].all()), games != {3}, games)
        clean = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(clean.store.close)
        self.assertNotIn('aux_valid', clean[0])

    def test_both_loss_routes_scale_the_auxiliary_error(self):
        from test_training_execution4 import batch_fixture
        from training4.device_loss import compute_device_loss
        from training4.execution import plan_batch
        from training4.loss_config import SupervisedLossConfig as Config
        torch.manual_seed(5)
        batch = batch_fixture(b=4, u=3)
        plans = plan_batch(batch, 0)
        outputs = (torch.randn(4, 7), torch.randn(4, 4), torch.rand(4), torch.rand(4))
        auxiliary = torch.rand(4, 4)
        for config in (None, Config(version=5, normalization='legacy_timestep')):
            def aux_stat(batch):
                return float(compute_device_loss(*outputs, auxiliary, batch, 1, plans[1], config)[1][2])
            plain = aux_stat(batch)
            self.assertGreater(plain, 0)
            keep = {**batch, 'aux_valid': torch.ones_like(batch['step_valid'])}
            self.assertAlmostEqual(aux_stat(keep), plain, places=6)
            none = {**batch, 'aux_valid': torch.zeros_like(batch['step_valid'])}
            self.assertEqual(aux_stat(none), 0.)
            half = {**batch, 'aux_valid': torch.tensor([[1, 1, 1], [0, 0, 0], [1, 1, 1], [0, 0, 0]], dtype=torch.bool)}
            self.assertLess(aux_stat(half), plain)


if __name__ == '__main__':
    unittest.main()
