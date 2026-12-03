"""Gradient probe (`--gradient-probe`): does the collection's policy gradient carry a direction?

The admitted learner histories split by position into two halves (even, odd). At the source
weights each half's PPO policy gradient, exactly the policy terms of an `episodes.episode_step`
(clipped surrogate and behavior regularizer, a mean over certified decisions), is accumulated,
and the cosine of the two is reported. Fable's reading: under 0.1 a step is noise, over 0.3 the
direction carries. The value term's gradient (.5·mean squared error over frames) is accumulated
beside it, and both norms are reported over all parameters and over the trunk alone: every
parameter outside the policy and value heads, the part both losses share. No weight moves.
"""
import math

import torch

from training4.partial import HEAD_PREFIXES, OTHER_HEADS, VALUE_HEADS
from .episodes import group_counts, group_terms

HEADS = HEAD_PREFIXES + OTHER_HEADS + VALUE_HEADS


def accumulate(sums, parameters, loss, retain):
    for total, gradient in zip(sums, torch.autograd.grad(loss, parameters, retain_graph=retain, allow_unused=True)):
        if gradient is not None:
            total += gradient


def gradient_probe(net, dataset, prefixes, device, lanes, clip_eps=.2, beta_kl=.02):
    named = [(name, parameter) for name, parameter in net.named_parameters() if parameter.requires_grad]
    parameters = [parameter for _, parameter in named]
    trunk = [not name.startswith(HEADS) for name, _ in named]
    halves = [dataset.trajectories[0::2], dataset.trajectories[1::2]]
    policy = [[torch.zeros_like(p) for p in parameters] for _ in halves]
    value = [torch.zeros_like(p) for p in parameters]
    counts = [group_counts(dataset, half) for half in halves]
    if not all(decisions for decisions, _ in counts):
        raise ValueError('Gradient probe needs certified decisions in both halves')
    net.eval()
    for sums, half in zip(policy, halves):
        for surrogate, regularizer, squared in group_terms(net, dataset, half, prefixes, device, lanes, clip_eps):
            if surrogate is not None:
                accumulate(sums, parameters, surrogate + beta_kl * regularizer, True)
            accumulate(value, parameters, .5 * squared, False)
    decisions, frames = (sum(count[i] for count in counts) for i in (0, 1))
    halves_mean = [[g / count[0] for g in sums] for sums, count in zip(policy, counts)]
    mean = [(a + b) / decisions for a, b in zip(*policy)]
    value = [g / frames for g in value]

    def dot(left, right, only_trunk):
        return sum(float((a.double() * b.double()).sum()) for a, b, inside in zip(left, right, trunk)
                   if inside or not only_trunk)

    def norms(gradient):
        return {scope: math.sqrt(dot(gradient, gradient, scope == 'trunk')) for scope in ('all', 'trunk')}

    def cosine(only_trunk):
        a, b = halves_mean
        return dot(a, b, only_trunk) / max(math.sqrt(dot(a, a, only_trunk) * dot(b, b, only_trunk)), 1e-30)

    step = norms([p + v for p, v in zip(mean, value)])
    value_norm = norms(value)
    return dict(split='learner history position % 2', histories=[len(half) for half in halves],
                decisions=[count[0] for count in counts], frames=[count[1] for count in counts],
                policy_cosine=dict(all=cosine(False), trunk=cosine(True)),
                policy_norm=norms(mean), policy_norm_halves=[norms(half) for half in halves_mean],
                value_norm=value_norm, step_norm=step,
                value_share_of_step_norm={scope: value_norm[scope] / max(step[scope], 1e-30) for scope in step},
                value_trunk_grad='off' if getattr(net, 'detach_value_input', False) else 'on',
                trunk='every parameter outside ' + ', '.join(prefix.rstrip('.') for prefix in HEADS),
                reading='policy cosine under 0.1: noise; over 0.3: the direction carries')
