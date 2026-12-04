"""`recurrent_ppo4.forward.advance` on CUDA against its per-frame-copy reference: speed and bit identity.

    cd tools/trainer && OMP_NUM_THREADS=4 python bench_unroll_inputs4.py --batch-size 32 --unroll 32

Run from tools/trainer with `trajectory_cache4` on PATH (the model's structure digest needs it).
Exits 0 when every identity holds, 1 when one fails, 2 without CUDA.

Arms: `reference` copies each frame of each input from the host on its own (8db69ee57b, frozen in
`test_unroll_inputs4`); `pinned` and `pageable` copy each batch tensor once (`UnrollInputs`), from
page-locked or pageable host memory (`forward.PIN_HOST`). The batches are synthetic, strided as
`collate_trajectories` gives them, of three extents taken in turn; the net is a fresh v5 with
activation checkpointing, as trained.

Identity runs under deterministic algorithms: two reference runs must agree before a comparison
means anything (`reference_repeatable`). Then outputs, final memory, parameter gradients and the
PPO log-probabilities from the staged fields must equal the reference's (`torch.equal`). Timing runs
without them, gradients on, arms interleaved: `host_ms` until `advance` returns, `device_ms` until
the stream drains, medians. Prints one JSON object.
"""
import argparse
import json
import os
import statistics
import sys
import time
from unittest.mock import patch

os.environ.setdefault('CUBLAS_WORKSPACE_CONFIG', ':4096:8')

import torch

import model5 as M
from policy_math4 import action_logprob_and_kl
from recurrent_ppo4 import episodes as E
from recurrent_ppo4 import forward as F
from test_unroll_inputs4 import finite_sum, reference_advance, synthetic_batch

ARMS = ('reference', 'pinned', 'pageable')


def parse_args(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    parser.add_argument('--batch-size', type=int, default=32)
    parser.add_argument('--unroll', type=int, default=32)
    parser.add_argument('--entities', type=int, default=160)
    parser.add_argument('--edges', type=int, default=640)
    parser.add_argument('--cands', type=int, default=48)
    parser.add_argument('--pairs', type=int, default=96)
    parser.add_argument('--d-model', type=int, default=512)
    parser.add_argument('--layers', type=int, default=8)
    parser.add_argument('--heads', type=int, default=8)
    parser.add_argument('--d-ff', type=int, default=2048)
    parser.add_argument('--batches', type=int, default=3, help='synthetic batches taken in turn, sizes x1, .75, 1.25')
    parser.add_argument('--repeats', type=int, default=12)
    parser.add_argument('--warmup', type=int, default=2)
    parser.add_argument('--device', default='cuda', help='cpu only smoke-tests this script')
    return parser.parse_args(argv)


def run(arm, net, batch, h, device, **options):
    if arm == 'reference':
        return reference_advance(net, batch, h, device, **options)
    with patch.object(F, 'PIN_HOST', arm == 'pinned'):
        return F.advance(net, batch, h, device, **options)


def result(arm, net, batch, h, device, **options):
    """Outputs, final memory and the parameter gradients of a scalar they all feed."""
    outputs, final = run(arm, net, batch, h, device, **options)
    finite_sum(outputs, final).backward()
    grads = [None if p.grad is None else p.grad.clone() for p in net.parameters()]
    net.zero_grad(set_to_none=True)
    return [tensor.detach() for out in outputs for tensor in out] + [final.detach()], grads


def equal(first, second):
    def same(a, b):
        return len(a) == len(b) and all((x is None and y is None) or (x is not None and y is not None and
                                                                     torch.equal(x, y)) for x, y in zip(a, b))
    return same(first[0], second[0]) and same(first[1], second[1])


def logprobs_equal(net, batch, h, device):
    """`action_logprob_and_kl` from the host batch and from the fields `group_terms` stages."""
    with torch.no_grad():
        outputs, _ = F.advance(net, batch, h, device)
    fields = {name: F.to_device(batch[name], device) for name in E.PPO_FIELDS}
    for t, out in enumerate(outputs):
        host = action_logprob_and_kl(*out[1:4], *out[1:4], batch, t)
        staged = action_logprob_and_kl(*out[1:4], *out[1:4], fields, t)
        if not all(torch.equal(a, b) for a, b in zip(host, staged)):
            return False
    return True


def main(argv=None):
    args = parse_args(argv)
    device = torch.device(args.device)
    cuda = device.type == 'cuda'
    if cuda and not torch.cuda.is_available():
        print('CUDA is not available', file=sys.stderr)
        return 2
    synchronize = torch.cuda.synchronize if cuda else (lambda: None)
    torch.manual_seed(0)
    net = M.PlayerNet5(M.Config5(d_model=args.d_model, n_heads=args.heads, n_layers=args.layers, d_ff=args.d_ff,
                                 relational_revision=2, candidate_context_revision=2,
                                 activation_checkpointing=True))
    net.checkpoint_during_eval = True
    net = net.to(device).eval()
    # Batches of different extents in turn, so a pinned arm's host buffers are not one size every time.
    batches = [synthetic_batch(args.batch_size, args.unroll, *(max(1, round(size * scale)) for size in
                               (args.entities, args.edges, args.cands, args.pairs)), seed=index)
               for index, scale in zip(range(args.batches), (1., .75, 1.25) * args.batches)]
    batch = batches[0]
    h = torch.randn(args.batch_size, M.RECURRENT_SLOTS, args.d_model, device=device)
    inputs = [sum(value[name].numel() * value[name].element_size() for name in F.FRAME_INPUTS) for value in batches]
    report = dict(gpu=torch.cuda.get_device_name(device) if cuda else None, torch=torch.__version__,
                  input_mib=[round(size / 2**20, 1) for size in inputs],
                  whole_unroll=[size <= F.WHOLE_UNROLL_BYTES for size in inputs], **vars(args))

    torch.use_deterministic_algorithms(True, warn_only=True)
    try:
        reference = result('reference', net, batch, h, device)
        report['reference_repeatable'] = equal(reference, result('reference', net, batch, h, device))
        identical = {arm: equal(reference, result(arm, net, batch, h, device)) for arm in ARMS[1:]}
        identical['board_chunk_4'] = equal(result('reference', net, batch, h, device, board_chunk=4),
                                           result('pinned', net, batch, h, device, board_chunk=4))
        identical['cpu_execution_hints'] = equal(result('reference', net, batch, h, device, cpu_execution_hints=True),
                                                 result('pinned', net, batch, h, device, cpu_execution_hints=True))
        identical['ppo_logprobs'] = logprobs_equal(net, batch, h, device)
        report['bit_identical'] = identical
    finally:
        torch.use_deterministic_algorithms(False)

    host = {arm: [] for arm in ARMS}
    total = {arm: [] for arm in ARMS}
    peak = dict.fromkeys(ARMS, 0)
    for repeat in range(args.warmup + args.repeats):
        batch = batches[repeat % len(batches)]
        for arm in ARMS:
            synchronize()
            if cuda:
                torch.cuda.reset_peak_memory_stats()
            start = time.perf_counter()
            outputs, final = run(arm, net, batch, h, device)
            returned = time.perf_counter()
            synchronize()
            drained = time.perf_counter()
            del outputs, final
            if repeat >= args.warmup:
                host[arm].append(1e3 * (returned - start))
                total[arm].append(1e3 * (drained - start))
                peak[arm] = max(peak[arm], torch.cuda.max_memory_allocated() if cuda else 0)
    report['host_ms'] = {arm: round(statistics.median(values), 2) for arm, values in host.items()}
    report['device_ms'] = {arm: round(statistics.median(values), 2) for arm, values in total.items()}
    report['peak_mib'] = {arm: round(value / 2**20) for arm, value in peak.items()}
    report['speedup'] = {arm: round(report['device_ms']['reference'] / report['device_ms'][arm], 3)
                         for arm in ARMS[1:]}
    print(json.dumps(report, sort_keys=True))
    return 0 if report['reference_repeatable'] and all(identical.values()) else 1


if __name__ == '__main__':
    sys.exit(main())
