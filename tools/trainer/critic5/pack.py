"""A run's own data: what it reads of its sets, written as a plan for the packer.

A run of a few hundred steps reads a tenth of its sets' frames, and which ones is fixed before it
starts: by the sets, the fold and hold-out settings (the splits) and the seed (the order of the
steps). `train_critic5 --plan-out FILE` writes that down without training: per set the store rows of

- the histories of the optimizer steps 1..`--plan-steps` (more than `--max-steps`, so that a run
  continued somewhat further still finds its frames),
- the histories the measuring passes read: the newest set's fit set and hold-outs (before, after and
  each epoch's hold-out reading) and the other sets' hold-outs,
- the first set's first segment, which the collation reads to pad a lane that has run out.

`trajectory_cache4 pack-run --plan FILE --out DIR` copies those frames into packed sets
(`baylee_train_ops::trajectory::pack`): each has the whole index of its set and that set's
fingerprint, so the histories, the splits, the order, the resume identity and the cache keys of a run
on the pack are those of the run on the sets. `train_critic5 --pack DIR` reads the sets from there.

Three caches make a run on a pack start without reading what the pack does not hold, and the packer
copies them from the plan's cache directory (`--before-cache`) into the pack's:

- the opened parts (`read_parts`): which histories each set keeps and what their markers and first
  frames say, after the duplicates are dropped. Opening reads a frame of every history and source
  records beside the sets, neither of which a pack has. A run on the sets themselves opens them
  anew every time;
- each set's long-menu rows (`data.long_menu_rows`);
- the "before" frames, where a run with the plan's settings has written them.
"""
import hashlib
import json
import os
from pathlib import Path

import numpy as np

from trajectory_store4 import ABSENT

from . import crossfit, markers
from .data import DECK_HOLD_OUT, GAME_HOLD_OUT, Part, history_conditions, history_game, history_seat, open_part

PLAN_KIND = 'critic5_plan_v1'
PARTS_KIND = 'critic5_opened_parts_v1'
MANIFEST = 'pack.json'
# The steps a plan covers beyond `--max-steps` where `--plan-steps` names none.
MARGIN = 1.2


def _digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def parts_cache(directory, specs, datasets, args):
    """The file of the opened parts of these sets: named by the sets in their order, whose seats are
    kept, the unroll (a history is a list of segments) and whether duplicates stay."""
    key = _digest(dict(kind=PARTS_KIND, sets=[[dataset.fingerprint, spec.seats] for spec, dataset in zip(specs, datasets)],
                       unroll=args.unroll, keep_duplicates=args.keep_duplicates))
    return Path(directory) / f'critic5-parts-{key[:24]}.json'


def write_parts(path, parts, duplicates):
    """Keep `parts` (opened, their duplicates dropped) at `path`; `duplicates` is the count per part."""
    sets = []
    for part in parts:
        number = {trajectory[0]: index for index, trajectory in enumerate(part.dataset.trajectories)}
        sets.append(dict(
            fingerprint=part.dataset.fingerprint, kept=[number[history[0]] for history in part.histories],
            dropped=part.dropped_histories, decks=[[game, seated] for game, seated in part.decks.items()],
            classes=part.classes, deals=part.deals, deal_basis=part.deal_basis, cut=part.cut,
            outcomes=[[game, sorted(seats.items())] for game, seats in part.outcomes.items()],
            formats=sorted(part.formats.items()), duplicates=duplicates.get(str(part.spec.path), 0),
            conditions=part.conditions))
    path.parent.mkdir(parents=True, exist_ok=True)
    partial = path.with_name(f'{path.name}.{os.getpid()}.partial')
    partial.write_text(json.dumps(dict(kind=PARTS_KIND, sets=sets)))
    os.replace(partial, path)


def read_parts(path, specs, datasets, keep_duplicates):
    """`(parts, duplicates)` as `write_parts` kept them, over these `datasets`; None without the file
    or where it is not of these sets."""
    try:
        stored = json.loads(path.read_text())
    except (OSError, ValueError):
        return None
    sets = stored.get('sets', [])
    if stored.get('kind') != PARTS_KIND or [entry['fingerprint'] for entry in sets] != [d.fingerprint for d in datasets]:
        return None
    parts, duplicates = [], {}
    for spec, dataset, entry in zip(specs, datasets, sets):
        histories = [list(dataset.trajectories[index]) for index in entry['kept']]
        parts.append(Part(
            spec, dataset, histories, [history_game(dataset, history) for history in histories],
            {int(game): seated for game, seated in entry['decks']}, entry['dropped'],
            seats=[history_seat(dataset, history) for history in histories],
            classes=[tuple(pair) for pair in entry['classes']],
            outcomes={int(game): {int(seat): share for seat, share in seats} for game, seats in entry['outcomes']},
            deals=entry['deals'], deal_basis=entry['deal_basis'],
            formats={int(game): name for game, name in entry['formats']}, cut=[]))
        # A set kept before `drop_duplicates` trimmed `cut` has one that no longer lines up: read it again.
        cuts = markers.cut_games(dataset)
        parts[-1].cut = [game in cuts for game in parts[-1].games]
        parts[-1].conditions = ([tuple(pair) for pair in entry['conditions']] if 'conditions' in entry else
                                history_conditions(dataset, parts[-1].games, parts[-1].seats, parts[-1].classes))
        if not keep_duplicates:
            duplicates[str(spec.path)] = entry['duplicates']
    return parts, duplicates


def open_parts(specs, datasets, args, directory):
    """`(parts, duplicates dropped per set)`. Sets are opened (a frame of every history is read,
    and the duplicates' frames) and what was found is kept in `directory`. Packed sets are read
    back from there: a pack holds neither those frames nor the source records beside the sets. Only
    a pack reads them back, because the file is named by the sets' fingerprints, which do not cover
    their ready markers."""
    cache = None if directory is None else parts_cache(directory, specs, datasets, args)
    packed = [str(spec.path) for spec, dataset in zip(specs, datasets) if dataset.store.packed]
    if packed:
        found = None if cache is None else read_parts(cache, specs, datasets, args.keep_duplicates)
        if found is not None:
            print(f'[critic5] parts: read from {cache}', flush=True)
            return found
        raise ValueError(f'{", ".join(packed)}: a packed set opens from the opened parts its plan kept, and '
                         f'{cache or "no cache directory (--before-cache off)"} has none for these sets, --unroll '
                         f'{args.unroll} and these seats; run it with --pack DIR, or plan and pack it again')
    parts = [open_part(spec, dataset) for spec, dataset in zip(specs, datasets)]
    duplicates = {} if args.keep_duplicates else crossfit.drop_duplicates(parts)
    if cache is not None:
        write_parts(cache, parts, duplicates)
    return parts, duplicates


def epoch_steps(training, order, position, steps, max_steps, histories_per_step):
    """`(starts, groups)` of an epoch from `position` of its `order` on: the steps it still takes when
    `steps` are done and `max_steps` (0: no limit) bounds the run."""
    starts = list(range(position, len(order), histories_per_step))
    if max_steps:
        starts = starts[:max(0, max_steps - steps)]
    return starts, [[training[index] for index in order[start:start + histories_per_step]] for start in starts]


def step_histories(training, seed, epochs, max_steps, histories_per_step):
    """The histories of a run's optimizer steps from its first on, as the fit draws them."""
    rng, steps, histories = np.random.default_rng(seed), 0, []
    for _ in range(epochs):
        if max_steps and steps >= max_steps:
            break
        _, groups = epoch_steps(training, rng.permutation(len(training)), 0, steps, max_steps, histories_per_step)
        steps += len(groups)
        histories += [history for group in groups for history in group]
    return histories, steps


def reads(args, mixture, training, measured, max_steps):
    """What a run of `max_steps` steps reads, by purpose: `{name: histories}`."""
    steps, count = step_histories(training, args.seed, args.epochs, max_steps, args.histories_per_step)
    # The collation pads an exhausted lane like the first set's first segment (`native_collation_config`).
    found = dict(lane_template=[[0]] if mixture.parts[0].dataset.segments else [],
                 steps=steps, fit=measured['fit'], game_hold_out=measured['game_hold_out'],
                 deck_hold_out=measured['deck_hold_out'],
                 other_hold_outs=[history for part in range(1, len(mixture.parts)) for name in (GAME_HOLD_OUT, DECK_HOLD_OUT)
                                  for history in mixture.histories(part, name)])
    if measured.get('calibration'):
        found['calibration'] = measured['calibration']
    return found, count


def rows(mixture, histories):
    """Per set, which of its store rows `histories` (global segment ids) hold."""
    wanted = [np.zeros(len(part.dataset.store.index), dtype=bool) for part in mixture.parts]
    for history in histories:
        part = mixture.part_of(history[0])
        segments = mixture.parts[part].dataset.segments
        for segment in history:
            wanted[part][segments[segment - mixture.offsets[part]]] = True
    return wanted


def plan_steps(args):
    """The steps a plan covers: `--plan-steps`, else a margin over `--max-steps` (0: the whole run)."""
    if args.plan_steps:
        return args.plan_steps
    return int(np.ceil(args.max_steps * MARGIN)) if args.max_steps else 0


def set_names(specs):
    """A directory name per set in a pack: its own, numbered where two sets share one."""
    names = []
    for spec in specs:
        name, number = Path(spec.path).name, 1
        while name in names:
            number += 1
            name = f'{Path(spec.path).name}-{number}'
        names.append(name)
    return names


def write_plan(args, mixture, training, measured, identity, caches, before):
    """`--plan-out`: the plan of this run at `args.plan_out`, each set's rows beside it. `caches`
    are the cache files a run on the pack needs, `before` the file its "before" frames are kept in."""
    out = Path(args.plan_out).expanduser()
    out.parent.mkdir(parents=True, exist_ok=True)
    steps = plan_steps(args)
    found, counted = reads(args, mixture, training, measured, steps)
    masks = {name: rows(mixture, histories) for name, histories in found.items()}
    sets, totals = [], {}
    for number, (part, name) in enumerate(zip(mixture.parts, set_names([part.spec for part in mixture.parts]))):
        index = part.dataset.store.index
        length = np.asarray(index['length'], dtype=np.int64)
        every = np.zeros(len(index), dtype=bool)
        sizes = {}
        for purpose, wanted in masks.items():
            # A frame read for several purposes counts for the first only.
            new = wanted[number] & ~every
            every |= wanted[number]
            sizes[purpose] = dict(frames=int(new.sum()), bytes=int(length[new].sum()))
            total = totals.setdefault(purpose, dict(frames=0, bytes=0))
            total['frames'] += sizes[purpose]['frames']
            total['bytes'] += sizes[purpose]['bytes']
        file = out.with_name(f'{out.stem}.{name}.rows')
        np.flatnonzero(every).astype('<u8').tofile(file)
        sets.append(dict(name=name, path=str(Path(part.spec.path).resolve()), fingerprint=part.dataset.fingerprint,
                         rows=file.name, frames=int(every.sum()), bytes=int(length[every].sum()),
                         set_frames=len(index), set_bytes=int(length.sum()), reads=sizes))
        print(f'[critic5] plan: {name} frames={sets[-1]["frames"]} of {len(index)} '
              f'bytes={sets[-1]["bytes"]} of {sets[-1]["set_bytes"]}', flush=True)
    run = dict(
        data=[f'{spec.path}={spec.weight}:{spec.hold}:{spec.domain}:{spec.seats}' for spec in args.specs],
        fold=args.fold, seed=args.seed, epochs=args.epochs, max_steps=args.max_steps, steps=counted,
        histories_per_step=args.histories_per_step, unroll=args.unroll, identity=identity,
        training_histories=len(training), reads=totals, before_cache=before.name if before else None,
        before_cache_packed=bool(before and before.is_file()),
        frames=sum(entry['frames'] for entry in sets), bytes=sum(entry['bytes'] for entry in sets))
    packed = [str(path) for path in [*caches, *([before] if before else [])] if path.is_file()]
    out.write_text(json.dumps(dict(kind=PLAN_KIND, sets=sets, cache=packed, run=run), indent=1, sort_keys=True))
    print('[critic5] plan ' + json.dumps(dict(out=str(out), steps=counted, frames=run['frames'], bytes=run['bytes'],
                                               reads=totals, cache=packed), sort_keys=True), flush=True)
    return run


def read_pack(directory):
    """A pack's plan (`plan.json`, as `write_plan` wrote it)."""
    directory = Path(directory).expanduser()
    if not (directory / MANIFEST).is_file():
        raise ValueError(f'{directory} is no pack: it has no {MANIFEST} (trajectory_cache4 pack-run writes one; a '
                         f'pack copied from a remote store is unpacked from its small.tar first)')
    plan = json.loads((directory / 'plan.json').read_text())
    if plan.get('kind') != PLAN_KIND:
        raise ValueError(f'{directory}: unknown plan kind {plan.get("kind")}')
    return plan


def pack_data(directory, data):
    """The `--data` of a run on the pack at `directory`: the plan's sets where `data` names none, else
    `data` with each set's path replaced by its packed set's (the same sets in the plan's order)."""
    plan = read_pack(directory)
    planned = plan['run']['data']
    data = list(data) or planned
    if len(data) != len(planned):
        raise ValueError(f'--pack {directory} holds {len(planned)} sets, --data names {len(data)}')
    found = []
    for text, entry, original in zip(data, plan['sets'], planned):
        path, _, rest = text.partition('=')
        if Path(path).name != Path(original.partition('=')[0]).name:
            raise ValueError(f'--pack {directory}: --data {path} is not the plan\'s {original.partition("=")[0]} '
                             f'(the sets are named in the plan\'s order)')
        found.append(f'{Path(directory).expanduser() / "sets" / entry["name"]}={rest}')
    return found, plan


class Follower:
    """The packs that appear in a directory while a fit runs (`--follow`): a subdirectory with a
    `pack.json` (written last by `trajectory_cache4 pack-run`, so a pack without it is still being
    written). `poll` gives those not yet `seen`, by name; the fit marks each it takes."""

    def __init__(self, directory, seen=()):
        self.directory = Path(directory).expanduser()
        self.seen = {str(Path(path)) for path in seen}

    def poll(self):
        if not self.directory.is_dir():
            return []
        return [path for path in sorted(self.directory.iterdir())
                if (path / MANIFEST).is_file() and str(path) not in self.seen]

    def take(self, path):
        self.seen.add(str(path))


def check_joined(part, number):
    """Refuse a joining part whose fit histories lack a frame (a packed set holds only what its plan named)."""
    if not part.dataset.store.packed:
        return
    absent = np.asarray(part.dataset.store.index['offset']) == ABSENT
    missing = 0
    for history, split in zip(part.histories, part.splits):
        if split != 'train':
            continue
        rows = np.concatenate([part.dataset.segments[segment] for segment in history])
        missing += int(absent[rows].any())
    if missing:
        raise ValueError(f'{part.spec.path}: {missing} of its fit histories lack frames in the pack: the pack of a '
                         f'block must hold all frames of its fit split')


def check_cover(args, mixture, training, measured, plan=None):
    """Refuse at the start a run whose packed sets lack a frame it reads."""
    if not any(part.dataset.store.packed for part in mixture.parts):
        return
    found, _ = reads(args, mixture, training, measured, args.max_steps)
    missing = []
    for purpose, histories in found.items():
        for number, wanted in enumerate(rows(mixture, histories)):
            part = mixture.parts[number]
            if not part.dataset.store.packed:
                continue
            absent = np.flatnonzero(wanted & (np.asarray(part.dataset.store.index['offset']) == ABSENT))
            if len(absent):
                missing.append(f'{part.spec.path}: {len(absent)} frames of its {purpose}')
    if missing:
        planned = '' if plan is None else (f' The pack was planned for fold {plan["run"]["fold"]}, seed '
                                           f'{plan["run"]["seed"]} and {plan["run"]["steps"]} steps of '
                                           f'{plan["run"]["histories_per_step"]} histories.')
        raise ValueError('The pack lacks frames this run reads (' + '; '.join(missing) + f').{planned} Run what was '
                         'planned (the same --data, --fold, --seed, hold-out settings and no more steps), or plan '
                         'and pack again')


def explain_miss(args, identity, plan):
    """Which settings of this run differ from its pack's plan: the "before" frames are kept by all of
    them, so one that differs means the pack's are not this run's."""
    planned = plan['run']['identity']
    return sorted(name for name in identity if json.dumps(identity[name], sort_keys=True)
                  != json.dumps(planned.get(name), sort_keys=True))
