"""The combat contracts (`injective_categorical_menu_exact_combat_v2` and
`injective_categorical_menu_exact_combat_mana_v3`) in the trainer: which recorded attackers' and
blockers' draws PPO reads, that it replays the probability the collector recorded for them, and
that data of the categorical contract trains as before. Each test runs under both: the mana
contract adds single choices the trainer replays as any categorical menu's."""
import math
import unittest

import numpy as np
import torch

import model4 as M
from policy_math4 import action_logprob_and_kl
from policy_training4.targets import (CATEGORICAL_CONTRACT, COMBAT_CONTRACT, COMBAT_CONTRACTS,
                                      MANA_CONTRACT, _bst4_choice,
                                      _raw_choice, actor_mask, prepare_policy_targets,
                                      probability_contract)
from test_policy_targets4 import Dataset, Frozen
from trajectory_store4 import pack_step_bst4

# One draw and the probability the collector's sampler records for it: entries taken where
# MASK is 1, a Bernoulli term at TEMPERATURE for each entry where FREE is 1 (the last is
# forced). The Rust samplers' sum for it is RECORDED to the bit
# (`features4::combat_probability_tests::the_trainers_replay_fixture_is_the_samplers_sum`).
LOGITS = (0.9, -0.3, 1.4)
MASK = (1, 0, 1)
FREE = (1, 1, 0)
TEMPERATURE = 0.7
RECORDED = -0.74573225
# The audit's tolerance (`prepare_policy_targets`); the replay is held far tighter here.
TOLERANCE = 1e-6


def frame(head, width):
    """One frame (B = U = 1) of a recorded combat draw on LOGITS as `policy_math4` reads it."""
    zeros = lambda: torch.zeros(1, 1, width)
    batch = dict(head=torch.tensor([[head]]), single_idx=torch.zeros(1, 1, dtype=torch.long),
                 temperature=torch.tensor([[TEMPERATURE]]),
                 cand_mask=torch.ones(1, 1, width, dtype=torch.bool),
                 pair_mask=torch.ones(1, 1, width, dtype=torch.bool),
                 cand_target_mask=zeros(), cand_free_mask=zeros(),
                 pair_target_mask=zeros(), pair_free_mask=zeros())
    prefix = 'cand' if head == 1 else 'pair'
    batch[prefix + '_target_mask'][0, 0] = torch.tensor(MASK, dtype=torch.float32)
    batch[prefix + '_free_mask'][0, 0] = torch.tensor(FREE, dtype=torch.float32)
    return batch


def step(head, **edits):
    """A recorded net decision of `head` as the converter writes it: three attackers' entries
    (head 1) or three blocker pairs over three entities (head 2)."""
    entities = 3
    out = dict(game_id=1, seat=0, step_cursor=0, turn=1, head=head, pending_kind={1: 5, 2: 6}[head],
               is_decision=True,
               state=dict(entity_feat=[[0.] * 4] * entities, entity_card_ids=[0] * entities,
                          entity_rule_refs=[[]] * entities,
                          seat_feat=np.zeros((8, M.SEAT_FEAT_WIDTH)).tolist(),
                          global_feat=[0.] * M.GLOBAL_FEAT_WIDTH, edges=[]),
               cand_feat=[[0.] * M.CAND_FEAT_WIDTH] * (3 if head == 1 else 0),
               cand_entity_idx=[-1] * (3 if head == 1 else 0),
               cand_rel_seat_idx=[-1] * (3 if head == 1 else 0),
               cand_rule_refs=[[]] * (3 if head == 1 else 0),
               pairs=[[0, 2], [1, 2], [0, 1]] if head == 2 else [],
               target=dict(single_idx=0, multi_mask=list(MASK), free_mask=list(FREE), scalar_norm=0.),
               provenance=dict(source='Net', has_logprob=True, temperature=TEMPERATURE,
                               behavior_logprob=RECORDED, thinking_steps=2),
               outcome=.5)
    for key, value in edits.items():
        if key in ('multi_mask', 'free_mask'):
            out['target'] = {**out['target'], key: value}
        else:
            out[key] = value
    return out


class Replay(unittest.TestCase):
    def test_the_recorded_probability_is_the_product_of_the_free_bernoulli_terms(self):
        exact = sum(math.log(1 / (1 + math.exp(-(1 if taken else -1) * logit / TEMPERATURE)))
                    for logit, taken, free in zip(LOGITS, MASK, FREE) if free)
        self.assertLess(abs(exact - RECORDED), TOLERANCE)

    def test_policy_math_replays_an_attacker_subset_and_a_blocker_assignment(self):
        logits = torch.tensor([LOGITS], dtype=torch.float32)
        for head in (1, 2):
            batch = frame(head, len(LOGITS))
            cand, pair = (logits, torch.zeros(1, 3)) if head == 1 else (torch.zeros(1, 3), logits)
            lp, kl = action_logprob_and_kl(cand, pair, torch.zeros(1), cand, pair, torch.zeros(1), batch, 0)
            with self.subTest(head=head):
                self.assertLess(abs(float(lp[0]) - RECORDED), TOLERANCE)
                self.assertEqual(float(kl[0]), 0.)
                # The forced entry contributes neither probability nor gradient.
                moved = logits.clone()
                moved[0, 2] = -50.
                cand, pair = (moved, pair) if head == 1 else (cand, moved)
                again, _ = action_logprob_and_kl(cand, pair, torch.zeros(1), cand, pair, torch.zeros(1),
                                                 batch, 0)
                self.assertEqual(float(again[0]), float(lp[0]))


class Selection(unittest.TestCase):
    def test_only_the_combat_contracts_select_a_combat_draw(self):
        for head, contract in ((head, contract) for head in (1, 2) for contract in COMBAT_CONTRACTS):
            recorded = step(head)
            blob = pack_step_bst4(recorded, {})
            with self.subTest(head=head, contract=contract):
                self.assertTrue(_raw_choice(recorded, contract))
                self.assertTrue(_bst4_choice(blob, contract))
                # The categorical contract reads exactly as before: no subset or pair draw.
                self.assertFalse(_raw_choice(recorded))
                self.assertFalse(_bst4_choice(blob))
                self.assertFalse(_bst4_choice(blob, CATEGORICAL_CONTRACT))
                # Without a probability, or another seat's, there is no draw to select.
                unclaimed = step(head, provenance={**recorded['provenance'], 'has_logprob': False})
                self.assertFalse(_bst4_choice(pack_step_bst4(unclaimed, {}), contract))
                house = step(head, provenance={**recorded['provenance'], 'source': 'House'})
                self.assertFalse(_raw_choice(house, contract))

    def test_a_combat_draw_the_trainer_cannot_replay_exactly_is_refused(self):
        bad = dict(
            question=dict(pending_kind=7),
            short_free_mask=dict(free_mask=[1, 1]),
            nothing_free=dict(free_mask=[0, 0, 0]),
            non_binary=dict(multi_mask=[2, 0, 1]))
        for head, contract in ((head, contract) for head in (1, 2) for contract in COMBAT_CONTRACTS):
            for name, edits in bad.items():
                recorded = step(head, **edits)
                with self.subTest(head=head, failure=name, contract=contract):
                    with self.assertRaises(ValueError):
                        _raw_choice(recorded, contract)
                    with self.assertRaises(ValueError):
                        _bst4_choice(pack_step_bst4(recorded, {}), contract)
        # A pair on an entity the frame does not hold would leave the replay.
        recorded = step(2, pairs=[[0, 2], [1, 3], [0, 1]])
        with self.assertRaisesRegex(ValueError, 'entities'):
            _raw_choice(recorded, COMBAT_CONTRACT)
        with self.assertRaisesRegex(ValueError, 'entities'):
            _bst4_choice(pack_step_bst4(recorded, {}), COMBAT_CONTRACT)

    def test_actor_mask_keeps_the_categorical_rows_and_adds_free_combat_draws(self):
        b = {k: torch.ones(1, 6, dtype=torch.bool) for k in ['step_valid', 'is_decision', 'has_logprob']}
        b.update(source_kind=torch.zeros(1, 6, dtype=torch.long), temperature=torch.ones(1, 6),
                 head=torch.tensor([[0, 0, 1, 1, 2, 3]]),
                 cand_mask=torch.tensor([[[1, 0], [1, 1], [1, 0], [1, 1], [1, 1], [1, 1]]], dtype=torch.bool),
                 pair_mask=torch.tensor([[[1, 1]] * 6], dtype=torch.bool),
                 cand_free_mask=torch.tensor([[[0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 1]]]),
                 pair_free_mask=torch.tensor([[[0, 0], [0, 0], [0, 0], [0, 0], [0, 1], [1, 1]]]))
        old = (b['step_valid'] & b['is_decision'] & (b['source_kind'] == 0) & b['has_logprob']
               & (b['temperature'] > 0.35) & (b['head'] == 0) & (b['cand_mask'].sum(-1) > 1))
        self.assertTrue(torch.equal(actor_mask(b), old))
        self.assertTrue(torch.equal(actor_mask(b, CATEGORICAL_CONTRACT), old))
        for contract in COMBAT_CONTRACTS:
            self.assertEqual(actor_mask(b, contract).tolist(), [[False, True, True, False, True, False]])
        b['temperature'][0, 2] = .35
        b['source_kind'][0, 4] = 1
        for contract in COMBAT_CONTRACTS:
            self.assertEqual(actor_mask(b, contract).tolist(), [[False, True, False, False, False, False]])
        with self.assertRaises(ValueError):
            actor_mask(b, 'injective_categorical_menu_v3')

    def test_a_dataset_names_one_of_the_three_contracts(self):
        for contract in (CATEGORICAL_CONTRACT, COMBAT_CONTRACT, MANA_CONTRACT):
            self.assertEqual(probability_contract({'action_probability_contract': contract}), contract)
        for meta in ({}, {'action_probability_contract': None},
                     {'action_probability_contract': 'injective_categorical_menu_v3'}):
            with self.assertRaisesRegex(ValueError, 'reconversion'):
                probability_contract(meta)


class CombatDataset(Dataset):
    """`test_policy_targets4`'s learner history with its decision an attackers' draw."""

    def __init__(self, contract=COMBAT_CONTRACT, recorded=RECORDED):
        super().__init__()
        self.meta['action_probability_contract'] = contract
        self.recorded = recorded
        categorical = self.store.read
        self.store.read = lambda row: {**categorical(row), **{
            key: value for key, value in step(1).items() if key in ('head', 'pending_kind', 'cand_feat',
                                                                      'state', 'pairs', 'target')},
            'provenance': dict(source='Net', has_logprob=True, temperature=TEMPERATURE,
                               behavior_logprob=recorded)}

    def __getitem__(self, idx):
        out = super().__getitem__(idx)
        out['head'] = np.ones(2, np.int64)
        out['cand_target_mask'] = np.tile(np.float32(MASK), (2, 1))
        out['cand_free_mask'] = np.tile(np.float32(FREE), (2, 1))
        out['behavior_logprob'] = np.full(2, self.recorded, np.float32)
        out['temperature'] = np.where(out['is_decision'], np.float32(TEMPERATURE), out['temperature'])
        return out


class Scorer(Frozen):
    """The frozen fixture whose candidate scorer reads LOGITS."""

    def forward(self, *args, **kwargs):
        h, cand, pair, scalar, value = super().forward(*args, **kwargs)
        return h, cand + torch.tensor(LOGITS)[:cand.shape[-1]], pair, scalar, value


class Targets(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)

    def test_an_attackers_draw_is_audited_and_trained_under_the_combat_contracts(self):
        for contract in COMBAT_CONTRACTS:
            with self.subTest(contract=contract):
                data = CombatDataset(contract)
                report = prepare_policy_targets(Scorer(), data, 'cpu', batch_size=2, board_chunk=0)
                self.assertEqual(report['decisions_checked'], 1)
                self.assertLess(report['max_logprob_error'], TOLERANCE)
                # The gradient's decisions by question kind, as the log prints them.
                self.assertEqual(report['decisions_by_kind'], {'attackers': {'decisions': 1, 'share': 1.0}})
                self.assertEqual(data.trajectories, [[0, 1]])
                self.assertEqual(int(np.asarray(data.ppo_cache['actor_mask']).sum()), 1)
                self.assertTrue(data.ppo_cache['actor_mask'][1, 0])
                self.assertAlmostEqual(float(data.ppo_cache['behavior_lp'][1, 0]), RECORDED, places=6)

    def test_the_audit_refuses_a_combat_draw_whose_probability_does_not_replay(self):
        for contract in COMBAT_CONTRACTS:
            data = CombatDataset(contract, recorded=RECORDED + .01)
            with self.assertRaisesRegex(ValueError, 'probability mismatch'):
                prepare_policy_targets(Scorer(), data, 'cpu', batch_size=2, board_chunk=0)
            self.assertFalse(hasattr(data, 'ppo_cache'))

    def test_the_categorical_contract_never_reads_the_same_draw(self):
        with self.assertRaisesRegex(ValueError, 'No genuine'):
            prepare_policy_targets(Scorer(), CombatDataset(CATEGORICAL_CONTRACT), 'cpu', board_chunk=0)


if __name__ == '__main__':
    unittest.main()
