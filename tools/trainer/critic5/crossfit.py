"""Cross-fit: two critics, A and B, each rating only the other half of the deals.

A deal is what a game was dealt: its seed (a marker's `deal.seed`, else its source run's) and its seats' decks (in any seat order, so a seat swap
stays with its twin). The measurement games are paired on the same deals, and a control run is
identical to another's up to a game or two; a split by game id would put near-twins into both
halves, and a critic would be rating games whose outcomes it had learned. The fold of a deal is the
parity of a SHA-256 of its key, so it is the same in every run and every dataset.

Byte-identical duplicate games (the same frames under another game id) are dropped first: only
games that share a deal key and a length are even compared, by the digest of their frames with the
header's game id zeroed.
"""
import hashlib
import json
from pathlib import Path

FOLDS = ('A', 'B')
GAME_ID_AT = slice(8, 12)   # BST4_HDR: magic (4s), version (I), then the game id (I)


def deal_key(seed, decks):
    """The deal's key: its seed and its seats' decks, order-insensitive."""
    return hashlib.sha256(json.dumps([seed, sorted(str(deck) for deck in decks)]).encode()).hexdigest()


def fold_of(key):
    """'A' or 'B' by the parity of a hash of the deal key."""
    return FOLDS[int(hashlib.sha256(('critic5-fold|' + key).encode()).hexdigest(), 16) % 2]


def hold_of(key, every):
    """Whether the deal with `key` is the game hold-out of `every` (one deal in `every`, by a hash)."""
    return int(hashlib.sha256(('critic5-hold|' + key).encode()).hexdigest(), 16) % every == 0


def calibration_of(key):
    """A deal's place in `0..99` for the calibration split (`--calibration-share`): lower than the share is held."""
    return int(hashlib.sha256(('critic5-calibration|' + key).encode()).hexdigest(), 16) % 100


def _source_games(root, cache):
    """`(shard name, offset, len)` to `(seed, decks)` of a source run's `games.jsonl`; empty if absent."""
    if root not in cache:
        found, path = {}, Path(root) / 'games.jsonl'
        if path.is_file():
            for line in path.read_text().splitlines():
                row = json.loads(line)
                found[(row['shard'], int(row['offset']), int(row['len']))] = (row.get('seed'), row.get('decks'))
        cache[root] = found
    return cache[root]


def deal_keys(dataset, games, decks):
    """`(game to deal key, basis counts)`. A marker's own `deal` wins; else the seed of the game's
    source record (`games.jsonl` beside its `records/`) with its seats' decks; else the decks alone
    (a coarser key: games on the same decks share a fold, never the reverse), counted in `basis`."""
    from . import markers
    entries = markers.markers(dataset)
    cache, keys, basis = {}, {}, dict(marker=0, source_seed=0, decks_only=0, none=0)
    for game in sorted(set(games)):
        entry = entries.get(game, {})
        seated = decks.get(game) or entry.get('seated_decks') or []
        deal = entry.get('deal') or {}
        if deal.get('seed') is not None and (seated or decks.get(game)):
            # The marker names the seed the game was dealt from (convert4 reads it from the record).
            keys[game], kind = deal_key(deal['seed'], seated), 'marker'
        else:
            shard = entry.get('source_shard')
            row = None
            if shard:
                row = _source_games(str(Path(shard).parent.parent), cache).get(
                    (Path(shard).name, int(entry.get('source_offset', -1)), int(entry.get('source_len', -1))))
            if row is not None and row[0] is not None:
                keys[game], kind = deal_key(row[0], row[1] or seated), 'source_seed'
            elif seated:
                keys[game], kind = deal_key(None, seated), 'decks_only'
            else:
                keys[game], kind = deal_key(None, [f'game-{game}']), 'none'
        basis[kind] += 1
    return keys, basis


def history_digest(dataset, history):
    """SHA-256 of a history's raw frames, game id zeroed."""
    digest = hashlib.sha256()
    for segment in history:
        for row in dataset.segments[segment]:
            raw = bytearray(dataset.store.read_raw(int(row)))
            raw[GAME_ID_AT] = b'\0\0\0\0'
            digest.update(len(raw).to_bytes(4, 'little'))
            digest.update(raw)
    return digest.hexdigest()


def drop_duplicates(parts):
    """Remove from `parts` every history byte-identical to an earlier one (same seat, same deal key
    and length first, then the digest). Returns the number dropped per part path."""
    groups = {}
    for number, part in enumerate(parts):
        for index, history in enumerate(part.histories):
            frames = sum(len(part.dataset.segments[segment]) for segment in history)
            groups.setdefault((part.deals[index], part.seats[index], frames), []).append((number, index))
    drop = {number: set() for number in range(len(parts))}
    for members in groups.values():
        if len(members) < 2:
            continue
        seen = set()
        for number, index in members:
            part = parts[number]
            digest = history_digest(part.dataset, part.histories[index])
            if digest in seen:
                drop[number].add(index)
            seen.add(digest)
    for number, part in enumerate(parts):
        if not drop[number]:
            continue
        keep = [index for index in range(len(part.histories)) if index not in drop[number]]
        for name in ('histories', 'games', 'seats', 'classes', 'deals', 'cut', 'conditions'):
            setattr(part, name, [getattr(part, name)[index] for index in keep])
    return {str(part.spec.path): len(drop[number]) for number, part in enumerate(parts)}


def fold_counts(parts):
    counts = dict.fromkeys(FOLDS, 0)
    for part in parts:
        for key in part.deals:
            counts[fold_of(key)] += 1
    return counts

