"""`train_critic5.py`: fit a whole network as the critic `--critic-checkpoint` reads (see `critic5`)."""
import argparse
import json
import os
import time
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

from . import crossfit, metrics, pilots, rates
from .data import (SEATS, DECK_HOLD_OUT, GAME_HOLD_OUT, OTHER_FOLD, TRAIN, Mixture, assign_splits, held_out_decks, holdout_floor,
                   open_part, parse_spec, Spec)
from .fit import Heads, LaneWeights, Settings, collect, group_step, parse_pilot_weights
from .head import AdvantageHead

KIND = 'critic5_whole_network_value_v2'
HEADS_KEY = 'critic5_heads'
THINKING = 'prepare_policy_targets: a net decision at its recorded depth, any other decision at 1'


def arguments(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--init', help='The network to start from (a full checkpoint, or a directory with net.pt)')
    ap.add_argument('--data', action='append', default=[], metavar='DIR=WEIGHT:HOLD:DOMAIN[:SEATS]',
                    help='A dataset, its loss weight, its game hold-out modulus (game id 0 modulo HOLD is held '
                         'out; 0 holds none out), its domain (0 is the deployed one; others get an intercept in '
                         'training only) and whose histories: net (the net played them, default) or all. The '
                         'first is the newest on-policy collection, on whose hold-outs the critic is measured.')
    ap.add_argument('--merge-probe', metavar='REPORT.json',
                    help='Gate 2\'s gradient probe: write the verdict into this report (a --report of this critic). '
                         'Give the `recurrent_ppo4 --gradient-probe` outputs of one collection at --gae-lambda 1 and '
                         'below 1; no training')
    ap.add_argument('--probe-lambda1', metavar='FILE', help='The probe\'s output at --gae-lambda 1')
    ap.add_argument('--probe-lambda-low', metavar='FILE', help='The probe\'s output at --gae-lambda below 1')
    ap.add_argument('--out', help='The critic checkpoint to write')
    ap.add_argument('--report', help='Also write the report here, as JSON')
    ap.add_argument('--epochs', type=int, default=2)
    ap.add_argument('--histories-per-step', type=int, default=64)
    ap.add_argument('--max-steps', type=int, default=0,
                    help='Stop after this many optimizer steps over all epochs (0: no limit). The steps take '
                         'histories in the seeded random order, so a limit trains on a random subset')
    ap.add_argument('--log-every', type=int, default=25, help='Print training progress every N steps')
    ap.add_argument('--lanes', type=int, default=32)
    ap.add_argument('--unroll', type=int, default=32)
    ap.add_argument('--lr', type=float, default=None,
                    help='One learning rate for the whole net and the heads (the older uniform setting); without it '
                         'the three below apply')
    ap.add_argument('--lr-lower', type=float, default=1e-5, help='Layers below the upper third, embedders, memory')
    ap.add_argument('--lr-upper', type=float, default=3e-5,
                    help='The upper third of the trunk layers (9-12 of 12), the thinking block and the norms')
    ap.add_argument('--lr-heads', type=float, default=1e-4, help='The value head and the advantage head')
    ap.add_argument('--weight-decay', type=float, default=0.)
    ap.add_argument('--intercept-lr', type=float, default=1e-2,
                    help='The domain intercepts and the pilot-class offset tables')
    ap.add_argument('--critic-train-layers', metavar='FIRST-LAST', default='',
                    help='Tower mode: train only trunk layers FIRST-LAST (1-based, e.g. 9-12), the thinking block, '
                         'the norms and the heads; everything below stays the init\'s. The default trains the whole net')
    ap.add_argument('--no-advantage-head', action='store_true',
                    help='Train the value alone: no per-candidate advantage head (the policy heads then never move)')
    ap.add_argument('--move-weight', type=float, default=1.,
                    help='Weight of the played move\'s cross-entropy beside the seat cross-entropy')
    ap.add_argument('--search-advantage', action='store_true',
                    help='Add the pairwise regression (q_i - q_own) -> A_i on roots of the datasets\' '
                         'search-advantage/ sidecars')
    ap.add_argument('--search-weight', type=float, default=1.)
    ap.add_argument('--fold', choices=crossfit.FOLDS,
                    help='Cross-fit: train and measure on this fold\'s deals only (a deal is its seed and decks, not '
                         'a game id); the other fold is what --rate-out rates')
    ap.add_argument('--keep-duplicates', action='store_true',
                    help='Keep byte-identical duplicate games (by default only the first of each is kept)')
    ap.add_argument('--rate-out', metavar='FILE.npz',
                    help='Rate mode: write per-frame V and Q of the other fold\'s histories (see critic5.rates)')
    ap.add_argument('--rate-data', action='append', default=[], metavar='DIR[=SEATS]',
                    help='What to rate (default: the other fold of --data); net or all histories')
    ap.add_argument('--rate-only', action='store_true',
                    help='Train nothing: --init is a critic5 checkpoint (a --fold one) and --rate-out rates --rate-data')
    ap.add_argument('--measure-only', action='store_true',
                    help='Train nothing: --init is the critic5 checkpoint of a --fold run on the same --data; '
                         'measure it on that run\'s splits and write to --report the gates before and after a value '
                         'calibration fitted on the fit split (per format, seat count and kind)')
    ap.add_argument('--reference', help='A checkpoint whose value head the decision gate must beat (default: --init)')
    ap.add_argument('--teacher-class', default='llm:gpt-6.1-terra@low', help='The pilot class whose moves gate 3b ranks')
    ap.add_argument('--min-cell-frames', type=int, default=metrics.MIN_CELL_FRAMES,
                    help='Frames a format x phase x kind cell needs before its ECE or drift gates')
    ap.add_argument('--sanity-rows', action='append', default=[], metavar='FILE.jsonl',
                    help='Gate 3d: `gamelog4 enc11-sanity` rows (positions of the --data games); scored with the '
                         'advantage head and reported under gates.sanity')
    ap.add_argument('--bootstrap-draws', type=int, default=400)
    ap.add_argument('--seed', type=int, default=31431)
    ap.add_argument('--deck-hold-out-every', type=int, default=8,
                    help='Hold out one in N of all seated decks (rounded up), chosen by the SHA-256 of their key; '
                         '0 holds out only --hold-out-deck')
    ap.add_argument('--hold-out-deck', action='append', default=[], metavar='KEY',
                    help='Also hold out this deck, whole: every game that seated it in either seat')
    ap.add_argument('--hold-by', choices=('deal', 'game'), default='deal',
                    help='What HOLD of --data takes out: one deal in HOLD by a hash of its key (a game\'s twins go '
                         'with it), or one game id in HOLD')
    ap.add_argument('--holdout-floor', type=int, default=300, metavar='GAMES',
                    help='Games per format the domain-0 hold-out must have, with a fifth of it (60 of 300) wins and '
                         'as many losses; the run fails below it. 0 turns the check off')
    ap.add_argument('--pilot-weight', default='', metavar='CLASS=W,...',
                    help='Weight of a history by its seat\'s pilot class, times its set\'s: house=0.3,llm=0.5,'
                         'human=0.5,unknown=0.5,baylee=1.0 (llm or llm:MODEL@EFFORT); `plan` is Fable plan 6\'s table')
    ap.add_argument('--no-format-balance', action='store_true',
                    help='Leave the formats\' weights as they are (default: standard, highlander and commander '
                         'each a third of the training weight by decisions)')
    ap.add_argument('--allow-games-without-decks', action='store_true',
                    help='Train on games whose markers name no seated decks (converted before convert4 recorded '
                         'them), although they may seat held-out decks; the report counts them')
    ap.add_argument('--loader-workers', type=int, default=-1,
                    help='Forked collation workers; -1 sizes them to the cores, /dev/shm and memory')
    ap.add_argument('--device', default='cuda')
    args = ap.parse_args(argv)
    if args.merge_probe:
        if not (args.probe_lambda1 and args.probe_lambda_low):
            ap.error('--merge-probe needs --probe-lambda1 and --probe-lambda-low')
        return args
    if not args.init:
        ap.error('--init is required')
    try:
        args.specs = [parse_spec(text) for text in args.data]
    except ValueError as error:
        ap.error(str(error))
    if args.lr is not None:
        args.lr_lower = args.lr_upper = args.lr_heads = args.lr
    if (args.epochs < 1 or args.histories_per_step < 1 or args.lanes < 1 or args.unroll < 1 or args.max_steps < 0
            or args.log_every < 1
            or not min(args.lr_lower, args.lr_upper, args.lr_heads) > 0 or args.weight_decay < 0
            or not args.intercept_lr > 0 or args.deck_hold_out_every < 0 or args.loader_workers < -1
            or args.move_weight < 0 or args.search_weight < 0 or args.min_cell_frames < 1):
        ap.error('Invalid critic training settings')
    if args.holdout_floor < 0:
        ap.error('--holdout-floor is not negative')
    try:
        args.pilot_weights = parse_pilot_weights(args.pilot_weight)
    except ValueError as error:
        ap.error(str(error))
    args.rate_specs = []
    for text in args.rate_data:
        path, _, seats = text.partition('=')
        if seats not in ('', *SEATS):
            ap.error(f'--rate-data {text!r} is DIR[=net|all]')
        args.rate_specs.append(Spec(Path(path).expanduser(), seats=seats or 'net'))
    if args.rate_only:
        if not (args.rate_out and args.rate_specs) or args.data:
            ap.error('--rate-only rates --rate-data into --rate-out with no --data')
    else:
        if not args.specs:
            ap.error('--data is required')
        if not args.specs[0].hold:
            ap.error('The first --data is measured on its game hold-out: give it a HOLD above 0')
        if not (args.out or args.measure_only):
            ap.error('--out is required')
    if args.measure_only and (args.rate_only or args.rate_out or not args.report or not args.fold):
        ap.error('--measure-only writes only --report, for the critic of a --fold run: give --report and --fold')
    if args.rate_out and not (args.fold or args.rate_only):
        ap.error('--rate-out rates the other fold: train with --fold A or B')
    if args.critic_train_layers:
        try:
            first, _, last = args.critic_train_layers.partition('-')
            args.tower = (int(first), int(last or first))
        except ValueError:
            ap.error('--critic-train-layers is FIRST-LAST, e.g. 9-12')
        if not 1 <= args.tower[0] <= args.tower[1]:
            ap.error('--critic-train-layers is FIRST-LAST with 1 <= FIRST <= LAST')
    else:
        args.tower = None
    return args


def open_parts(specs, saved, net, args, resources):
    parts, seen = [], {}
    for spec in specs:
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


def _plain(value):
    """JSON of numpy scalars and arrays."""
    if isinstance(value, np.generic):
        return value.item()
    if isinstance(value, np.ndarray):
        return value.tolist()
    raise TypeError(f'{type(value)} is not JSON')


def _counts(values):
    counts = {}
    for value in values:
        counts[value] = counts.get(value, 0) + 1
    return counts


def describe(mixture, unknown):
    sets = []
    for number, part in enumerate(mixture.parts):
        splits = {}
        for name in (TRAIN, GAME_HOLD_OUT, DECK_HOLD_OUT, OTHER_FOLD):
            histories = mixture.histories(number, name)
            splits[name] = dict(histories=len(histories), frames=sum(mixture.frames(history) for history in histories))
        sets.append(dict(path=str(part.spec.path), fingerprint=part.dataset.fingerprint, weight=part.spec.weight,
                         hold=part.spec.hold, domain=part.spec.domain, seats=part.spec.seats,
                         histories=len(part.histories), dropped_histories=part.dropped_histories,
                         games=len(set(part.games)), histories_without_seated_decks=unknown.get(str(part.spec.path), 0),
                         pilot_classes=_counts(own for own, _ in part.classes),
                         opponent_classes=_counts(other for _, other in part.classes),
                         deal_key_basis=part.deal_basis,
                         games_with_a_recorded_format=sum(game in part.formats for game in set(part.games)),
                         formats=_counts(part.formats.get(game, 'unknown') for game in set(part.games)),
                         splits=splits))
    return sets


def tower_freeze(net, first, last):
    """Train only trunk layers `first`..`last` (1-based), the thinking block, the norms and the
    value head (the V1 tower of `training4.afterstate`); returns the names that can still train."""
    count = len(net.trunk_layers)
    if last > count:
        raise ValueError(f'--critic-train-layers {first}-{last}: the net has {count} trunk layers')
    names = [f'trunk_layers.{index}' for index in range(first - 1, last)] + [
        'trunk_norm', 'h_norm', 'thinking_block', 'seat_value_head']
    for parameter in net.parameters():
        parameter.requires_grad_(False)
    for name in names:
        for parameter in net.get_submodule(name).parameters():
            parameter.requires_grad_(True)
    return names


def optimizer_groups(net, heads, args):
    """AdamW groups: the lower layers and embedders, the upper third of the trunk with the thinking
    block, norms and candidate path, the value and advantage heads, and the offset tables."""
    count = len(net.trunk_layers)
    upper_from = count - max(1, round(count / 3))
    upper_prefixes = tuple(f'trunk_layers.{index}.' for index in range(upper_from, count)) + (
        'trunk_norm.', 'h_norm.', 'thinking_block.', 'deliberation.', 'cand_scorer.', 'cand_decoder.')
    lower, upper, value = [], [], []
    for name, parameter in net.named_parameters():
        if not parameter.requires_grad:
            continue
        (value if name.startswith('seat_value_head.') else upper if name.startswith(upper_prefixes) else lower
         ).append(parameter)
    groups = []
    for parameters, lr in ((lower, args.lr_lower), (upper, args.lr_upper), (value, args.lr_heads)):
        if parameters:
            groups.append(dict(params=parameters, lr=lr, weight_decay=args.weight_decay))
    if heads.adv is not None:
        groups.append(dict(params=list(heads.adv.parameters()), lr=args.lr_heads, weight_decay=args.weight_decay))
    groups.append(dict(params=[heads.domain] + list(heads.pilots.parameters()), lr=args.intercept_lr, weight_decay=0.))
    return groups


def build_heads(vocabulary, domains, width, device, advantage=True, saved=None):
    heads = Heads(torch.nn.Parameter(torch.zeros(domains, device=device)), pilots.PilotOffsets(vocabulary).to(device),
                  AdvantageHead(width).to(device) if advantage else None)
    if saved is not None:
        heads = load_heads(saved, heads, vocabulary, device)
    return heads


def load_heads(saved, heads, vocabulary, device):
    """The heads a critic5 checkpoint carries (`HEADS_KEY`), over `vocabulary`, a superset of its own."""
    state = saved[HEADS_KEY]
    own = pilots.PilotOffsets(pilots.Vocabulary.from_list(state['pilots']['classes']))
    own.load(state['pilots'])
    heads.pilots = own.extended(vocabulary).to(device)
    if state['adv_head'] is None:
        heads.adv = None
    else:
        heads.adv = AdvantageHead(state['adv_width']).to(device)
        heads.adv.load_state_dict(state['adv_head'])
    return heads


def heads_state(heads, args, fold):
    return dict(version=1, adv_head=None if heads.adv is None else {
        key: value.detach().cpu() for key, value in heads.adv.state_dict().items()},
        adv_width=None if heads.adv is None else heads.adv.body[0].in_features // 2,
        pilots=heads.pilots.state(), domain=heads.domain.detach().cpu(), fold=fold,
        train_layers=None if args.tower is None else list(args.tower))


def annotate(frames, mixture):
    """Adds `group` (a whole game's id: the bootstrap's unit), `history`, `format` and `kind`."""
    if frames is None:
        return None
    segments = frames['segment'].astype(np.int64)
    group, history = np.zeros(len(mixture), dtype=np.int64), np.zeros(len(mixture), dtype=np.int64)
    fmt = np.full(len(mixture), 'unknown', dtype=object)
    for number, part in enumerate(mixture.parts):
        for chosen, game in zip(mixture.histories(number), part.games):
            for segment in chosen:
                group[segment], history[segment] = number * 10 ** 9 + game, chosen[0]
                fmt[segment] = part.formats.get(game, 'unknown')
    frames['group'], frames['history'], frames['format'] = group[segments], history[segments], fmt[segments].astype(str)
    if 'decision' in frames:
        frames['kind'] = np.where(frames['decision'], 'decision', 'passive')
    return frames


def join(first, second):
    """The frames of two collections as one (their histories are disjoint)."""
    if first is None or second is None:
        return first or second
    return {name: np.concatenate([first[name], second[name]]) for name in first}


def subset(frames, mask):
    return {name: value[mask] for name, value in frames.items()}


def gates_report(summaries, fit_frames, frames, reference, args, classes):
    """Every gate on the hold-outs of the newest collection (`frames`: game and deck hold-out together,
    `reference` a value head's values on the same frames) and the training prior's."""
    step = metrics.step_a(summaries['game_hold_out'], summaries['deck_hold_out'], summaries['fit'])
    gates = dict(step_a=dict(passed=step['all_passed'], **step))
    decision = metrics.decision_gates(frames, reference, args.bootstrap_draws)
    gates['decision_frames'] = dict(passed=decision['all_passed'], **decision)
    gates['calibration_cells'] = metrics.calibration_cells(frames, args.min_cell_frames)
    gates['prior'] = metrics.prior_gate(frames, metrics.fit_prior(fit_frames), args.bootstrap_draws)
    gates['drift'] = metrics.drift(frames, args.min_cell_frames)
    return gates


def main(argv=None):
    args = arguments(argv)
    if args.merge_probe:
        from recurrent_ppo4.critic_gate import merge_probe
        verdict = merge_probe(args.merge_probe, args.probe_lambda1, args.probe_lambda_low)
        print('[critic5] gradient probe ' + json.dumps(verdict, sort_keys=True), flush=True)
        return verdict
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
        if args.rate_only:
            return rate_only(args, saved, net, init, workers, resources, device)
        parts = open_parts(args.specs, saved, net, args, resources)
        duplicates = {} if args.keep_duplicates else crossfit.drop_duplicates(parts)
        vocabulary = pilots.Vocabulary([name for part in parts for pair in part.classes for name in pair])
        held = held_out_decks(parts, args.deck_hold_out_every, args.hold_out_deck)
        unknown = assign_splits(parts, held, args.allow_games_without_decks, args.fold, args.hold_by)
        floor = holdout_floor(parts, args.holdout_floor) if args.holdout_floor else None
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
        try:
            contract = probability_contract(newest.dataset.meta)
        except ValueError as error:
            # A value-only conversion (convert4 --value-only) records no action probabilities, so no
            # decision is certified: the certified-decision figures are undefined and their gates fail.
            contract = None
            print(f'[critic5] {newest.spec.path}: no certified decisions ({error})', flush=True)
        tower = None if args.tower is None else tower_freeze(net, *args.tower)
        heads = build_heads(vocabulary, max(spec.domain for spec in args.specs) + 1, net.cfg.d_model, device,
                            not args.no_advantage_head)
        if args.measure_only:
            if HEADS_KEY not in saved or saved[HEADS_KEY].get('fold') != args.fold:
                raise ValueError(f'--measure-only needs the critic5 checkpoint of a --fold {args.fold} run')
            heads = load_heads(saved, heads, vocabulary, device)
            heads.domain.data.copy_(saved[HEADS_KEY]['domain'].to(device))
        weights = LaneWeights(mixture, vocabulary, args.pilot_weights, not args.no_format_balance)
        search = None
        if args.search_advantage:
            from .search import SearchLabels
            search = SearchLabels.load(parts)
        settings = Settings(args.move_weight, search, args.search_weight)
        measured = dict(fit=mixture.histories(0, TRAIN), game_hold_out=mixture.histories(0, GAME_HOLD_OUT),
                        deck_hold_out=mixture.histories(0, DECK_HOLD_OUT))

        def read(name, part=0, model=None):
            """Annotated frames of a set of the newest collection (certified decisions marked), or of
            a hold-out of another; None without histories."""
            histories = measured[name] if part == 0 else mixture.histories(part, name)
            return annotate(collect(model or net, mixture, histories, prefixes, device, args.lanes,
                                    contract if part == 0 else None, heads=heads, weights=weights), mixture)

        if args.measure_only:
            return measure_only(args, init, read, vocabulary)
        reference_net = net
        if args.reference:
            reference_saved = torch.load(Path(args.reference).expanduser(), map_location='cpu', weights_only=False)
            reference_net = load_policy(reference_saved, device).eval()
        before_frames = {name: read(name, model=reference_net) for name in ('game_hold_out', 'deck_hold_out')}
        before = {name: metrics.summary(frames) for name, frames in before_frames.items()}
        print('[critic5] before ' + json.dumps(before, sort_keys=True), flush=True)
        initial = {name: parameter.detach().cpu().clone() for name, parameter in net.named_parameters()}
        groups = optimizer_groups(net, heads, args)
        parameters = [parameter for group in groups for parameter in group['params']]
        optimizer = torch.optim.AdamW(groups)
        order_rng, epochs, steps, touched = np.random.default_rng(args.seed), [], 0, set()
        started = time.monotonic()
        for epoch in range(1, args.epochs + 1):
            if args.max_steps and steps >= args.max_steps:
                break
            order = order_rng.permutation(len(training))
            losses, moves, pairs, norms = [], [], [], []
            for start in range(0, len(order), args.histories_per_step):
                if args.max_steps and steps >= args.max_steps:
                    break
                group = [training[index] for index in order[start:start + args.histories_per_step]]
                loss, move, pairwise, norm = group_step(net, heads, optimizer, parameters, mixture, group, prefixes,
                                                        device, args.lanes, weights, settings)
                touched.update(name for name, parameter in net.named_parameters() if parameter.grad is not None)
                losses.append(loss)
                moves.append(move)
                pairs.append(pairwise)
                norms.append(norm)
                steps += 1
                if steps % args.log_every == 0:
                    tail = slice(-args.log_every, None)
                    print(f'[critic5] step={steps} epoch={epoch} seat_ce={np.mean(losses[tail]):.4f} '
                          f'move_ce={np.mean(moves[tail]):.4f} grad_norm={np.mean(norms[tail]):.3f} '
                          f'elapsed_s={time.monotonic() - started:.0f}', flush=True)
            monitored = metrics.summary(read('game_hold_out'))
            epochs.append(dict(epoch=epoch, steps=len(losses), train_seat_cross_entropy_mean=float(np.mean(losses)),
                               train_move_cross_entropy_mean=float(np.mean(moves)),
                               train_pairwise_mean=float(np.mean(pairs)),
                               grad_norm_mean=float(np.mean(norms)), grad_norm_max=float(np.max(norms)),
                               game_hold_out_value_loss=monitored['value_loss'],
                               game_hold_out_explained_variance=monitored['explained_variance'],
                               intercepts=heads.domain.detach().cpu().tolist()))
            print('[critic5] ' + json.dumps(epochs[-1], sort_keys=True), flush=True)
        after_frames = {name: read(name) for name in measured}
        after = {name: metrics.summary(frames) for name, frames in after_frames.items()}
        holdouts = {part: {name: read(name, part) for name in (GAME_HOLD_OUT, DECK_HOLD_OUT)}
                    for part in range(1, len(parts))}
        others = {str(parts[part].spec.path): {name: metrics.summary(frames) for name, frames in sets.items()}
                  for part, sets in holdouts.items()}
        untouched = sorted(set(initial) - touched)
        current = dict(net.named_parameters())
        moved = [name for name in untouched if not torch.equal(current[name].detach().cpu(), initial[name])]
        if moved:
            raise RuntimeError(f'Parameters without a gradient moved: {moved[:5]}')
        holdout = join(after_frames['game_hold_out'], after_frames['deck_hold_out'])
        before_holdout = join(before_frames['game_hold_out'], before_frames['deck_hold_out'])
        for name in ('segment', 'step'):
            if not np.array_equal(before_holdout[name], holdout[name]):
                raise RuntimeError('The reference values are not on the same frames as the critic\'s')
        reference = before_holdout['value']
        gates = gates_report(after, after_frames['fit'], holdout, reference, args, vocabulary.classes)
        everything = [holdout] + [frames for sets in holdouts.values() for frames in sets.values() if frames is not None]
        pooled = {name: np.concatenate([frames[name] for frames in everything]) for name in holdout}
        ranks = metrics.teacher_ranks(pooled, vocabulary.classes)
        gates['teacher_rank'] = dict(by_class=ranks, **metrics.teacher_gate(ranks, args.teacher_class))
        gates['per_format'] = {}
        for name in sorted(set(holdout['format'])):
            here = holdout['format'] == name
            gates['per_format'][name] = dict(
                summary=metrics.summary(subset(holdout, here)),
                decision_frames=metrics.decision_gates(subset(holdout, here), reference[here], args.bootstrap_draws))
        seated = {key for part in parts for seats in part.decks.values() for key in seats if key}
        if args.sanity_rows:
            from . import sanity
            gates['sanity'] = sanity.score(net, heads, mixture, sanity.read_rows(args.sanity_rows), device, args.lanes)
        gate1 = metrics._all([gates['step_a']['passed'], gates['decision_frames']['passed'],
                              gates['calibration_cells']['passed'], gates['prior']['passed']])
        report = dict(
            kind=KIND, init=str(init), init_sha256=file_digest(init), sets=describe(mixture, unknown),
            held_out_decks=held, named_decks_never_seated=sorted(set(args.hold_out_deck) - seated),
            fold=dict(fold=args.fold, deals=crossfit.fold_counts(parts), duplicates_dropped=duplicates),
            settings=dict(epochs=args.epochs, max_steps=args.max_steps, steps=steps, histories_per_step=args.histories_per_step, lanes=args.lanes,
                          unroll=args.unroll, lr_lower=args.lr_lower, lr_upper=args.lr_upper, lr_heads=args.lr_heads,
                          weight_decay=args.weight_decay, intercept_lr=args.intercept_lr, seed=args.seed,
                          deck_hold_out_every=args.deck_hold_out_every, collation_workers=workers,
                          thinking=THINKING, memory='zero at each history, detached at each unroll boundary',
                          loss='seat-distribution cross-entropy (allies: the frame\'s outcome; others: siblings\' '
                               'outcomes where known, else the model\'s own conditional) + move_weight * binary '
                               'cross-entropy of the played candidate at covered decisions (+ pairwise search term)',
                          tower=None if args.tower is None else list(args.tower), tower_modules=tower,
                          advantage_head=heads.adv is not None, move_weight=args.move_weight,
                          search_advantage=None if search is None else dict(
                              joined=search.joined, skipped_menu_mismatch=search.skipped)),
            steps=steps, epochs=epochs, intercepts=dict(enumerate(heads.domain.detach().cpu().tolist())),
            pilot_offsets=heads.pilots.report(), holdout_floor=floor, hold_by=args.hold_by,
            pilot_weights=args.pilot_weights, format_factors=weights.format_factor, measured=str(newest.spec.path), before=before, after=after,
            other_sets=others, step_a=gates['step_a'], gates=gates, gate1_passed=gate1,
            gate2_passed=gates['drift']['passed'], metric_definitions=metrics.__doc__,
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
                     'critic5': report, HEADS_KEY: heads_state(heads, args, args.fold)}, out)
        report = dict(report, checkpoint_sha256=file_digest(out))
        if args.rate_out:
            report['rates'] = write_rates(args, saved, net, heads, mixture, prefixes, weights, device,
                                          report['checkpoint_sha256'], resources, vocabulary)
        if args.report:
            Path(args.report).expanduser().write_text(json.dumps(report, indent=1, sort_keys=True, default=_plain))
            Path(args.report).expanduser().with_suffix('.txt').write_text(metrics.text_summary(report) + '\n')
        print('[critic5] ' + json.dumps(dict(out=str(out), gate1=gate1, gate2=gates['drift']['passed'],
                                             step_a=report['step_a']['all_passed'], after=after), sort_keys=True),
              flush=True)
        return report


def write_rates(args, saved, net, heads, mixture, prefixes, weights, device, sha, resources, vocabulary):
    """Rate the other fold's histories: those of `--rate-data`, else of the training sets."""
    fold = args.fold
    if args.rate_specs:
        rate_parts = open_parts(args.rate_specs, saved, net, args, resources)
        extended = pilots.Vocabulary(list(vocabulary.classes) + [name for part in rate_parts
                                                                  for pair in part.classes for name in pair])
        rated = Mixture(rate_parts)
        rated.collate_workers = mixture.collate_workers
        assign_splits(rate_parts, [], True, fold)
        use = Heads(heads.domain, heads.pilots.extended(extended), heads.adv)
        lane_weights, rated_prefixes = LaneWeights(rated, extended), rated.prefixes()
    else:
        rated, rated_prefixes, lane_weights, use = mixture, prefixes, weights, heads
    histories = [history for number in range(len(rated.parts)) for history in rated.histories(number, OTHER_FOLD)]
    if not histories:
        raise ValueError(f'--rate-out: no history belongs to the other fold than {fold}')
    arrays, meta = rates.rate(net, use, rated, histories, rated_prefixes, device, args.lanes, lane_weights, sha, fold)
    out = Path(args.rate_out).expanduser()
    out.parent.mkdir(parents=True, exist_ok=True)
    rates.write(out, arrays, meta)
    return dict(path=str(out), frames=int(len(arrays['v'])), histories=len(histories),
                fold_rated='B' if fold == 'A' else 'A')


def measure_only(args, init, read, vocabulary):
    """`--measure-only`: a trained critic's gates on its own run's splits, as read (`raw`) and after a
    value calibration fitted on the fit split (`calibrated`, see `metrics.fit_calibration`). The
    decision gates' reference is the uncalibrated critic itself, not terra11."""
    raw = {name: read(name) for name in ('fit', 'game_hold_out', 'deck_hold_out')}
    tables = metrics.fit_calibration(raw['fit'], min_frames=args.min_cell_frames)
    calibrated = {name: None if frames is None else dict(frames, value=metrics.apply_calibration(tables, frames))
                  for name, frames in raw.items()}
    holdout_raw = join(raw['game_hold_out'], raw['deck_hold_out'])
    report = dict(kind=KIND + '_measure', init=str(init), init_sha256=file_digest(init), fold=args.fold,
                  calibration=tables, reference='the uncalibrated critic (--measure-only reads no terra11)')
    for label, sets in (('raw', raw), ('calibrated', calibrated)):
        summaries = {name: metrics.summary(frames) for name, frames in sets.items()}
        holdout = join(sets['game_hold_out'], sets['deck_hold_out'])
        gates = gates_report(summaries, sets['fit'], holdout, holdout_raw['value'], args, vocabulary.classes)
        gates['per_format'] = {name: metrics.summary(subset(holdout, holdout['format'] == name))
                               for name in sorted(set(holdout['format']))}
        gate1 = metrics._all([gates['step_a']['passed'], gates['decision_frames']['passed'],
                              gates['calibration_cells']['passed'], gates['prior']['passed']])
        report[label] = dict(summaries=summaries, gates=gates, gate1_passed=gate1, gate2_passed=gates['drift']['passed'])
        print(f'[critic5] measure {label} ' + json.dumps(dict(gate1=gate1, hold_out=summaries['game_hold_out']),
                                                          sort_keys=True), flush=True)
    ranks = metrics.teacher_ranks(holdout_raw, vocabulary.classes)
    report['teacher_rank'] = dict(by_class=ranks, **metrics.teacher_gate(ranks, args.teacher_class))
    path = Path(args.report).expanduser()
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(report, indent=1, sort_keys=True, default=_plain))
    path.with_suffix('.txt').write_text(''.join(f'[{label}]\n{metrics.text_summary(report[label])}\n'
                                                for label in ('raw', 'calibrated')))
    return report


def rate_only(args, saved, net, init, workers, resources, device):
    """`--rate-only`: rate `--rate-data` with a trained critic5 checkpoint, the fold it did not train on."""
    if HEADS_KEY not in saved or saved[HEADS_KEY].get('fold') is None:
        raise ValueError('--rate-only needs a critic5 checkpoint trained with --fold')
    args.fold = saved[HEADS_KEY]['fold']
    parts = open_parts(args.rate_specs, saved, net, args, resources)
    vocabulary = pilots.Vocabulary(list(saved[HEADS_KEY]['pilots']['classes'])
                                   + [name for part in parts for pair in part.classes for name in pair])
    assign_splits(parts, [], True, args.fold)
    mixture = Mixture(parts)
    mixture.collate_workers = workers
    heads = build_heads(vocabulary, 1, net.cfg.d_model, device, saved=saved)
    histories = [history for number in range(len(parts)) for history in mixture.histories(number, OTHER_FOLD)]
    if not histories:
        raise ValueError(f'--rate-only: no history belongs to the other fold than {args.fold}')
    arrays, meta = rates.rate(net, heads, mixture, histories, mixture.prefixes(), device, args.lanes,
                              LaneWeights(mixture, vocabulary), file_digest(init), args.fold)
    out = Path(args.rate_out).expanduser()
    out.parent.mkdir(parents=True, exist_ok=True)
    rates.write(out, arrays, meta)
    report = dict(path=str(out), frames=int(len(arrays['v'])), histories=len(histories),
                  fold_rated='B' if args.fold == 'A' else 'A')
    print('[critic5] ' + json.dumps(report, sort_keys=True), flush=True)
    return report
