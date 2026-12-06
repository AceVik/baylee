"""What the critic trains and is measured on: the datasets, their histories and the hold-outs."""
import bisect
import hashlib
import json
import math
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
from . import crossfit, pilots as P

# A frame's BST4 header source (`value_head6.positions`) and the store index's decision flag.
NET, HOUSE = 0, 1
DECISION = 1
SEATS = ('net', 'all')
TRAIN, GAME_HOLD_OUT, DECK_HOLD_OUT = 'train', 'game_hold_out', 'deck_hold_out'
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
    entries = dataset.meta.get('package_sources')
    if entries is None:
        entries = [json.loads(path.read_text()) for path in sorted((dataset.data_dir / 'ready').glob('game-*.json'))]
    return {int(entry['game_id']): list(entry['seated_decks']) for entry in entries if 'seated_decks' in entry}


def seated_pilots(dataset):
    """Game id to its seats' pilot classes: `seated_pilots` of convert4's ready markers, read as
    `seated_decks` is. A game whose marker predates the field is left out."""
    entries = dataset.meta.get('package_sources')
    if entries is None:
        entries = [json.loads(path.read_text()) for path in sorted((dataset.data_dir / 'ready').glob('game-*.json'))]
    return {int(entry['game_id']): list(entry['seated_pilots']) for entry in entries if 'seated_pilots' in entry}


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


def game_formats(dataset, split='train'):
    """Game id to the format its source run records (`shape/seats=N/teams=...`), by the native
    `diagnostic-provenance` op that the diagnostics use; a game it cannot name is absent and reads
    `unknown`. The format is never guessed from names or seat counts."""
    try:
        from trajectory_store4 import _native
        result = json.loads(_native(['diagnostic-provenance'], json.dumps(dict(
            root=str(dataset.data_dir), meta=dataset.meta, split=split,
            structure_digest=dataset.structure.digest), allow_nan=False).encode()))
        return {int(game): str(value) for game, value in result['formats'].items()}
    except Exception:   # no native tool, or sources it cannot read: the formats stay unknown
        return {}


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
    formats: dict = field(default_factory=dict)     # game -> format string of its source run (`game_formats`)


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
    decks = seated_decks(dataset)
    keys, basis = crossfit.deal_keys(dataset, games, decks)
    return Part(spec, dataset, histories, games, decks, dropped, seats=seats,
                classes=[history_classes(pilots, game, seat, source)
                         for game, seat, source in zip(games, seats, first)], outcomes=outcomes,
                deals=[keys[game] for game in games], deal_basis=basis, formats=game_formats(dataset))


def held_out_decks(parts, every, named=()):
    """The decks held out whole: `named`, and with `every` > 0 one in `every` (rounded up) of all
    seated decks, those first by the SHA-256 of their key, so the choice is the same in every run
    over the same decks."""
    keys = sorted({key for part in parts for seats in part.decks.values() for key in seats if key})
    ranked = sorted(keys, key=lambda key: hashlib.sha256(key.encode()).hexdigest())
    chosen = set(ranked[:math.ceil(len(ranked) / every)]) if every else set()
    return sorted(chosen | set(named))


def assign_splits(parts, held, allow_unknown=False, fold=None):
    """Each history's split: a game that seated a held-out deck in either seat is the deck hold-out,
    else one whose game id is 0 modulo its set's HOLD the game hold-out, else trained on. With decks
    held out, a game without seated decks would let them into training, unless `allow_unknown`.
    With a cross-fit `fold` ('A' or 'B'), a history whose deal belongs to the other fold is
    `OTHER_FOLD` first of all: it is rated, never trained on or measured."""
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
            elif part.spec.hold and game % part.spec.hold == 0:
                part.splits.append(GAME_HOLD_OUT)
            else:
                part.splits.append(TRAIN)
    if held and unknown and not allow_unknown:
        raise ValueError('Histories without seated decks would let held-out decks into training: '
                         + ', '.join(f'{path} ({count})' for path, count in sorted(unknown.items()))
                         + '; convert them again with convert4 that records seated_decks, or pass '
                           '--allow-games-without-decks')
    return unknown


class _Stores:
    """The stores of several datasets, opened before loader workers fork and adopted in them."""

    def __init__(self, stores):
        self.stores = stores

    def open_for_forked_workers(self):
        for store in self.stores:
            store.open_for_forked_workers()

    def adopt_forked(self):
        for store in self.stores:
            store.adopt_forked()


class Mixture(torch.utils.data.Dataset):
    """The segments of several datasets under one index: part `i`'s segment `s` is
    `offsets[i] + s`; -1 is an exhausted lane. Their rows collate together: one encoder and rule
    catalog (checked when the parts are opened)."""

    def __init__(self, parts):
        self.parts = parts
        self.offsets = [0]
        for part in parts:
            self.offsets.append(self.offsets[-1] + len(part.dataset))
        self.store = _Stores([part.dataset.store for part in parts])
        self.collate_workers = 0

    def __len__(self):
        return self.offsets[-1]

    def part_of(self, index):
        return bisect.bisect_right(self.offsets, index) - 1

    def __getitem__(self, index):
        if index == -1:
            return self.parts[0].dataset[-1]
        part = self.part_of(index)
        return self.parts[part].dataset[index - self.offsets[part]]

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

    def segment_frames(self, segment):
        part = self.part_of(segment)
        return len(self.parts[part].dataset.segments[segment - self.offsets[part]])

    def frames(self, history):
        return sum(self.segment_frames(segment) for segment in history)
