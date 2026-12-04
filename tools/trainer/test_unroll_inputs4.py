"""An unroll's inputs copied to the device once must give the net exactly what per-frame copies gave."""
import copy
from contextlib import nullcontext
import unittest
from unittest.mock import patch

import torch

import dataset4 as D
import model4
import model5 as M
from policy_math4 import action_logprob_and_kl
from recurrent_ppo4 import episodes as E
from recurrent_ppo4 import forward as F
from recurrent_ppo4.execution import recorded_step_hints
from recurrent_ppo4.forward import episode_prefixes
from recurrent_ppo4.optimization import behavior_divergence
from test_episode_ppo4 import CachedEpisodes
from training4.execution import encode_boards

CPU = torch.device('cpu')
DEPTH_ERROR = 'Recorded thinking depth exceeds model contract'


# The reference: `step_inputs`, `advance` and `group_terms` as of 8db69ee57b, one copy per frame.

def reference_step_inputs(batch, t, device, *, recorded_k=None):
    values = [batch[name][:, t].to(device) for name in model4.INPUT_NAMES[:-2]]
    if recorded_k is not None:
        return values, recorded_k.to(device)
    recorded = batch["thinking_steps"][:, t].to(device)
    decision = batch["is_decision"][:, t].to(device)
    k = torch.where(decision, recorded.clamp_min(1), 0)
    if bool((k > 8).any()):
        raise ValueError("Recorded thinking depth exceeds model contract")
    return values, k


def reference_advance(net, batch, h, device, *, board_chunk=0, phase=None, cpu_execution_hints=False):
    scope = phase or (lambda _name: nullcontext())
    metadata = None
    if cpu_execution_hints:
        if board_chunk:
            raise ValueError('CPU execution-hint probe retains per-frame board arithmetic')
        with scope('cpu_execution_metadata'):
            metadata = recorded_step_hints(batch)
    with scope("board_encoding"):
        boards = encode_boards(net, batch, board_chunk, device)
    outputs = []
    with scope("advance"):
        for t in range(batch["step_valid"].shape[1]):
            if metadata is not None:
                recorded_k, hint = metadata[t]
                inputs, k = reference_step_inputs(batch, t, device, recorded_k=recorded_k)
                out = net(*inputs, h, k, execution_hint=hint)
            elif boards is None:
                inputs, k = reference_step_inputs(batch, t, device)
                out = net(*inputs, h, k)
            else:
                inputs, k = reference_step_inputs(batch, t, device)
                out = net(*inputs, h, k, encoded_board=boards[t])
            valid = batch["step_valid"][:, t].to(device)
            h = torch.where(valid[:, None, None], out[0].float(), h)
            outputs.append(out)
    return outputs, h


def reference_group_terms(net, dataset, histories, prefixes, device, lanes, clip_eps=.2):
    hidden = previous = None
    try:
        for indices, batch in D.collated_batches(dataset, E.lane_schedule(histories, lanes)):
            if hidden is None:
                hidden = torch.zeros(len(indices), M.RECURRENT_SLOTS, net.cfg.d_model, device=device)
                previous = [None] * len(indices)
            reset = []
            for lane, index in enumerate(indices):
                prefix = () if index < 0 else prefixes[index]
                if prefix and previous[lane] != prefix[-1]:
                    raise ValueError('PPO episode lane is not a contiguous history')
                reset.append(not prefix)
                previous[lane] = index if index >= 0 else None
            hidden = torch.where(torch.tensor(reset, device=device)[:, None, None],
                                 torch.zeros_like(hidden), hidden.detach())
            net.clear_structure()
            net.prepare_structure((batch['entity_rules'], batch['cand_rules']))
            outputs, hidden = reference_advance(net, batch, hidden, device)
            current, recorded, advantage, values, returns = [], [], [], [], []
            for t, out in enumerate(outputs):
                mask = batch['actor_mask'][:, t].to(device).bool()
                lp, _ = action_logprob_and_kl(*out[1:4], *[x.detach() for x in out[1:4]], batch, t)
                current.append(lp[mask])
                recorded.append(batch['behavior_lp'][:, t].to(device)[mask])
                advantage.append(batch['advantages'][:, t].to(device)[mask])
                valid = batch['step_valid'][:, t].to(device).bool()
                values.append(out[4][valid])
                returns.append(batch['returns'][:, t].to(device)[valid])
            lp, old, adv = torch.cat(current), torch.cat(recorded), torch.cat(advantage)
            value, target = torch.cat(values), torch.cat(returns)
            policy = regularizer = None
            if lp.numel():
                ratio = (lp - old).exp()
                policy = -torch.minimum(ratio * adv, ratio.clamp(1 - clip_eps, 1 + clip_eps) * adv).sum()
                regularizer = behavior_divergence(lp, old)
            yield policy, regularizer, (value - target).square().sum()
            net.clear_structure()
    finally:
        net.clear_structure()


#: The fields `dataset4.collate_trajectories` trims along their third axis.
TRIMMED = ('entity_', 'edge_', 'cand_', 'pair_')


def synthetic_batch(b, u, entities=5, edges=3, cands=7, pairs=4, seed=0):
    """Every field `advance` and the PPO sums read, with varied extents, depths and heads.

    The entity, edge, candidate and pair fields are views trimmed along their third axis, the
    strided layout `dataset4.collate_trajectories` gives them."""
    g = torch.Generator().manual_seed(seed)

    def extent(size, least=1):
        count = torch.randint(least, size + 1, (b, u, 1), generator=g)
        return torch.arange(size) < count

    def randn(*shape):
        return torch.randn(b, u, *shape, generator=g)

    def randint(low, high, *shape):
        return torch.randint(low, high, (b, u, *shape), generator=g)

    batch = dict(
        entity_feat=randn(entities, M.ENTITY_FEAT_WIDTH), entity_dsl=randn(entities, M.CARD_DSL_WIDTH),
        entity_mask=extent(entities), seat_feat=torch.zeros(b, u, M.MAX_SEATS, M.SEAT_FEAT_WIDTH),
        global_feat=randn(M.GLOBAL_FEAT_WIDTH), edge_index=randint(0, entities, edges, 2),
        edge_type=randint(0, M.NUM_EDGE_TYPES, edges), edge_mask=extent(edges, 0),
        cand_feat=randn(cands, M.CAND_FEAT_WIDTH), cand_entity_idx=randint(0, entities, cands),
        cand_seat_idx=randint(-1, 4, cands), cand_mask=extent(cands), pair_index=randint(0, entities, pairs, 2),
        pair_mask=extent(pairs, 0), cand_dsl=randn(cands, M.CARD_DSL_WIDTH),
        entity_rules=torch.zeros(b, u, entities, 1, 2, dtype=torch.long),
        cand_rules=torch.zeros(b, u, cands, 1, 2, dtype=torch.long))
    batch['seat_feat'][..., :4, M.SEAT_FEAT_PRESENT] = 1.
    batch['seat_feat'][..., 0, M.SEAT_FEAT_SELF] = 1.
    batch['seat_feat'][..., 1:4, M.SEAT_FEAT_OPPONENT] = 1.
    valid = torch.ones(b, u, dtype=torch.bool)
    valid[0, -1] = False
    decision = randint(0, 2).bool()
    # K 0 at a decision runs as 1; any K at a passive frame runs as 0, an out-of-contract 9 too.
    thinking = torch.where(decision, randint(0, 4), randint(0, 10))
    batch.update(step_valid=valid, is_decision=decision, thinking_steps=thinking,
                 head=randint(0, 4), single_idx=torch.zeros(b, u, dtype=torch.long),
                 temperature=torch.where(randint(0, 4) == 0, 0., .5 + torch.rand(b, u, generator=g)),
                 actor_mask=decision & valid, behavior_lp=-torch.rand(b, u, generator=g),
                 advantages=randn(), returns=randn())
    for prefix in ('cand', 'pair'):
        batch[prefix + '_free_mask'] = batch[prefix + '_mask'].float()
        chosen = torch.rand(batch[prefix + '_mask'].shape, generator=g) < .5
        batch[prefix + '_target_mask'] = (chosen & batch[prefix + '_mask']).float()
    for name, value in batch.items():
        if name.startswith(TRIMMED):
            padding = torch.zeros_like(value[:, :, :2])
            batch[name] = torch.cat((value, padding), 2)[:, :, :value.shape[2]]
    return batch


def layout(tensor):
    """Shape, dtype, device and the strides that address memory (a unit axis's never does)."""
    return (tuple(tensor.shape), tensor.dtype, tensor.device.type, tensor.is_contiguous(),
            tuple(stride for stride, size in zip(tensor.stride(), tensor.shape) if size != 1))


def tiny_net():
    return M.PlayerNet5(M.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64, relational_revision=2,
                                  candidate_context_revision=2)).eval()


def finite_sum(outputs, h):
    """A scalar that every output and the final memory feed, masked logits left out."""
    total = h.sum()
    for out in outputs:
        for value in out:
            total = total + torch.where(torch.isfinite(value), value, 0).sum()
    return total


class UnrollInputs(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        torch.manual_seed(5)
        self.net = tiny_net()

    def gradients(self):
        grads = {name: None if p.grad is None else p.grad.clone() for name, p in self.net.named_parameters()}
        self.net.zero_grad(set_to_none=True)
        return grads

    def assert_equal_outputs(self, expected, actual):
        (expected, expected_h), (actual, actual_h) = expected, actual
        self.assertTrue(torch.equal(actual_h, expected_h))
        self.assertEqual(len(actual), len(expected))
        for reference, current in zip(expected, actual):
            self.assertEqual(len(current), len(reference))
            for expected_tensor, actual_tensor in zip(reference, current):
                self.assertTrue(torch.equal(actual_tensor, expected_tensor))

    def test_outputs_memory_and_gradients_are_bit_identical_on_every_path(self):
        cases = dict(plain={}, boards=dict(board_chunk=2), hints=dict(cpu_execution_hints=True))
        for b, seed in ((4, 0), (1, 1), (3, 2)):
            batch = synthetic_batch(b, 5, seed=seed)
            h = torch.randn(b, M.RECURRENT_SLOTS, 32)
            for name, options in cases.items():
                for whole in (1 << 30, 0):
                    with self.subTest(b=b, path=name, whole=whole):
                        expected = reference_advance(self.net, batch, h, CPU, **options)
                        finite_sum(*expected).backward()
                        reference = self.gradients()
                        with patch.object(F, 'WHOLE_UNROLL_BYTES', whole):
                            actual = F.advance(self.net, batch, h, CPU, **options)
                        finite_sum(*actual).backward()
                        self.assert_equal_outputs(expected, actual)
                        for key, value in self.gradients().items():
                            self.assertEqual(value is None, reference[key] is None, key)
                            if value is not None:
                                self.assertTrue(torch.equal(value, reference[key]), key)

    def test_frames_are_the_views_on_their_own_device_and_fresh_copies_like_to_elsewhere(self):
        for b in (4, 1):
            batch = synthetic_batch(b, 3, seed=b)
            frames = F.UnrollInputs(batch, CPU)
            for t in range(3):
                values, k, valid = frames.step(t)
                expected, expected_k = reference_step_inputs(batch, t, CPU)
                for value, reference in zip(values + [valid], expected + [batch['step_valid'][:, t]]):
                    self.assertEqual(value.data_ptr(), reference.data_ptr())
                    self.assertEqual(value.stride(), reference.stride())
                self.assertTrue(torch.equal(k, expected_k))
                self.assertTrue(k.is_contiguous())
            # On another device each frame is laid out as `.to` laid out the frame's host view;
            # the meta device checks that without CUDA.
            meta = torch.device('meta')
            for whole in (1 << 30, 0):
                with patch.object(F, 'WHOLE_UNROLL_BYTES', whole):
                    frames = F.UnrollInputs(batch, meta)
                for t in range(3):
                    values, k, valid = frames.step(t)
                    host = [batch[name][:, t] for name in F.FRAME_INPUTS] + [batch['step_valid'][:, t]]
                    self.assertEqual([layout(x) for x in values + [valid]], [layout(x.to(meta)) for x in host])
                    self.assertEqual(layout(k), ((b,), torch.long, 'meta', True, (1,) if b > 1 else ()))

    def test_depth_is_checked_once_for_the_batch_before_any_frame_runs(self):
        batch = synthetic_batch(4, 5)
        h = torch.zeros(4, M.RECURRENT_SLOTS, 32)
        with patch('recurrent_ppo4.forward.recorded_depths', wraps=F.recorded_depths) as depths:
            F.advance(self.net, batch, h, CPU)
        self.assertEqual(depths.call_count, 1)
        self.assertEqual(depths.call_args.args[0].shape, (4, 5))
        batch['is_decision'][2, 3] = True
        batch['thinking_steps'][2, 3] = 9
        with self.assertRaisesRegex(ValueError, DEPTH_ERROR):
            reference_advance(self.net, batch, h, CPU)
        for options in ({}, dict(board_chunk=2), dict(cpu_execution_hints=True)):
            with self.subTest(**options), patch.object(self.net, 'forward', side_effect=AssertionError('ran')):
                with self.assertRaisesRegex(ValueError, DEPTH_ERROR):
                    F.advance(self.net, batch, h, CPU, **options)
        with self.assertRaisesRegex(ValueError, DEPTH_ERROR):
            F.step_inputs(batch, 3, CPU)
        F.step_inputs(batch, 2, CPU)
        with self.assertRaisesRegex(ValueError, 'per-frame board arithmetic'):
            F.advance(self.net, batch, h, CPU, cpu_execution_hints=True, board_chunk=2)

    def test_depth_follows_the_recorded_clock(self):
        batch = synthetic_batch(4, 5)
        batch['is_decision'][:, 1] = torch.tensor([True, True, False, False])
        batch['thinking_steps'][:, 1] = torch.tensor([0, 8, 9, 3])
        frames = F.UnrollInputs(batch, CPU)
        self.assertEqual(frames.step(1)[1].tolist(), [1, 8, 0, 0])
        for t in range(5):
            self.assertTrue(torch.equal(frames.step(t)[1], reference_step_inputs(batch, t, CPU)[1]))
            self.assertTrue(torch.equal(F.step_inputs(batch, t, CPU)[1], reference_step_inputs(batch, t, CPU)[1]))

    def test_group_terms_and_gradients_are_bit_identical(self):
        data = CachedEpisodes(self.net)
        prefixes = episode_prefixes(data)
        for lanes in (2, 1):
            runs = []
            for terms in (reference_group_terms, E.group_terms):
                net = copy.deepcopy(self.net)
                yielded = []
                for policy, regularizer, squared in terms(net, data, [(0, 1), (2, 3)], prefixes, CPU, lanes):
                    yielded.append((policy, regularizer, squared))
                    loss = squared if policy is None else squared + policy + .02 * regularizer
                    loss.backward()
                runs.append((yielded, {name: p.grad for name, p in net.named_parameters()}))
            (expected, expected_grads), (actual, actual_grads) = runs
            with self.subTest(lanes=lanes):
                self.assertEqual(len(actual), len(expected))
                for reference, current in zip(expected, actual):
                    for expected_term, actual_term in zip(reference, current):
                        self.assertEqual(actual_term is None, expected_term is None)
                        if actual_term is not None:
                            self.assertTrue(torch.equal(actual_term, expected_term))
                for key, value in actual_grads.items():
                    self.assertEqual(value is None, expected_grads[key] is None, key)
                    if value is not None:
                        self.assertTrue(torch.equal(value, expected_grads[key]), key)


if __name__ == '__main__':
    unittest.main()
