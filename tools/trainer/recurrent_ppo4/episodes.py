"""Whole-episode PPO steps (`--episode-batch`): one optimizer step per group of complete
learner histories, each frame computed once under the current weights.

`segment_outputs` rebuilds each sampled segment's memory from its episode's start at
batch one. An update over B segments therefore costs the square of the episodes' lengths
and still sees only B·U frames. Here a group's histories run in persistent lanes, as the
collection audit runs them (`collection.stream_collection_batches`). The memory is carried
within a history under the weights of this step and detached at every unroll boundary,
just as `segment_outputs` detaches its burn-in, so the gradient is the same truncated BPTT.
Every certified decision and every frame of the group enters one accumulated gradient. It
is normalised by the group's own counts, so the step is the mean loss over the group:
exactly what one `optimization.ppo_loss` over the group's segments would give.
"""
from __future__ import annotations

import copy
import heapq
import json
import math
import random
from contextlib import contextmanager
from itertools import zip_longest

import torch

import dataset4 as D
import model4 as M
from checkpoint4 import rng_state, restore_rng
from policy_math4 import action_logprob_and_kl
from policy_training4.drift import Drift
from training4.partial import HEAD_PREFIXES, OTHER_HEADS, VALUE_HEADS
from .forward import advance, to_device
from .optimization import behavior_divergence, collection_divergence

#: The policy, other and value heads; the trunk is every parameter outside them (`probe.py`).
HEADS = HEAD_PREFIXES + OTHER_HEADS + VALUE_HEADS
#: The batch fields of a frame's PPO sums, those `action_logprob_and_kl` reads included.
PPO_FIELDS = ('actor_mask', 'behavior_lp', 'advantages', 'step_valid', 'returns', 'head', 'single_idx',
              'temperature', 'cand_mask', 'pair_mask', 'cand_target_mask', 'pair_target_mask',
              'cand_free_mask', 'pair_free_mask')


def episode_groups(dataset, games, seed, epoch):
    """The learner histories of one epoch, shuffled and cut into groups of `games`."""
    if games < 1:
        raise ValueError('An episode group holds at least one history')
    histories = [tuple(history) for history in dataset.trajectories if history]
    random.Random(seed * 1_000_003 + epoch).shuffle(histories)
    return [histories[start:start + games] for start in range(0, len(histories), games)]


def lane_schedule(histories, lanes):
    """Whole histories to equally loaded lanes, longest first, padded with -1 at the tail.

    A lane plays its histories one after another; a history never changes lanes."""
    width = min(max(1, lanes), len(histories))
    streams = [[] for _ in range(width)]
    loads = [(0, lane) for lane in range(width)]
    for history in sorted(histories, key=len, reverse=True):
        load, lane = heapq.heappop(loads)
        streams[lane].extend(history)
        heapq.heappush(loads, (load + len(history), lane))
    return [list(batch) for batch in zip_longest(*streams, fillvalue=-1)]


def group_counts(dataset, histories):
    """Certified decisions and valid frames of a group, from the audited target cache."""
    actor = dataset.ppo_cache['actor_mask']
    decisions = frames = 0
    for history in histories:
        for segment in history:
            decisions += int(actor[segment].sum())
            frames += len(dataset.segments[segment])
    return decisions, frames


def group_terms(net, dataset, histories, prefixes, device, lanes, clip_eps=.2, beta=None):
    """Per lane batch of a group, its differentiable PPO sums: clipped surrogate, behavior
    divergence (both None without a certified decision) and squared value error. The caller
    takes its gradient before the next batch: the rule cache is cleared after each.

    With `beta` (one weight per segment, `formats.segment_betas`) the divergence each decision adds is
    multiplied by its history's beta: the yielded divergence is then already the anchor term."""
    hidden = previous = None
    try:
        for indices, batch in D.collated_batches(dataset, lane_schedule(histories, lanes)):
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
            # Truncated BPTT: the memory crosses the unroll boundary as a value, not a graph.
            hidden = torch.where(torch.tensor(reset, device=device)[:, None, None],
                                 torch.zeros_like(hidden), hidden.detach())
            net.clear_structure()
            net.prepare_structure((batch['entity_rules'], batch['cand_rules']))
            outputs, hidden = advance(net, batch, hidden, device)
            # One copy per field and batch, not per frame. On the device the `.to(device)` of
            # `action_logprob_and_kl` is free; its frames enter only masks and elementwise ops.
            fields = {name: to_device(batch[name], device) for name in PPO_FIELDS}
            current, recorded, advantage, values, returns, weights = [], [], [], [], [], []
            if beta is not None:
                lane_beta = torch.tensor([float(beta[i]) if i >= 0 else 0. for i in indices], dtype=torch.float64, device=device)
            for t, out in enumerate(outputs):
                mask = fields['actor_mask'][:, t].bool()
                lp, _ = action_logprob_and_kl(*out[1:4], *[x.detach() for x in out[1:4]], fields, t)
                current.append(lp[mask])
                if beta is not None:
                    weights.append(lane_beta[mask])
                recorded.append(fields['behavior_lp'][:, t][mask])
                advantage.append(fields['advantages'][:, t][mask])
                valid = fields['step_valid'][:, t].bool()
                values.append(out[4][valid])
                returns.append(fields['returns'][:, t][valid])
            lp, old, adv = torch.cat(current), torch.cat(recorded), torch.cat(advantage)
            value, target = torch.cat(values), torch.cat(returns)
            policy = regularizer = None
            if lp.numel():
                ratio = (lp - old).exp()
                policy = -torch.minimum(ratio * adv, ratio.clamp(1 - clip_eps, 1 + clip_eps) * adv).sum()
                regularizer = behavior_divergence(lp, old, torch.cat(weights) if beta is not None else None)
            yield policy, regularizer, (value - target).square().sum()
            net.clear_structure()
    finally:
        net.clear_structure()


def episode_step(net, optimizer, dataset, histories, prefixes, device, lanes,
                 clip_eps=.2, beta_kl=.02, beta=None):
    """Accumulate one group's PPO gradient over its complete histories and take one step.
    With `beta` (per segment, see `group_terms`) the anchor weight is the segment's, `beta_kl` is not used."""
    if beta is not None:
        beta_kl = 1.
    decisions, frames = group_counts(dataset, histories)
    if not frames:
        raise ValueError('Empty PPO episode group')
    totals = dict(policy=0., value=0., regularizer=0.)
    net.eval()
    optimizer.zero_grad(set_to_none=True)
    try:
        for policy, regularizer, squared in group_terms(net, dataset, histories, prefixes, device, lanes, clip_eps, beta):
            loss = .5 * squared / frames
            totals['value'] += float(squared.detach())
            if policy is not None:
                loss = loss + (policy + beta_kl * regularizer) / decisions
                totals['policy'] += float(policy.detach())
                totals['regularizer'] += float(regularizer.detach())
            if not bool(torch.isfinite(loss)):
                raise FloatingPointError('Nonfinite PPO loss')
            loss.backward()
        norm = torch.nn.utils.clip_grad_norm_(net.parameters(), 1, error_if_nonfinite=True)
        optimizer.step()
    finally:
        net.clear_structure()
    per_decision = max(decisions, 1)
    return dict(histories=len(histories), decisions=decisions, frames=frames, grad_norm=float(norm),
                policy_loss=totals['policy'] / per_decision, value_loss=.5 * totals['value'] / frames,
                behavior_regularizer=totals['regularizer'] / per_decision,
                loss=(totals['policy'] + beta_kl * totals['regularizer']) / per_decision
                     + .5 * totals['value'] / frames)


class TrunkUpdate:
    """`update_cosine_trunk`: the cosine between one step's trunk update and the trunk's
    displacement from the initial weights before that step. Near 1 the steps keep one direction,
    near 0 they wander, below 0 a step undoes the earlier ones. None while that displacement is
    zero, as at a run's first step. The trunk is every parameter outside `HEADS`.

    `initial` is the state dict the run started from (on a resume the `--init` weights, not the
    resumed ones), else the net's weights now. Its trunk stays on the net's device in FP32, flat;
    a step costs one flat copy of the trunk before it and one after, and three dot products."""

    def __init__(self, net, initial=None):
        named = [(name, parameter) for name, parameter in net.named_parameters() if not name.startswith(HEADS)]
        self.parameters = [parameter for _, parameter in named]
        self.before = None
        self.initial = self.flat() if initial is None else torch.cat(
            [initial[name].detach().reshape(-1) for name, _ in named]).to(
                device=self.parameters[0].device, dtype=torch.float32)

    @torch.no_grad()
    def flat(self):
        return torch.cat([parameter.detach().reshape(-1).float() for parameter in self.parameters])

    def begin(self):
        """The trunk before a step."""
        self.before = self.flat()

    @torch.no_grad()
    def cosine(self):
        """The cosine of the update since `begin`, whose copy it releases."""
        before, self.before = self.before, None
        update = self.flat().sub_(before)
        displacement = before.sub_(self.initial)
        norms = float(update.norm()) * float(displacement.norm())
        return float(update @ displacement) / norms if norms > 0 else None


@contextmanager
def step_matmul(tf32):
    """TF32 matmuls for one optimizer step when asked; the previous settings come back after it,
    so every replay, readout and gate stays FP32."""
    if not tf32:
        yield
        return
    saved = torch.backends.cuda.matmul.allow_tf32, torch.backends.cudnn.allow_tf32
    torch.backends.cuda.matmul.allow_tf32 = torch.backends.cudnn.allow_tf32 = True
    try:
        yield
    finally:
        torch.backends.cuda.matmul.allow_tf32, torch.backends.cudnn.allow_tf32 = saved


def _snapshot(net, optimizer, progress):
    return dict(state={key: value.detach().cpu().clone() for key, value in net.state_dict().items()},
                optimizer=copy.deepcopy(optimizer.state_dict()), rng=rng_state(),
                progress=copy.deepcopy(progress))


def episode_steps(net, optimizer, dataset, prefixes, device, args, progress, source, save, initial=None):
    """The epochs of whole-episode steps, gated every `args.audit_every` steps.

    Each step's line carries `update_cosine_trunk` (`TrunkUpdate`), measured from `initial`, the
    state dict the run started from (else the weights at this call).

    A gate is the whole-collection behavior divergence of the certified decisions, with the
    uncertified heads' drift against the frozen source (`policy_training4.drift`), exactly as
    `optimization.transactional_update` gates one update. Passed, it keeps the steps since the
    last gate and saves `last.pt`, so a resume starts at a gated state. Failed, it restores the
    last gated weights, optimizer and RNG, records the rejected steps and stops."""
    audited = _snapshot(net, optimizer, progress)
    pending = []
    trunk = TrunkUpdate(net, initial)

    def gate():
        drift = Drift(source)
        try:
            divergence = collection_divergence(net, dataset, prefixes, device,
                                               getattr(args, 'audit_batch_size', 0) or args.batch_size, drift)
        except FloatingPointError:
            divergence = float('inf')
        drifted = drift.refused(args.uncertified_target_kl)
        report = drift.report()
        if not math.isfinite(divergence) or divergence > args.target_kl:
            return False, 'collection_behavior_kl_rejected', divergence, report
        if drifted:
            return False, 'uncertified_drift_rejected: ' + ', '.join(drifted), divergence, report
        # The driver's final gate reads this when no step follows (`last_gate`).
        progress['last_gate'] = dict(attempts=progress['attempts'], collection_behavior_kl=divergence,
                                     uncertified_drift=report, refused=list(drifted))
        return True, 'accepted', divergence, report

    for epoch in range(progress['epoch'], args.epochs):
        groups = episode_groups(dataset, args.episode_batch, args.seed, epoch)
        start = progress['next_batch'] if epoch == progress['epoch'] else 0
        for group_index in range(start, len(groups)):
            if progress['attempts'] >= args.max_steps:
                break
            failure = None
            trunk.begin()
            try:
                with step_matmul(getattr(args, 'tf32_steps', False)):
                    record = episode_step(net, optimizer, dataset, groups[group_index], prefixes, device,
                                          args.batch_size, args.clip_eps, args.beta_kl,
                                          getattr(args, 'beta_segments', None))
            except FloatingPointError as error:
                failure, record = str(error), {}
            else:
                record['update_cosine_trunk'] = trunk.cosine()
            progress['attempts'] += 1
            progress['epoch'], progress['next_batch'] = epoch, group_index + 1
            pending.append(dict(epoch=epoch, group=group_index, **record))
            print('[episode-ppo-step] ' + json.dumps(pending[-1], sort_keys=True), flush=True)
            closing = progress['attempts'] >= args.max_steps or group_index == len(groups) - 1
            if failure is None and len(pending) < args.audit_every and not closing:
                continue
            if failure is None:
                kept, reason, divergence, report = gate()
            else:
                kept, reason, divergence, report = False, failure, None, None
            for entry in pending:
                entry.update(accepted=kept, reason=reason)
            pending[-1].update(collection_behavior_kl=divergence, uncertified_drift=report)
            if not kept:
                rejected = pending
                net.load_state_dict(audited['state'], strict=True)
                optimizer.load_state_dict(audited['optimizer'])
                restore_rng(audited['rng'])
                net.clear_structure()
                progress.clear()
                progress.update(audited['progress'])
                progress['updates'].extend(rejected)
                progress['terminal'] = True
                print('[episode-ppo-gate] ' + json.dumps(dict(accepted=False, reason=reason,
                      collection_behavior_kl=divergence, rolled_back_steps=len(rejected)), sort_keys=True), flush=True)
                save()
                return
            progress['accepted'] += len(pending)
            progress['updates'].extend(pending)
            pending = []
            print('[episode-ppo-gate] ' + json.dumps(dict(accepted=True, collection_behavior_kl=divergence,
                  attempts=progress['attempts']), sort_keys=True), flush=True)
            save()
            audited = _snapshot(net, optimizer, progress)
        if progress['attempts'] >= args.max_steps:
            break
        progress['epoch'], progress['next_batch'] = epoch + 1, 0
        save()
        audited = _snapshot(net, optimizer, progress)
