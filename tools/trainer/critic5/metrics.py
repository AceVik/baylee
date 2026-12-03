"""How well a critic reads who wins, and Fable plan 3's step A thresholds.

Every figure is over valid frames, each frame alike, with the head's own value `V` (no intercept)
against the outcome `y` of the frame's seat:

- `value_loss`: PPO's value term, `.5 * mean((V - y)^2)`; `brier`: `mean((V - y)^2)`.
- `explained_variance`: `1 - Var(y - V) / Var(y)`, population variances; None where `y` is constant.
- `explained_variance_last_third`: the same over frames in the last third of their history: frame
  `t` (from 0) of a history of `L` frames when `3 t >= 2 L`.
- `explained_variance_certified_decisions`: over the decisions whose advantages PPO trains on.
- `calibration_error_10_bins`: `sum_b n_b / N * |mean_b(V) - mean_b(y)|` over ten equal bins of `V`.
"""
import numpy as np

STEP_A = dict(explained_variance=.30, explained_variance_last_third=.50, brier=.175,
              calibration_error_10_bins=.03, deck_explained_variance_below_game=.05, fit_gap_relative=.02)


def explained_variance(value, outcome):
    variance = float(outcome.var()) if len(outcome) else 0.
    return None if variance <= 0 else 1 - float((outcome - value).var()) / variance


def calibration_error(value, outcome, bins=10):
    which = np.clip((value * bins).astype(np.int64), 0, bins - 1)
    gap = np.bincount(which, value, bins) - np.bincount(which, outcome, bins)
    return float(np.abs(gap).sum() / len(value))


def summary(frames):
    """The figures above for one set of `fit.collect` frames; None for no frames."""
    if frames is None or not len(frames['value']):
        return None
    value, outcome = frames['value'].astype(np.float64), frames['outcome'].astype(np.float64)
    late = frames['position'] * 3 >= frames['length'] * 2
    certified = frames['certified'].astype(bool)
    squared = (value - outcome) ** 2
    return dict(frames=len(value), last_third_frames=int(late.sum()), certified_decisions=int(certified.sum()),
                value_loss=.5 * float(squared.mean()), brier=float(squared.mean()),
                explained_variance=explained_variance(value, outcome),
                explained_variance_last_third=explained_variance(value[late], outcome[late]),
                explained_variance_certified_decisions=explained_variance(value[certified], outcome[certified]),
                calibration_error_10_bins=calibration_error(value, outcome),
                outcome_mean=float(outcome.mean()), value_mean=float(value.mean()))


def relative_gap(fit, hold_out):
    """How far the hold-out's value loss lies from the fit's, relative to the fit's."""
    if not fit or not hold_out or not fit['value_loss']:
        return None
    return (hold_out['value_loss'] - fit['value_loss']) / fit['value_loss']


def step_a(game, deck, fit):
    """Each threshold on the newest collection: the game hold-out's figures, the deck hold-out's
    explained variance against the game hold-out's, and the fit's loss against the game hold-out's.
    `passed` is None where a figure cannot be read."""
    game, deck = game or {}, deck or {}
    ev_game, ev_deck = game.get('explained_variance'), deck.get('explained_variance')
    readings = dict(
        explained_variance=(game.get('explained_variance'), lambda v: v >= STEP_A['explained_variance']),
        explained_variance_last_third=(game.get('explained_variance_last_third'),
                                       lambda v: v >= STEP_A['explained_variance_last_third']),
        brier=(game.get('brier'), lambda v: v <= STEP_A['brier']),
        calibration_error_10_bins=(game.get('calibration_error_10_bins'),
                                   lambda v: v <= STEP_A['calibration_error_10_bins']),
        deck_explained_variance_below_game=(None if ev_game is None or ev_deck is None else ev_game - ev_deck,
                                            lambda v: v <= STEP_A['deck_explained_variance_below_game']),
        fit_gap_relative=(relative_gap(fit, game or None), lambda v: abs(v) <= STEP_A['fit_gap_relative']))
    checks = {name: dict(value=value, threshold=STEP_A[name], passed=None if value is None else bool(ok(value)))
              for name, (value, ok) in readings.items()}
    return dict(checks=checks, all_passed=all(check['passed'] is True for check in checks.values()))
