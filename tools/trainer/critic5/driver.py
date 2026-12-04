"""`train_critic5.py`: fit a whole network as the critic `--critic-checkpoint` reads (see `critic5`)."""
import argparse
import json
import os
from contextlib import ExitStack
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
from checkpoint4 import atomic_save
from policy_training4.targets import probability_contract
from recurrent_ppo4.checkpoint import load_policy
from recurrent_ppo4.driver import host_budget, loader_workers
from value_calibration4.checkpoint import file_digest
from value_calibration4.model_identity import source_identity

from . import metrics
from .data import (DECK_HOLD_OUT, GAME_HOLD_OUT, TRAIN, Mixture, assign_splits, held_out_decks, open_part,
                   parse_spec)
from .fit import LaneWeights, collect, group_step

KIND = 'critic5_whole_network_value_v1'
THINKING = 'prepare_policy_targets: a net decision at its recorded depth, any other decision at 1'


def arguments(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--init', required=True, help='The network to start from (a full checkpoint, or a directory with net.pt)')
    ap.add_argument('--data', action='append', required=True, metavar='DIR=WEIGHT:HOLD:DOMAIN[:SEATS]',
                    help='A dataset, its loss weight, its game hold-out modulus (game id 0 modulo HOLD is held '
                         'out; 0 holds none out), its domain (0 is the deployed one; others get an intercept in '
                         'training only) and whose histories: net (the net played them, default) or all. The '
                         'first is the newest on-policy collection, on whose hold-outs the critic is measured.')
    ap.add_argument('--out', required=True, help='The critic checkpoint to write')
    ap.add_argument('--report', help='Also write the report here, as JSON')
    ap.add_argument('--epochs', type=int, default=2)
    ap.add_argument('--histories-per-step', type=int, default=64)
    ap.add_argument('--lanes', type=int, default=32)
    ap.add_argument('--unroll', type=int, default=32)
    ap.add_argument('--lr', type=float, default=3e-5)
    ap.add_argument('--weight-decay', type=float, default=0.)
    ap.add_argument('--intercept-lr', type=float, default=1e-2)
    ap.add_argument('--seed', type=int, default=31431)
    ap.add_argument('--deck-hold-out-every', type=int, default=8,
                    help='Hold out one in N of all seated decks (rounded up), chosen by the SHA-256 of their key; '
                         '0 holds out only --hold-out-deck')
    ap.add_argument('--hold-out-deck', action='append', default=[], metavar='KEY',
                    help='Also hold out this deck, whole: every game that seated it in either seat')
    ap.add_argument('--allow-games-without-decks', action='store_true',
                    help='Train on games whose markers name no seated decks (converted before convert4 recorded '
                         'them), although they may seat held-out decks; the report counts them')
    ap.add_argument('--loader-workers', type=int, default=-1,
                    help='Forked collation workers; -1 sizes them to the cores, /dev/shm and memory')
    ap.add_argument('--device', default='cuda')
    args = ap.parse_args(argv)
    try:
        args.specs = [parse_spec(text) for text in args.data]
    except ValueError as error:
        ap.error(str(error))
    if (args.epochs < 1 or args.histories_per_step < 1 or args.lanes < 1 or args.unroll < 1
            or not args.lr > 0 or args.weight_decay < 0 or not args.intercept_lr > 0
            or args.deck_hold_out_every < 0 or args.loader_workers < -1):
        ap.error('Invalid critic training settings')
    if not args.specs[0].hold:
        ap.error('The first --data is measured on its game hold-out: give it a HOLD above 0')
    return args


def open_parts(args, saved, net, resources):
    parts, seen = [], {}
    for spec in args.specs:
        dataset = D.TrajectoryDataset4(spec.path, split='train', encoder_version=saved['encoder_version'],
                                       unroll_len=args.unroll, max_shards=0)
        resources.callback(dataset.store.close)
        if dataset.structure.digest != net.rules.digest:
            raise ValueError(f"{spec.path}: its rule catalog differs from the init network's")
        if dataset.fingerprint in seen:
            raise ValueError(f'{spec.path} is the same dataset as {seen[dataset.fingerprint]}')
        seen[dataset.fingerprint] = spec.path
        parts.append(open_part(spec, dataset))
    return parts


def describe(mixture, unknown):
    sets = []
    for number, part in enumerate(mixture.parts):
        splits = {}
        for name in (TRAIN, GAME_HOLD_OUT, DECK_HOLD_OUT):
            histories = mixture.histories(number, name)
            splits[name] = dict(histories=len(histories), frames=sum(mixture.frames(history) for history in histories))
        sets.append(dict(path=str(part.spec.path), fingerprint=part.dataset.fingerprint, weight=part.spec.weight,
                         hold=part.spec.hold, domain=part.spec.domain, seats=part.spec.seats,
                         histories=len(part.histories), dropped_histories=part.dropped_histories,
                         games=len(set(part.games)), histories_without_seated_decks=unknown.get(str(part.spec.path), 0),
                         splits=splits))
    return sets


def main(argv=None):
    args = arguments(argv)
    os.environ.setdefault('CUBLAS_WORKSPACE_CONFIG', ':4096:8')
    torch.use_deterministic_algorithms(True)
    cores = len(os.sched_getaffinity(0))
    torch.set_num_threads(int(os.environ.get('OMP_NUM_THREADS') or cores))
    torch.manual_seed(args.seed)
    device = torch.device(args.device)
    init = Path(args.init).expanduser()
    if init.is_dir():
        init = init / 'net.pt'
    saved = torch.load(init, map_location='cpu', weights_only=False)
    net = load_policy(saved, device).eval()
    shm, available = host_budget()
    workers = loader_workers(args.loader_workers, cores, args.lanes, args.unroll, shm, available)
    print(f'[loader] cores={cores} collation_workers={workers} shm_gib={shm / 2**30:.1f} '
          f'available_gib={available / 2**30:.1f}', flush=True)
    with ExitStack() as resources:
        parts = open_parts(args, saved, net, resources)
        held = held_out_decks(parts, args.deck_hold_out_every, args.hold_out_deck)
        unknown = assign_splits(parts, held, args.allow_games_without_decks)
        newest = parts[0]
        if (args.deck_hold_out_every or args.hold_out_deck) and DECK_HOLD_OUT not in newest.splits:
            raise ValueError(f'{newest.spec.path}: no game seated a held-out deck '
                             f'({", ".join(held) or "no ready marker names seated decks"}); convert it again with '
                             f'convert4 that records seated_decks, name decks it seated with --hold-out-deck, or '
                             f'pass --deck-hold-out-every 0 to measure no deck hold-out')
        if 2 * newest.splits.count(DECK_HOLD_OUT) > len(newest.splits):
            raise ValueError(f'{newest.spec.path}: the held-out decks ({", ".join(held)}) sat in most of its games; '
                             f'name fewer with --deck-hold-out-every 0 and --hold-out-deck')
        if GAME_HOLD_OUT not in newest.splits:
            raise ValueError(f'{newest.spec.path}: no game is in its game hold-out')
        mixture = Mixture(parts)
        mixture.collate_workers = workers
        prefixes = mixture.prefixes()
        training = [history for number in range(len(parts)) for history in mixture.histories(number, TRAIN)]
        if not training:
            raise ValueError('No history is left to train on')
        contract = probability_contract(newest.dataset.meta)
        measured = dict(fit=mixture.histories(0, TRAIN), game_hold_out=mixture.histories(0, GAME_HOLD_OUT),
                        deck_hold_out=mixture.histories(0, DECK_HOLD_OUT))

        def measure(name, part=0):
            """A set of the newest collection (certified decisions marked), or a hold-out of another."""
            if part:
                return metrics.summary(collect(net, mixture, mixture.histories(part, name), prefixes, device,
                                               args.lanes))
            return metrics.summary(collect(net, mixture, measured[name], prefixes, device, args.lanes, contract))

        before = dict(game_hold_out=measure('game_hold_out'), deck_hold_out=measure('deck_hold_out'))
        print('[critic5] before ' + json.dumps(before, sort_keys=True), flush=True)
        initial = {name: parameter.detach().cpu().clone() for name, parameter in net.named_parameters()}
        offsets = torch.zeros(max(spec.domain for spec in args.specs) + 1, device=device, requires_grad=True)
        parameters = [parameter for parameter in net.parameters() if parameter.requires_grad]
        optimizer = torch.optim.AdamW([dict(params=parameters, lr=args.lr, weight_decay=args.weight_decay),
                                       dict(params=[offsets], lr=args.intercept_lr, weight_decay=0.)])
        weights, rng, epochs, steps = LaneWeights(mixture), np.random.default_rng(args.seed), [], 0
        touched = set()
        for epoch in range(1, args.epochs + 1):
            order = rng.permutation(len(training))
            losses, norms = [], []
            for start in range(0, len(order), args.histories_per_step):
                group = [training[index] for index in order[start:start + args.histories_per_step]]
                loss, norm = group_step(net, offsets, optimizer, parameters + [offsets], mixture, group, prefixes,
                                        device, args.lanes, weights)
                touched.update(name for name, parameter in net.named_parameters() if parameter.grad is not None)
                losses.append(loss)
                norms.append(norm)
                steps += 1
            monitored = measure('game_hold_out')
            epochs.append(dict(epoch=epoch, steps=len(losses), train_value_loss_mean=float(np.mean(losses)),
                               grad_norm_mean=float(np.mean(norms)), grad_norm_max=float(np.max(norms)),
                               game_hold_out_value_loss=monitored['value_loss'],
                               game_hold_out_explained_variance=monitored['explained_variance'],
                               intercepts=offsets.detach().cpu().tolist()))
            print('[critic5] ' + json.dumps(epochs[-1], sort_keys=True), flush=True)
        after = {name: measure(name) for name in measured}
        others = {str(part.spec.path): {name: measure(name, number) for name in (GAME_HOLD_OUT, DECK_HOLD_OUT)}
                  for number, part in enumerate(parts) if number}
        untouched = sorted(set(initial) - touched)
        current = dict(net.named_parameters())
        moved = [name for name in untouched if not torch.equal(current[name].detach().cpu(), initial[name])]
        if moved:
            raise RuntimeError(f'Parameters without a gradient moved: {moved[:5]}')
        seated = {key for part in parts for seats in part.decks.values() for key in seats if key}
        report = dict(
            kind=KIND, init=str(init), init_sha256=file_digest(init), sets=describe(mixture, unknown),
            held_out_decks=held, named_decks_never_seated=sorted(set(args.hold_out_deck) - seated),
            settings=dict(epochs=args.epochs, histories_per_step=args.histories_per_step, lanes=args.lanes,
                          unroll=args.unroll, lr=args.lr, weight_decay=args.weight_decay,
                          intercept_lr=args.intercept_lr, seed=args.seed,
                          deck_hold_out_every=args.deck_hold_out_every, collation_workers=workers,
                          thinking=THINKING, memory='zero at each history, detached at each unroll boundary',
                          loss='.5 * sum(w * (V_domain - outcome)^2) / sum(w) over each step\'s frames'),
            steps=steps, epochs=epochs, intercepts=dict(enumerate(offsets.detach().cpu().tolist())),
            measured=str(newest.spec.path), before=before, after=after, other_sets=others,
            step_a=metrics.step_a(after['game_hold_out'], after['deck_hold_out'], after['fit']),
            metric_definitions=metrics.__doc__,
            parameters=dict(trained=len(touched), untouched=len(untouched),
                            untouched_modules=sorted({name.split('.')[0] for name in untouched})))
        identity = source_identity(saved)
        for key in ('encoder_warmstart', 'candidate_context_warmstart'):
            if key in saved:
                identity[key] = saved[key]
        out = Path(args.out).expanduser()
        out.parent.mkdir(parents=True, exist_ok=True)
        atomic_save({**identity, 'structure': saved['structure'],
                     'state_dict': {key: value.detach().cpu() for key, value in net.state_dict().items()},
                     'critic5': report}, out)
        if args.report:
            Path(args.report).expanduser().write_text(json.dumps(report, indent=1, sort_keys=True))
        print('[critic5] ' + json.dumps(dict(out=str(out), step_a=report['step_a'], after=after), sort_keys=True),
              flush=True)
        return report
