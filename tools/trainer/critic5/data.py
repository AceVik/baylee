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

# A frame's BST4 header source (`value_head6.positions`) and the store index's decision flag.
NET, HOUSE = 0, 1
DECISION = 1
SEATS = ('net', 'all')
TRAIN, GAME_HOLD_OUT, DECK_HOLD_OUT = 'train', 'game_hold_out', 'deck_hold_out'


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


def net_played(dataset, history, flags):
    """A history the net played (`value_head6 --seats net`): its first answer by the net or the
    house is the net's."""
    rows = np.concatenate([dataset.segments[segment] for segment in history])
    for row in rows[(flags[rows] & DECISION) != 0]:
        source = D.BST4_HDR.unpack_from(dataset.store.read_raw(int(row)))[9]
        if source in (NET, HOUSE):
            return source == NET
    return False


def seated_decks(dataset):
    """Game id to its seats' decks: `seated_decks` of convert4's ready markers (`ready/game-*.json`),
    which a package carries in its meta's `package_sources`. A game whose marker predates the field
    is left out."""
    entries = dataset.meta.get('package_sources')
    if entries is None:
        entries = [json.loads(path.read_text()) for path in sorted((dataset.data_dir / 'ready').glob('game-*.json'))]
    return {int(entry['game_id']): list(entry['seated_decks']) for entry in entries if 'seated_decks' in entry}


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


def open_part(spec, dataset):
    """`dataset`'s histories `spec.seats` keeps, with their games and seated decks."""
    flags = np.asarray(dataset.store.index['flags'])
    histories, dropped = [], 0
    for history in dataset.trajectories:
        if spec.seats == 'all' or net_played(dataset, history, flags):
            histories.append(list(history))
        else:
            dropped += 1
    if not histories:
        raise ValueError(f'{spec.path}: no history is kept with seats {spec.seats}' +
                         ('; a set the net did not play (an agent or language model seat) needs :all'
                          if spec.seats == 'net' else ''))
    return Part(spec, dataset, histories, [history_game(dataset, history) for history in histories],
                seated_decks(dataset), dropped)


def held_out_decks(parts, every, named=()):
    """The decks held out whole: `named`, and with `every` > 0 one in `every` (rounded up) of all
    seated decks, those first by the SHA-256 of their key, so the choice is the same in every run
    over the same decks."""
    keys = sorted({key for part in parts for seats in part.decks.values() for key in seats if key})
    ranked = sorted(keys, key=lambda key: hashlib.sha256(key.encode()).hexdigest())
    chosen = set(ranked[:math.ceil(len(ranked) / every)]) if every else set()
    return sorted(chosen | set(named))


def assign_splits(parts, held, allow_unknown=False):
    """Each history's split: a game that seated a held-out deck in either seat is the deck hold-out,
    else one whose game id is 0 modulo its set's HOLD the game hold-out, else trained on. With decks
    held out, a game without seated decks would let them into training, unless `allow_unknown`."""
    held = set(held)
    unknown = {}
    for part in parts:
        part.splits = []
        for game in part.games:
            seats = part.decks.get(game)
            if seats is None:
                unknown[str(part.spec.path)] = unknown.get(str(part.spec.path), 0) + 1
            if held and seats is not None and any(key in held for key in seats if key):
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
