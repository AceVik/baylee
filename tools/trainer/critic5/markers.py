"""What convert4's ready markers (`ready/game-*.json`) tell the critic about each game.

A package carries them in its meta's `package_sources`; a plain conversion keeps them as files. Per
game: `seated_decks`, `seated_pilots` (a class per seat), `seat_outcomes` (each seat's win share),
`deal` (`seed`, `format`), `value_prefix` (the record was cut at a replay divergence: its frames
are exact, its final-state targets are not).
"""
import json

import numpy as np

FIELDS = ('seated_decks', 'seated_pilots', 'seat_outcomes', 'deal', 'value_prefix', 'pilot_levels', 'play_mode')


def markers(dataset):
    """Game id to its marker's entry."""
    entries = dataset.meta.get('package_sources')
    if entries is None:
        entries = [json.loads(path.read_text()) for path in sorted((dataset.data_dir / 'ready').glob('game-*.json'))]
    return {int(entry['game_id']): entry for entry in entries}


def field(dataset, name):
    """Game id to a marker field, for the games whose marker has it."""
    return {game: entry[name] for game, entry in markers(dataset).items() if entry.get(name) is not None}


def seat_outcomes(dataset):
    """Game id to `{seat: win share}` where the marker lists every seat's share (finite numbers)."""
    found = {}
    for game, shares in field(dataset, 'seat_outcomes').items():
        if shares and all(isinstance(share, (int, float)) and np.isfinite(share) for share in shares):
            found[game] = {seat: float(share) for seat, share in enumerate(shares)}
    return found


def deal_formats(dataset):
    """Game id to the format its marker's `deal` names."""
    return {game: str(deal['format']) for game, deal in field(dataset, 'deal').items() if deal.get('format')}


def cut_games(dataset):
    """Game id to `value_prefix` for the games cut at a replay divergence."""
    return {game: cut for game, cut in field(dataset, 'value_prefix').items()}
