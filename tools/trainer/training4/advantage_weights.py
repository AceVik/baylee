"""Advantage-weighted BC (`train5 --bc-advantage-weights`): each played-move target weighted by what the critic
of the other fold thinks the move adds.

The files are `train_critic5 --rate-out` / `--rate-only` outputs (`critic5.rates`). A frame's advantage
is `A = Q(s, a) - V(s)`, the played move's win probability less the position's, both from the critic that
never trained on that frame's deal. Its weight:

- `exp` mode (default): `w = clip(exp(A / beta), 0, clip)`, beta 0.03 in win probability, clip 5;
- threshold mode (`--bc-advantage-threshold X`, the fallback): `w = 1` where `A > X`, else 0.

Weight 0 for every forced decision and for every decision of a seat whose pilot class is `house`, in
any mode. Decisions the move head does not cover (attackers' subsets, blockers' assignments, a single
choice whose side value was undefined) are neither judged nor forced: they keep `other_weight` (1.0 by
default) so that combat is not trained any differently than before. Frames that are not decisions keep
their weight. Anything that cannot be joined (a decision with no rating) refuses the run: no frame
silently defaults to weight 1.

The weighting must keep the effective sample size `(sum w)^2 / (N sum w^2)` of the judged decisions above
`min_ess` (30 %), else the run is refused. `probe` reports, per source and per pilot class, the weight
distribution and the share of judged decisions with `|A| > beta` (Fable plan 6, section 4, "Vorprobe") and
changes nothing.
"""
import hashlib
import json
from pathlib import Path

import numpy as np

KIND = 'critic5_rates_v1'
DEFAULTS = dict(beta=.03, clip=5., threshold=None, min_ess=.30, other_weight=1., with_offsets=False)
SHARE_FLOOR = .10        # a source below this share of |A| > beta is unfiltered BC (plan 6, section 4)
HOUSE = 'house'
QUANTILES = (0, 5, 25, 50, 75, 95, 100)


def frame_key(game, seat, cursor):
    """One sortable integer per frame: game (29 bits), seat (3), cursor (24); a source number goes above them."""
    return (np.asarray(game, dtype=np.uint64) << np.uint64(27)) | (np.asarray(seat, dtype=np.uint64) << np.uint64(24)) \
        | np.asarray(cursor, dtype=np.uint64)


class Rates:
    """Rate files read together: their frames keyed by `(source fingerprint, game, seat, cursor)`,
    refused where two files rate the same frame."""

    def __init__(self, paths):
        paths = [Path(path).expanduser() for path in paths]
        if not paths:
            raise ValueError('No rate file')
        self.paths = paths
        self.digest = hashlib.sha256()
        self.classes, self.sources, columns = [], [], {}
        for path in paths:
            self.digest.update(path.read_bytes())
            with np.load(path, allow_pickle=False) as file:
                meta = json.loads(str(file['meta']))
                if meta.get('kind') != KIND:
                    raise ValueError(f'{path} is no {KIND} file')
                arrays = {name: file[name] for name in file.files if name != 'meta'}
            for name in meta['classes']:
                if name not in self.classes:
                    self.classes.append(name)
            numbers = np.array([self.classes.index(name) for name in meta['classes']])
            sources = np.array([self._source(entry) for entry in meta['sources']])
            arrays['source'] = sources[arrays['source']]
            arrays['own'] = numbers[arrays['own']]
            for name, value in arrays.items():
                columns.setdefault(name, []).append(value)
            columns.setdefault('critic_name', []).append(meta['critic_sha256'])
        self.table = {name: np.concatenate(value) for name, value in columns.items() if name != 'critic_name'}
        self.critics = columns['critic_name']
        keys = self.table['source'].astype(np.uint64) << np.uint64(56) | frame_key(
            self.table['game'], self.table['seat'], self.table['cursor'])
        order = np.argsort(keys, kind='stable')
        if (np.diff(keys[order]) == 0).any():
            raise ValueError('Rate files overlap: a frame is rated twice (give each fold\'s file once)')
        self.table = {name: value[order] for name, value in self.table.items()}
        self.keys = keys[order]

    def _source(self, entry):
        key = (entry['fingerprint'], entry['path'])
        if key not in self.sources:
            self.sources.append(key)
        return self.sources.index(key)

    def __len__(self):
        return len(self.keys)


def weights(rates, beta=DEFAULTS['beta'], clip=DEFAULTS['clip'], threshold=None,
            other_weight=DEFAULTS['other_weight'], with_offsets=False):
    """`(w, judged)` per rated frame: its weight and whether the move head judged it (a covered decision
    of a seat that is not the house's)."""
    table = rates.table
    house = np.array([name == HOUSE for name in rates.classes])[table['own']] if len(rates.classes) else \
        np.zeros(len(rates), dtype=bool)
    decision, covered, forced = (table[name].astype(bool) for name in ('decision', 'covered', 'forced'))
    advantage = (table['q_offset'] - table['v_offset']) if with_offsets else table['advantage']
    judged = decision & covered & ~house
    with np.errstate(over='ignore', invalid='ignore'):
        score = np.where(judged, advantage, 0.)
        w = (score > threshold).astype(np.float64) if threshold is not None else np.clip(np.exp(score / beta), 0., clip)
    out = np.ones(len(rates), dtype=np.float64)
    out[decision] = other_weight
    out[judged] = w[judged]
    out[decision & (forced | house)] = 0.
    return out.astype(np.float32), judged


def effective_fraction(w):
    """`(sum w)^2 / (N sum w^2)`: the share of N frames the weights are worth; 0 without frames or mass."""
    w = np.asarray(w, dtype=np.float64)
    squares = float((w * w).sum())
    return 0. if not len(w) or not squares else float(w.sum() ** 2 / (len(w) * squares))


def describe(w, advantage, beta, clip):
    if not len(w):
        return dict(judged=0)
    return dict(judged=int(len(w)), mean=float(w.mean()), quantiles=dict(zip(map(str, QUANTILES), np.percentile(
        w, QUANTILES).tolist())), share_at_clip=float((w >= clip).mean()), share_zero=float((w == 0).mean()),
        share_abs_advantage_above_beta=float((np.abs(advantage) > beta).mean()),
        advantage_mean=float(advantage.mean()), effective_sample_fraction=effective_fraction(w))


def probe(rates, beta=DEFAULTS['beta'], clip=DEFAULTS['clip'], threshold=None, with_offsets=False,
          min_ess=DEFAULTS['min_ess']):
    """The pre-probe: per source and per pilot class, the weight distribution over judged decisions and
    the share with `|A| > beta`; a source under 10 % is flagged as unfiltered BC. Reads nothing else."""
    w, judged = weights(rates, beta, clip, threshold, with_offsets=with_offsets)
    table = rates.table
    advantage = (table['q_offset'] - table['v_offset']) if with_offsets else table['advantage']
    report = dict(beta=beta, clip=clip, threshold=threshold, mode='threshold' if threshold is not None else 'exp',
                  rate_files=[str(path) for path in rates.paths], critics=rates.critics, sources={})
    for number, (fingerprint, path) in enumerate(rates.sources):
        here = judged & (table['source'] == number)
        entry = describe(w[here], advantage[here], beta, clip)
        entry.update(path=path, fingerprint=fingerprint, by_pilot_class={})
        for index, name in enumerate(rates.classes):
            own = here & (table['own'] == index)
            if own.any():
                entry['by_pilot_class'][name] = describe(w[own], advantage[own], beta, clip)
        if entry['judged']:
            entry['filters'] = entry['share_abs_advantage_above_beta'] >= SHARE_FLOOR
            entry['effective_sample_ok'] = entry['effective_sample_fraction'] >= min_ess
        report['sources'][path] = entry
    return report


def probe_text(report):
    lines = [f'advantage weights ({report["mode"]}, beta {report["beta"]}, clip {report["clip"]})']
    for path, entry in report['sources'].items():
        if not entry['judged']:
            lines.append(f'{path}: no judged decisions')
            continue
        lines.append(f'{path}: {entry["judged"]} judged decisions, |A| > beta in '
                     f'{entry["share_abs_advantage_above_beta"]:.1%}, mean weight {entry["mean"]:.3f}, effective '
                     f'sample {entry["effective_sample_fraction"]:.1%}, '
                     + ('filters' if entry['filters'] else 'UNFILTERED BC (under 10 %)'))
    return '\n'.join(lines)


class AdvantageWeights:
    """Per-row weights of one BC dataset, from rate files."""

    def __init__(self, paths, beta=DEFAULTS['beta'], clip=DEFAULTS['clip'], threshold=None,
                 min_ess=DEFAULTS['min_ess'], other_weight=DEFAULTS['other_weight'], with_offsets=False,
                 any_dataset=False):
        if not beta > 0 or not clip > 0 or other_weight < 0 or not 0 <= min_ess <= 1:
            raise ValueError('Invalid advantage-weight settings')
        self.rates = Rates(paths)
        self.settings = dict(beta=beta, clip=clip, threshold=threshold, min_ess=min_ess, other_weight=other_weight,
                             with_offsets=with_offsets, any_dataset=any_dataset)
        self.w, self.judged = weights(self.rates, beta, clip, threshold, other_weight, with_offsets)
        self.report = None

    def contract(self):
        """What a resumed run must repeat."""
        return dict(kind='bc_advantage_weights_v1', rates_sha256=self.rates.digest.hexdigest(), **self.settings)

    def row_weights(self, dataset):
        """`[len(store.index)]` float32: the weight of every row of `dataset`, 1 where it is no decision.
        Refuses a decision without a rating and (unless `any_dataset`) a dataset the files did not rate."""
        index, table = dataset.store.index, self.rates.table
        fingerprints = [fingerprint for fingerprint, _ in self.rates.sources]
        if not self.settings['any_dataset'] and dataset.fingerprint not in fingerprints:
            raise ValueError(f'The rate files rated {fingerprints}, not this dataset ({dataset.fingerprint}); rate it '
                             f'(`train_critic5 --rate-data`) or pass --bc-advantage-any-dataset if its game, seat and '
                             f'cursor ids are the same')
        wanted = np.array([number for number, (fingerprint, _) in enumerate(self.rates.sources)
                           if self.settings['any_dataset'] or fingerprint == dataset.fingerprint], dtype=np.uint64)
        decision = (np.asarray(index['flags']) & 1) != 0
        out = np.ones(len(index), dtype=np.float32)
        found = np.zeros(len(index), dtype=bool)
        keys = frame_key(index['game'], index['seat'], index['cursor'])
        for number in wanted:
            probe_keys = (number << np.uint64(56)) | keys
            at = np.minimum(np.searchsorted(self.rates.keys, probe_keys), len(self.rates.keys) - 1)
            hit = self.rates.keys[at] == probe_keys
            out[hit & ~found] = self.w[at][hit & ~found]
            found |= hit
        # Only the rows a trajectory of this dataset reads: the index may hold others (shard limits,
        # dropped trajectories) that no batch ever sees.
        used = np.zeros(len(index), dtype=bool)
        for segment in dataset.segments:
            used[np.asarray(segment, dtype=np.int64)] = True
        missing = decision & used & ~found
        if missing.any():
            raise ValueError(f'{int(missing.sum())} of {int((decision & used).sum())} decisions have no rating in the '
                             f'rate files (no frame defaults to weight 1): rate the other fold too, or drop those games')
        out[~decision & ~found] = 1.
        return out

    def check_effective_sample(self, dataset, row_weights):
        """Report the weights over this dataset's judged decisions and refuse an effective sample under
        `min_ess`. Returns the report (per pilot class and overall)."""
        index = dataset.store.index
        rows = np.unique(np.concatenate([np.asarray(segment) for segment in dataset.segments]))
        keys = frame_key(index['game'][rows], index['seat'][rows], index['cursor'][rows])
        judged = np.zeros(len(rows), dtype=bool)
        advantage = np.zeros(len(rows), dtype=np.float64)
        table = self.rates.table
        which = self.rates.sources
        for number, (fingerprint, _) in enumerate(which):
            if not self.settings['any_dataset'] and fingerprint != dataset.fingerprint:
                continue
            probe_keys = (np.uint64(number) << np.uint64(56)) | keys
            at = np.minimum(np.searchsorted(self.rates.keys, probe_keys), len(self.rates.keys) - 1)
            hit = (self.rates.keys[at] == probe_keys) & self.judged[at]
            judged |= hit
            advantage[hit] = (table['q_offset'][at][hit] - table['v_offset'][at][hit]) if self.settings[
                'with_offsets'] else table['advantage'][at][hit]
        w = row_weights[rows][judged]
        decisions = int(((np.asarray(index['flags'])[rows] & 1) != 0).sum())
        report = dict(decisions=decisions, judged=int(judged.sum()),
                      overall=describe(w, advantage[judged], self.settings['beta'], self.settings['clip']),
                      effective_sample_fraction_of_judged=effective_fraction(w),
                      effective_sample_fraction_of_decisions=0. if not decisions else float(
                          w.sum() ** 2 / max(float((w * w).sum()), 1e-30) / decisions),
                      zero_weight_decisions=int((((np.asarray(index['flags'])[rows] & 1) != 0)
                                                 & (row_weights[rows] == 0)).sum()),
                      by_pilot_class={})
        for number, name in enumerate(self.rates.classes):
            by_class = np.zeros(len(rows), dtype=bool)
            for source_number, (fingerprint, _) in enumerate(which):
                if not self.settings['any_dataset'] and fingerprint != dataset.fingerprint:
                    continue
                probe_keys = (np.uint64(source_number) << np.uint64(56)) | keys
                at = np.minimum(np.searchsorted(self.rates.keys, probe_keys), len(self.rates.keys) - 1)
                by_class |= (self.rates.keys[at] == probe_keys) & self.judged[at] & (table['own'][at] == number)
            if by_class.any():
                report['by_pilot_class'][name] = describe(row_weights[rows][by_class], advantage[by_class],
                                                          self.settings['beta'], self.settings['clip'])
        if report['judged'] and report['effective_sample_fraction_of_judged'] < self.settings['min_ess']:
            raise ValueError(f'The advantage weights leave an effective sample of '
                             f'{report["effective_sample_fraction_of_judged"]:.1%} of the judged decisions '
                             f'(minimum {self.settings["min_ess"]:.0%}): raise --bc-advantage-beta')
        self.report = report
        return report

    def apply(self, dataset):
        """Weight `dataset`'s frames in `__getitem__` (`dataset.advantage_row_weights`); returns the report."""
        row_weights = self.row_weights(dataset)
        report = self.check_effective_sample(dataset, row_weights)
        dataset.advantage_row_weights = row_weights
        return report
