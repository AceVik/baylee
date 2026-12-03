"""The critic's forward, exactly as `prepare_policy_targets(critic=...)` reads it, and its training.

A lane plays whole histories one after another (`lane_schedule`); the memory starts at zero with
each history and crosses each unroll boundary as a value, not a graph (truncated BPTT). The loss is
PPO's value term weighted by set, `.5 * sum(w * (V - outcome)^2) / sum(w)` over a step's frames.
"""
import numpy as np
import torch

import dataset4 as D
import model4 as M
from recurrent_ppo4.episodes import lane_schedule

EPS = 1e-6


def frame_k(batch, t, device):
    """`prepare_policy_targets`' thinking depth: a decision the net answered with a recorded depth
    thinks that long, any other decision once, any other frame not at all."""
    decision = batch['is_decision'][:, t].to(device)
    recorded = batch['thinking_steps'][:, t].to(device)
    source = batch['source_kind'][:, t].to(device) == 0
    return torch.where(decision, torch.where(source & (recorded > 0), recorded, 1), 0)


def critic_values(net, batch, memory, device):
    """Values `[lanes, unroll]` of one lane batch from `memory`, and the memory after it. Policy
    heads stay off: only the memory and the value are read."""
    net.clear_structure()
    net.prepare_structure((batch['entity_rules'], batch['cand_rules']))
    values = []
    for t in range(batch['step_valid'].shape[1]):
        inputs = [batch[name][:, t].to(device) for name in M.INPUT_NAMES[:-2]]
        output = net(*inputs, memory, frame_k(batch, t, device), policy_heads=(False,) * 4)
        valid = batch['step_valid'][:, t].to(device)
        memory = torch.where(valid[:, None, None], output[0], memory)
        values.append(output[4].float())
    return torch.stack(values, 1), memory


def unrolled(net, mixture, histories, prefixes, device, lanes):
    """`(indices, batch, values)` for each lane batch of `histories`, in order. The caller takes
    any gradient before the next batch: the rule cache is cleared after each."""
    memory = previous = None
    try:
        for indices, batch in D.collated_batches(mixture, lane_schedule(histories, lanes)):
            if memory is None:
                memory = torch.zeros(len(indices), M.RECURRENT_SLOTS, net.cfg.d_model, device=device)
                previous = [None] * len(indices)
            reset = []
            for lane, index in enumerate(indices):
                prefix = () if index < 0 else prefixes[index]
                if prefix and previous[lane] != prefix[-1]:
                    raise ValueError('Critic lane is not a contiguous history')
                reset.append(not prefix)
                previous[lane] = index if index >= 0 else None
            memory = torch.where(torch.tensor(reset, device=device)[:, None, None],
                                 torch.zeros_like(memory), memory.detach())
            values, memory = critic_values(net, batch, memory, device)
            yield indices, batch, values
            net.clear_structure()
    finally:
        net.clear_structure()


def domain_value(value, domain, offsets):
    """The value a frame is fitted with: in domain 0 the head's own; in another, the head's logit
    moved by that domain's intercept (base rates differ by who sits opposite). Only training sees
    intercepts; the saved critic is the head alone, calibrated for domain 0."""
    if offsets is None or not bool((domain > 0).any()):
        return value
    shifted = torch.sigmoid(torch.logit(value.clamp(EPS, 1 - EPS)) + offsets[domain])
    return torch.where(domain > 0, shifted, value)


class LaneWeights:
    """Each global segment's set weight and domain."""

    def __init__(self, mixture):
        self.weight = np.zeros(len(mixture), dtype=np.float32)
        self.domain = np.zeros(len(mixture), dtype=np.int64)
        for part, (start, end) in enumerate(zip(mixture.offsets, mixture.offsets[1:])):
            self.weight[start:end] = mixture.parts[part].spec.weight
            self.domain[start:end] = mixture.parts[part].spec.domain

    def lanes(self, indices, device):
        index = np.asarray(indices)
        real = index >= 0
        weight = np.where(real, self.weight[np.where(real, index, 0)], 0)
        domain = np.where(real, self.domain[np.where(real, index, 0)], 0)
        return torch.from_numpy(weight).to(device), torch.from_numpy(domain).to(device)

    def history(self, history):
        return float(self.weight[history[0]])


def group_step(net, offsets, optimizer, parameters, mixture, group, prefixes, device, lanes, weights):
    """One optimizer step over the complete histories of `group`. Returns the step's weighted value
    loss (intercepts applied) and the gradient norm before clipping."""
    total_weight = sum(weights.history(history) * mixture.frames(history) for history in group)
    if not total_weight:
        raise ValueError('Empty critic step')
    optimizer.zero_grad(set_to_none=True)
    squares = 0.
    for indices, batch, values in unrolled(net, mixture, group, prefixes, device, lanes):
        weight, domain = weights.lanes(indices, device)
        valid = batch['step_valid'].to(device)
        target = batch['outcome'].to(device).float()
        fitted = domain_value(values, domain[:, None].expand_as(values), offsets)
        squared = (weight[:, None] * (fitted - target).square())[valid].sum()
        loss = .5 * squared / total_weight
        if not bool(torch.isfinite(loss)):
            raise FloatingPointError('Nonfinite critic loss')
        loss.backward()
        squares += float(squared.detach())
    norm = torch.nn.utils.clip_grad_norm_(parameters, 1., error_if_nonfinite=True)
    optimizer.step()
    return .5 * squares / total_weight, float(norm)


@torch.no_grad()
def collect(net, mixture, histories, prefixes, device, lanes, contract=None):
    """Every valid frame of `histories`: the head's value (no intercept), the outcome, its place in
    its history (`position`, from 0) and the history's frames (`length`), and with `contract`
    whether it is a certified decision (`actor_mask`). None without histories."""
    if not histories:
        return None
    start, length = {}, {}
    for history in histories:
        total = mixture.frames(history)
        frames = 0
        for segment in history:
            start[segment], length[segment] = frames, total
            frames += mixture.segment_frames(segment)
    names = ('value', 'outcome', 'segment', 'step', 'certified')
    rows = {name: [] for name in names}
    net.eval()
    for indices, batch, values in unrolled(net, mixture, histories, prefixes, device, lanes):
        valid = batch['step_valid'].numpy()
        index = np.broadcast_to(np.asarray(indices)[:, None], valid.shape)
        step = np.broadcast_to(np.arange(valid.shape[1])[None], valid.shape)
        if contract is None:
            certified = np.zeros(valid.shape, dtype=bool)
        else:
            from policy_training4.targets import actor_mask
            certified = actor_mask(batch, contract).numpy()
        rows['value'].append(values.cpu().numpy()[valid])
        rows['outcome'].append(batch['outcome'].float().numpy()[valid])
        rows['segment'].append(index[valid])
        rows['step'].append(step[valid])
        rows['certified'].append(certified[valid])
    frames = {name: np.concatenate(rows[name]) for name in names}
    frames['position'] = np.array([start[int(s)] for s in frames['segment']], dtype=np.int64) + frames['step']
    frames['length'] = np.array([length[int(s)] for s in frames['segment']], dtype=np.int64)
    return frames
