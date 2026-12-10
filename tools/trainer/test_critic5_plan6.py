"""critic5 as Fable plan 6 asks: pilot-class offsets, the seat cross-entropy, the advantage head, tower
mode, cross-fit folds with rate mode, and the decision-frame gates."""
import io
import json
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
import model4 as M
import model5 as M5
from critic5 import crossfit, metrics, pilots, rates
from critic5 import data as C
from critic5 import head as H
from critic5.driver import HEADS_KEY, main
from recurrent_ppo4.checkpoint import load_policy
from test_critic_prefit4 import GAMES, small_net, write_collection

CPU = torch.device('cpu')


def seats(rows):
    """`seat_feat` `[len(rows), 8, width]` from rows of `(present, self, teammate, lost)`."""
    feat = torch.zeros(len(rows), M.MAX_SEATS, M.SEAT_FEAT_WIDTH)
    for number, row in enumerate(rows):
        for seat, (present, own, mate, lost) in enumerate(row):
            feat[number, seat, M.SEAT_FEAT_PRESENT] = present
            feat[number, seat, M.SEAT_FEAT_SELF] = own
            feat[number, seat, M.SEAT_FEAT_TEAMMATE] = mate
            feat[number, seat, M.SEAT_FEAT_LOST] = lost
    return feat


DUEL = [(1, 1, 0, 0), (1, 0, 0, 0)]
FOUR = [(1, 1, 0, 0), (1, 0, 0, 0), (1, 0, 0, 0), (1, 0, 0, 0)]


class Pilots(unittest.TestCase):
    def test_classes_normalise_and_each_seat_sees_itself_and_its_opponents(self):
        self.assertEqual([pilots.normalize(x) for x in ('baylee', 'house', 'human', 'llm:gpt-6.1-terra@low', 'llm:x',
                                                        'robot', None, 'unknown')],
                         ['baylee', 'house', 'human', 'llm:gpt-6.1-terra@low', 'unknown', 'unknown', 'unknown',
                          'unknown'])
        self.assertEqual(pilots.seat_classes(['baylee', 'house'], 0), ('baylee', 'house'))
        self.assertEqual(pilots.seat_classes(['baylee', 'house'], 1), ('house', 'baylee'))
        self.assertEqual(pilots.seat_classes(['baylee', 'house', 'human', 'house'], 0), ('baylee', 'mixed'))
        self.assertEqual(pilots.seat_classes(['baylee', 'house', 'house'], 0), ('baylee', 'house'))
        self.assertEqual(pilots.seat_classes(['baylee'], 3), ('unknown', 'unknown'))

    def test_baylee_is_first_and_never_gets_an_offset_whoever_sat_opposite(self):
        vocabulary = pilots.Vocabulary(['house', 'baylee', 'llm:a@low', 'house'])
        self.assertEqual(vocabulary.classes, ['baylee', 'house', 'llm:a@low'])
        self.assertEqual((vocabulary.find('house'), vocabulary.find('nobody')), (1, -1))
        self.assertEqual(vocabulary.index('nobody'), 0)
        offsets = pilots.PilotOffsets(vocabulary)
        with torch.no_grad():
            for table in offsets.table.values():
                table.copy_(torch.tensor([5., 2., 3.]))
        own, opponent = torch.tensor([0, 1, 2, 0]), torch.tensor([1, 0, 2, 2])
        value, move = offsets.offsets(own, opponent)
        self.assertEqual(value.tolist(), [0., 7., 6., 0.])
        self.assertEqual(move.tolist(), [0., 7., 6., 0.])
        value.sum().backward()
        # The baylee row of the own tables gets no gradient; the opponent tables' baylee row does.
        self.assertEqual(offsets.table['own_value'].grad[0].item(), 0.)
        self.assertGreater(offsets.table['opp_value'].grad[0].item(), 0.)

    def test_tables_survive_a_bigger_vocabulary_by_class_name(self):
        small = pilots.PilotOffsets(pilots.Vocabulary(['house']))
        with torch.no_grad():
            small.table['own_move'].copy_(torch.tensor([0., .5]))
        again = pilots.PilotOffsets(pilots.Vocabulary(['house']))
        again.load(small.state())
        self.assertEqual(again.table['own_move'].tolist(), [0., .5])
        big = small.extended(pilots.Vocabulary(['house', 'human']))
        self.assertEqual(big.vocabulary.classes, ['baylee', 'house', 'human'])
        self.assertEqual(big.table['own_move'].tolist(), [0., .5, 0.])
        with self.assertRaisesRegex(ValueError, 'another vocabulary'):
            pilots.PilotOffsets(pilots.Vocabulary(['human'])).load(small.state())


class SeatDistribution(unittest.TestCase):
    def test_a_duel_is_the_binary_cross_entropy_of_the_side_value(self):
        logits = torch.tensor([[1., -.5, 0, 0, 0, 0, 0, 0], [0., 2., 0, 0, 0, 0, 0, 0]])
        feat, outcome = seats([DUEL, DUEL]), torch.tensor([1., .25])
        loss, usable = H.seat_cross_entropy(logits, feat, outcome)
        side = torch.sigmoid(torch.tensor([1.5, -2.]))
        expected = torch.nn.functional.binary_cross_entropy(side, outcome, reduction='none')
        torch.testing.assert_close(loss, expected)
        self.assertTrue(bool(usable.all()))
        torch.testing.assert_close(H.side_logit(logits, feat)[0], torch.tensor([1.5, -2.]))

    def test_an_offset_moves_the_side_logit_exactly_and_nothing_else(self):
        logits = torch.tensor([[.3, -.5, .2, 1., 0, 0, 0, 0]])
        feat, outcome = seats([FOUR]), torch.tensor([1.])
        plain, _ = H.seat_cross_entropy(logits, feat, outcome)
        shifted, _ = H.seat_cross_entropy(logits, feat, outcome, torch.tensor([.7]))
        side = H.side_logit(logits, feat)[0]
        torch.testing.assert_close(plain, torch.nn.functional.softplus(-side))
        torch.testing.assert_close(shifted, torch.nn.functional.softplus(-(side + .7)))

    def test_the_others_split_follows_siblings_outcomes_and_is_the_models_own_without_them(self):
        logits = torch.tensor([[0., 0., 0., 0., 0, 0, 0, 0]])
        feat, outcome = seats([FOUR]), torch.tensor([0.])
        # I lost; seat 2 won: the others' target puts everything on seat 2.
        siblings = torch.tensor([[0., 0., 1., 0., float('nan'), float('nan'), float('nan'), float('nan')]])
        loss, _ = H.seat_cross_entropy(logits, feat, outcome, None, siblings)
        torch.testing.assert_close(loss, torch.tensor([float(-np.log(.25))]), atol=1e-6, rtol=0)
        # With the model's own uniform conditional the target splits 1/3 each: the same loss here,
        # but the gradient towards seat 2 differs.
        logits.requires_grad_(True)
        H.seat_cross_entropy(logits, feat, outcome, None, siblings)[0].sum().backward()
        informed = logits.grad.clone()
        logits.grad = None
        H.seat_cross_entropy(logits, feat, outcome)[0].sum().backward()
        self.assertLess(float(informed[0, 2]), float(logits.grad[0, 2]))
        self.assertLess(float(informed[0, 2]), 0.)
        self.assertGreater(float(informed[0, 1]), float(logits.grad[0, 1]))
        # An unknown sibling (NaN among the active others) falls back to the model's own conditional.
        partial = siblings.clone()
        partial[0, 3] = float('nan')
        logits.grad = None
        H.seat_cross_entropy(logits, feat, outcome, None, partial)[0].sum().backward()
        self.assertTrue(bool(torch.isfinite(logits.grad).all()))
        # Known siblings that all lost leave no share to split: also the model's own conditional.
        nobody = torch.zeros(1, 8)
        torch.testing.assert_close(H.seat_cross_entropy(logits.detach(), feat, outcome, None, nobody)[0],
                                   H.seat_cross_entropy(logits.detach(), feat, outcome)[0])

    def test_soft_outcomes_lost_seats_and_one_sided_tables(self):
        logits = torch.tensor([[0., 0., 0, 0, 0, 0, 0, 0]])
        draw, _ = H.seat_cross_entropy(logits, seats([DUEL]), torch.tensor([.5]))
        torch.testing.assert_close(draw, torch.tensor([float(np.log(2.))]))
        # Everyone else has lost: no others are active, the side value is undefined and not trained on.
        over = [(1, 1, 0, 0), (1, 0, 0, 1)]
        loss, usable = H.seat_cross_entropy(logits, seats([over]), torch.tensor([1.]))
        self.assertFalse(bool(usable[0]))
        self.assertEqual(float(loss[0]), 0.)
        # Teammates are allies: the side is the pair.
        team = [(1, 1, 0, 0), (1, 0, 0, 0), (1, 0, 1, 0), (1, 0, 0, 0)]
        logits = torch.tensor([[1., 0., 2., 0., 0, 0, 0, 0]])
        side = H.side_logit(logits, seats([team]))[0]
        torch.testing.assert_close(side[0], torch.logsumexp(torch.tensor([1., 2.]), 0) - torch.logsumexp(torch.tensor([0., 0.]), 0))


class MoveHead(unittest.TestCase):
    def test_zero_initialised_so_that_q_is_v_and_covered_decisions_are_single_choices_among_several(self):
        head = H.AdvantageHead(6)
        tokens, state = torch.randn(2, 4, 6), torch.randn(2, 6)
        self.assertEqual(float(head(tokens, state).abs().max().detach()), 0.)
        base = torch.tensor([.3, -1.])
        torch.testing.assert_close(H.move_logits(base, head(tokens, state)), base[:, None].expand(2, 4))
        head(tokens, state).sum().backward()
        self.assertGreater(float(head.body[2].weight.grad.abs().max()), 0.)
        self.assertEqual(float(head.body[0].weight.grad.abs().max()), 0.)
        menu = torch.tensor([[1, 1, 1, 0], [1, 0, 0, 0], [1, 1, 0, 0], [1, 1, 1, 1], [1, 1, 0, 0]], dtype=torch.bool)
        single = torch.tensor([2, 0, 1, 3, 2])
        decision = torch.tensor([True, True, False, True, True])
        head_kind = torch.tensor([0, 0, 0, 1, 0])
        # Forced (one candidate), passive, subset heads and an answer off the menu are not covered.
        self.assertEqual(H.covered(head_kind, decision, menu, single).tolist(), [True, False, False, False, False])
        self.assertEqual(H.forced(head_kind, decision, menu).tolist(), [False, True, False, False, False])
        # A subset or pair decision on a lone candidate is a choice, not a forced one.
        self.assertEqual(H.forced(torch.tensor([1, 2, 0]), torch.tensor([True] * 3), menu[[1, 1, 1]]).tolist(),
                         [False, False, True])

    def test_the_played_candidates_cross_entropy_and_the_pairwise_regression(self):
        q = torch.tensor([[0., 1., -1.], [2., 0., 0.]])
        loss = H.played_move_loss(q, torch.tensor([1, 0]), torch.tensor([1., 0.]))
        softplus = torch.nn.functional.softplus
        torch.testing.assert_close(loss, torch.stack([softplus(torch.tensor(-1.)), softplus(torch.tensor(2.))]))
        prob = torch.sigmoid(q[:1])
        got = H.pairwise_loss(q[:1], torch.tensor([0]), torch.tensor([[0., .1, -.2]]), torch.tensor([[0., .1, .1]]),
                              torch.tensor([[True, True, False]]), tau=.1)
        # Item 1 weighs 1 / (.1^2 + .1^2); the own item has no error; the unsearched one is left out.
        torch.testing.assert_close(got, (50 * ((prob[0, 1] - prob[0, 0]) - .1) ** 2).reshape(1))


class Folds(unittest.TestCase):
    def test_a_deal_is_its_seed_and_decks_in_any_seat_order_and_its_fold_is_stable(self):
        self.assertEqual(crossfit.deal_key(7, ['a', 'b']), crossfit.deal_key(7, ['b', 'a']))
        self.assertNotEqual(crossfit.deal_key(7, ['a', 'b']), crossfit.deal_key(8, ['a', 'b']))
        keys = [crossfit.deal_key(seed, ['a', 'b']) for seed in range(200)]
        folds = [crossfit.fold_of(key) for key in keys]
        self.assertEqual(folds, [crossfit.fold_of(key) for key in keys])
        self.assertGreater(folds.count('A'), 60)
        self.assertGreater(folds.count('B'), 60)

    def test_source_seeds_come_from_the_run_beside_the_records_else_the_decks_alone(self):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (root / 'records').mkdir()
        (root / 'games.jsonl').write_text(
            json.dumps(dict(shard='a.gz', offset=0, len=10, seed=41, decks=['x', 'y'])) + '\n'
            + json.dumps(dict(shard='a.gz', offset=10, len=10, seed=41, decks=['y', 'x'])) + '\n')
        entries = [dict(game_id=1, source_shard=str(root / 'records/a.gz'), source_offset=0, source_len=10),
                   dict(game_id=2, source_shard=str(root / 'records/a.gz'), source_offset=10, source_len=10),
                   dict(game_id=3, seated_decks=['x', 'y']), dict(game_id=4)]

        class Fake:
            meta = dict(package_sources=entries)
        keys, basis = crossfit.deal_keys(Fake, [1, 2, 3, 4], {3: ['x', 'y']})
        self.assertEqual(keys[1], keys[2])      # a seat swap is the same deal
        self.assertEqual(keys[1], crossfit.deal_key(41, ['x', 'y']))
        self.assertEqual(keys[3], crossfit.deal_key(None, ['x', 'y']))
        self.assertEqual(basis, dict(marker=0, source_seed=2, decks_only=1, none=1))
        self.assertEqual(crossfit.deal_keys(Fake, [1], {})[0][1], keys[1])


class Metrics(unittest.TestCase):
    def frames(self, games=30, per=60, seed=0, good=True):
        """`good` frames carry the outcome in V; the others do not."""
        rng = np.random.default_rng(seed)
        game = np.repeat(np.arange(games), per)
        outcome = np.repeat(rng.integers(0, 2, games), per).astype(np.float32)
        position = np.tile(np.arange(per), games)
        noise = rng.normal(0, .05, len(game))
        signal = (outcome - .5) * (position / per) * .9 if good else 0.
        value = np.clip(.5 + signal + noise, .01, .99).astype(np.float32)
        decision = position % 2 == 1
        return dict(value=value, outcome=outcome, position=position, length=np.full(len(game), per),
                    certified=decision, segment=game, step=position, group=game, history=game,
                    format=np.where(game % 2 == 0, 'duel', 'ffa'), kind=np.where(decision, 'decision', 'passive'),
                    decision=decision, own=np.zeros(len(game)), seats=np.full(len(game), 2.),
                    rank=np.where(decision, rng.integers(0, 3, len(game)), -1).astype(np.float32),
                    cands=np.full(len(game), 4.))

    def test_bootstrap_resamples_whole_games(self):
        groups = np.repeat(np.arange(10), 5)
        numerator, denominator = np.ones(50), np.full(50, 2.)
        estimate, low, high = metrics.bootstrap(numerator, denominator, groups)
        self.assertEqual((estimate, low, high), (.5, .5, .5))
        numerator = np.repeat(np.arange(10) % 2, 5).astype(float)
        estimate, low, high = metrics.bootstrap(numerator, np.ones(50), groups)
        self.assertEqual(estimate, .5)
        self.assertLess(low, .5)
        self.assertGreater(high, .5)

    def test_the_decision_gate_needs_variance_and_a_brier_gain_with_an_interval_above_zero(self):
        frames = self.frames()
        reference = np.full(len(frames['value']), .5)
        verdict = metrics.decision_gates(frames, reference)
        brier = verdict['checks']['brier_gain_over_reference']
        self.assertTrue(brier['passed'], brier)
        self.assertGreater(brier['interval'][0], 0.)
        self.assertTrue(verdict['all_passed'], verdict)
        # The reference itself is no 10 % improvement; no reference is no pass.
        self.assertFalse(metrics.decision_gates(frames, frames['value'].copy())['checks']['brier_gain_over_reference']['passed'])
        self.assertIsNone(metrics.decision_gates(frames)['all_passed'])
        weak = metrics.decision_gates(self.frames(good=False), reference)
        self.assertFalse(weak['checks']['explained_variance_certified_decisions']['passed'])
        self.assertFalse(weak['all_passed'])

    def test_calibration_cells_need_enough_frames_and_a_cell_without_them_is_no_pass(self):
        frames = self.frames(games=40, per=60)
        small = metrics.calibration_cells(frames, min_frames=5000)
        self.assertIsNone(small['passed'])
        self.assertEqual(small['cells_read'], 0)
        cells = metrics.calibration_cells(frames, min_frames=50)
        self.assertEqual(len(cells['cells']), 2 * 3 * 2)
        self.assertTrue(cells['cells_read'] >= 6)
        self.assertEqual(cells['passed'], all(cell['passed'] is not False for cell in cells['cells'].values())
                         if cells['cells_read'] else None)
        bad = dict(frames, value=np.clip(1 - frames['value'], .01, .99))
        self.assertFalse(metrics.calibration_cells(bad, min_frames=50)['passed'])

    def test_the_prior_from_format_seats_and_pilot_class_is_beaten_by_15_percent_or_not(self):
        frames = self.frames()
        prior = metrics.fit_prior(frames)
        self.assertEqual(set(prior['table']), {('duel', 2, 0), ('ffa', 2, 0)})
        verdict = metrics.prior_gate(frames, prior)
        self.assertTrue(verdict['passed'], verdict)
        # A critic no better than the prior gains nothing.
        same = dict(frames, value=metrics.prior_values(prior, frames).astype(np.float32))
        self.assertFalse(metrics.prior_gate(same, prior)['passed'])

    def test_drift_is_the_mean_step_of_v_within_a_history_by_format_and_phase(self):
        frames = self.frames(games=20, per=300)
        flat = dict(frames, value=np.full(len(frames['value']), .4, dtype=np.float32))
        verdict = metrics.drift(flat, min_frames=100)
        self.assertEqual(verdict['max_abs_mean_step'], 0.)
        self.assertTrue(verdict['passed'])
        # A value that climbs .01 per frame drifts; frames of different histories never count as steps.
        ramp = dict(frames, value=(.2 + .01 * frames['position'] * 0 + .0025 * frames['position']).astype(np.float32))
        up = metrics.drift(ramp, min_frames=100)
        self.assertAlmostEqual(up['max_abs_mean_step'], .0025, places=4)
        self.assertFalse(up['passed'])
        self.assertIsNone(metrics.drift(flat, min_frames=10 ** 6)['passed'])

    def test_calibration_fits_each_group_and_takes_off_a_groups_offset(self):
        rng = np.random.default_rng(5)
        n = 40000
        value = rng.uniform(.05, .95, n)
        fmt = np.where(np.arange(n) % 2 == 0, 'commander', 'standard')
        # Commander's outcomes run below its V (a logit offset of -.6), standard's match it.
        truth = 1 / (1 + np.exp(-(metrics.logit(value) - np.where(fmt == 'commander', .6, 0.))))
        frames = dict(value=value.astype(np.float32), outcome=(rng.uniform(size=n) < truth).astype(np.float32),
                      format=fmt, seats=np.full(n, 4.), kind=np.where(np.arange(n) % 3 == 0, 'decision', 'passive'))
        tables = metrics.fit_calibration(frames, levels=(('format',), ()), min_frames=1000)
        a, b = tables[0]['table']['commander']
        self.assertAlmostEqual(a, 1., delta=.1)
        self.assertAlmostEqual(b, -.6, delta=.1)
        self.assertEqual(set(tables[1]['table']), {''})
        calibrated = metrics.apply_calibration(tables, frames)
        here = fmt == 'commander'
        before = metrics.calibration_error(value[here], frames['outcome'][here])
        after = metrics.calibration_error(calibrated[here], frames['outcome'][here])
        self.assertGreater(before, .08)
        self.assertLess(after, .03)
        # A frame's stage is its place in its history, bucketed.
        staged = dict(frames, position=np.array([0, 24, 25, 799, 800, 5000] * (n // 6) + [0] * (n % 6)))
        self.assertEqual(list(metrics.group_keys(staged, ('format', 'stage'))[:6]),
                         ['commander|0', 'standard|0', 'commander|1', 'standard|5', 'commander|6', 'standard|6'])
        # A group under min_frames takes the next coarser level's fit.
        sparse = metrics.fit_calibration(frames, levels=(('format', 'kind'), ()), min_frames=n)
        self.assertEqual(sparse[0]['table'], {})
        np.testing.assert_allclose(metrics.apply_calibration(sparse, frames),
                                   metrics.apply_calibration([sparse[1]], frames))

    def test_teacher_ranks_are_by_class_at_covered_decisions_with_three_or_more_candidates(self):
        frames = self.frames()
        frames['own'] = np.where(frames['group'] % 3 == 0, 1., 0.)
        frames['rank'] = np.where(frames['decision'], np.where(frames['own'] == 1, 0., 2.), -1.).astype(np.float32)
        ranks = metrics.teacher_ranks(frames, ['baylee', 'llm:t@low'])
        self.assertEqual(ranks['llm:t@low']['top1'], 1.)
        self.assertEqual(ranks['baylee']['top2'], 0.)
        gate = metrics.teacher_gate(ranks, 'llm:t@low')
        self.assertTrue(gate['passed'])
        self.assertTrue(gate['provisional'])
        self.assertIsNone(metrics.teacher_gate(ranks, 'house')['passed'])
        few = dict(frames, cands=np.full(len(frames['rank']), 2.))
        self.assertEqual(metrics.teacher_ranks(few, ['baylee', 'llm:t@low']), {})


def write_markers(data, decks, seated=None):
    """convert4's ready markers with each game's `seated_decks` and, where given, `seated_pilots`."""
    (data / 'ready').mkdir()
    for game, deck in decks.items():
        entry = dict(game_id=game, seated_decks=deck)
        if seated is not None:
            entry['seated_pilots'] = seated(game)
        (data / 'ready' / f'game-{game:06d}.json').write_text(json.dumps(entry))


def fold_of_game(game):
    return crossfit.fold_of(crossfit.deal_key(None, [f'deal-{game}', 'house']))


class Driver(unittest.TestCase):
    """A fold-A critic over two collections whose seats pilots named: the newest (domain 0: Baylee
    against the house) and another (domain 1: language-model and house seats)."""

    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = cls.root = Path(cls.directory.name)
        for name in 'ab':
            (root / name).mkdir()
        cls.newest, cls.source, cls.admission = write_collection(root / 'a', small_net(814))
        decks = {game: [f'deal-{game}', 'house'] for game in range(GAMES)}
        write_markers(cls.newest, decks, lambda game: ['baylee', 'house'])
        cls.other, _, _ = write_collection(root / 'b', small_net(814), seed=9, house_games=(1, 2))
        write_markers(cls.other, decks, lambda game: ['house' if game in (1, 2) else 'llm:test@low', 'baylee'])
        folds = [fold_of_game(game) for game in range(GAMES)]
        # The fold whose newest games hold at least one game id 0 modulo 4 out.
        cls.fold = next(fold for fold in 'AB' if any(f == fold and game % 4 == 0 for game, f in enumerate(folds)))
        cls.rated_fold = 'B' if cls.fold == 'A' else 'A'
        cls.out, cls.rates = root / 'critic' / 'net.pt', root / 'rates.npz'
        cls.arguments = ['--init', str(cls.source), '--data', f'{cls.newest}=1:4:0', '--data',
                         f'{cls.other}=0.5:0:1:all', '--deck-hold-out-every', '0', '--holdout-floor', '0', '--hold-by', 'game', '--epochs', '2',
                         '--histories-per-step', '3', '--lanes', '2', '--unroll', '3', '--lr', '1e-3',
                         '--intercept-lr', '.1', '--loader-workers', '0', '--device', 'cpu', '--seed', '3',
                         '--min-cell-frames', '5', '--bootstrap-draws', '50', '--fold', cls.fold]
        with redirect_stdout(io.StringIO()):
            cls.report = main(cls.arguments + ['--out', str(cls.out), '--rate-out', str(cls.rates),
                                               '--report', str(root / 'report.json')])

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def test_pilot_classes_folds_and_the_report(self):
        report = self.report
        newest, other = report['sets']
        self.assertEqual(newest['pilot_classes'], {'baylee': GAMES})
        self.assertEqual(newest['opponent_classes'], {'house': GAMES})
        self.assertEqual(other['pilot_classes'], {'house': 2, 'llm:test@low': GAMES - 2})
        mine = [game for game in range(GAMES) if fold_of_game(game) == self.fold]
        for entry in (newest, other):
            split = {name: value['histories'] for name, value in entry['splits'].items()}
            self.assertEqual(sum(split.values()), GAMES)
            self.assertEqual(split[C.OTHER_FOLD], GAMES - len(mine))
        # Where the sources are not there to name a format, the report says so.
        self.assertEqual(newest['games_with_a_recorded_format'], 0)
        self.assertEqual(newest['formats'], {'unknown': GAMES})
        self.assertEqual(report['fold']['fold'], self.fold)
        self.assertEqual(sum(report['fold']['deals'].values()), 2 * GAMES)
        self.assertEqual(report['sets'][0]['deal_key_basis']['decks_only'], GAMES)
        self.assertEqual(set(report['gates']), {'step_a', 'decision_frames', 'calibration_cells', 'prior', 'drift',
                                                'teacher_rank', 'per_format'})
        # The cells are tiny (--min-cell-frames 5): the drift gate is read, and a random net drifts.
        self.assertGreater(report['gates']['drift']['max_abs_mean_step'], 0.)
        self.assertIs(report['gates']['drift']['passed'], report['gate2_passed'])
        self.assertIsInstance(report['gate2_passed'], bool)
        self.assertIsNot(report['gate1_passed'], True)
        self.assertIn('unknown', report['gates']['per_format'])
        self.assertTrue(json.loads((self.root / 'report.json').read_text())['checkpoint_sha256'])
        self.assertIn('gate 2', (self.root / 'report.txt').read_text())
        # Offsets: Baylee's seat has none; the house and the model have their own.
        offsets = report['pilot_offsets']
        self.assertEqual(offsets['own_value']['baylee'], 0.)
        self.assertNotEqual(offsets['own_value']['house'], 0.)
        self.assertNotEqual(offsets['own_move']['llm:test@low'], 0.)

    def test_the_checkpoint_keeps_the_nets_state_dict_and_carries_the_heads_beside_it(self):
        saved = torch.load(self.out, map_location='cpu', weights_only=False)
        source = torch.load(self.source, map_location='cpu', weights_only=False)
        self.assertEqual(set(saved['state_dict']), set(source['state_dict']))
        load_policy(saved, CPU)       # strict: --critic-checkpoint reads it unchanged
        heads = saved[HEADS_KEY]
        self.assertEqual(heads['fold'], self.fold)
        self.assertEqual(heads['pilots']['classes'], ['baylee', 'house', 'llm:test@low'])
        self.assertGreater(float(heads['adv_head']['body.2.weight'].abs().max()), 0.)
        self.assertEqual(heads['domain'][0].item(), 0.)
        # The candidate path trains with the head here (the move reads it); the policy's pointer layers do not.
        moved = {key for key, value in saved['state_dict'].items() if not torch.equal(value, source['state_dict'][key])}
        self.assertTrue(any(key.startswith('cand_scorer.') for key in moved))
        self.assertEqual(self.report['parameters']['untouched'] + self.report['parameters']['trained'],
                         len(list(load_policy(saved, CPU).parameters())))

    def test_rate_mode_writes_the_other_folds_frames_and_nothing_of_its_own(self):
        with np.load(self.rates, allow_pickle=False) as file:
            arrays = {name: file[name] for name in file.files if name != 'meta'}
            meta = json.loads(str(file['meta']))
        self.assertEqual(set(arrays), set(rates.COLUMNS))
        self.assertEqual(meta['kind'], rates.KIND)
        self.assertEqual(meta['fold'], self.fold)
        self.assertEqual(meta['critic_sha256'], self.report['checkpoint_sha256'])
        self.assertEqual(meta['classes'], ['baylee', 'house', 'llm:test@low'])
        self.assertEqual([entry['path'] for entry in meta['sources']], [str(self.newest), str(self.other)])
        theirs = {game for game in range(GAMES) if fold_of_game(game) == self.rated_fold}
        self.assertTrue(theirs)
        for source in (0, 1):
            here = arrays['source'] == source
            self.assertEqual(set(arrays['game'][here].tolist()), theirs)
        frames = self.report['rates']['frames']
        self.assertEqual(len(arrays['v']), frames)
        self.assertEqual(len({len(value) for value in arrays.values()}), 1)
        covered = arrays['covered'].astype(bool)
        self.assertTrue(covered.any())
        self.assertTrue(np.isfinite(arrays['q'][covered]).all())
        self.assertTrue(np.isnan(arrays['q'][~covered]).all())
        np.testing.assert_allclose(arrays['advantage'][covered], (arrays['q'] - arrays['v'])[covered], atol=1e-6)
        self.assertTrue((arrays['decision'][covered] == 1).all())
        # The key is unique per frame.
        key = set(zip(arrays['source'].tolist(), arrays['game'].tolist(), arrays['seat'].tolist(),
                      arrays['cursor'].tolist()))
        self.assertEqual(len(key), frames)
        # The classes of the second set: the house's two games, the model's the rest.
        names = np.array(meta['classes'])[arrays['own']]
        second = arrays['source'] == 1
        self.assertEqual({int(g): n for g, n in zip(arrays['game'][second], names[second])},
                         {game: 'house' if game in (1, 2) else 'llm:test@low' for game in theirs})
        # Offsets were applied to the offset columns only.
        self.assertFalse(np.allclose(arrays['v_offset'][second], arrays['v'][second]))
        first = arrays['source'] == 0
        np.testing.assert_allclose(arrays['v_offset'][first], arrays['v'][first], atol=1e-6)

    def test_rate_only_rates_the_same_frames_from_the_saved_critic(self):
        again = self.root / 'again.npz'
        with redirect_stdout(io.StringIO()):
            report = main(['--init', str(self.out), '--rate-only', '--rate-out', str(again), '--rate-data',
                           f'{self.newest}=net', '--rate-data', f'{self.other}=all', '--lanes', '2', '--unroll', '3',
                           '--loader-workers', '0', '--device', 'cpu'])
        self.assertEqual(report['fold_rated'], self.rated_fold)
        with np.load(self.rates) as first, np.load(again) as second:
            for name in ('game', 'seat', 'cursor', 'source'):
                np.testing.assert_array_equal(first[name], second[name], err_msg=name)
            np.testing.assert_allclose(first['v'], second['v'], atol=1e-5)
            np.testing.assert_allclose(first['q'], second['q'], atol=1e-5, equal_nan=True)
        # A critic trained without a fold has nothing it may rate.
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, 'trained with --fold'):
            main(['--init', str(self.source), '--rate-only', '--rate-out', str(again), '--rate-data', str(self.newest),
                  '--device', 'cpu'])

    def test_measure_only_reads_the_runs_own_splits_again_and_reports_a_calibrated_reading(self):
        path = self.root / 'measure.json'
        with redirect_stdout(io.StringIO()):
            report = main(self.arguments + ['--init', str(self.out), '--measure-only', '--report', str(path)])
        again = report['raw']['summaries']['game_hold_out']
        for name in ('frames', 'brier', 'explained_variance', 'calibration_error_10_bins'):
            self.assertAlmostEqual(again[name], self.report['after']['game_hold_out'][name], places=5, msg=name)
        self.assertEqual(report['calibration'][-1]['fields'], [])
        self.assertIn('gate1_passed', report['calibrated'])
        self.assertEqual(json.loads(path.read_text())['fold'], self.fold)
        self.assertIn('[calibrated]', path.with_suffix('.txt').read_text())
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, 'checkpoint of a --fold'):
            main(self.arguments[:-1] + [self.rated_fold, '--init', str(self.out), '--measure-only', '--report', str(path)])

    def test_the_two_folds_are_disjoint_and_cover_every_deal(self):
        parts = []
        for path, seats in ((self.newest, 'net'), (self.other, 'all')):
            dataset = D.TrajectoryDataset4(path, unroll_len=3)
            self.addCleanup(dataset.store.close)
            parts.append(C.open_part(C.Spec(path, seats=seats), dataset))
        seen = {}
        for fold in 'AB':
            C.assign_splits(parts, [], True, fold)
            seen[fold] = {(number, game) for number, part in enumerate(parts)
                          for game, split in zip(part.games, part.splits) if split != C.OTHER_FOLD}
        self.assertFalse(seen['A'] & seen['B'])
        self.assertEqual(len(seen['A'] | seen['B']), len(parts[0].games) + len(parts[1].games))


class Legacy(unittest.TestCase):
    def test_without_seated_pilots_the_headers_say_who_answered_and_a_fold_needs_a_deal(self):
        torch.set_num_threads(1)
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        data, _, _ = write_collection(root, small_net(814), house_games=(1, 2))
        decks = {game: [f'deal-{game}', 'house'] for game in range(GAMES)}
        write_markers(data, decks)
        dataset = D.TrajectoryDataset4(data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        part = C.open_part(C.Spec(data, seats='all'), dataset)
        classes = dict(zip(part.games, part.classes))
        self.assertEqual(classes[1], ('house', 'unknown'))
        self.assertEqual(classes[2], ('house', 'unknown'))
        self.assertEqual({classes[game] for game in range(GAMES) if game not in (1, 2)}, {('baylee', 'unknown')})
        # A net-seats set drops the house's histories as before.
        net = C.open_part(C.Spec(data, seats='net'), dataset)
        self.assertEqual(sorted(net.games), [0, 3, 4, 5, 6, 7, 8])
        self.assertEqual(part.deal_basis['decks_only'], GAMES)
        # No marker at all: the deal is unknown, and a fold would be a split by game id.
        part.deal_basis = dict(part.deal_basis, none=3)
        with self.assertRaisesRegex(ValueError, 'would be a split by game id'):
            C.assign_splits([part], [], True, 'A')
        self.assertEqual(C.assign_splits([part], [], True), {})


class Duplicates(unittest.TestCase):
    def test_byte_identical_games_of_one_deal_are_dropped_from_the_later_set_only(self):
        root = Path(tempfile.mkdtemp())
        self.addCleanup(lambda: __import__('shutil').rmtree(root, ignore_errors=True))
        for name in 'abc':
            (root / name).mkdir()
        decks = {game: [f'deal-{game}', 'house'] for game in range(GAMES)}
        paths = []
        for name, seed in (('a', 5), ('b', 5), ('c', 6)):
            data, _, _ = write_collection(root / name, small_net(814), seed=seed)
            write_markers(data, decks, lambda game: ['baylee', 'house'])
            paths.append(data)
        parts = []
        for path in paths:
            dataset = D.TrajectoryDataset4(path, unroll_len=3)
            self.addCleanup(dataset.store.close)
            parts.append(C.open_part(C.Spec(path), dataset))
        self.assertEqual(crossfit.history_digest(parts[0].dataset, parts[0].histories[0]),
                         crossfit.history_digest(parts[1].dataset, parts[1].histories[0]))
        self.assertNotEqual(crossfit.history_digest(parts[0].dataset, parts[0].histories[0]),
                            crossfit.history_digest(parts[2].dataset, parts[2].histories[0]))
        dropped = crossfit.drop_duplicates(parts)
        self.assertEqual(list(dropped.values()), [0, GAMES, 0])
        self.assertEqual((len(parts[0].histories), len(parts[1].histories), len(parts[2].histories)),
                         (GAMES, 0, GAMES))
        self.assertEqual(len(parts[1].games), len(parts[1].deals))


class Siblings(unittest.TestCase):
    def test_relative_seats_map_back_to_absolute_ones_by_the_viewer(self):
        from critic5.fit import relative_outcomes
        feat = seats([[(1, 1, 0, 0)] * 3, [(1, 1, 0, 0)] * 2]).unsqueeze(1)
        siblings = torch.tensor([[.1, .2, .3, float('nan'), 0, 0, 0, 0], [.7, .9, 0, 0, 0, 0, 0, 0]])
        got = relative_outcomes(siblings, torch.tensor([1, 1]), feat)
        # Viewer in seat 1 of 3: relative 0, 1, 2 are absolute 1, 2, 0; of 2: absolute 1, 0.
        torch.testing.assert_close(got[0, 0, :3], torch.tensor([.2, .3, .1]))
        torch.testing.assert_close(got[1, 0, :2], torch.tensor([.9, .7]))
        self.assertTrue(bool(torch.isnan(got[:, :, 3:]).all()))


def two_layer_net(seed):
    torch.manual_seed(seed)
    return M5.PlayerNet5(M5.Config5(d_model=32, n_heads=4, n_layers=2, d_ff=64, relational_revision=2,
                                  candidate_context_revision=2)).eval()


class Tower(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = cls.root = Path(cls.directory.name)
        cls.data, cls.source, _ = write_collection(root, two_layer_net(7))
        write_markers(cls.data, {game: [f'deal-{game}', 'house'] for game in range(GAMES)},
                      lambda game: ['baylee', 'house'])
        cls.arguments = ['--init', str(cls.source), '--data', f'{cls.data}=1:4:0', '--deck-hold-out-every', '0', '--holdout-floor', '0', '--hold-by', 'game',
                         '--epochs', '1', '--histories-per-step', '3', '--lanes', '2', '--unroll', '3',
                         '--loader-workers', '0', '--device', 'cpu', '--seed', '3', '--lr-lower', '1e-3',
                         '--lr-upper', '1e-3', '--lr-heads', '1e-3', '--min-cell-frames', '5', '--bootstrap-draws', '20']

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def moved(self, *extra):
        out = self.root / f'tower-{len(list(self.root.iterdir()))}.pt'
        with redirect_stdout(io.StringIO()):
            report = main(self.arguments + ['--out', str(out), *extra])
        saved = torch.load(out, map_location='cpu', weights_only=False)
        source = torch.load(self.source, map_location='cpu', weights_only=False)
        return report, {key for key, value in saved['state_dict'].items()
                        if not torch.equal(value, source['state_dict'][key])}

    def test_tower_mode_trains_the_upper_layers_the_thinking_block_and_the_heads_only(self):
        report, moved = self.moved('--critic-train-layers', '2-2')
        self.assertEqual(report['settings']['tower'], [2, 2])
        self.assertEqual(report['settings']['tower_modules'],
                         ['trunk_layers.1', 'trunk_norm', 'h_norm', 'thinking_block', 'seat_value_head'])
        # The upper layer learns although everything below it is frozen (non-reentrant checkpoints
        # let gradients through a frozen input).
        self.assertTrue(any(key.startswith('trunk_layers.1.') for key in moved))
        self.assertTrue(any(key.startswith('seat_value_head.') for key in moved))
        allowed = ('trunk_layers.1.', 'trunk_norm.', 'h_norm.', 'thinking_block.', 'seat_value_head.')
        self.assertEqual({key for key in moved if not key.startswith(allowed)}, set())
        self.assertGreater(float(report['epochs'][0]['grad_norm_mean']), 0.)

    def test_the_whole_net_is_the_default_and_a_tower_past_the_last_layer_is_refused(self):
        report, moved = self.moved()
        self.assertIsNone(report['settings']['tower'])
        self.assertTrue(any(key.startswith('trunk_layers.0.') for key in moved))
        self.assertTrue(any(key.startswith('global_proj.') for key in moved))
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, 'has 2 trunk layers'):
            main(self.arguments + ['--out', str(self.root / 'x.pt'), '--critic-train-layers', '2-3'])

    def test_each_group_has_its_own_learning_rate(self):
        from types import SimpleNamespace
        from critic5.driver import build_heads, optimizer_groups
        net = two_layer_net(7)
        heads = build_heads(pilots.Vocabulary(['house']), 2, 32, CPU)
        args = SimpleNamespace(lr_lower=1e-5, lr_upper=3e-5, lr_heads=1e-4, intercept_lr=1e-2, weight_decay=0.)
        groups = optimizer_groups(net, heads, args)
        self.assertEqual([group['lr'] for group in groups], [1e-5, 3e-5, 1e-4, 1e-4, 1e-2])
        names = {id(parameter): name for name, parameter in net.named_parameters()}
        lower, upper, value = ({names[id(p)] for p in group['params']} for group in groups[:3])
        self.assertTrue(any(name.startswith('trunk_layers.0.') for name in lower))
        self.assertTrue(any(name.startswith('trunk_layers.1.') for name in upper))
        self.assertIn('thinking_block', {name.split('.')[0] for name in upper})
        self.assertTrue(all(name.startswith('seat_value_head.') for name in value))
        self.assertFalse(any(name.startswith('trunk_layers.1.') for name in lower))


class Search(unittest.TestCase):
    def test_the_pairwise_term_joins_the_roots_whose_menus_match_and_trains_the_head(self):
        from critic5.fit import Settings
        from critic5.search import SearchLabels
        from training4.advantage import SIDECAR_CONTRACT, SIDECAR_INDEX, SIDECAR_ITEM, SearchAdvantage
        torch.set_num_threads(1)
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        data, source, _ = write_collection(root, small_net(814))
        write_markers(data, {game: [f'deal-{game}', 'house'] for game in range(GAMES)}, lambda game: ['baylee', 'house'])
        index, items = np.zeros(2, dtype=SIDECAR_INDEX), np.zeros(6, dtype=SIDECAR_ITEM)
        index['game'], index['seat'], index['root_cursor'] = [3, 5], 0, 1
        index['n_cand'], index['offset'], index['own_idx'] = [3, 3], [0, 3], [0, 1]
        for field in ('choice4_idx', 'half_a_idx', 'half_b_idx'):
            index[field] = 0xFFFFFFFF
        items['searched'], items['SE'], items['A'] = 1, .1, [0, .2, -.1, .1, 0, -.2]
        sidecar = root / 'data' / 'search-advantage'
        sidecar.mkdir()
        index.tofile(sidecar / 'index.bin')
        items.tofile(sidecar / 'cands.bin')
        (sidecar / 'header.json').write_text(json.dumps(dict(contract=SIDECAR_CONTRACT)))
        self.assertEqual(len(SearchAdvantage.load(sidecar).index), 2)
        dataset = D.TrajectoryDataset4(data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        part = C.open_part(C.Spec(data), dataset)
        C.assign_splits([part], [])
        mixture = C.Mixture([part])
        labels = SearchLabels.load([part])
        # The segment holding game 3's frame at cursor 1.
        record = next(row for row in range(len(dataset.store.index))
                      if (int(dataset.store.index[row]['game']), int(dataset.store.index[row]['cursor'])) == (3, 1))
        segment = next(number for number, rows in enumerate(dataset.segments) if record in rows.tolist())
        t = dataset.segments[segment].tolist().index(record)
        q = torch.tensor([[.3, -.2, .9]], requires_grad=True)
        menu = torch.ones(1, 3, dtype=torch.bool)
        total = labels.loss(mixture, [segment], t, q, menu, torch.tensor([True]), CPU)
        prob = torch.sigmoid(q)
        weight = 1 / (.1 ** 2 + H.TAU ** 2)
        want = weight * ((prob[0, 1] - prob[0, 0]) - .2) ** 2 + weight * ((prob[0, 2] - prob[0, 0]) + .1) ** 2
        torch.testing.assert_close(total, want)
        self.assertEqual((labels.joined, labels.skipped), (1, 0))
        total.backward()
        self.assertGreater(float(q.grad.abs().sum()), 0.)
        # A menu of another length, a house seat (not usable) and an unsearched frame add nothing.
        zero = labels.loss(mixture, [segment], t, q, torch.tensor([[True, True, False]]), torch.tensor([True]), CPU)
        self.assertEqual((float(zero), labels.skipped), (0., 1))
        self.assertEqual(float(labels.loss(mixture, [segment], t, q, menu, torch.tensor([False]), CPU)), 0.)
        self.assertEqual(float(labels.loss(mixture, [segment], 0 if t else 1, q, menu, torch.tensor([True]), CPU)), 0.)
        with self.assertRaisesRegex(ValueError, 'none of the datasets'):
            SearchLabels.load([part.__class__(part.spec, type('D', (), dict(data_dir=root / 'nowhere'))(), [], [], {}, 0)])
        self.assertTrue(Settings(search=labels).search is labels)


if __name__ == '__main__':
    unittest.main()
