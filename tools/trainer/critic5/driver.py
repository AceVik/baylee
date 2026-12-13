"""`train_critic5.py`: fit a whole network as the critic `--critic-checkpoint` reads (see `critic5`)."""
import argparse
import hashlib
import json
import os
import time
from contextlib import ExitStack
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
import model4 as M
from checkpoint4 import atomic_save, move_optimizer, restore_rng, rng_state
from policy_training4.targets import probability_contract
from recurrent_ppo4.episodes import lane_schedule
from recurrent_ppo4.checkpoint import load_policy
from value_calibration4.checkpoint import file_digest
from value_calibration4.model_identity import source_identity

from . import bench, condition, crossfit, metrics, pack, pilots, rates
from .data import (SEATS, CALIBRATION, DECK_HOLD_OUT, deal_leaks, GAME_HOLD_OUT, OTHER_FOLD, TRAIN, Mixture, assign_splits, held_out_decks, holdout_floor,
                   long_menu_cache, open_part, parse_spec, Spec)
from .feed import Steps
from .fit import (BF16, FP32, LONG_MENU_LANES, PRECISIONS, TF32, critic_mode, uses_tf32, Heads, LaneWeights, Settings, collect, critic_outputs, group_step,
                  parse_pilot_weights, precision_gap, step_parts)
from .head import AdvantageHead

KIND = 'critic5_whole_network_value_v2'
RESUME_KIND = 'critic5_training_state_v1'
# Lanes of the measuring passes for histories with a very long menu (`Mixture.long_menus`).
NARROW_LANES = 8
WARM_START_LIMIT = 1e-5
BEFORE_KIND = 'critic5_before_frames_v1'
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
                    help='Threads of the native collation service (trajectory_cache4 collate), which decodes the '
                         'frames and writes every lane batch; -1: the cores this process\'s own threads leave, '
                         'less one')
    ap.add_argument('--collation-record', default=None,
                    help='Have the collation service write its configuration and requests to this file; '
                         '`trajectory_cache4 collate --discard < FILE` replays them and measures the collation alone')
    ap.add_argument('--torch-threads', type=int, default=0,
                    help='Threads of this process\'s own tensor work; 0 takes OMP_NUM_THREADS, else 4 (or the cores, '
                         'if fewer). The collation service has the other cores')
    ap.add_argument('--prefetch-chunks', type=int, default=2,
                    help='Lane batches made ready on the device ahead of the net, by one stream that runs through '
                         'all the steps of an epoch; 0 reads each step on its own. The batches are the same either '
                         'way')
    ap.add_argument('--measure-lanes', type=int, default=64,
                    help='Lanes of the forward-only passes (before, after, each epoch\'s hold-out, --measure-only)')
    ap.add_argument('--before-cache', metavar='DIR',
                    help='Where the frames of the "before" pass are kept, by the reference, the data, the splits and '
                         'the settings that reach them, so that a run over the same ones reads them back '
                         '(default: beside --out; `off` keeps none)')
    ap.add_argument('--plan-out', metavar='FILE.json',
                    help='Train nothing: write which frames of the sets this run reads (its steps up to --plan-steps '
                         'and its measuring passes), for `trajectory_cache4 pack-run` to pack them (see critic5.pack)')
    ap.add_argument('--plan-steps', type=int, default=0, metavar='N',
                    help='The optimizer steps a plan covers (default: a fifth more than --max-steps; all without one)')
    ap.add_argument('--pack', metavar='DIR',
                    help='Read the sets from the pack at DIR (`trajectory_cache4 pack-run`): the frames its plan '
                         'named, with the fingerprints, histories and caches of the sets they were taken from. '
                         '--data may be left out (the plan\'s sets) and --before-cache defaults to DIR/cache')
    ap.add_argument('--checkpoint-every', type=int, default=0, metavar='N',
                    help='Every N optimizer steps write the whole training state to --checkpoint (0: never)')
    ap.add_argument('--checkpoint', metavar='FILE', help='The training state\'s file (default: --out with .resume)')
    ap.add_argument('--resume', metavar='FILE',
                    help='Continue the run that wrote this training state, with the same --init, --data and settings')
    ap.add_argument('--precision', choices=PRECISIONS, default=FP32,
                    help='bf16 runs the net\'s forward under bfloat16 autocast, in training and in the measuring '
                         'passes, and lets float32 matrix products use TF32; tf32 keeps the float32 forward and lets '
                         'its matrix products use TF32 (see --gate-candidate); the weights, the memory carried on, '
                         'the losses and the optimizer stay float32')
    ap.add_argument('--board-chunk', type=int, default=0, metavar='FRAMES',
                    help='Run the trunk over this many frames of every one of the --lanes at a time (the memory and '
                         'the thinking still go frame by frame): fewer, larger launches, the same numbers up to '
                         'float rounding; 0 or 1 encodes each frame on its own. A wider measuring batch keeps to '
                         'the same frames per launch')
    ap.add_argument('--activation-checkpointing', choices=('on', 'off'), default='on',
                    help='off keeps every trained layer\'s activations for the backward pass instead of computing '
                         'them again: the same gradients, faster, with more device memory')
    ap.add_argument('--precision-gap', type=int, default=0, metavar='BATCHES',
                    help='Train nothing: read the first BATCHES lane batches (of --measure-lanes) of the game '
                         'hold-out in float32 and in bfloat16 and report how far the values lie apart')
    ap.add_argument('--condition', choices=('off', 'on'), default='off',
                    help='Kritiker 2: two zero-initialised embedding tables (the opponents\' class, the play mode) added '
                         'to the seats\' summaries that enter the value readout; the warm start is checked on the CPU '
                         '(--warm-start-check). Saved under critic5_heads, the state dict unchanged (critic5.condition)')
    ap.add_argument('--warm-start-check', choices=('on', 'off'), default='on',
                    help='With --condition on: before training, check on the CPU that the zero tables leave a lane '
                         'batch\'s values as they were (difference below 1e-5) and that a moved table reaches them')
    ap.add_argument('--bake-condition', metavar='OPPONENT,MODE',
                    help='Also write the checkpoint with this opponent class and mode baked into the value readout\'s '
                         'first bias, for a reader that passes no condition (e.g. house:expert,sample)')
    ap.add_argument('--endgame-weight', type=float, default=0., metavar='W',
                    help='Add the endgame head: one logit per frame for "the game ends within two turn cycles", '
                         'trained with this weight beside the value loss (0: no such head)')
    ap.add_argument('--calibration-share', type=int, default=0, metavar='PERCENT',
                    help='Hold out this percentage of the deals (a hash of the deal key, apart from the hold-out) as '
                         'the calibration split: not trained on, not measured as the gate; the Platt layer per '
                         'format x seat count is fitted on it (Kritiker 2: 8)')
    ap.add_argument('--follow', metavar='DIR',
                    help='Read new packs during the fit: every pack directory (with a pack.json) that appears in DIR '
                         'joins the training sets at the next step boundary, after --follow-every steps at the soonest')
    ap.add_argument('--follow-every', type=int, default=10, metavar='N', help='Steps between two looks at --follow')
    ap.add_argument('--follow-data', metavar='WEIGHT:HOLD:DOMAIN[:SEATS]',
                    help='Instead of each followed pack\'s own plan, give all its sets this weight, hold-out modulus, '
                         'domain and seats')
    ap.add_argument('--pilot-classes', default='', metavar='CLASS,...',
                    help='Pilot classes the vocabulary has from the start, beside those of the data: a pack that joins '
                         'with --follow may name no class the vocabulary has not met')
    ap.add_argument('--raw-head', action='store_true',
                    help='With --measure-only: --init is a plain net (terra11, terra12): its own value head is measured '
                         'as read (zero heads), no --fold checkpoint needed')
    ap.add_argument('--move-head', choices=('legacy', 'off', 'fork'), default='legacy',
                    help='legacy: the advantage head trains on played moves as before; off: no advantage head (stage 1, '
                         'the value alone); fork: the head trains from --search-advantage labels only')
    ap.add_argument('--mixed-target-weight', type=float, default=0., metavar='W',
                    help='Stage 2, prepared and off: the weight of a TD(lambda) target from an EMA target net beside '
                         'the outcome (critic5.mixed); above 0 is not wired into the loss yet')
    ap.add_argument('--td-lambda', type=float, default=.9)
    ap.add_argument('--ema-decay', type=float, default=.999)
    ap.add_argument('--bench-steps', type=int, default=0, metavar='N',
                    help='Train nothing to keep: take N optimizer steps of this run\'s settings after --bench-warmup '
                         'unmeasured ones, no measuring pass, and write to --report the seconds, frames and decisions '
                         'a second, the data wait and the device memory (critic5.bench)')
    ap.add_argument('--bench-warmup', type=int, default=2, metavar='N', help='Steps --bench-steps takes unmeasured first')
    ap.add_argument('--bench-profile', action='store_true',
                    help='With --bench-steps: one more step under the torch profiler, for the device\'s share of the wall time')
    ap.add_argument('--precision-gate', type=int, default=0, metavar='STEPS',
                    help='Kritiker 2\'s precision gate: over STEPS steps read each step\'s gradient in float32 and in '
                         'bfloat16 on the same weights and batches; passes where the norms differ by at most 10 %%. '
                         'Writes the verdict to --report; no checkpoint')
    ap.add_argument('--gate-candidate', choices=(BF16, TF32), default=BF16,
                    help='The precision --precision-gate reads against float32: bf16 (the default) or tf32 (float32 '
                         'forward, TF32 matrix products)')
    ap.add_argument('--compile', choices=('off', 'trunk'), default='off',
                    help='trunk: torch.compile the trunk layers (dynamic shapes). Worth it only where --bench-steps '
                         'says it gains at least 15 %% in 30 steps')
    ap.add_argument('--device', default='cuda')
    args = ap.parse_args(argv)
    if args.merge_probe:
        if not (args.probe_lambda1 and args.probe_lambda_low):
            ap.error('--merge-probe needs --probe-lambda1 and --probe-lambda-low')
        return args
    if not args.init:
        ap.error('--init is required')
    args.pack_plan = None
    if args.pack:
        if args.rate_only or args.rate_out or args.search_advantage or args.sanity_rows or args.plan_out:
            ap.error('--pack holds the frames of a planned training run: no --rate-out, --rate-only, '
                     '--search-advantage, --sanity-rows or --plan-out reads from it')
        try:
            args.data, args.pack_plan = pack.pack_data(args.pack, args.data)
        except (OSError, ValueError) as error:
            ap.error(str(error))
        args.before_cache = args.before_cache or str(Path(args.pack).expanduser() / 'cache')
    try:
        args.specs = [parse_spec(text) for text in args.data]
    except ValueError as error:
        ap.error(str(error))
    if args.plan_out and (args.rate_only or args.rate_out or args.search_advantage or args.sanity_rows
                          or args.measure_only or args.precision_gap or args.resume or not args.fold
                          or args.before_cache == 'off' or args.plan_steps < 0
                          or 0 < args.plan_steps < args.max_steps):
        ap.error('--plan-out plans a --fold training run (its --data, --seed, hold-out settings and --max-steps), '
                 'with --plan-steps of at least --max-steps and a cache directory; a pack holds no frames for '
                 '--rate-out, --search-advantage or --sanity-rows')
    if args.lr is not None:
        args.lr_lower = args.lr_upper = args.lr_heads = args.lr
    if (args.epochs < 1 or args.histories_per_step < 1 or args.lanes < 1 or args.unroll < 1 or args.max_steps < 0
            or args.log_every < 1
            or not min(args.lr_lower, args.lr_upper, args.lr_heads) > 0 or args.weight_decay < 0
            or not args.intercept_lr > 0 or args.deck_hold_out_every < 0 or args.loader_workers < -1
            or args.move_weight < 0 or args.search_weight < 0 or args.min_cell_frames < 1
            or args.torch_threads < 0 or args.prefetch_chunks < 0 or args.measure_lanes < 1
            or args.checkpoint_every < 0 or args.precision_gap < 0 or args.board_chunk < 0
            or args.bench_steps < 0 or args.bench_warmup < 0 or args.precision_gate < 0):
        ap.error('Invalid critic training settings')
    args.follow_spec = None
    if (not 0 <= args.calibration_share < 100 or args.endgame_weight < 0 or args.follow_every < 1
            or not 0 <= args.mixed_target_weight <= 1 or not 0 <= args.td_lambda <= 1 or not 0 < args.ema_decay < 1):
        ap.error('Invalid Kritiker 2 settings')
    if args.mixed_target_weight:
        ap.error('--mixed-target-weight above 0 is stage 2 (W7): prepared in critic5.mixed, not wired into the loss')
    if args.move_head == 'off':
        args.no_advantage_head = True
    if args.move_head == 'fork':
        if args.no_advantage_head or not args.search_advantage:
            ap.error('--move-head fork trains the advantage head from --search-advantage labels: give that flag')
        args.move_weight = 0.
    if args.follow:
        if args.rate_only or args.rate_out or args.search_advantage or args.sanity_rows or args.plan_out:
            ap.error('--follow reads packs beside a fit: no --rate-out, --search-advantage or --plan-out')
        if args.deck_hold_out_every or args.hold_out_deck:
            ap.error('--follow adds sets whose decks would change the held-out ones: give --deck-hold-out-every 0')
        try:
            args.follow_spec = parse_spec('x=' + args.follow_data) if args.follow_data else None
        except ValueError as error:
            ap.error(str(error))
    if args.bake_condition:
        opponent, _, mode = args.bake_condition.partition(',')
        if args.condition != 'on' or opponent not in condition.OPPONENTS or mode not in condition.MODES:
            ap.error('--bake-condition OPPONENT,MODE needs --condition on and rows of critic5.condition')
    if args.raw_head and not args.measure_only:
        ap.error('--raw-head belongs to --measure-only')
    if args.bench_steps and args.precision_gate:
        ap.error('--bench-steps and --precision-gate are two runs')
    if (args.bench_steps or args.precision_gate) and not args.max_steps:
        # What a pack has to cover (`pack.check_cover`) is the steps this run takes.
        args.max_steps = args.bench_warmup + args.bench_steps if args.bench_steps else args.precision_gate
    if (args.bench_steps or args.precision_gate) and (args.measure_only or args.rate_only or args.rate_out
                                                      or args.plan_out or args.resume or args.precision_gap):
        ap.error('--bench-steps and --precision-gate take steps and write only --report')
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
        if not (args.out or args.measure_only or args.precision_gap or args.plan_out or args.bench_steps
                or args.precision_gate):
            ap.error('--out is required')
    if (args.resume or args.checkpoint_every) and (args.rate_only or args.measure_only):
        ap.error('--resume and --checkpoint-every belong to a training run')
    if args.measure_only and (args.rate_only or args.rate_out or not args.report):
        ap.error('--measure-only writes only --report, for the critic of a run with the same --fold (or none): give '
                 '--report (--raw-head for a plain net)')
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


def cache_directory(args):
    """Where a run keeps what a later one over the same data reads back (the opened parts, the
    long-menu rows, the "before" frames): `--before-cache`, else beside `--out`; None with `off`."""
    if args.before_cache:
        return None if args.before_cache == 'off' else Path(args.before_cache).expanduser()
    beside = args.out or args.plan_out
    return Path(beside).expanduser().parent if beside else None


def open_datasets(specs, saved, net, args, resources):
    datasets, seen = [], {}
    for spec in specs:
        dataset = D.TrajectoryDataset4(spec.path, split='train', encoder_version=saved['encoder_version'],
                                       unroll_len=args.unroll, max_shards=0)
        resources.callback(dataset.store.close)
        if dataset.structure.digest != net.rules.digest:
            raise ValueError(f"{spec.path}: its rule catalog differs from the init network's")
        if dataset.fingerprint in seen:
            raise ValueError(f'{spec.path} is the same dataset as {seen[dataset.fingerprint]}')
        seen[dataset.fingerprint] = spec.path
        datasets.append(dataset)
    return datasets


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


def describe(mixture, unknown, calibration=False):
    sets = []
    for number, part in enumerate(mixture.parts):
        splits = {}
        for name in (TRAIN, GAME_HOLD_OUT, DECK_HOLD_OUT, *((CALIBRATION,) if calibration else ()), OTHER_FOLD):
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
    for extra in (heads.condition, heads.endgame):
        if extra is not None:
            groups.append(dict(params=list(extra.parameters()), lr=args.lr_heads, weight_decay=0.))
    return groups


def build_heads(vocabulary, domains, width, device, advantage=True, saved=None, with_condition=False, endgame=False):
    heads = Heads(torch.nn.Parameter(torch.zeros(domains, device=device)), pilots.PilotOffsets(vocabulary).to(device),
                  AdvantageHead(width).to(device) if advantage else None,
                  condition.Condition(width).to(device) if with_condition else None,
                  new_endgame(width, device) if endgame else None)
    if saved is not None:
        heads = load_heads(saved, heads, vocabulary, device)
    return heads


def new_endgame(width, device):
    """The endgame head: a linear read of the state embedding, zero at the start."""
    head = torch.nn.Linear(width, 1).to(device)
    torch.nn.init.zeros_(head.weight)
    torch.nn.init.zeros_(head.bias)
    return head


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
    # Kritiker 2's additions: a checkpoint of the first critic has none, and a run that does not ask for
    # them keeps none.
    if state.get('condition') is not None and heads.condition is not None:
        heads.condition.load(state['condition'])
    if state.get('endgame') is not None and heads.endgame is not None:
        heads.endgame.load_state_dict(state['endgame'])
    return heads


def heads_state(heads, args, fold, platt=None):
    return dict(version=1, adv_head=None if heads.adv is None else {
        key: value.detach().cpu() for key, value in heads.adv.state_dict().items()},
        adv_width=None if heads.adv is None else heads.adv.body[0].in_features // 2,
        pilots=heads.pilots.state(), domain=heads.domain.detach().cpu(), fold=fold,
        train_layers=None if args.tower is None else list(args.tower),
        condition=None if heads.condition is None else heads.condition.state(),
        endgame=None if heads.endgame is None else {key: value.detach().cpu() for key, value in
                                                    heads.endgame.state_dict().items()},
        platt=platt)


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


def allow_tf32(allowed):
    torch.backends.cuda.matmul.allow_tf32 = allowed
    torch.backends.cudnn.allow_tf32 = allowed


def _digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, default=_plain).encode()).hexdigest()


def data_identity(args, parts):
    """What decides the histories and their splits: the sets and the hold-out and fold settings."""
    return dict(sets=[[part.dataset.fingerprint, part.spec.weight, part.spec.hold, part.spec.domain, part.spec.seats]
                      for part in parts],
                fold=args.fold, hold_by=args.hold_by, deck_hold_out_every=args.deck_hold_out_every,
                hold_out_deck=sorted(args.hold_out_deck), keep_duplicates=args.keep_duplicates,
                allow_games_without_decks=args.allow_games_without_decks, unroll=args.unroll, seed=args.seed,
                advantage_head=not args.no_advantage_head, pilot_weight=args.pilot_weight,
                format_balance=not args.no_format_balance, measure_lanes=args.measure_lanes,
                precision=args.precision, board_chunk=args.board_chunk,
                # Kritiker 2's settings enter only where they are on: a run without them keeps the
                # identity (and so the kept "before" frames and the packs' keys) of the first critic.
                **({} if not args.calibration_share else dict(calibration_share=args.calibration_share)),
                **({} if args.condition == 'off' else dict(condition=args.condition)))


def run_identity(args, init_sha, parts, training):
    """What a training state belongs to: a run continues only with the same net, data, order and
    settings of the fit. Its length (`--epochs`, `--max-steps`) may differ, and so may how it is
    executed where the device asks for it (`--lanes`, `--activation-checkpointing`: the same sums up to
    float rounding, in less memory)."""
    return dict(kind=RESUME_KIND, init_sha256=init_sha, data=data_identity(args, parts), training=_digest(training),
                histories_per_step=args.histories_per_step, lr_lower=args.lr_lower,
                lr_upper=args.lr_upper, lr_heads=args.lr_heads, weight_decay=args.weight_decay,
                intercept_lr=args.intercept_lr, tower=None if args.tower is None else list(args.tower),
                move_weight=args.move_weight, search_advantage=args.search_advantage,
                search_weight=args.search_weight,
                **({} if not args.endgame_weight else dict(endgame_weight=args.endgame_weight)))


def check_resume(state, identity):
    if state.get('kind') != RESUME_KIND:
        raise ValueError('--resume is not a critic5 training state')
    theirs = json.loads(json.dumps(state['identity'], default=_plain))
    ours = json.loads(json.dumps(identity, default=_plain))
    differing = sorted(key for key in set(theirs) | set(ours) if theirs.get(key) != ours.get(key))
    if differing:
        raise ValueError(f'--resume belongs to another run: {", ".join(differing)} differ')


def training_state(identity, net, heads, optimizer, order_rng, before_frames, **progress):
    """All a run needs to go on exactly where it is: the net, the heads beside it, the optimizer, the
    random states, the epoch's order and place, what the report gathers, and the before frames."""
    return dict(kind=RESUME_KIND, identity=identity,
                net={key: value.detach().cpu() for key, value in net.state_dict().items()},
                heads=[parameter.detach().cpu() for parameter in heads.parameters()],
                optimizer=optimizer.state_dict(), rng=rng_state(), order_rng=order_rng.bit_generator.state,
                before_frames=before_frames, **progress)


def restore_training(state, net, heads, optimizer, order_rng, device):
    net.load_state_dict(state['net'], strict=True)
    own = list(heads.parameters())
    if len(own) != len(state['heads']) or any(a.shape != b.shape for a, b in zip(own, state['heads'])):
        raise ValueError('--resume carries other heads than this run builds')
    with torch.no_grad():
        for parameter, value in zip(own, state['heads']):
            parameter.copy_(value.to(device))
    optimizer.load_state_dict(state['optimizer'])
    move_optimizer(optimizer, device)
    restore_rng(state['rng'])
    order_rng.bit_generator.state = state['order_rng']


def before_cache(args, reference_sha, parts, measured, vocabulary, contract):
    """The file of this run's "before" frames, or None with `--before-cache off`: named by all that
    reaches them (the reference net, the sets and splits, the measured histories and their lane
    schedule, the pilot vocabulary and whether decisions are certified)."""
    if args.before_cache == 'off':
        return None
    key = _digest(dict(kind=BEFORE_KIND, reference_sha256=reference_sha, data=data_identity(args, parts),
                       measured={name: _digest(measured[name]) for name in ('game_hold_out', 'deck_hold_out')},
                       classes=list(vocabulary.classes), certified=contract is not None))
    directory = Path(args.before_cache).expanduser() if args.before_cache else Path(args.out).expanduser().parent
    return directory / f'critic5-before-{key[:24]}.npz'


def read_frames(path):
    """The frames `write_frames` wrote to `path`, or None where it wrote none."""
    if not path.is_file():
        return None
    with np.load(path, allow_pickle=False) as stored:
        if str(stored['kind']) != BEFORE_KIND:
            return None
        frames = {name: None for name in json.loads(str(stored['absent']))}
        for key in stored.files:
            name, _, column = key.partition('/')
            if column:
                frames.setdefault(name, {})[column] = stored[key]
    return frames


def write_frames(path, frames):
    """Each named set's frame columns (None where a set has no histories), published whole."""
    arrays = {f'{name}/{column}': values for name, columns in frames.items() if columns is not None
              for column, values in columns.items()}
    path.parent.mkdir(parents=True, exist_ok=True)
    partial = path.with_name(path.name + '.partial.npz')
    np.savez(partial, kind=np.array(BEFORE_KIND),
             absent=np.array(json.dumps(sorted(name for name, columns in frames.items() if columns is None))), **arrays)
    os.replace(partial, path)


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
    # This process issues the net's kernels and a few host masks; more threads only take the cores
    # from the collation service.
    threads = args.torch_threads or int(os.environ.get('OMP_NUM_THREADS') or min(4, cores))
    torch.set_num_threads(threads)
    torch.manual_seed(args.seed)
    device = torch.device(args.device)
    init = Path(args.init).expanduser()
    if init.is_dir():
        init = init / 'net.pt'
    saved = torch.load(init, map_location='cpu', weights_only=False)
    net = load_policy(saved, device).eval()
    net.critic_precision = critic_mode(args.precision)
    # The trunk's launch is sized by the steps' lanes; a wider measuring batch merges fewer frames.
    net.critic_board_rows = args.board_chunk * args.lanes
    if args.activation_checkpointing == 'off':
        net.cfg.activation_checkpointing = False
    if args.compile == 'trunk':
        # In place (`Module.compile`), so the state dict keeps its names.
        for layer in net.trunk_layers:
            layer.compile(dynamic=True)
    # What stays float32 beside the autocast forward may use TF32, as the other bf16 trainers do.
    allow_tf32(uses_tf32(args.precision))
    # The service decodes a batch's lanes on its threads, one batch ahead of the stream.
    workers = args.loader_workers if args.loader_workers > 0 else max(1, cores - threads - 1)
    print(f'[loader] cores={cores} torch_threads={threads} collation_threads={workers} '
          f'prefetch_chunks={args.prefetch_chunks}', flush=True)
    with ExitStack() as resources:
        if args.rate_only:
            return rate_only(args, saved, net, init, workers, resources, device)
        parts, duplicates = pack.open_parts(args.specs, open_datasets(args.specs, saved, net, args, resources),
                                            args, cache_directory(args))
        vocabulary = pilots.Vocabulary([name for part in parts for pair in part.classes for name in pair]
                                       + [name for name in args.pilot_classes.split(',') if name])
        held = held_out_decks(parts, args.deck_hold_out_every, args.hold_out_deck)
        unknown = assign_splits(parts, held, args.allow_games_without_decks, args.fold, args.hold_by,
                                args.calibration_share)
        initial_parts = len(parts)
        state = None
        if args.resume:
            state = torch.load(Path(args.resume).expanduser(), map_location='cpu', weights_only=False)
        # Packs a fit followed (`--follow`) are opened again, in their order, before the run goes on.
        joins = [dict(entry) for entry in (state or {}).get('joins', [])]
        # `--measure-only`, `--bench-steps` and `--precision-gate` take no steps along a stream: with `--follow` they open
        # the packs of DIR up front (as a fit would have joined them); a measurement also spans their hold-outs.
        pooled = bool(args.measure_only and args.follow)
        if args.follow and (args.measure_only or args.bench_steps or args.precision_gate):
            # K1 over packs: `--measure-only --follow DIR` opens every pack of DIR as the fit would have joined it, and
            # measures the hold-outs of all of them (below), not only the first pack's.
            joins = [dict(step=0, pack=str(path), histories=0) for path in pack.Follower(args.follow).poll()]
        for entry in joins:
            parts += open_followed(entry['pack'], saved, net, args, resources, held, parts, vocabulary)
        follower = pack.Follower(args.follow, [entry['pack'] for entry in joins]) if args.follow else None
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
        resources.callback(mixture.close)
        mixture.threads, mixture.record = workers, args.collation_record
        # Each set's long-menu rows are kept beside the "before" frames.
        mixture.long_cache = cache_directory(args)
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
        kept = saved.get(HEADS_KEY, {})
        heads = build_heads(vocabulary, max(spec.domain for spec in args.specs) + 1, net.cfg.d_model, device,
                            not args.no_advantage_head and not args.raw_head,
                            with_condition=args.condition == 'on' or (args.measure_only and kept.get('condition') is not None),
                            endgame=bool(args.endgame_weight))
        if args.measure_only and not args.raw_head:
            if HEADS_KEY not in saved or saved[HEADS_KEY].get('fold') != args.fold:
                raise ValueError(f'--measure-only needs the critic5 checkpoint of a --fold {args.fold} run')
            heads = load_heads(saved, heads, vocabulary, device)
            heads.domain.data.copy_(saved[HEADS_KEY]['domain'].to(device))
        weights = LaneWeights(mixture, vocabulary, args.pilot_weights, not args.no_format_balance)
        search = None
        if args.search_advantage:
            from .search import SearchLabels
            search = SearchLabels.load(parts)
        settings = Settings(args.move_weight, search, args.search_weight, args.endgame_weight)
        # The fit reading stays the first set's (a sample); a pooled measurement takes the hold-outs of every set.
        everywhere = ((lambda name: [history for number in range(len(parts)) for history in mixture.histories(number, name)])
                      if pooled else (lambda name: mixture.histories(0, name)))
        if pooled:
            contracts = {part.dataset.meta.get('action_probability_contract') for part in parts}
            if len(contracts) != 1:
                raise ValueError(f'--measure-only --follow: the packs were converted under different action probability contracts: {contracts}')
        measured = dict(fit=mixture.histories(0, TRAIN), game_hold_out=everywhere(GAME_HOLD_OUT),
                        deck_hold_out=everywhere(DECK_HOLD_OUT))
        if args.calibration_share:
            measured['calibration'] = everywhere(CALIBRATION)

        def read(name, part=0, model=None):
            """Annotated frames of a set of the newest collection (certified decisions marked), or of
            a hold-out of another; None without histories."""
            histories = measured[name] if part == 0 else mixture.histories(part, name)
            # Histories with a very long menu are read in few lanes: a wide batch padded to such a
            # menu would not fit the device.
            wide, narrow = (histories, []) if args.measure_lanes <= NARROW_LANES else mixture.long_menus(histories)

            def frames(chosen, lanes):
                return collect(model or net, mixture, chosen, prefixes, device, lanes,
                               contract if part == 0 else None, heads=heads, weights=weights,
                               prefetch=args.prefetch_chunks)

            return annotate(join(frames(wide, args.measure_lanes), frames(narrow, NARROW_LANES)), mixture)

        if args.precision_gap:
            gap = precision_gap(net, mixture, mixture.long_menus(measured['game_hold_out'])[0], prefixes, device,
                                args.measure_lanes,
                                args.precision_gap, heads.adv, allow_tf32)
            print('[critic5] precision gap (bf16 against fp32) ' + json.dumps(gap, sort_keys=True), flush=True)
            if args.report:
                Path(args.report).expanduser().write_text(json.dumps(dict(kind=KIND + '_precision_gap', **gap),
                                                                     indent=1, sort_keys=True))
            return gap
        if args.plan_out:
            reference = Path(args.reference).expanduser() if args.reference else init
            mixture.long_menus([])
            caches = [pack.parts_cache(mixture.long_cache, args.specs, [part.dataset for part in parts], args),
                      *(long_menu_cache(mixture.long_cache, part.dataset) for part in parts)]
            return pack.write_plan(args, mixture, training, measured, data_identity(args, parts), caches,
                                   before_cache(args, file_digest(reference), parts, measured, vocabulary, contract))
        # A pack that lacks a frame of this run is refused here, not at the step that reads it.
        if not joins:
            pack.check_cover(args, mixture, training, measured, args.pack_plan)
        if args.measure_only:
            reference_net = None
            if args.reference:
                reference_net = load_policy(torch.load(Path(args.reference).expanduser(), map_location='cpu',
                                                       weights_only=False), device).eval()
                reference_net.critic_precision = critic_mode(args.precision)
                reference_net.critic_board_rows = net.critic_board_rows
            return measure_only(args, init, read, vocabulary, reference_net)
        init_sha = file_digest(init)
        # A step reads its histories with a very long menu apart, in few lanes (`fit.step_parts`).
        long = {history[0] for history in mixture.long_menus(training)[1]}
        print(f'[critic5] long menus: {len(long)} of {len(training)} training histories go in {LONG_MENU_LANES} lanes',
              flush=True)
        if args.bench_steps or args.precision_gate:
            return probe(args, net, heads, mixture, training, prefixes, device, weights, settings, long)
        # A run is the same run after packs have joined it: its identity is that of its first sets.
        identity = run_identity(args, init_sha, parts[:initial_parts],
                                [history for number in range(initial_parts) for history in
                                 mixture.histories(number, TRAIN)])
        if state is not None:
            check_resume(state, identity)
        warm_check = None
        if heads.condition is not None and args.warm_start_check == 'on' and state is None:
            warm_check = warm_start(args, saved, mixture, training, prefixes, weights, vocabulary, heads, net)
        if state is not None:
            before_frames = state['before_frames']
        else:
            reference, reference_net = init, net
            if args.reference:
                reference = Path(args.reference).expanduser()
                reference_saved = torch.load(reference, map_location='cpu', weights_only=False)
                reference_net = load_policy(reference_saved, device).eval()
                reference_net.critic_precision = critic_mode(args.precision)
                reference_net.critic_board_rows = net.critic_board_rows
            cache = before_cache(args, init_sha if reference == init else file_digest(reference), parts, measured,
                                 vocabulary, contract)
            before_frames = None if cache is None else read_frames(cache)
            if before_frames is None:
                if cache is not None:
                    differ = (pack.explain_miss(args, data_identity(args, parts), args.pack_plan)
                              if args.pack_plan else [])
                    print(f'[critic5] before: no frames kept at {cache}; reading the hold-outs'
                          + (f' (settings that differ from the pack\'s plan: {", ".join(differ)})' if differ else ''),
                          flush=True)
                before_frames = {name: read(name, model=reference_net) for name in ('game_hold_out', 'deck_hold_out')}
                if cache is not None:
                    write_frames(cache, before_frames)
            else:
                print(f'[critic5] before: read from {cache}', flush=True)
        before = {name: metrics.summary(frames) for name, frames in before_frames.items()}
        print('[critic5] before ' + json.dumps(before, sort_keys=True), flush=True)
        initial = {name: parameter.detach().cpu().clone() for name, parameter in net.named_parameters()}
        groups = optimizer_groups(net, heads, args)
        parameters = [parameter for group in groups for parameter in group['params']]
        optimizer = torch.optim.AdamW(groups)
        order_rng, epochs, steps, touched = np.random.default_rng(args.seed), [], 0, set()
        first_epoch, elapsed = 1, 0.
        if state is not None:
            restore_training(state, net, heads, optimizer, order_rng, device)
            epochs, steps, touched = list(state['epochs']), state['steps'], set(state['touched'])
            first_epoch, elapsed = state['epoch'], state['elapsed']
            print(f'[critic5] resumed at step={steps} epoch={first_epoch} from {args.resume}', flush=True)
        checkpoint = None
        if args.checkpoint_every:
            checkpoint = Path(args.checkpoint or Path(args.out).with_suffix('.resume')).expanduser()
            checkpoint.parent.mkdir(parents=True, exist_ok=True)
        started = time.monotonic() - elapsed
        seen_frames = seen_decisions = 0
        for epoch in range(first_epoch, args.epochs + 1):
            resumed = state is not None and epoch == first_epoch
            # A resumed epoch is finished as it was begun, also where only its hold-out reading is left.
            if not resumed and args.max_steps and steps >= args.max_steps:
                break
            position = 0
            if resumed:
                order, position = state['order'], state['position']
                losses, moves, pairs, norms = (list(state[name]) for name in ('losses', 'moves', 'pairs', 'norms'))
            else:
                order, position = order_rng.permutation(len(training)), 0
                losses, moves, pairs, norms = [], [], [], []
            while True:
                starts, step_groups = pack.epoch_steps(training, order, position, steps, args.max_steps,
                                                       args.histories_per_step)
                if follower is not None:
                    # A look at `--follow` every few steps: the stream of one chunk ends there.
                    starts, step_groups = starts[:args.follow_every], step_groups[:args.follow_every]
                step_lanes = [step_parts(group, args.lanes, long) for group in step_groups]
                # One stream for the epoch's steps: the service collates the next step while this one trains.
                feed = (Steps(mixture, step_lanes, device, args.prefetch_chunks)
                        if args.prefetch_chunks and step_groups else None)
                try:
                    for start, group, lane_parts in zip(starts, step_groups, step_lanes):
                        step_began = time.monotonic()
                        loss, move, pairwise, norm = group_step(
                            net, heads, optimizer, parameters, mixture, group, prefixes, device, args.lanes, weights,
                            settings, chunks=None if feed is None else feed.next_step(), parts=lane_parts)
                        touched.update(name for name, parameter in net.named_parameters() if parameter.grad is not None)
                        losses.append(loss)
                        moves.append(move)
                        pairs.append(pairwise)
                        norms.append(norm)
                        steps += 1
                        position = start + args.histories_per_step
                        seen_frames += sum(mixture.frames(history) for history in group)
                        seen_decisions += sum(int(sum(weights.decisions[segment] for segment in history))
                                              for history in group)
                        if steps % args.log_every == 0:
                            tail = slice(-args.log_every, None)
                            gone = time.monotonic() - started
                            print(f'[critic5] step={steps} epoch={epoch} seat_ce={np.mean(losses[tail]):.4f} '
                                  f'move_ce={np.mean(moves[tail]):.4f} grad_norm={np.mean(norms[tail]):.3f} '
                                  + (f'endgame_ce={settings.last["endgame"]:.4f} ' if heads.endgame is not None else '')
                                  + f'elapsed_s={gone:.0f} frames_per_s={seen_frames / max(gone, 1e-9):.1f} '
                                  f'decisions_per_s={seen_decisions / max(gone, 1e-9):.1f}', flush=True)
                        if checkpoint is not None and steps % args.checkpoint_every == 0:
                            atomic_save(training_state(
                                identity, net, heads, optimizer, order_rng, before_frames, epoch=epoch, order=order,
                                position=start + args.histories_per_step, steps=steps, losses=losses, moves=moves,
                                pairs=pairs, norms=norms, epochs=epochs, touched=sorted(touched),
                                elapsed=time.monotonic() - started, joins=joins), checkpoint)
                            print(f'[critic5] checkpoint step={steps} {checkpoint}', flush=True)
                finally:
                    if feed is not None:
                        feed.close()
                if follower is None or not starts:
                    break
                for directory in follower.poll():
                    new_parts = open_followed(directory, saved, net, args, resources, held, parts, vocabulary)
                    old_count = len(training)
                    parts = parts + new_parts
                    mixture.close()
                    mixture = Mixture(parts)
                    resources.callback(mixture.close)
                    mixture.threads, mixture.record, mixture.long_cache = workers, None, cache_directory(args)
                    prefixes = mixture.prefixes()
                    training = [history for number in range(len(parts)) for history in mixture.histories(number, TRAIN)]
                    weights = LaneWeights(mixture, vocabulary, args.pilot_weights, not args.no_format_balance)
                    long = {history[0] for history in mixture.long_menus(training)[1]}
                    # The steps still to take in this epoch draw from what is left and what has come.
                    order = interleave(order, position, np.arange(old_count, len(training)), order_rng)
                    joins.append(dict(step=steps, pack=str(directory), histories=len(training) - old_count))
                    follower.take(directory)
                    print(f'[critic5] joined {directory} at step={steps}: {len(training) - old_count} fit histories '
                          f'(now {len(training)})', flush=True)
                if position >= len(order) or (args.max_steps and steps >= args.max_steps):
                    break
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
        platt = None
        if args.calibration_share:
            platt = calibration_layer(args, after_frames, holdout, reference)
        seated = {key for part in parts for seats in part.decks.values() for key in seats if key}
        if args.sanity_rows:
            from . import sanity
            gates['sanity'] = sanity.score(net, heads, mixture, sanity.read_rows(args.sanity_rows), device, args.lanes)
        gate1 = metrics._all([gates['step_a']['passed'], gates['decision_frames']['passed'],
                              gates['calibration_cells']['passed'], gates['prior']['passed']])
        report = dict(
            kind=KIND, init=str(init), init_sha256=init_sha, sets=describe(mixture, unknown, bool(args.calibration_share)),
            held_out_decks=held, named_decks_never_seated=sorted(set(args.hold_out_deck) - seated),
            fold=dict(fold=args.fold, deals=crossfit.fold_counts(parts), duplicates_dropped=duplicates),
            settings=dict(epochs=args.epochs, max_steps=args.max_steps, steps=steps, histories_per_step=args.histories_per_step, lanes=args.lanes,
                          measure_lanes=args.measure_lanes, prefetch_chunks=args.prefetch_chunks,
                          precision=args.precision, board_chunk=args.board_chunk,
                          activation_checkpointing=args.activation_checkpointing,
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
            k2=None if platt is None else platt['reading'], joins=joins,
            warm_start=warm_check if heads.condition is not None else None,
            condition=None if heads.condition is None else dict(
                opponents=dict(zip(condition.OPPONENTS, heads.condition.opponent.weight.norm(dim=1).tolist())),
                modes=dict(zip(condition.MODES, heads.condition.mode.weight.norm(dim=1).tolist()))),
            endgame=None if heads.endgame is None else dict(weight=args.endgame_weight, last_train_ce=settings.last.get('endgame')),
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
                     'critic5': report, HEADS_KEY: heads_state(heads, args, args.fold,
                                                                None if platt is None else platt['tables'])}, out)
        if args.bake_condition:
            opponent, _, mode = args.bake_condition.partition(',')
            vector = heads.condition.vector(torch.tensor([condition.OPPONENTS.index(opponent)], device=device),
                                            torch.tensor([condition.MODES.index(mode)], device=device))[0].detach().cpu()
            baked = condition.bake_state({key: value.detach().cpu() for key, value in net.state_dict().items()},
                                         vector, net.cfg.d_model)
            atomic_save({**identity, 'structure': saved['structure'], 'state_dict': baked, 'critic5': report,
                         HEADS_KEY: heads_state(heads, args, args.fold, None if platt is None else platt['tables']),
                         'baked_condition': args.bake_condition}, out.with_suffix('.baked.pt'))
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


def open_followed(directory, saved, net, args, resources, held, parts, vocabulary):
    """The parts of the pack at `directory` that joins a running fit (`--follow`): opened from the opened
    parts its plan kept, split as the first sets were, and refused where it would break the fit's
    contract: a set already in it, a pilot class the vocabulary has not met, a deal in the fit split of
    one part that is held out (the calibration or the gate) in another, or fit histories without frames."""
    data, plan = pack.pack_data(directory, [])
    specs = [parse_spec(text) for text in data]
    if args.follow_spec is not None:
        specs = [Spec(spec.path, args.follow_spec.weight, args.follow_spec.hold, args.follow_spec.domain,
                      args.follow_spec.seats) for spec in specs]
    datasets = open_datasets(specs, saved, net, args, resources)
    known = {part.dataset.fingerprint for part in parts}
    for spec, dataset in zip(specs, datasets):
        if dataset.fingerprint in known:
            raise ValueError(f'{directory}: {spec.path} is a set the fit has already')
    new, _ = pack.open_parts(specs, datasets, args, Path(directory).expanduser() / 'cache')
    assign_splits(new, held, args.allow_games_without_decks, args.fold, args.hold_by, args.calibration_share)
    classes = {name for part in new for pair in part.classes for name in pair}
    if not classes <= set(vocabulary.classes):
        raise ValueError(f'{directory} names pilot classes the fit has not met: '
                         f'{sorted(classes - set(vocabulary.classes))}; start the fit with --pilot-classes')
    leaks = deal_leaks(parts, new)
    if leaks:
        raise ValueError(f'{directory}: {leaks} deals are in the fit split of one set and held out (calibration or '
                         f'gate) in another: stop, a gate deal must never train')
    for number, part in enumerate(new):
        pack.check_joined(part, number)
    return new


def warm_start(args, saved, mixture, training, prefixes, weights, vocabulary, heads, net):
    """The warm-start check of `--condition on`, on the CPU: with zero tables and a non-trivial opponent
    and mode the first training lane batch reads as it does without the condition (difference below
    1e-5), and a table that is not zero does move it."""
    cpu = torch.device('cpu')
    plain = load_policy(saved, cpu).eval()
    plain.critic_precision = FP32
    first = lane_schedule(training[:2], 2)[:1]
    stream = mixture.batches(first)
    try:
        indices, batch = next(stream)
    finally:
        stream.close()
    width = plain.cfg.d_model
    memory = torch.zeros(len(indices), M.RECURRENT_SLOTS, width)
    table = condition.Condition(width)
    probe = (torch.full((len(indices),), condition.OPPONENTS.index('house:expert')),
             torch.full((len(indices),), condition.MODES.index('sample')))

    def run(vector):
        return critic_outputs(plain, batch, memory, cpu, condition=vector)[0].values

    zero, moved = condition.warm_start_gap(run, table, probe)
    print(f'[critic5] warm start: zero tables {zero:.2e} (limit 1e-5), a moved table {moved:.2e}', flush=True)
    if not zero < WARM_START_LIMIT:
        raise RuntimeError(f'The condition tables at zero change the values by {zero:.2e}, not below {WARM_START_LIMIT}')
    if not moved > 0:
        raise RuntimeError('A condition table that is not zero does not reach the values')
    return dict(zero_tables=zero, moved_tables=moved, limit=WARM_START_LIMIT)


def calibration_layer(args, frames, holdout, reference):
    """Platt per format x seat count fitted on the calibration split, and K0's reading of the gate frames
    through it (`metrics.k2_reading`)."""
    if frames.get('calibration') is None:
        raise ValueError('--calibration-share: no deal of the newest set is in the calibration split')
    tables = metrics.fit_calibration(frames['calibration'], levels=metrics.K2_LEVELS, min_frames=args.min_cell_frames)
    calibrated = dict(holdout, value=metrics.apply_calibration(tables, holdout))
    return dict(tables=tables, reading=metrics.k2_reading(holdout, calibrated, frames['fit'], reference,
                                                          args.bootstrap_draws, args.min_cell_frames))


def interleave(order, position, fresh, rng):
    """`order` with the histories `fresh` (shuffled) put among those it has not yet taken (from
    `position`), the old ones keeping their order: a pack the fit started on holds the frames of exactly
    that order, so a join may only delay it."""
    rest, fresh = order[position:], rng.permutation(fresh)
    total = len(rest) + len(fresh)
    place = np.zeros(total, dtype=bool)
    place[rng.choice(total, len(fresh), replace=False)] = True
    merged = np.empty(total, dtype=order.dtype)
    merged[place] = fresh
    merged[~place] = rest
    return np.concatenate([order[:position], merged])


def probe(args, net, heads, mixture, training, prefixes, device, weights, settings, long):
    """`--bench-steps` or `--precision-gate`: the steps of this run's order, measured, writing only `--report`."""
    groups = optimizer_groups(net, heads, args)
    parameters = [parameter for group in groups for parameter in group['params']]
    optimizer = torch.optim.AdamW(groups)
    order = np.random.default_rng(args.seed).permutation(len(training))
    if args.bench_steps:
        report = bench.throughput(net, heads, optimizer, parameters, mixture, training, order, prefixes, device, args,
                                  weights, settings, long)
        print('[critic5] bench ' + json.dumps({key: value for key, value in report.items() if key != 'steps_detail'},
                                              sort_keys=True), flush=True)
    else:
        report = bench.precision_gate(net, heads, optimizer, parameters, mixture, training, order, prefixes, device,
                                      args, weights, settings, long, allow_tf32)
        print('[critic5] precision gate ' + json.dumps({key: value for key, value in report.items()
                                                       if key != 'steps_detail'}, sort_keys=True), flush=True)
    if args.report:
        path = Path(args.report).expanduser()
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(report, indent=1, sort_keys=True, default=_plain))
    return report


def write_rates(args, saved, net, heads, mixture, prefixes, weights, device, sha, resources, vocabulary):
    """Rate the other fold's histories: those of `--rate-data`, else of the training sets."""
    fold = args.fold
    if args.rate_specs:
        rate_parts = [open_part(spec, dataset) for spec, dataset in
                      zip(args.rate_specs, open_datasets(args.rate_specs, saved, net, args, resources))]
        extended = pilots.Vocabulary(list(vocabulary.classes) + [name for part in rate_parts
                                                                  for pair in part.classes for name in pair])
        rated = Mixture(rate_parts)
        resources.callback(rated.close)
        rated.threads = mixture.threads
        assign_splits(rate_parts, [], True, fold)
        use = Heads(heads.domain, heads.pilots.extended(extended), heads.adv, heads.condition, heads.endgame)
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


def measure_only(args, init, read, vocabulary, reference_net=None):
    """`--measure-only`: a trained critic's gates on its own run's splits, as read (`raw`) and after a
    value calibration (`calibrated`, see `metrics.fit_calibration`). The decision gates' reference is the
    uncalibrated critic itself, not terra11, unless `--reference` names the base policy: then (Kritiker 2)
    its value head is read on the same gate frames.

    With `--calibration-share` the calibration is K1's: Platt per format x seat count fitted on the
    calibration split, and the report carries K0's reading and the K1 thresholds (`metrics.k2_reading`,
    the keys of `k2/k0-terra11.json`). Otherwise it is the first critic's, fitted on the fit split. With
    `--raw-head` the net is read as it is (terra11's own value head, zero heads)."""
    names = ('fit', 'game_hold_out', 'deck_hold_out') + (('calibration',) if args.calibration_share else ())
    raw = {name: read(name) for name in names}
    k2 = bool(args.calibration_share)
    source = raw['calibration'] if k2 else raw['fit']
    if source is None:
        raise ValueError('--measure-only: no history of the calibration split' if k2 else '--measure-only: no fit history')
    tables = metrics.fit_calibration(source, levels=metrics.K2_LEVELS if k2 else metrics.CALIBRATION_LEVELS,
                                     min_frames=args.min_cell_frames)
    calibrated = {name: None if frames is None else dict(frames, value=metrics.apply_calibration(tables, frames))
                  for name, frames in raw.items()}
    holdout_raw = join(raw['game_hold_out'], raw['deck_hold_out'])
    base = None
    if reference_net is not None:
        base = join(read('game_hold_out', model=reference_net), read('deck_hold_out', model=reference_net))['value']
    reference = holdout_raw['value'] if base is None else base
    report = dict(kind=KIND + '_measure', init=str(init), init_sha256=file_digest(init), fold=args.fold,
                  raw_head=args.raw_head, calibration=tables,
                  calibration_fitted_on='calibration split' if k2 else 'fit split',
                  reference=('the base policy\'s value head, --reference' if base is not None else
                             'the uncalibrated critic (--measure-only reads no terra11)'))
    for label, sets in (('raw', raw), ('calibrated', calibrated)):
        summaries = {name: metrics.summary(frames) for name, frames in sets.items()}
        holdout = join(sets['game_hold_out'], sets['deck_hold_out'])
        gates = gates_report(summaries, sets['fit'], holdout, reference, args, vocabulary.classes)
        gates['per_format'] = {name: metrics.summary(subset(holdout, holdout['format'] == name))
                               for name in sorted(set(holdout['format']))}
        gate1 = metrics._all([gates['step_a']['passed'], gates['decision_frames']['passed'],
                              gates['calibration_cells']['passed'], gates['prior']['passed']])
        report[label] = dict(summaries=summaries, gates=gates, gate1_passed=gate1, gate2_passed=gates['drift']['passed'])
        print(f'[critic5] measure {label} ' + json.dumps(dict(gate1=gate1, hold_out=summaries['game_hold_out']),
                                                          sort_keys=True), flush=True)
    calibrated_holdout = join(calibrated['game_hold_out'], calibrated['deck_hold_out'])
    report['k2'] = metrics.k2_reading(holdout_raw, calibrated_holdout, raw['fit'], base if k2 else None,
                                      args.bootstrap_draws, args.min_cell_frames)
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
    parts = [open_part(spec, dataset) for spec, dataset in
             zip(args.rate_specs, open_datasets(args.rate_specs, saved, net, args, resources))]
    vocabulary = pilots.Vocabulary(list(saved[HEADS_KEY]['pilots']['classes'])
                                   + [name for part in parts for pair in part.classes for name in pair])
    assign_splits(parts, [], True, args.fold)
    mixture = Mixture(parts)
    resources.callback(mixture.close)
    mixture.threads = workers
    heads = build_heads(vocabulary, 1, net.cfg.d_model, device, saved=saved,
                        with_condition=saved[HEADS_KEY].get('condition') is not None)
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
