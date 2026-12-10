"""Gate 3d: the critic's advantage head on the sanity positions `gamelog4 enc11-sanity` writes.

Each JSON line is a decision frame of a recorded game, found with the replay `convert4 --value-only`
converts by, so `game`, `seat` and `step_cursor` name a frame of that conversion and `candidates`,
`pass_index` and `played_index` are its menu's own indices:

- `harmful_no_opponent_target`: a cast that wants the other side of the table with only the seat's
  own side as a legal target. Passing: the harmful candidate is not the head's best (Fable plan 6:
  at least 200 positions, at least 95 %).
- `repeated_view`: the decision a repeated-view loop guard fired at; `candidates` are what looped.
  Passing: the pass candidate's advantage is at least that of every looped one (at least 90 %).

All candidates of a frame share the value, so they are ranked by the advantage logit alone. A row is
scored only if it names a frame of a kept history outside the training split, its cursor and menu
size match, and the frame has a menu; every other row is counted under its reason, never guessed.
"""
import json
from pathlib import Path

import numpy as np
import torch

import model4 as M

from . import head as H
from .data import TRAIN
from .fit import unrolled

HARMFUL, REPEATED_VIEW = 'harmful_no_opponent_target', 'repeated_view'
MIN_POSITIONS = {HARMFUL: 200}
THRESHOLD = {HARMFUL: .95, REPEATED_VIEW: .90}


def read_rows(paths):
    """The rows of JSON-lines files; ValueError on a line that is not a position row."""
    rows = []
    for path in paths:
        for number, line in enumerate(Path(path).expanduser().read_text().splitlines(), 1):
            if not line.strip():
                continue
            row = json.loads(line)
            if row.get('kind') not in (HARMFUL, REPEATED_VIEW) or 'game' not in row or 'seat' not in row:
                raise ValueError(f'{path}:{number}: not an enc11-sanity position row')
            rows.append(row)
    return rows


def _same_source(entry, row):
    """Whether a marker's source (shard, offset, len) is the row's, where both name one."""
    if not entry or not row.get('shard') or entry.get('source_shard') is None:
        return True
    return (Path(entry['source_shard']).name == Path(str(row['shard'])).name
            and entry.get('source_offset', row.get('offset')) == row.get('offset')
            and entry.get('source_len', row.get('len')) == row.get('len'))


def locate(mixture, rows):
    """`(targets, skipped)`: `targets` maps `(global segment, step)` to the rows there; `skipped` counts
    the rows that name no usable frame, by reason."""
    from .markers import markers
    skipped, targets, wanted = {}, {}, {}
    for number, part in enumerate(mixture.parts):
        marks = markers(part.dataset)
        index = part.dataset.store.index
        offset = mixture.offsets[number]
        for history, game, seat, split in zip(part.histories, part.games, part.seats, part.splits):
            wanted.setdefault((game, seat), []).append((number, history, split, offset, marks.get(game), index))
    for row in rows:
        reason = None
        for number, history, split, offset, entry, index in wanted.get((int(row['game']), int(row['seat'])), []):
            if not _same_source(entry, row):
                continue
            reason = 'training_split' if split == TRAIN else None
            if reason:
                continue
            found = None
            for segment in history:
                rows_here = mixture.parts[number].dataset.segments[segment]
                cursors = np.asarray(index['cursor'])[np.asarray(rows_here, dtype=np.int64)]
                at = np.flatnonzero(cursors == int(row['step_cursor']))
                if len(at):
                    found = (offset + segment, int(at[0]))
                    break
            if found is None:
                reason = 'cursor_not_in_history'
                continue
            targets.setdefault(found, []).append(row)
            reason = None
            break
        else:
            reason = reason or 'game_not_in_data'
        if reason:
            skipped[reason] = skipped.get(reason, 0) + 1
    return targets, skipped


def score(net, heads, mixture, rows, device, lanes):
    """The gate-3d report over `rows` for the critic `net` with its advantage `heads.adv`."""
    if heads.adv is None:
        raise ValueError('Gate 3d reads the advantage head: train without --no-advantage-head')
    targets, skipped = locate(mixture, rows)
    wanted = {segment for segment, _ in targets}
    histories = [history for number in range(len(mixture.parts)) for history in mixture.histories(number)
                 if wanted & set(history)]
    prefixes = mixture.prefixes()
    results = {HARMFUL: [], REPEATED_VIEW: []}

    def force(indices, batch):
        mask = torch.zeros(batch['step_valid'].shape, dtype=torch.bool)
        for lane, index in enumerate(indices):
            for (segment, step) in targets:
                if segment == index:
                    mask[lane, step] = True
        return mask

    net.eval()
    with torch.no_grad():
        for indices, batch, outputs in unrolled(net, mixture, histories, prefixes, device, lanes, heads.adv, force):
            menu_all = batch['cand_mask']
            for lane, index in enumerate(indices):
                for (segment, step), here in targets.items():
                    advantage = outputs.advantage[step]
                    if segment != index or advantage is None:
                        continue
                    c_len = advantage.shape[1]
                    menu = menu_all[lane, step, :c_len].bool()
                    logits = advantage[lane].float().cpu().masked_fill(~menu.cpu(), -1e9)
                    for row in here:
                        results[row['kind']].append(grade(row, logits, int(menu.sum()), skipped))
    report = {}
    for kind, graded in results.items():
        done = [g for g in graded if g is not None]
        passed = sum(done)
        floor = MIN_POSITIONS.get(kind, 0)
        share = passed / len(done) if done else None
        report[kind] = dict(scored=len(done), passing=passed, share=share, threshold=THRESHOLD[kind],
                            min_positions=floor, enough_positions=len(done) >= floor,
                            passed=bool(done) and share >= THRESHOLD[kind] and len(done) >= floor)
    report['rows'] = len(rows)
    report['skipped'] = skipped
    report['passed'] = all(report[kind]['passed'] for kind in results if report[kind]['scored'] or kind in MIN_POSITIONS)
    return report


def grade(row, logits, menu_size, skipped):
    """True/False for one row at a frame with advantage logits `[C]` (menu-masked), None if skipped."""
    def skip(reason):
        skipped[reason] = skipped.get(reason, 0) + 1
    if menu_size != int(row['n_candidates']):
        return skip('menu_size_differs')
    candidates = [int(c) for c in row['candidates'] if 0 <= int(c) < len(logits)]
    if not candidates:
        return skip('no_candidates')
    if row['kind'] == HARMFUL:
        return bool(int(torch.argmax(logits)) not in candidates)
    pass_index = row.get('pass_index')
    if pass_index is None or not 0 <= int(pass_index) < len(logits):
        return skip('no_pass_candidate')
    return bool(float(logits[int(pass_index)]) >= float(max(logits[c] for c in candidates)))
