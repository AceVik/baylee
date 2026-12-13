"""What the critic trains and is measured on: the datasets, their histories and the hold-outs."""
import bisect
import hashlib
import json
import math
import os
import time
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
from . import condition as Cond, crossfit, markers, pilots as P

# A frame's BST4 header source (`value_head6.positions`) and the store index's decision flag.
NET, HOUSE = 0, 1
DECISION = 1
SEATS = ('net', 'all')
TRAIN, GAME_HOLD_OUT, DECK_HOLD_OUT = 'train', 'game_hold_out', 'deck_hold_out'
# Deals kept for the Platt layer (`--calibration-share`): neither trained on nor the gate.
CALIBRATION = 'calibration'
# A frame's candidate count in its BST4 header; a menu longer than `MENU_LIMIT` keeps its history out
# of wide lane batches (`Mixture.long_menus`). Only frames longer on disk (compressed) than
# `MENU_SUSPECT_BYTES` are opened to count. On the collections of December 2026 menus are either
# short (at most 377 candidates, in frames up to some 12 kB) or name any card (over 16,000, in
# frames of 257 kB and more); a menu of a few thousand in a smaller frame would pass uncounted and
# cost a wide batch a few gigabytes, not tens.
HEADER_CANDIDATES = 28
MENU_LIMIT = 512
MENU_SUSPECT_BYTES = 64 * 1024
LONG_MENU_KIND = 'critic5_long_menu_rows_v1'
# The other cross-fit fold's histories: neither trained on nor measured, only rated.
OTHER_FOLD = 'other_fold'


@dataclass(frozen=True)
class Spec:
    """One `--data DIR=WEIGHT:HOLD:DOMAIN[:SEATS]`: value_head6's sets, and whose histories."""
    path: Path
    weight: float = 1.
    hold: int = 0
    domain: int = 0
    seats: str = 'net'


def parse_spec(text):
    """`DIR=WEIGHT:HOLD:DOMAIN[:SEATS]`; each part after DIR may be left out (1, 0, 0, net)."""
    path, _, rest = text.partition('=')
    weight, hold, domain, seats = (rest.split(':') + [''] * 4)[:4]
    try:
        spec = Spec(Path(path).expanduser(), float(weight or 1), int(hold or 0), int(domain or 0), seats or 'net')
    except ValueError as error:
        raise ValueError(f'--data {text!r}: {error}') from None
    if (not path or not 0 < spec.weight < math.inf or spec.hold < 0 or spec.domain < 0
            or spec.seats not in SEATS):
        raise ValueError(f'--data {text!r} is DIR=WEIGHT:HOLD:DOMAIN[:SEATS]: a weight above 0, a hold-out '
                         f'modulus and a domain of 0 or more, seats net or all')
    return spec


def history_game(dataset, history):
    return int(dataset.store.index[int(dataset.segments[history[0]][0])]['game'])


def first_source(dataset, history, flags):
    """Who gave a history's first answer by the net or the house (`NET` or `HOUSE`), else None."""
    rows = np.concatenate([dataset.segments[segment] for segment in history])
    for row in rows[(flags[rows] & DECISION) != 0]:
        source = D.BST4_HDR.unpack_from(dataset.store.read_raw(int(row)))[9]
        if source in (NET, HOUSE):
            return source
    return None


def net_played(dataset, history, flags):
    """A history the net played (`value_head6 --seats net`): its first answer by the net or the
    house is the net's."""
    return first_source(dataset, history, flags) == NET


def seated_decks(dataset):
    """Game id to its seats' decks: `seated_decks` of convert4's ready markers (`ready/game-*.json`),
    which a package carries in its meta's `package_sources`. A game whose marker predates the field
    is left out."""
    return {game: list(seated) for game, seated in markers.field(dataset, 'seated_decks').items()}


def seated_pilots(dataset):
    """Game id to its seats' pilot classes: `seated_pilots` of convert4's ready markers, read as
    `seated_decks` is. A game whose marker predates the field is left out."""
    return {game: list(seated) for game, seated in markers.field(dataset, 'seated_pilots').items()}


def history_seat(dataset, history):
    return int(dataset.store.index[int(dataset.segments[history[0]][0])]['seat'])


def history_outcome(dataset, history):
    """The side utility a history's frames carry (the same in each: the game's)."""
    row = int(dataset.segments[history[0]][0])
    return float(D.BST4_HDR.unpack_from(dataset.store.read_raw(row))[15])


def history_classes(pilots, game, seat, first):
    """`(own, opponents)` pilot classes of one history. Without a marker's `seated_pilots` (older
    data) the frame headers' answer source tells: a history whose first answer by the net or the
    house was the net's is `baylee` (a PPO or evaluation collection), the house's is `house`, and
    any other `unknown`; its opponents are `unknown`."""
    seated = pilots.get(game)
    if seated is not None:
        return P.seat_classes(seated, seat)
    return {NET: P.BAYLEE, HOUSE: P.HOUSE}.get(first, P.UNKNOWN), P.UNKNOWN


def history_conditions(dataset, games, seats, classes):
    """Each history's `(opponent, mode)` labels of `condition`: its opponents' class (the house's level
    where the marker's `pilot_levels` names one) and the marker's `play_mode`; `unknown` without them."""
    levels, modes = markers.field(dataset, 'pilot_levels'), markers.field(dataset, 'play_mode')
    return [(Cond.opponent_label(opponent, Cond.seat_level(levels.get(game), seat)), Cond.mode_label(modes.get(game)))
            for game, seat, (_, opponent) in zip(games, seats, classes)]


def game_formats(dataset, split='train'):
    """Game id to its format: the marker's `deal.format` where it has one, else the format its source
    run records (`shape/seats=N/teams=...`) by the native `diagnostic-provenance` op that the
    diagnostics use; a game neither can name is absent and reads `unknown`. The format is never
    guessed from names or seat counts."""
    named = markers.deal_formats(dataset)
    if named and all(game in named for game in markers.markers(dataset)):
        return named
    try:
        from trajectory_store4 import _native
        result = json.loads(_native(['diagnostic-provenance'], json.dumps(dict(
            root=str(dataset.data_dir), meta=dataset.meta, split=split,
            structure_digest=dataset.structure.digest), allow_nan=False).encode()))
        return {**{int(game): str(value) for game, value in result['formats'].items()}, **named}
    except Exception:   # no native tool, or sources it cannot read: the formats stay unknown
        return named


def long_menu_cache(cache, dataset):
    """The file in the directory `cache` that keeps `dataset`'s long-menu rows."""
    return Path(cache) / f'critic5-long-menus-{dataset.fingerprint[:24]}-{MENU_LIMIT}-{MENU_SUSPECT_BYTES}.json'


def long_menu_rows(dataset, cache=None, name=''):
    """The store rows of `dataset` whose frame has more than `MENU_LIMIT` candidates, ascending.

    The index's lengths are read once, front to back, and only the frames longer on disk than
    `MENU_SUSPECT_BYTES` are opened (their headers, in file order): a few hundred reads a set, not
    one per history. With `cache` (a directory) the rows are kept there under the dataset's
    fingerprint and read back by the next run. Prints what it found and how long it took."""
    started = time.monotonic()
    path = None
    if cache is not None:
        path = long_menu_cache(cache, dataset)
        try:
            kept = json.loads(path.read_text())
        except (OSError, ValueError):   # not there, or not whole: scan again
            kept = None
        if isinstance(kept, dict) and isinstance(kept.get('rows'), list):
            if kept.get('kind') == LONG_MENU_KIND and kept.get('fingerprint') == dataset.fingerprint:
                print(f'[critic5] long menus: {name} rows={len(kept["rows"])} read from {path}', flush=True)
                return np.asarray(kept['rows'], dtype=np.int64)
    index = dataset.store.index
    suspects = np.flatnonzero(np.asarray(index['length']) > MENU_SUSPECT_BYTES) if len(index) else np.empty(0, int)
    rows = np.asarray([row for row in suspects
                       if dataset.store.read_header(int(row))[HEADER_CANDIDATES] > MENU_LIMIT], dtype=np.int64)
    print(f'[critic5] long menus: {name} frames={len(index)} opened={len(suspects)} rows={len(rows)} '
          f'seconds={time.monotonic() - started:.1f}', flush=True)
    if path is not None:
        path.parent.mkdir(parents=True, exist_ok=True)
        # Two runs over the same sets (the folds) may write it at once: each its own file, then renamed.
        partial = path.with_name(f'{path.name}.{os.getpid()}.partial')
        partial.write_text(json.dumps(dict(kind=LONG_MENU_KIND, fingerprint=dataset.fingerprint,
                                           menu_limit=MENU_LIMIT, suspect_bytes=MENU_SUSPECT_BYTES,
                                           rows=rows.tolist())))
        os.replace(partial, path)
    return rows


@dataclass
class Part:
    """One dataset: its kept histories (local segment lists) and each one's game and split."""
    spec: Spec
    dataset: object
    histories: list
    games: list
    decks: dict
    dropped_histories: int
    splits: list = field(default_factory=list)
    seats: list = field(default_factory=list)      # each history's absolute seat
    classes: list = field(default_factory=list)    # each history's (own, opponents) pilot classes
    outcomes: dict = field(default_factory=dict)   # game -> {seat: side utility} of the kept histories
    deals: list = field(default_factory=list)      # each history's deal key (`crossfit.deal_keys`)
    deal_basis: dict = field(default_factory=dict)  # how many games' keys rest on what (`crossfit.deal_keys`)
    formats: dict = field(default_factory=dict)     # game -> format string (`game_formats`)
    cut: list = field(default_factory=list)         # each history's game was cut at a replay divergence
    conditions: list = field(default_factory=list)  # each history's (opponent, mode) rows of `condition`


def open_part(spec, dataset):
    """`dataset`'s histories `spec.seats` keeps, with their games and seated decks."""
    flags = np.asarray(dataset.store.index['flags'])
    histories, dropped, first = [], 0, []
    pilots = seated_pilots(dataset)
    for history in dataset.trajectories:
        # The headers are read only where the filter or the classes need them.
        named = history_game(dataset, history) in pilots
        source = first_source(dataset, history, flags) if spec.seats == 'net' or not named else None
        if spec.seats == 'all' or source == NET:
            histories.append(list(history))
            first.append(source)
        else:
            dropped += 1
    if not histories:
        raise ValueError(f'{spec.path}: no history is kept with seats {spec.seats}' +
                         ('; a set the net did not play (an agent or language model seat) needs :all'
                          if spec.seats == 'net' else ''))
    games = [history_game(dataset, history) for history in histories]
    seats = [history_seat(dataset, history) for history in histories]
    outcomes = {}
    for history, game, seat in zip(histories, games, seats):
        outcomes.setdefault(game, {})[seat] = history_outcome(dataset, history)
    # The marker's per-seat win shares are every seat's target, kept histories or not.
    for game, shares in markers.seat_outcomes(dataset).items():
        if game in outcomes:
            outcomes[game] = {**outcomes[game], **shares} if len(shares) > 1 else outcomes[game]
    cuts = markers.cut_games(dataset)
    decks = seated_decks(dataset)
    keys, basis = crossfit.deal_keys(dataset, games, decks)
    classes = [history_classes(pilots, game, seat, source) for game, seat, source in zip(games, seats, first)]
    return Part(spec, dataset, histories, games, decks, dropped, seats=seats,
                classes=classes, outcomes=outcomes,
                deals=[keys[game] for game in games], deal_basis=basis, formats=game_formats(dataset),
                cut=[game in cuts for game in games], conditions=history_conditions(dataset, games, seats, classes))


def deal_leaks(old, new):
    """How many deals sit in the fit split of one of the `old` and `new` parts and are held out (the
    calibration, the game or deck hold-out) in the other: such a deal would train what it measures."""
    held = lambda parts: {deal for part in parts for deal, split in zip(part.deals, part.splits)
                          if split in (CALIBRATION, GAME_HOLD_OUT, DECK_HOLD_OUT)}
    fit = lambda parts: {deal for part in parts for deal, split in zip(part.deals, part.splits) if split == TRAIN}
    return len(fit(old) & held(new)) + len(fit(new) & held(old))


def holdout_floor(parts, games=300, per_side=None):
    """The hold-out's size for domain 0 (Baylee's seat against anything): per format the games held
    out (the game or deck hold-out) with their wins and losses; ValueError naming each format below
    `games` games or below `per_side` (default a fifth of `games`: 60 of 300) wins or losses. Returns
    the counts. A draw is neither. Without a domain-0 set there is nothing to size and it returns {}."""
    per_side = math.ceil(games / 5) if per_side is None else per_side
    seen, counts = set(), {}
    for number, part in enumerate(parts):
        if part.spec.domain != 0:
            continue
        for history, game, split, seat in zip(part.histories, part.games, part.splits, part.seats):
            if split not in (GAME_HOLD_OUT, DECK_HOLD_OUT) or (number, game) in seen:
                continue
            seen.add((number, game))
            row = counts.setdefault(part.formats.get(game, 'unknown'), dict(games=0, wins=0, losses=0))
            outcome = part.outcomes[game][seat]
            row['games'] += 1
            row['wins'] += outcome > .5
            row['losses'] += outcome < .5
    formats = {name for part in parts if part.spec.domain == 0 for name in
               (part.formats.get(game, 'unknown') for game in part.games)}
    for name in formats:
        counts.setdefault(name, dict(games=0, wins=0, losses=0))
    short = [f'{name}: {row["games"]} games, {row["wins"]} wins, {row["losses"]} losses'
             for name, row in sorted(counts.items())
             if row['games'] < games or row['wins'] < per_side or row['losses'] < per_side]
    if short:
        raise ValueError(f'The domain-0 hold-out is under its floor of {games} games with {per_side} wins and '
                         f'{per_side} losses per format: ' + '; '.join(short) + '. Hold out more (--hold-out-deck, a '
                         'smaller HOLD in --data) or pass --holdout-floor 0')
    return counts


def held_out_decks(parts, every, named=()):
    """The decks held out whole: `named`, and with `every` > 0 one in `every` (rounded up) of all
    seated decks, those first by the SHA-256 of their key, so the choice is the same in every run
    over the same decks."""
    keys = sorted({key for part in parts for seats in part.decks.values() for key in seats if key})
    ranked = sorted(keys, key=lambda key: hashlib.sha256(key.encode()).hexdigest())
    chosen = set(ranked[:math.ceil(len(ranked) / every)]) if every else set()
    return sorted(chosen | set(named))


def assign_splits(parts, held, allow_unknown=False, fold=None, hold_by='game', calibration_share=0):
    """Each history's split: a game that seated a held-out deck in either seat is the deck hold-out,
    else one whose game id is 0 modulo its set's HOLD the game hold-out, else trained on. With decks
    held out, a game without seated decks would let them into training, unless `allow_unknown`.
    With a cross-fit `fold` ('A' or 'B'), a history whose deal belongs to the other fold is
    `OTHER_FOLD` first of all: it is rated, never trained on or measured. With `hold_by='deal'` the
    game hold-out takes one deal in HOLD (by a hash of its key) instead of one game id in HOLD, so
    the twins of a held-out game (the same deal, another seat order or a control run) are held out
    with it. With `calibration_share` (a percentage), that share of the other sets' deals (a hash of the
    deal key) is the `CALIBRATION` split of a set that has a hold-out (HOLD above 0), after the
    hold-outs: not trained on and not the gate."""
    held = set(held)
    unknown = {}
    for part in parts:
        if fold is not None and part.deal_basis.get('none'):
            raise ValueError(f'{part.spec.path}: {part.deal_basis["none"]} games name neither a source seed nor seated '
                             f'decks, so their deal is unknown and a fold would be a split by game id; convert them '
                             f'again with convert4 that records seated_decks')
        part.splits = []
        for number, game in enumerate(part.games):
            seats = part.decks.get(game)
            if seats is None:
                unknown[str(part.spec.path)] = unknown.get(str(part.spec.path), 0) + 1
            if fold is not None and crossfit.fold_of(part.deals[number]) != fold:
                part.splits.append(OTHER_FOLD)
            elif held and seats is not None and any(key in held for key in seats if key):
                part.splits.append(DECK_HOLD_OUT)
            elif part.spec.hold and (crossfit.hold_of(part.deals[number], part.spec.hold) if hold_by == 'deal'
                                     else game % part.spec.hold == 0):
                part.splits.append(GAME_HOLD_OUT)
            elif calibration_share and part.spec.hold and crossfit.calibration_of(part.deals[number]) < calibration_share:
                part.splits.append(CALIBRATION)
            else:
                part.splits.append(TRAIN)
    if held and unknown and not allow_unknown:
        raise ValueError('Histories without seated decks would let held-out decks into training: '
                         + ', '.join(f'{path} ({count})' for path, count in sorted(unknown.items()))
                         + '; convert them again with convert4 that records seated_decks, or pass '
                           '--allow-games-without-decks')
    return unknown


class Mixture:
    """The segments of several datasets under one index: part `i`'s segment `s` is
    `offsets[i] + s`; -1 is an exhausted lane. Their rows collate together: one encoder and rule
    catalog (checked when the parts are opened).

    `batches` reads lane batches through one native collation service over all the parts
    (`trajectory_cache4 collate`, `threads` threads), which stays up between the passes; `close`
    stops it. The batches are compact (`trajectory_store4.collation.Batch`)."""

    def __init__(self, parts):
        self.parts = parts
        self.offsets = [0]
        for part in parts:
            self.offsets.append(self.offsets[-1] + len(part.dataset))
        self.threads = 1
        #: A file the next service records its requests to (`--collation-record`).
        self.record = None
        self._service = None
        self._sent = 0
        #: A directory that keeps each set's long-menu rows between runs (`long_menu_rows`), or None.
        self.long_cache = None
        self._long = None
        self._config = self._collation_config()

    def _collation_config(self):
        """The one configuration the parts' frames are read with; ValueError where native collation
        cannot read a part or the parts encode differently."""
        configs = []
        for part in self.parts:
            refusal = D.native_collation_refusal(part.dataset)
            if refusal is not None:
                raise ValueError(f'{part.spec.path}: the critic reads its batches through native collation, which '
                                 f'cannot read {refusal}')
            configs.append(D.native_collation_config(part.dataset))
        first = configs[0]
        for part, config in zip(self.parts, configs):
            differing = sorted(key for key in first if key != 'segment0' and config[key] != first[key])
            if differing:
                raise ValueError(f'{part.spec.path} and {self.parts[0].spec.path} do not collate together: they '
                                 f'differ in {", ".join(differing)}')
        return dict(first, compact=True)

    def _lane(self, index):
        if index == -1:
            return None
        if not 0 <= index < self.offsets[-1]:
            raise ValueError('A batch lane names no segment')
        part = self.part_of(index)
        return D.native_lane(self.parts[part].dataset, index - self.offsets[part], part)

    def batches(self, batches):
        """`(indices, batch)` for each list of global segment ids, in order: the batch
        `dataset4.collate_trajectories` gives for the lanes' segments (an exhausted lane, -1, is
        padded like part 0's segment 0), compact. The service collates one batch ahead of the
        reader. Whoever stops reading early closes the generator."""
        from trajectory_store4.collation import CollationService
        batches = [list(indices) for indices in batches]
        if not batches:
            return
        service, self._service = self._service, None
        if service is None:
            service = CollationService([(part.dataset.store, part.dataset.data_dir) for part in self.parts],
                                       self._config, self.threads, self.record)
            self.record = None
        sent, done = 0, False
        try:
            for number, indices in enumerate(batches):
                while sent < len(batches) and sent <= number + D.NATIVE_BATCHES_AHEAD:
                    service.request(self._sent, [self._lane(index) for index in batches[sent]])
                    sent += 1
                    self._sent += 1
                yield indices, service.receive()
            done = True
        finally:
            # A stream left early leaves answers behind: its service ends with it.
            if done and not service.outstanding and self._service is None:
                self._service = service
            else:
                service.close()

    def close(self):
        service, self._service = self._service, None
        if service is not None:
            service.close()

    def __del__(self):
        self.close()

    def __len__(self):
        return self.offsets[-1]

    def part_of(self, index):
        return bisect.bisect_right(self.offsets, index) - 1

    def histories(self, part, split=None):
        """Part `part`'s histories in global segment ids, all or those of `split`."""
        offset, chosen = self.offsets[part], self.parts[part]
        return [[offset + segment for segment in history]
                for history, which in zip(chosen.histories, chosen.splits) if split in (None, which)]

    def prefixes(self):
        """Each kept segment's earlier segments of its history, in global ids."""
        prefixes = {}
        for part in range(len(self.parts)):
            for history in self.histories(part):
                for place, segment in enumerate(history):
                    prefixes[segment] = tuple(history[:place])
        return prefixes

    def long_menus(self, histories):
        """`(others, those)` of `histories`: those have a frame with more than `MENU_LIMIT` candidates. A
        lane batch pads every frame to its longest menu, so one such frame (naming any card offers
        thousands) makes a batch of many lanes many gigabytes. Each set is scanned once
        (`long_menu_rows`), whatever is asked afterwards."""
        key = (MENU_LIMIT, MENU_SUSPECT_BYTES)
        if self._long is None or self._long[0] != key:
            long = set()
            for number, part in enumerate(self.parts):
                cache = self.long_cache
                if part.dataset.store.packed:
                    # A packed set keeps its long-menu rows in its own pack (`DIR/cache`); a scan of it would open frames it does not hold.
                    own = Path(part.spec.path).parent.parent / 'cache'
                    cache = own if own.is_dir() else cache
                rows = long_menu_rows(part.dataset, cache, str(part.spec.path))
                if len(rows):
                    wanted = np.zeros(len(part.dataset.store.index), dtype=bool)
                    wanted[rows] = True
                    long.update(self.offsets[number] + segment
                                for segment, frames in enumerate(part.dataset.segments) if wanted[frames].any())
            self._long = key, long
        long = self._long[1]
        others, those = [], []
        for history in histories:
            (those if any(segment in long for segment in history) else others).append(history)
        return others, those

    def segment_frames(self, segment):
        part = self.part_of(segment)
        return len(self.parts[part].dataset.segments[segment - self.offsets[part]])

    def frames(self, history):
        return sum(self.segment_frames(segment) for segment in history)
