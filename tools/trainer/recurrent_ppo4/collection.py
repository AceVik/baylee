"""Linear-time, current-weight recurrent inference for a complete PPO audit."""

from contextlib import nullcontext

import torch

import dataset4 as D
import model4 as M
from policy_math4 import action_logprob_and_kl
from .forward import advance


def stream_collection_probabilities(net, dataset, prefixes, device, batch_size, observe=None):
    """Visit each segment once while weights are fixed for this entire audit.

    State starts at zero for each admitted history. It is carried only within
    that history, never taken from the behavior cache or an earlier audit. The
    optimizer's differentiable unroll/burn-in remains a separate computation.
    The caller owns no_grad and clears the rule cache on completion/failure.
    `observe(indices, batch, t, output)` sees every frame's outputs as well, such
    as `policy_training4.drift.Drift.observe`.
    """
    for indices, batch, outputs in stream_collection_batches(
            net, dataset, prefixes, device, batch_size):
        for t, output in enumerate(outputs):
            if observe is not None:
                observe(indices, batch, t, output)
            mask = (batch["actor_mask"][:, t] & batch["step_valid"][:, t]).to(device).bool()
            logprob, _ = action_logprob_and_kl(
                *output[1:4], *output[1:4], batch, t)
            yield logprob[mask], batch["behavior_lp"][:, t].to(device)[mask]


def stream_collection_batches(net, dataset, prefixes, device, batch_size, *,
                              board_chunk=0, phase=None, cpu_execution_hints=False, resume=None, carry=None):
    """Same complete-history scheduling, with optional tensor-probe instrumentation.

    Chunking merges independent board encodings only. No optimizer grouping or
    history boundary changes. The caller still owns no_grad/cache cleanup.

    `resume` `(batch, hidden)` starts at that batch of the schedule with the lanes' memory after
    the one before it (a journaled pass, `passcache`); `carry` (a dict) gets `batches` (their count),
    `next` and `hidden` after each batch yielded.
    """
    if batch_size < 1:
        raise ValueError("Collection audit batch size must be positive")
    if board_chunk not in (0, 4):
        raise ValueError("Collection spatial chunk must be zero or four")
    if cpu_execution_hints and (board_chunk != 0 or batch_size != 4):
        raise ValueError('CPU execution-hint probe requires B4 and per-frame boards')
    scope = phase or (lambda _name: nullcontext())
    net.eval()
    hidden = None
    previous = None
    batches = list(D.StatefulBatchSampler4(dataset, batch_size, shuffle=False))
    first = 0
    if resume is not None:
        first, hidden = resume
        if first:
            hidden = hidden.to(device)
            previous = [index if index >= 0 else None for index in batches[first - 1]]
        else:
            hidden = None
    if carry is not None:
        carry['batches'] = len(batches)
    # Encoded ahead by `dataset.collate_workers` loader workers, where set: the same batches.
    loaded = D.collated_batches(dataset, batches[first:])
    for number, indices in enumerate(batches[first:], first):
        if hidden is None:
            hidden = torch.zeros(len(indices), M.RECURRENT_SLOTS, net.cfg.d_model,
                                 device=device)
            previous = [None] * len(indices)
        reset = []
        for lane, index in enumerate(indices):
            prefix = () if index < 0 else prefixes[index]
            if prefix and previous[lane] != prefix[-1]:
                raise ValueError("Collection audit lane is not a contiguous history")
            reset.append(not prefix)
            previous[lane] = index if index >= 0 else None
        hidden = torch.where(torch.tensor(reset, device=device)[:, None, None],
                             torch.zeros_like(hidden), hidden)
        with scope("collation"):
            _, batch = next(loaded)
        with scope("structure"):
            net.clear_structure()
            net.prepare_structure((batch["entity_rules"], batch["cand_rules"]))
        outputs, hidden = advance(net, batch, hidden, device,
                                  board_chunk=board_chunk, phase=phase,
                                  cpu_execution_hints=cpu_execution_hints)
        if carry is not None:
            carry['next'], carry['hidden'] = number + 1, hidden
        yield indices, batch, outputs
