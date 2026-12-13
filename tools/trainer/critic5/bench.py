"""Throughput of the critic's optimizer step, and the precision gate of bfloat16 (Kritiker 2, W8a).

`--bench-steps N` trains N optimizer steps of the run's own settings (the same stream, the same
`group_step`) with no measuring pass before or after, and reports per step the seconds, the seconds
the device waited for the next lane batch, the frames and decisions it read and, in total, the rates
and the device memory. It is the measurement of what a setting (`--lanes`, `--precision`,
`--board-chunk`, `--activation-checkpointing`, `--compile`) is worth; it trains the net it is given and
writes nothing but the report.

`--precision-gate N` is the gate bf16 (or, with `--gate-candidate tf32`, TF32) must pass before a long fit
uses it: over N steps, on the same weights and the same lane batches, the step's gradient is read in
float32 (TF32 off) and in the candidate, and the gate holds where the norms differ by at most
`PRECISION_TOLERANCE` (Kritiker 2 plan, section 3.1: 10 %; the first critic's were 35 %). The step itself
is taken with the float32 gradient, so the two readings follow one path. The cosine of the two gradients
and the relative difference of the step's loss are reported beside it.
"""
import time

import numpy as np
import torch

from . import pack
from .feed import Ahead, Steps
from .fit import BF16, FP32, critic_mode, group_step, step_parts, uses_tf32

#: The largest relative difference of the gradient norms (bf16 against fp32) the gate allows.
PRECISION_TOLERANCE = .10


class NoStep:
    """An optimizer that takes no step: the gradients of `group_step` stay for the reader."""

    def __init__(self, optimizer):
        self.optimizer = optimizer

    def zero_grad(self, set_to_none=True):
        self.optimizer.zero_grad(set_to_none=set_to_none)

    def step(self):
        pass


def _flat(parameters):
    return torch.cat([p.grad.detach().float().flatten() for p in parameters if p.grad is not None])


def precision_gate(net, heads, optimizer, parameters, mixture, training, order, prefixes, device, args, weights,
                   settings, long, allow_tf32):
    """The precision gate over `args.precision_gate` steps (see the module's doc): a dict with each
    step's two norms and losses, their relative differences and the gradients' cosine, and `passed`."""
    count = args.precision_gate
    candidate = args.gate_candidate
    starts, groups = pack.epoch_steps(training, order, 0, 0, count, args.histories_per_step)
    was, tf32 = getattr(net, 'critic_precision', FP32), torch.backends.cuda.matmul.allow_tf32
    rows = []
    try:
        for number, group in enumerate(groups):
            parts = step_parts(group, args.lanes, long)
            grads, norms, losses = {}, {}, {}
            for precision in (FP32, candidate):
                net.critic_precision = critic_mode(precision)
                allow_tf32(uses_tf32(precision))
                losses[precision], _, _, norms[precision] = group_step(
                    net, heads, NoStep(optimizer), parameters, mixture, group, prefixes, device, args.lanes, weights,
                    settings, parts=parts)
                grads[precision] = _flat(parameters).clone()
            net.critic_precision = FP32
            allow_tf32(False)
            # The step follows the float32 reading: its (clipped) gradients are restored and applied.
            offset = 0
            for parameter in parameters:
                if parameter.grad is not None:
                    size = parameter.numel()
                    parameter.grad.copy_(grads[FP32][offset:offset + size].view_as(parameter.grad))
                    offset += size
            optimizer.step()
            full, other = norms[FP32], norms[candidate]
            cosine = float(torch.nn.functional.cosine_similarity(grads[FP32], grads[candidate], dim=0))
            rows.append({'step': number + 1, 'norm_fp32': full, f'norm_{candidate}': other,
                         'loss_fp32': losses[FP32], f'loss_{candidate}': losses[candidate],
                         'loss_relative_difference': abs(losses[candidate] - losses[FP32]) / max(abs(losses[FP32]), 1e-12),
                         'relative_difference': abs(other - full) / max(full, 1e-12), 'cosine': cosine})
            print(f'[critic5] precision gate step={number + 1} fp32={full:.4f} {candidate}={other:.4f} '
                  f'difference={rows[-1]["relative_difference"]:.4f} loss_difference={rows[-1]["loss_relative_difference"]:.5f} '
                  f'cosine={cosine:.5f}', flush=True)
    finally:
        net.critic_precision = was
        allow_tf32(tf32)
    worst = max(row['relative_difference'] for row in rows)
    return dict(kind='critic5_precision_gate_v1', candidate=candidate, steps=len(rows), tolerance=PRECISION_TOLERANCE,
                worst_relative_difference=worst,
                mean_relative_difference=float(np.mean([row['relative_difference'] for row in rows])),
                worst_loss_relative_difference=max(row['loss_relative_difference'] for row in rows),
                min_cosine=min(row['cosine'] for row in rows), passed=bool(worst <= PRECISION_TOLERANCE),
                steps_detail=rows)


def _waited(feed):
    stream = feed.stream if feed is not None else None
    return stream.waited if isinstance(stream, Ahead) else 0.


def profiled_step(net, heads, optimizer, parameters, mixture, group, parts, prefixes, device, args, weights, settings):
    """One more step under the torch profiler: the wall seconds, the seconds the device spent in kernels
    and what share of them the five largest kernels took. The rest of the wall time is the host's (the
    launches, the Python around them, the copies)."""
    from torch.profiler import ProfilerActivity, profile
    torch.cuda.synchronize()
    with profile(activities=[ProfilerActivity.CPU, ProfilerActivity.CUDA]) as trace:
        began = time.monotonic()
        group_step(net, heads, optimizer, parameters, mixture, group, prefixes, device, args.lanes, weights, settings,
                   parts=parts)
        torch.cuda.synchronize()
        wall = time.monotonic() - began
    events = [event for event in trace.key_averages() if event.self_device_time_total > 0]
    kernel = sum(event.self_device_time_total for event in events) / 1e6
    top = sorted(events, key=lambda event: -event.self_device_time_total)[:5]
    return dict(wall_seconds=wall, kernel_seconds=kernel, gpu_busy_fraction=kernel / wall,
                host_seconds=wall - kernel, kernels=len(events),
                top=[dict(name=event.key[:80], seconds=event.self_device_time_total / 1e6, calls=event.count)
                     for event in top])


def throughput(net, heads, optimizer, parameters, mixture, training, order, prefixes, device, args, weights,
               settings, long):
    """`--bench-steps`: a report of `args.bench_steps` steps after `args.bench_warmup` unmeasured ones."""
    total = args.bench_warmup + args.bench_steps
    _, groups = pack.epoch_steps(training, order, 0, 0, total, args.histories_per_step)
    if len(groups) < total:
        raise ValueError(f'--bench-steps {args.bench_steps} with {args.bench_warmup} warm-up steps needs {total} '
                         f'steps of {args.histories_per_step} histories; the training set has {len(groups)}')
    step_lanes = [step_parts(group, args.lanes, long) for group in groups]
    feed = Steps(mixture, step_lanes, device, args.prefetch_chunks) if args.prefetch_chunks else None
    cuda = torch.device(device).type == 'cuda'
    rows, mark = [], 0.
    try:
        for number, (group, parts) in enumerate(zip(groups, step_lanes)):
            if number == args.bench_warmup:
                if cuda:
                    torch.cuda.synchronize()
                    torch.cuda.reset_peak_memory_stats()
                mark = _waited(feed)
            if cuda:
                torch.cuda.synchronize()
            started, waited = time.monotonic(), _waited(feed)
            loss, move, _, norm = group_step(net, heads, optimizer, parameters, mixture, group, prefixes, device,
                                             args.lanes, weights, settings,
                                             chunks=None if feed is None else feed.next_step(), parts=parts)
            if cuda:
                torch.cuda.synchronize()
            seconds = time.monotonic() - started
            frames = sum(mixture.frames(history) for history in group)
            decisions = sum(int(sum(weights.decisions[segment] for segment in history)) for history in group)
            row = dict(step=number + 1, seconds=seconds, wait_seconds=_waited(feed) - waited, frames=frames,
                       decisions=decisions, loss=loss, move_loss=move, grad_norm=norm, measured=number >= args.bench_warmup)
            rows.append(row)
            print(f'[critic5] bench step={row["step"]} seconds={seconds:.2f} wait={row["wait_seconds"]:.2f} '
                  f'frames={frames} decisions={decisions} loss={loss:.4f}', flush=True)
    finally:
        if feed is not None:
            feed.close()
    profile = None
    if args.bench_profile and cuda:
        profile = profiled_step(net, heads, optimizer, parameters, mixture, groups[-1], step_lanes[-1], prefixes, device,
                                args, weights, settings)
    measured = [row for row in rows if row['measured']]
    seconds = sum(row['seconds'] for row in measured)
    report = dict(kind='critic5_throughput_v1', steps=len(measured), warmup_steps=args.bench_warmup,
                  seconds=seconds, seconds_per_step=seconds / len(measured),
                  wait_seconds=sum(row['wait_seconds'] for row in measured),
                  frames=sum(row['frames'] for row in measured), decisions=sum(row['decisions'] for row in measured),
                  histories_per_step=args.histories_per_step, lanes=args.lanes, precision=args.precision,
                  board_chunk=args.board_chunk, activation_checkpointing=args.activation_checkpointing,
                  compile=getattr(args, 'compile', 'off'), tower=None if args.tower is None else list(args.tower),
                  collation_threads=mixture.threads)
    report['frames_per_s'] = report['frames'] / seconds
    report['decisions_per_s'] = report['decisions'] / seconds
    report['data_wait_fraction'] = report['wait_seconds'] / seconds
    report['final_loss'] = rows[-1]['loss']
    if cuda:
        free, whole = torch.cuda.mem_get_info()
        report['device'] = dict(name=torch.cuda.get_device_name(device), total_bytes=int(whole),
                                peak_allocated_bytes=int(torch.cuda.max_memory_allocated()),
                                peak_reserved_bytes=int(torch.cuda.max_memory_reserved()))
    if profile is not None:
        report['profile'] = profile
    report['steps_detail'] = rows
    return report
