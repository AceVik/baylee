"""The advantages' value baseline: a head-only pre-fit on the collection (`recurrent_ppo4.critic`)
and a separately trained critic network (`prepare_policy_targets(critic=...)`)."""
import copy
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
import model5 as M
from policy_math4 import action_logprob_and_kl
from policy_training4.targets import ACTION_PROBABILITY_CONTRACT, prepare_policy_targets
from recurrent_ppo4 import critic as C
from recurrent_ppo4.collection import stream_collection_batches
from recurrent_ppo4.forward import advance, episode_prefixes
from test_policy_training4 import assert_state_equal
from test_recurrent4 import write_dataset
from test_structure4 import small_forest
from value_calibration4.checkpoint import file_digest

GAMES = 9  # game 7 is held out
WIDTH = 32


def small_net(seed, d_model=WIDTH):
    torch.manual_seed(seed)
    return M.PlayerNet5(M.Config5(d_model=d_model, n_heads=4, n_layers=1, d_ff=64,
                                  relational_revision=2, candidate_context_revision=2)).eval()


def save_net(net, path, forest, encoder=7):
    net.attach_structure(forest)
    torch.save(dict(config=net.cfg.to_dict(), model_version=5, model_family='v5',
                    architecture=M.architecture_for_config(net.cfg), encoder_version=encoder,
                    trajectory_version=M.TRAJECTORY_VERSION, sampling_version=M.SAMPLING_VERSION,
                    structure=forest, state_dict=net.state_dict()), path)


def write_collection(root, net, seed=5, house_games=(), edit=None):
    """Nine one-seat learner games of two present seats, decisions at odd cursors with the net's
    own probabilities, outcomes the side's win, and a source checkpoint with its admission.
    `seed` draws the features; the house answers `house_games` without a probability; `edit`
    may change each step before its probability is recorded."""
    data = root / 'data'
    data.mkdir()
    write_dataset(data, [5 + game % 3 for game in range(GAMES)], candidates=3)
    forest = small_forest()
    net.attach_structure(forest)
    with gzip.open(data / 'train/steps.jsonl.gz', 'rt') as stream:
        rows = [json.loads(line) for line in stream]
    generator = torch.Generator().manual_seed(seed)
    for row in rows:
        cursor, won = row['step_cursor'], float(row['game_id'] % 2 == 0)
        decision = cursor % 2 == 1
        house = row['game_id'] in house_games
        answered = decision and not house
        seats = torch.zeros(8, M.SEAT_FEAT_WIDTH)
        seats[0, [M.SEAT_FEAT_PRESENT, M.SEAT_FEAT_SELF]] = 1
        seats[1, [M.SEAT_FEAT_PRESENT, M.SEAT_FEAT_OPPONENT]] = 1
        row.update(is_decision=decision, outcome=won)
        row['state'].update(entity_feat=torch.randn(2, M.ENTITY_FEAT_WIDTH, generator=generator).tolist(),
                            entity_card_ids=[M.UNKNOWN_CARD] * 2, entity_rule_refs=[[], []],
                            edges=[[9, 10, 0], [10, 9, 1]], seat_feat=seats.tolist(),
                            global_feat=(torch.randn(M.GLOBAL_FEAT_WIDTH, generator=generator) + won).tolist())
        row.update(cand_feat=torch.randn(3, M.CAND_FEAT_WIDTH, generator=generator).tolist(),
                   cand_entity_idx=[0, 1, -1], cand_rel_seat_idx=[-1] * 3, cand_rule_refs=[[], [], []],
                   target={'single_idx': cursor % 3, 'scalar_norm': 0.},
                   provenance={'source': 'House' if house else 'Net', 'has_logprob': answered,
                               'behavior_logprob': 0., 'temperature': .7, 'thinking_steps': 2 if answered else 0})
        if edit is not None:
            edit(row)

    def write_rows():
        with gzip.open(data / 'train/steps.jsonl.gz', 'wt') as stream:
            for row in rows:
                stream.write(json.dumps(row) + '\n')
    write_rows()
    meta = json.loads((data / 'meta.json').read_text())
    meta.update(policy_provenance_version=2, action_probability_contract=ACTION_PROBABILITY_CONTRACT)
    (data / 'meta.json').write_text(json.dumps(meta))
    dataset = D.TrajectoryDataset4(data, unroll_len=3)
    bykey = {(row['game_id'], row['seat'], row['step_cursor']): row for row in rows}
    with torch.no_grad():
        net.clear_structure()
        net.prepare_structure()
        for trajectory in dataset.trajectories:
            h = torch.zeros(1, 9, WIDTH)
            for index in trajectory:
                host = D.collate_trajectories([dataset[index]])
                outputs, h = advance(net, host, h, torch.device('cpu'))
                for t, record in enumerate(dataset.segments[index]):
                    key = dataset.store.index[int(record)]
                    row = bykey[(int(key['game']), int(key['seat']), int(key['cursor']))]
                    if row['provenance']['has_logprob']:
                        row['provenance']['behavior_logprob'] = float(
                            action_logprob_and_kl(*outputs[t][1:4], *outputs[t][1:4], host, t)[0][0])
    net.clear_structure()
    dataset.store.close()
    write_rows()
    source = root / 'source.pt'
    save_net(net, source, forest)
    admission = root / 'admission.json'
    # A fixture receipt for the PyTorch consumer, never a real collection claim.
    admission.write_text(json.dumps(dict(
        version=1, admitted=True, source_checkpoint_sha256=file_digest(source),
        dataset_fingerprint=D.TrajectoryDataset4(data, unroll_len=3).fingerprint,
        collection_contract=dict(mode='raw', actor_role='learner', precision='float32', thinking_steps=2,
                                 temperature=.7, action_probability_contract=ACTION_PROBABILITY_CONTRACT),
        admitted_learner_histories=[dict(game_id=game, seat=0) for game in range(GAMES)],
        completed_games=GAMES, learner_histories=GAMES,
        decisions=sum(bool(row['provenance']['has_logprob']) for row in rows))))
    return data, source, admission


def policy_outputs(net, dataset):
    """Memory, candidate, pair and scalar outputs at every frame of the collection."""
    with torch.no_grad():
        try:
            return [output[:4] for _, _, outputs in stream_collection_batches(
                net, dataset, episode_prefixes(dataset), torch.device('cpu'), 2) for output in outputs]
        finally:
            net.clear_structure()


class CriticBaseline(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        self.device = torch.device('cpu')
        self.net = small_net(814)
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data, self.source, self.admission = write_collection(self.root, self.net)

    def dataset(self):
        dataset = D.TrajectoryDataset4(self.data, unroll_len=3)
        self.addCleanup(dataset.store.close)
        return dataset

    def prefit(self, net, dataset, steps=40, lr=1e-2):
        return C.critic_prefit(net, dataset, self.device, 2, steps, lr, 16, 1, 31)

    def test_only_the_value_head_moves_and_no_policy_output_does(self):
        dataset = self.dataset()
        state, outputs = copy.deepcopy(self.net.state_dict()), policy_outputs(self.net, dataset)
        report = self.prefit(self.net, dataset)
        moved = {key for key, value in self.net.state_dict().items() if not torch.equal(value, state[key])}
        self.assertEqual(moved, {key for key in state if key.startswith('seat_value_head.')})
        after = policy_outputs(self.net, dataset)
        self.assertEqual(len(after), len(outputs))
        for old, new in zip(outputs, after):
            for a, b in zip(old, new):
                self.assertTrue(torch.equal(a, b))
        self.assertGreater(report['probe_frames'], 0)
        self.assertTrue(all(parameter.grad is None for parameter in self.net.parameters()))

    def test_value_loss_drops_on_the_fit_histories(self):
        report = self.prefit(self.net, self.dataset())
        self.assertEqual((report['fit_histories'], report['hold_out_histories']), (8, 1))
        self.assertEqual(report['hold_out'], 'game % 8 == 7')
        self.assertGreater(report['hold_out_frames'], 0)
        self.assertLess(report['value_loss_after']['fit'], .5 * report['value_loss_before']['fit'])
        self.assertIsNotNone(report['value_loss_after']['hold_out'])

    def test_an_older_collection_is_fitted_and_this_one_is_the_hold_out_it_never_saw(self):
        older = self.root / 'older'
        older.mkdir()
        fit_data = D.TrajectoryDataset4(write_collection(older, small_net(815), seed=6, house_games=(2,))[0],
                                        unroll_len=3)
        self.addCleanup(fit_data.store.close)
        self.assertNotEqual(fit_data.fingerprint, self.dataset().fingerprint)
        # The house played game 2: its seat's values are not the net's.
        self.assertEqual(C.net_histories(fit_data), GAMES - 1)
        dataset, same = self.dataset(), self.prefit(copy.deepcopy(self.net), self.dataset())
        outputs = policy_outputs(self.net, dataset)
        report = C.critic_prefit(self.net, dataset, self.device, 2, 40, 1e-2, 16, 1, 31, fit_data=fit_data)
        for old, new in zip(outputs, policy_outputs(self.net, dataset)):
            self.assertTrue(all(torch.equal(a, b) for a, b in zip(old, new)))
        self.assertEqual((report['data'], report['fit_data_fingerprint']), ('older_collection', fit_data.fingerprint))
        self.assertEqual((report['fit_histories'], report['hold_out_histories']), (7, 1))
        self.assertEqual(report['collection_frames'], sum(len(dataset.segments[s]) for h in dataset.trajectories for s in h))
        # This collection's spread before the fit, as with the same-data fit.
        self.assertEqual(report['advantage_std_before_normalization'], same['advantage_std_before_normalization'])
        self.assertNotIn('collection', same['value_loss_after'])
        self.assertEqual(same['fit_gap_against'], 'hold_out')
        before, after = report['value_loss_before'], report['value_loss_after']
        self.assertLess(after['fit'], before['fit'])
        self.assertEqual(report['fit_gap_against'], 'collection')
        for moment, losses in (('before', before), ('after', after)):
            self.assertAlmostEqual(report['fit_gap_relative'][moment],
                                   (losses['collection'] - losses['fit']) / losses['fit'])
        self.assertEqual(report['fit_gap_within_2_percent'], abs(report['fit_gap_relative']['after']) <= .02)

    def test_the_source_spread_is_the_audit_of_the_unfitted_head_and_the_fit_is_repeatable(self):
        audit = prepare_policy_targets(copy.deepcopy(self.net), self.dataset(), self.device, batch_size=2, board_chunk=0)
        twin = copy.deepcopy(self.net)
        report = self.prefit(self.net, self.dataset())
        self.assertEqual(report['decisions'], audit['decisions_checked'])
        torch.testing.assert_close(report['advantage_std_before_normalization']['source'],
                                   audit['advantage_std_before_normalization'], rtol=1e-6, atol=0)
        fitted = prepare_policy_targets(self.net, self.dataset(), self.device, batch_size=2, board_chunk=0)
        self.assertNotEqual(fitted['advantage_std_before_normalization'], audit['advantage_std_before_normalization'])
        # A resume fits the very same head again: the fit draws from no global RNG.
        torch.manual_seed(1)
        self.prefit(twin, self.dataset())
        assert_state_equal(self, twin.state_dict(), self.net.state_dict())

    def test_a_moved_shared_layer_is_refused(self):
        real = C.fit

        def leaky(net, *args):
            real(net, *args)
            with torch.no_grad():
                net.h_norm.weight.add_(1e-3)
        with patch.object(C, 'fit', leaky), self.assertRaisesRegex(ValueError, 'moved the policy'):
            self.prefit(self.net, self.dataset())
        probe = C.policy_probe(self.net, self.dataset(), self.device, 2)
        before = probe()
        with torch.no_grad():
            self.net.seat_value_head[0].weight.add_(1.)
        self.assertTrue(all(torch.equal(a, b) for old, new in zip(before, probe()) for a, b in zip(old, new)))
        with torch.no_grad():
            self.net.h_norm.bias.add_(1e-3)
        self.assertFalse(all(torch.equal(a, b) for old, new in zip(before, probe()) for a, b in zip(old, new)))

    def test_a_critic_network_is_the_baseline_and_the_policy_keeps_every_other_target(self):
        critic = small_net(99, d_model=48)
        critic.attach_structure(small_forest())
        own = self.dataset()
        audit = prepare_policy_targets(self.net, own, self.device, batch_size=2, board_chunk=0)
        judged = self.dataset()
        report = prepare_policy_targets(self.net, judged, self.device, batch_size=2, board_chunk=0, critic=critic)
        for name in ('actor_mask', 'behavior_lp', 'returns', 'behavior_h'):
            np.testing.assert_array_equal(judged.ppo_cache[name], own.ppo_cache[name], err_msg=name)
        self.assertEqual((report['baseline'], report['decisions_checked']), ('critic_checkpoint', audit['decisions_checked']))
        self.assertEqual(report['own_value_head']['advantage_std_before_normalization'],
                         audit['advantage_std_before_normalization'])
        # The baseline is the critic's own value, from its own memory.
        values = np.zeros(own.ppo_cache['returns'].shape, dtype=np.float32)
        with torch.no_grad():
            for indices, batch, outputs in stream_collection_batches(
                    critic, judged, episode_prefixes(judged), self.device, 2):
                for lane, index in enumerate(indices):
                    if index >= 0:
                        values[index] = [float(output[4][lane]) for output in outputs]
        critic.clear_structure()
        mask = judged.ppo_cache['actor_mask']
        raw = (judged.ppo_cache['returns'] - values)[mask]
        expected = (raw - report['advantage_mean_before_normalization']) / report['advantage_std_before_normalization']
        np.testing.assert_allclose(judged.ppo_cache['advantages'][mask], expected, rtol=1e-5, atol=1e-5)
        np.testing.assert_allclose(raw.std(), report['advantage_std_before_normalization'], rtol=1e-4)


class CriticDriver(unittest.TestCase):
    def test_driver_binds_the_baseline_only_when_asked_and_resumes_exactly(self):
        from recurrent_ppo4.driver import main
        torch.set_num_threads(1)
        net = small_net(814)
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        data, source, admission = write_collection(root, net)
        base = ['train_rl4', '--init', str(source), '--rollout-data', str(data), '--admission', str(admission),
                '--batch-size', '2', '--unroll', '3', '--device', 'cpu', '--episode-batch', '3', '--lr', '1e-4',
                '--target-kl', '1']
        prefit = ('--critic-prefit-steps', '6', '--critic-prefit-batch', '8', '--critic-prefit-stride', '2',
                  '--critic-prefit-same-data')

        def run(output, steps, resume=False, extra=()):
            args = base + ['--out', str(output), '--max-steps', str(steps), *extra]
            if resume:
                args += ['--resume', str(output / 'last.pt')]
            printed = io.StringIO()
            with patch('sys.argv', args), redirect_stdout(printed), \
                    patch('recurrent_ppo4.checkpoint.native_verify_admission'), \
                    patch('recurrent_ppo4.checkpoint.native_source_digest', side_effect=file_digest):
                main()
            report = json.loads(printed.getvalue().strip().splitlines()[-1])
            return (None if '--audit-only' in extra else torch.load(output / 'net.pt', weights_only=False)), report

        plain, plain_report = run(root / 'plain', 1)
        self.assertNotIn('critic_prefit', plain['full_ppo_contract'])
        self.assertNotIn('critic_checkpoint_sha256', plain['full_ppo_contract'])
        self.assertNotIn('critic_prefit', plain_report['audit'])
        fitted, report = run(root / 'fitted', 2, extra=prefit)
        contract = fitted['full_ppo_contract']
        self.assertEqual(contract['critic_prefit'], dict(kind=C.KIND, steps=6, lr=1e-4, batch=8, frame_stride=2,
                                                         hold_out='game % 8 == 7', data='same_collection'))
        # Nothing else in the contract changes: an earlier experiment resumes as it was.
        self.assertEqual({k: v for k, v in contract.items() if k != 'critic_prefit'}, plain['full_ppo_contract'])
        spread = report['audit']['critic_prefit']['advantage_std_before_normalization']
        self.assertEqual(spread['source'], plain_report['audit']['advantage_std_before_normalization'])
        self.assertEqual(spread['fitted'], report['audit']['advantage_std_before_normalization'])
        # The advantages were computed after the fit, from the fitted head.
        self.assertNotEqual(spread['fitted'], spread['source'])
        self.assertEqual(fitted['full_ppo_progress']['attempts'], 2)
        # The audit alone reports the same fit, before any PPO step.
        _, audited = run(root / 'audited', 1, extra=(*prefit, '--audit-only'))
        self.assertEqual(audited['probability_replay']['critic_prefit'], report['audit']['critic_prefit'])
        self.assertFalse((root / 'audited').exists())
        # A run without the pre-fit does not resume with one, nor the other way round.
        mixed = root / 'mixed'
        mixed.mkdir()
        torch.save(torch.load(root / 'plain/last.pt', weights_only=False), mixed / 'last.pt')
        with self.assertRaisesRegex(ValueError, 'experiment contract differs'):
            run(mixed, 2, True, prefit)
        first, _ = run(root / 'resumed', 1, extra=prefit)
        self.assertEqual(first['full_ppo_progress']['attempts'], 1)
        resumed, _ = run(root / 'resumed', 2, True, prefit)
        assert_state_equal(self, resumed['state_dict'], fitted['state_dict'])
        assert_state_equal(self, resumed['optimizer'], fitted['optimizer'])
        # A separate critic: bound by its digest, refused with other rules or another encoder.
        critic = small_net(99)
        save_net(critic, root / 'critic.pt', small_forest())
        judged, judged_report = run(root / 'judged', 1, extra=('--critic-checkpoint', str(root / 'critic.pt')))
        self.assertEqual(judged['full_ppo_contract']['critic_checkpoint_sha256'], file_digest(root / 'critic.pt'))
        self.assertEqual(judged_report['audit']['baseline'], 'critic_checkpoint')
        self.assertEqual(judged_report['audit']['own_value_head']['advantage_std_before_normalization'],
                         plain_report['audit']['advantage_std_before_normalization'])
        # Both: the critic's head is pre-fit, the policy's own head stays the source's.
        both, both_report = run(root / 'both', 1, extra=(*prefit, '--critic-checkpoint', str(root / 'critic.pt')))
        self.assertEqual(both['full_ppo_contract']['critic_prefit'], contract['critic_prefit'])
        self.assertEqual(both['full_ppo_contract']['critic_checkpoint_sha256'], file_digest(root / 'critic.pt'))
        spread = both_report['audit']['critic_prefit']['advantage_std_before_normalization']
        self.assertEqual(spread['source'], judged_report['audit']['advantage_std_before_normalization'])
        self.assertNotEqual(spread['fitted'], spread['source'])
        self.assertEqual(both_report['audit']['own_value_head'], judged_report['audit']['own_value_head'])
        for name, forest, encoder in (('rules', {**small_forest(), 'dsl_source_sha256': 'other'}, 7),
                                      ('encoder', small_forest(), 8)):
            save_net(critic, root / f'{name}.pt', forest, encoder)
            with self.subTest(name), self.assertRaisesRegex(ValueError, 'Critic and rollout'):
                run(root / f'refused-{name}', 1, extra=('--critic-checkpoint', str(root / f'{name}.pt')))
        # An older collection: bound by its fingerprint. The same-data fit only when asked for.
        older = root / 'older'
        older.mkdir()
        older_data = write_collection(older, small_net(815), seed=6)[0]
        steps = prefit[:-1]
        aged, aged_report = run(root / 'aged', 1, extra=(*steps, '--critic-prefit-data', str(older_data)))
        bound = aged['full_ppo_contract']['critic_prefit']
        self.assertEqual(bound, {**contract['critic_prefit'],
                                 'data': D.TrajectoryDataset4(older_data, unroll_len=3).fingerprint})
        self.assertEqual(aged_report['audit']['critic_prefit']['fit_gap_against'], 'collection')
        with self.assertRaisesRegex(ValueError, 'is this collection'):
            run(root / 'itself', 1, extra=(*steps, '--critic-prefit-data', str(data)))
        for flags in (steps, ('--critic-prefit-same-data',), (*prefit, '--critic-prefit-data', str(older_data))):
            with self.subTest(flags), redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                run(root / 'misused', 1, extra=flags)


if __name__ == '__main__':
    unittest.main()
