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


# --- Fable plan 6: the decision-frame gates, calibration cells, prior, drift and teacher ranks -----------
#
# Frames are `fit.collect` frames with `group` (a whole game's id, the bootstrap's unit), `history`
# (its history's), `format` (the source run's recorded format string, never guessed), `kind`
# (`decision` or `passive`), `own` and `seats`; with a move head also `rank` and `cands`.

DECISION_GATES = dict(explained_variance_certified_decisions=.25, brier_gain_over_reference=.10,
                      ece_cell=.05, brier_gain_over_prior=.15, drift_per_frame=.002,
                      teacher_top1=.55, teacher_top2=.80)
MIN_CELL_FRAMES = 5000
PHASES = ('first_third', 'middle_third', 'last_third')


def phase_of(frames):
    """Each frame's third of its history: 0, 1 or 2."""
    return np.minimum(frames['position'] * 3 // np.maximum(frames['length'], 1), 2)


def bootstrap(numerator, denominator, groups, draws=400, seed=0, level=.95):
    """`(estimate, low, high)` of `sum(numerator) / sum(denominator)` with the games `groups` resampled
    whole (the interval is the percentile one). Frames of one game are never split."""
    codes, inverse = np.unique(groups, return_inverse=True)
    top = np.bincount(inverse, numerator, len(codes))
    bottom = np.bincount(inverse, denominator, len(codes))
    estimate = float(top.sum() / bottom.sum()) if bottom.sum() else None
    if estimate is None or len(codes) < 2:
        return estimate, None, None
    counts = np.random.default_rng(seed).multinomial(len(codes), np.full(len(codes), 1 / len(codes)), draws)
    with np.errstate(divide='ignore', invalid='ignore'):
        values = (counts @ top) / (counts @ bottom)
    values = values[np.isfinite(values)]
    if not len(values):
        return estimate, None, None
    low, high = np.quantile(values, [(1 - level) / 2, 1 - (1 - level) / 2])
    return estimate, float(low), float(high)


def gain(frames, mask, baseline, draws=400, seed=0):
    """How much better (relative) the head's Brier is than `baseline`'s on `mask`'s frames, with the
    bootstrap interval over whole games: `1 - sum (V - y)^2 / sum (b - y)^2`."""
    if not mask.any():
        return dict(frames=0, estimate=None, low=None, high=None)
    outcome = frames['outcome'][mask].astype(np.float64)
    mine = (frames['value'][mask].astype(np.float64) - outcome) ** 2
    theirs = (np.asarray(baseline)[mask].astype(np.float64) - outcome) ** 2
    ratio, low, high = bootstrap(mine, theirs, frames['group'][mask], draws, seed)
    flip = lambda value: None if value is None else 1 - value
    # A larger ratio is a smaller gain: the interval flips.
    return dict(frames=int(mask.sum()), estimate=flip(ratio), low=flip(high), high=flip(low),
                brier=float(mine.mean()), baseline_brier=float(theirs.mean()))


def decision_gates(frames, reference=None, draws=400):
    """Gate 1's new decision-frame thresholds: explained variance at certified decisions of at least
    .25, and Brier there at least 10 % better than `reference` (per-frame values of a given value
    head, e.g. the init net's own) with the interval above zero. `passed` is None where a figure cannot
    be read."""
    certified = frames['certified'].astype(bool)
    ev = explained_variance(frames['value'][certified].astype(np.float64),
                            frames['outcome'][certified].astype(np.float64))
    checks = dict(explained_variance_certified_decisions=dict(
        value=ev, threshold=DECISION_GATES['explained_variance_certified_decisions'],
        passed=None if ev is None else bool(ev >= DECISION_GATES['explained_variance_certified_decisions'])))
    if reference is None:
        checks['brier_gain_over_reference'] = dict(value=None, threshold=DECISION_GATES['brier_gain_over_reference'],
                                                   passed=None)
    else:
        result = gain(frames, certified, reference, draws)
        ok = None if result['estimate'] is None or result['low'] is None else bool(
            result['estimate'] >= DECISION_GATES['brier_gain_over_reference'] and result['low'] > 0)
        checks['brier_gain_over_reference'] = dict(value=result['estimate'], interval=[result['low'], result['high']],
                                                   threshold=DECISION_GATES['brier_gain_over_reference'],
                                                   passed=ok, frames=result['frames'])
    return dict(checks=checks, all_passed=_all(check['passed'] for check in checks.values()))


def _all(verdicts):
    """True if every verdict is True, False if one is False, None otherwise (an unread figure is no pass)."""
    verdicts = list(verdicts)
    if any(verdict is False for verdict in verdicts):
        return False
    return True if verdicts and all(verdict is True for verdict in verdicts) else None


def calibration_cells(frames, min_frames=MIN_CELL_FRAMES):
    """ECE (10 bins) per format x phase (thirds) x decision/passive cell. A cell under `min_frames`
    is listed with `passed` None; the verdict is True only if at least one cell is read and none
    exceeds .05."""
    phase = phase_of(frames)
    kind = frames['kind']
    cells, verdicts = {}, []
    for name in sorted(set(frames['format'])):
        in_format = frames['format'] == name
        for number in range(3):
            for label in ('decision', 'passive'):
                mask = in_format & (phase == number) & (kind == label)
                count = int(mask.sum())
                if not count:
                    continue
                ece = calibration_error(frames['value'][mask].astype(np.float64),
                                        frames['outcome'][mask].astype(np.float64))
                passed = None if count < min_frames else bool(ece <= DECISION_GATES['ece_cell'])
                cells[f'{name}|{PHASES[number]}|{label}'] = dict(frames=count, ece=ece, passed=passed)
                verdicts.append(passed)
    read = [verdict for verdict in verdicts if verdict is not None]
    return dict(cells=cells, threshold=DECISION_GATES['ece_cell'], min_frames=min_frames,
                cells_read=len(read), passed=_all(read))


def prior_keys(frames):
    return list(zip(frames['format'].tolist(), frames['seats'].astype(int).tolist(),
                    frames['own'].astype(int).tolist()))


def fit_prior(frames):
    """The prior to beat: the mean outcome per (format, seat count, own pilot class) of `frames`
    (the training histories), and the overall mean for the rest."""
    total, count = {}, {}
    for key, outcome in zip(prior_keys(frames), frames['outcome'].tolist()):
        total[key] = total.get(key, 0.) + outcome
        count[key] = count.get(key, 0) + 1
    return dict(table={key: total[key] / count[key] for key in total}, fallback=float(frames['outcome'].mean()))


def prior_values(prior, frames):
    return np.array([prior['table'].get(key, prior['fallback']) for key in prior_keys(frames)])


def prior_gate(frames, prior, draws=400):
    """Gate 1: Brier at least 15 % better than the prior from format, seat count and pilot class."""
    result = gain(frames, np.ones(len(frames['value']), dtype=bool), prior_values(prior, frames), draws)
    ok = None if result['estimate'] is None else bool(result['estimate'] >= DECISION_GATES['brier_gain_over_prior'])
    return dict(value=result['estimate'], interval=[result['low'], result['high']],
                threshold=DECISION_GATES['brier_gain_over_prior'], passed=ok, frames=result['frames'])


def drift(frames, min_frames=MIN_CELL_FRAMES):
    """Gate 2: the mean of `V(t+1) - V(t)` over consecutive frames of one history, by format and phase
    (the earlier frame's third); every cell with at least `min_frames` steps must lie within .002 of
    zero. `passed` is None where no cell is that large."""
    order = np.lexsort((frames['position'], frames['history']))
    history, position, value = frames['history'][order], frames['position'][order], frames['value'][order].astype(np.float64)
    step = (history[1:] == history[:-1]) & (position[1:] == position[:-1] + 1)
    change = (value[1:] - value[:-1])[step]
    kept = order[:-1][step]
    phase, name = phase_of(frames)[kept], frames['format'][kept]
    cells = {}
    for label in sorted(set(name)):
        for number in range(3):
            mask = (name == label) & (phase == number)
            if mask.any():
                cells[f'{label}|{PHASES[number]}'] = dict(steps=int(mask.sum()), mean=float(change[mask].mean()))
    read = {key: cell for key, cell in cells.items() if cell['steps'] >= min_frames}
    worst = max((abs(cell['mean']) for cell in read.values()), default=None)
    return dict(cells=cells, min_frames=min_frames, threshold=DECISION_GATES['drift_per_frame'],
                max_abs_mean_step=worst,
                passed=None if worst is None else bool(worst <= DECISION_GATES['drift_per_frame']))


def teacher_ranks(frames, classes, min_candidates=3):
    """Where the move head puts the played move, at covered decisions with at least `min_candidates`
    candidates, per pilot class (`classes` names each class index): the shares at rank 0 (top-1) and
    within the first two."""
    covered = (frames['rank'] >= 0) & (frames['cands'] >= min_candidates)
    ranks = {}
    for index, name in enumerate(classes):
        mask = covered & (frames['own'].astype(int) == index)
        if mask.any():
            rank = frames['rank'][mask]
            ranks[name] = dict(decisions=int(mask.sum()), top1=float((rank < 1).mean()), top2=float((rank < 2).mean()))
    return ranks


def teacher_gate(ranks, name):
    """Gate 3b for pilot class `name` (provisional thresholds: Fable plan 6 fixes them after the
    first run)."""
    entry = ranks.get(name)
    if entry is None:
        return dict(pilot_class=name, passed=None, provisional=True)
    ok = bool(entry['top1'] >= DECISION_GATES['teacher_top1'] and entry['top2'] >= DECISION_GATES['teacher_top2'])
    return dict(pilot_class=name, provisional=True, passed=ok, **entry,
                thresholds=dict(top1=DECISION_GATES['teacher_top1'], top2=DECISION_GATES['teacher_top2']))


def text_summary(report):
    """The report's verdicts as a few lines."""
    lines = []
    for name, gate in sorted(report.get('gates', {}).items()):
        if isinstance(gate, dict) and 'passed' in gate:
            lines.append(f'{name}: {gate["passed"]}')
    lines.append(f'gate 1 (calibration and separation): {report.get("gate1_passed")}')
    lines.append(f'gate 2 (drift, needed for lambda below 1): {report.get("gate2_passed")}')
    return '\n'.join(lines)


# Value calibration (`--measure-only`): Platt scaling of `V` per group, fitted on the training
# histories. The groups are what a deployed critic knows at the frame: the format, the seat count,
# whether the frame is a decision and its `stage`, the frame's place in its history in buckets
# (`STAGE_EDGES`). A history's third is not among them: it needs the game's length.
STAGE_EDGES = (25, 50, 100, 200, 400, 800)
CALIBRATION_LEVELS = (('format', 'seats', 'kind', 'stage'), ('format', 'seats', 'kind'), ('format', 'seats'),
                      ('format',), ())


def stage_of(position):
    """The bucket of `STAGE_EDGES` a frame's place in its history (from 0) falls in."""
    return np.searchsorted(np.asarray(STAGE_EDGES), np.asarray(position), side='right')


def logit(value):
    value = np.clip(np.asarray(value, dtype=np.float64), 1e-6, 1 - 1e-6)
    return np.log(value) - np.log1p(-value)


def fit_platt(value, outcome, iterations=50):
    """`(a, b)` of the logistic fit `y ~ sigmoid(a * logit(V) + b)` (Newton's method on the
    cross-entropy); `(1, 0)`, the identity, where the fit does not converge."""
    x, y = logit(value), np.clip(np.asarray(outcome, dtype=np.float64), 0., 1.)
    a, b = 1., 0.
    for _ in range(iterations):
        p = 1 / (1 + np.exp(-(a * x + b)))
        w = p * (1 - p)
        grad = np.array([((p - y) * x).sum(), (p - y).sum()])
        hess = np.array([[(w * x * x).sum(), (w * x).sum()], [(w * x).sum(), w.sum()]]) + 1e-9 * np.eye(2)
        step = np.linalg.solve(hess, grad)
        a, b = a - step[0], b - step[1]
        if not np.isfinite([a, b]).all():
            return 1., 0.
        if np.abs(step).max() < 1e-10:
            break
    return float(a), float(b)


def group_keys(frames, fields):
    """Each frame's group under `fields` as one string (`seats` as a whole number)."""
    keys = np.full(len(frames['value']), '', dtype=object)
    for number, field in enumerate(fields):
        if field == 'stage':
            text = stage_of(frames['position']).astype(str)
        else:
            column = np.asarray(frames[field])
            text = np.rint(column).astype(np.int64).astype(str) if field == 'seats' else column.astype(str)
        keys = keys + ('|' if number else '') + text.astype(object)
    return keys


def fit_calibration(frames, levels=CALIBRATION_LEVELS, min_frames=MIN_CELL_FRAMES):
    """Platt fits per group of `frames` (the training histories) at each level of `levels`, finest
    first: a group needs `min_frames` frames, the last level (no fields: all frames) always fits."""
    tables = []
    for fields in levels:
        keys, table = group_keys(frames, fields), {}
        for key in np.unique(keys):
            mask = keys == key
            if not fields or mask.sum() >= min_frames:
                table[str(key)] = fit_platt(frames['value'][mask], frames['outcome'][mask])
        tables.append(dict(fields=list(fields), table=table))
    return tables


def apply_calibration(tables, frames):
    """`V` calibrated by the finest fitted group each frame belongs to (see `fit_calibration`)."""
    x, out = logit(frames['value']), np.full(len(frames['value']), np.nan)
    for level in tables:
        keys = group_keys(frames, level['fields'])
        for key, (a, b) in level['table'].items():
            mask = np.isnan(out) & (keys == key)
            out[mask] = 1 / (1 + np.exp(-(a * x[mask] + b)))
    return out


# --- Kritiker 2: the K0/K1 reading -----------------------------------------------------------------------
#
# The calibration layer of K1 is Platt per format x seat count, fitted on the calibration split (never
# on the fit or the gate split); `k2_reading` reads the gate frames raw and through it, as K0 read
# terra11 (`k2/k0-terra11.json`): per format, the 18 cells of format x third x decision/passive, and
# the K1 thresholds of the Kritiker 2 plan (section 5, K1).

K2_LEVELS = (('format', 'seats'), ('format',), ())
K1 = dict(ece_per_format=.03, explained_variance=.30, explained_variance_decisions=.25, brier_gain=.10,
          cell_ece=.05, cell_ece_max=.10, cells_needed=15, cells_total=18, fit_gap_relative=.02,
          min_cell_frames=MIN_CELL_FRAMES)


def per_format(frames):
    """K0's per-format figures of `frames`: frames, ECE (10 bins), explained variance, Brier, the means
    of the value and the outcome, and the explained variance over the last third of the histories."""
    found = {}
    for name in sorted(set(frames['format'])):
        part = {key: value[frames['format'] == name] for key, value in frames.items()}
        figures = summary(part)
        found[name] = dict(frames=figures['frames'], ece=figures['calibration_error_10_bins'],
                           ev=figures['explained_variance'], brier=figures['brier'],
                           value_mean=figures['value_mean'], outcome_mean=figures['outcome_mean'],
                           ev_last_third=figures['explained_variance_last_third'])
    return found


def cells_of(frames, min_frames=MIN_CELL_FRAMES):
    """The ECE cells (`calibration_cells`) as K0 lists them: `{cell: dict(frames, ece)}` for the cells with
    frames, plus how many of those with at least `min_frames` frames are within the bound and the cell
    count that K1 divides by (`K1['cells_total']`)."""
    cells = calibration_cells(frames, min_frames)
    read = {name: cell for name, cell in cells['cells'].items() if cell['frames'] >= min_frames}
    ok = sum(cell['ece'] <= K1['cell_ece'] for cell in read.values())
    worst = max((cell['ece'] for cell in read.values()), default=None)
    return dict(cells={name: dict(frames=cell['frames'], ece=cell['ece']) for name, cell in cells['cells'].items()},
                cells_ok=int(ok), cells_read=len(read), worst_cell_ece=worst)


def k2_reading(raw, calibrated, fit, reference=None, draws=400, min_frames=MIN_CELL_FRAMES):
    """Gate frames `raw` and `calibrated` (same frames, calibrated values), the fit frames for the gap, and
    optionally the base policy's values `reference` on the gate frames. Returns K0's keys (`raw`,
    `platt`) and the K1 reading: each threshold with its value and verdict, and `passed` (None where a
    figure cannot be read)."""
    result = dict(raw=dict(per_format=per_format(raw)), platt=dict(per_format=per_format(calibrated),
                                                                    **cells_of(calibrated, min_frames)))
    result['raw'].update(cells_of(raw, min_frames))
    checks = {}
    formats = result['platt']['per_format']
    checks['ece_le_0_03_per_format'] = {name: dict(value=row['ece'], passed=bool(row['ece'] <= K1['ece_per_format']))
                                        for name, row in formats.items()}
    whole, decisions = summary(calibrated), calibrated['kind'] == 'decision'
    ev_all = whole['explained_variance']
    ev_decisions = explained_variance(calibrated['value'][decisions].astype(np.float64),
                                      calibrated['outcome'][decisions].astype(np.float64)) if decisions.any() else None
    checks['ev_ge_0_30'] = dict(value=ev_all, passed=None if ev_all is None else bool(ev_all >= K1['explained_variance']))
    checks['ev_decisions_ge_0_25'] = dict(value=ev_decisions, passed=None if ev_decisions is None else bool(
        ev_decisions >= K1['explained_variance_decisions']))
    cells = result['platt']
    checks['cells_ge_15_of_18'] = dict(value=cells['cells_ok'], of=K1['cells_total'],
                                       passed=bool(cells['cells_ok'] >= K1['cells_needed']))
    checks['no_cell_over_0_10'] = dict(value=cells['worst_cell_ece'], passed=None if cells['worst_cell_ece'] is None
                                       else bool(cells['worst_cell_ece'] <= K1['cell_ece_max']))
    gap = relative_gap(summary(fit), summary(calibrated)) if fit is not None else None
    checks['fit_gap_le_2_percent'] = dict(value=gap, passed=None if gap is None else bool(abs(gap) <= K1['fit_gap_relative']))
    if reference is not None:
        every = np.ones(len(calibrated['value']), dtype=bool)
        for label, mask in (('all', every), ('decisions', decisions)):
            result_gain = gain(calibrated, mask, reference, draws)
            ok = None if result_gain['estimate'] is None or result_gain['low'] is None else bool(
                result_gain['estimate'] >= K1['brier_gain'] and result_gain['low'] > 0)
            checks[f'brier_gain_over_base_{label}'] = dict(value=result_gain['estimate'],
                                                           interval=[result_gain['low'], result_gain['high']],
                                                           frames=result_gain['frames'], passed=ok)
    verdicts = [value['passed'] for key, value in checks.items() if key != 'ece_le_0_03_per_format']
    verdicts += [row['passed'] for row in checks['ece_le_0_03_per_format'].values()]
    result['k1_reading'] = dict(checks=checks, thresholds=K1, passed=_all(verdicts))
    return result
