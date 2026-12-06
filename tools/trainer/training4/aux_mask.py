"""Auxiliary targets of cut records (`ready/game-*.json` `value_prefix`).

`convert4 --value-only --value-prefix-on-divergence` cuts a record at the input where the replay no
longer matches this engine. Everything before the cut is exact, so its frames keep their outcome,
value and policy targets; but the auxiliary targets that read the final state (life totals, turns
left) are not those of the game. The dataset hands the loss an `aux_valid` flag per frame, false on a
cut game's frames, which `loss_v5` and `device_loss` multiply into the auxiliary error.
"""
import numpy as np


def mark_cut_records(dataset):
    """Set `dataset.aux_cut_rows` (bool per store row) from its markers; returns the cut games' count
    (0: nothing is set)."""
    if getattr(dataset, 'meta', None) is None or getattr(dataset, 'data_dir', None) is None:
        return 0
    from critic5.markers import cut_games
    cuts = set(cut_games(dataset))
    if not cuts:
        return 0
    dataset.aux_cut_rows = np.isin(np.asarray(dataset.store.index['game']), np.fromiter(cuts, dtype=np.int64))
    return len(cuts)
