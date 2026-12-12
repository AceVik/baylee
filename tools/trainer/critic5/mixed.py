"""Kritiker 2, stage 2, prepared and off: the mixed target `w * TD(lambda) + (1 - w) * outcome`.

The plan (section 3.3) mixes the game's outcome with a TD(lambda = 0.9) target read from an EMA copy of
the critic, after K1 has passed. TD is biased where the start net reads too high; it only lowers the
variance. This module holds the two pieces that do not depend on the loss's seat distribution, so that
stage 2 is the loss's wiring and not their invention: the lambda-return of one history and the EMA
target net. `--mixed-target-weight` above 0 is refused until the loss uses them (W7).
"""
import copy

import torch


def lambda_returns(values, final, lam):
    """The lambda-returns `[T]` of a history of `T` frames: `values[t]` is the target net's value of frame
    t, `final` the game's outcome for the same viewer. The last frame's return is `final`; before it,
    `G[t] = (1 - lam) * values[t + 1] + lam * G[t + 1]`. `lam = 1` gives the outcome at every frame
    (Monte Carlo), `lam = 0` the one-step bootstrap."""
    returns = torch.empty_like(values)
    returns[-1] = final
    for t in range(len(values) - 2, -1, -1):
        returns[t] = (1 - lam) * values[t + 1] + lam * returns[t + 1]
    return returns


def mixed_target(returns, final, weight):
    """`weight * returns + (1 - weight) * final`; `weight = 0` is the outcome alone."""
    return weight * returns + (1 - weight) * final


class Ema:
    """An exponential moving average copy of a net: `update(net)` moves it `1 - decay` towards `net`."""

    def __init__(self, net, decay):
        self.decay = decay
        self.net = copy.deepcopy(net).eval()
        for parameter in self.net.parameters():
            parameter.requires_grad_(False)

    @torch.no_grad()
    def update(self, net):
        for mine, theirs in zip(self.net.parameters(), net.parameters()):
            mine.mul_(self.decay).add_(theirs.detach(), alpha=1 - self.decay)
