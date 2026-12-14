"""The format of every history of a collection, and the KL anchor weight each format gets (`--beta-kl-by-format`).

The format is the one the game's source run was started with (`--shape`, read by the native
`diagnostic-provenance` op), never the marker's `deal.format`: eval4 records Highlander deals as `standard`
(B29, #600), which would give Highlander the Standard anchor.
"""
from __future__ import annotations

import json
from pathlib import Path

import numpy as np

#: A run's `--shape` and the plan's name of the format.
SHAPES = {'constructed': 'standard', 'highlander': 'highlander', 'commander': 'commander'}
FORMATS = tuple(SHAPES.values())


def parse_beta_by_format(text):
    """`standard=0.10,highlander=0.02,commander=0.02` -> {format: beta}; every format named once, none negative."""
    betas = {}
    for item in text.split(','):
        name, sep, value = item.partition('=')
        name = name.strip()
        if not sep or name not in FORMATS or name in betas:
            raise ValueError(f'--beta-kl-by-format: {item!r}; NAME=VALUE with NAME one of {", ".join(FORMATS)}, each once')
        betas[name] = float(value)
        if not betas[name] >= 0:
            raise ValueError(f'--beta-kl-by-format: {name} must be at least 0')
    missing = [name for name in FORMATS if name not in betas]
    if missing:
        raise ValueError(f'--beta-kl-by-format: no value for {", ".join(missing)}')
    return betas


def format_of_run(label):
    """`highlander/seats=2/teams=1,2` -> `highlander`; `constructed/...` -> `standard`; anything else is an error."""
    shape = str(label).split('/', 1)[0]
    if shape not in SHAPES:
        raise ValueError(f'The source run of a game names no known format: {label!r}')
    return SHAPES[shape]


def game_formats_by_run(dataset, split='train'):
    """Game id -> format, from the shape of each game's source run."""
    from trajectory_store4 import _native
    result = json.loads(_native(['diagnostic-provenance'], json.dumps(dict(
        root=str(dataset.data_dir), meta=dataset.meta, split=split,
        structure_digest=dataset.structure.digest), allow_nan=False).encode()))
    return {int(game): _format_of(label, result['sources'].get(game)) for game, label in result['formats'].items()}


def _format_of(label, source):
    """The shape of the source run; for an eval4 run, whose run.json has no shape or teams (the native op says `unknown`), the format of the
    pool manifest the run was played from (`pool/<constructed|highlander|commander>.manifest.json`, which `k2-collect` writes per format)."""
    if label != 'unknown' or not source:
        return format_of_run(label)
    run = Path(source['source_shard']).parent.parent
    manifest = Path(json.loads((run / 'run.json').read_text())['decks_manifest']).name
    shape = manifest.split('.', 1)[0]
    if not manifest.endswith('.manifest.json') or shape not in SHAPES:
        raise ValueError(f'The source run {run} names no known format: its deck manifest is {manifest!r}')
    return SHAPES[shape]


def segment_betas(dataset, betas, formats=None):
    """One beta per segment of `dataset` (its histories' format's), and the histories each format has.

    `formats` is game id -> format (default: the source runs'); a history whose game has none is an error,
    not a default."""
    formats = game_formats_by_run(dataset) if formats is None else formats
    index = dataset.store.index
    out = np.zeros(len(dataset.segments), dtype=np.float64)
    counts = {name: 0 for name in FORMATS}
    for history in dataset.trajectories:
        game = int(index[int(dataset.segments[history[0]][0])]['game'])
        if game not in formats:
            raise ValueError(f'Game {game} has no format: its source run is unknown')
        name = formats[game]
        counts[name] += 1
        for segment in history:
            out[segment] = betas[name]
    return out, counts
