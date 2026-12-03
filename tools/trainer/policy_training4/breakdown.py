"""Advantage breakdown (`--advantage-breakdown`): which recorded choices the PPO step pushes up.

Per prompt kind and chosen action variant, from the probability audit's own pass
(`prepare_policy_targets(breakdown=...)`): the certified decisions, the sum and mean of their
advantage before normalization, the sum after it (what the surrogate multiplies into the
chosen action's log-probability), and the chosen action's replayed probability; beside them
the net's uncertified decisions of the group, with the same outcome-minus-value advantage
that no gradient sees. At Priority the groups split by whether the menu offered a mana
ability: the mana alias leaves such menus uncertified, so the Priority gradient could come
only from menus where passing is often right.

The variant is the chosen candidate's action column. At Priority the columns are encoder 4's
(`baylee-train` `features4::candidates`, kept by encoders 7 and 10): 0 PassPriority,
1 CancelCast, 2 PlayLand, 3 CastSpell (column 18 is 1 for Suspend, .5 for Foretell),
4 ActivateAbility, 5 ActivateManaAbility, 8 TakeGrantedAction. Elsewhere a single choice is
named by its first set column among 0..15, whose meaning depends on the kind; subset, pair
and scalar answers by their head. The kind is the frame header's pending kind.

It only reads: no target, cache entry or contract changes.
"""
import numpy as np

from training4.diagnostics.data import PENDING_NAMES

PRIORITY = 0
PRIORITY_COLUMNS = {0: 'PassPriority', 1: 'CancelCast', 2: 'PlayLand', 3: 'CastSpell', 4: 'ActivateAbility',
                    5: 'ActivateManaAbility', 8: 'TakeGrantedAction'}
CAST, MANA, ALTERNATIVE = 3, 5, 18
ALTERNATIVES = {1.: 'Suspend', .5: 'Foretell'}
HEADS = ('single', 'subset', 'pair', 'scalar')
NET = 0


def kind_name(kind):
    return PENDING_NAMES[kind] if kind < len(PENDING_NAMES) else f'kind{kind}'


def chosen_variant(kind, head, chosen):
    """The answer's variant from the chosen candidate's features `chosen` (a numpy row)."""
    if head != 0:
        return HEADS[head] if 0 <= head < len(HEADS) else f'head{head}'
    if kind == PRIORITY:
        column = next((column for column in PRIORITY_COLUMNS if chosen[column] > .5), None)
        if column is None:
            return 'unmarked'
        if column == CAST:
            return ALTERNATIVES.get(float(chosen[ALTERNATIVE]), 'CastSpell')
        return PRIORITY_COLUMNS[column]
    hot = np.flatnonzero(chosen[:16] > .5)
    return f'column{int(hot[0])}' if len(hot) else 'unmarked'


class AdvantageBreakdown:
    """Collects one audit pass's decisions; `report` names the groups."""

    def __init__(self, dataset):
        self.dataset = dataset
        self.groups = {}

    def observe(self, ids, host, certified, logprob, advantage):
        """One collated batch: `certified` the audited actor mask, `logprob` the replayed
        log-probability and `advantage` outcome minus baseline, each `[lanes, steps]`."""
        net = (host['step_valid'] & host['is_decision'] & (host['source_kind'] == NET)).numpy()
        features, masks = host['cand_feat'].numpy(), host['cand_mask'].numpy()
        heads, singles = host['head'].numpy(), host['single_idx'].numpy()
        for lane, step in zip(*np.nonzero(net | certified)):
            kind = int(self.dataset.store.read_header(int(self.dataset.segments[ids[lane]][step]))[8])
            head = int(heads[lane, step])
            menu = features[lane, step]
            chosen = menu[int(singles[lane, step])] if head == 0 else None
            offers_mana = bool((menu[masks[lane, step], MANA] > .5).any()) if kind == PRIORITY else None
            key = (kind, chosen_variant(kind, head, chosen), offers_mana)
            group = self.groups.setdefault(key, dict(certified=0, advantage=0., probability=0.,
                                                     uncertified=0, uncertified_advantage=0.))
            value = float(advantage[lane, step])
            if certified[lane, step]:
                group['certified'] += 1
                group['advantage'] += value
                group['probability'] += float(np.exp(logprob[lane, step]))
            else:
                group['uncertified'] += 1
                group['uncertified_advantage'] += value

    def report(self, mean, std):
        """The groups, by kind and then by certified count, with a Priority summary;
        `mean` and `std` are the audit's normalization of the certified advantages."""
        rows = []
        for (kind, variant, offers_mana), group in sorted(
                self.groups.items(), key=lambda item: (item[0][0], -item[1]['certified'], item[0][1], str(item[0][2]))):
            certified, uncertified = group['certified'], group['uncertified']
            rows.append(dict(
                kind=kind_name(kind), variant=variant,
                **({} if offers_mana is None else dict(menu_offers_mana_ability=offers_mana)),
                certified=certified, uncertified=uncertified,
                advantage_sum=group['advantage'],
                advantage_mean=group['advantage'] / certified if certified else None,
                normalized_advantage_sum=(group['advantage'] - certified * mean) / std,
                chosen_probability_mean=group['probability'] / certified if certified else None,
                uncertified_advantage_sum=group['uncertified_advantage'],
                uncertified_advantage_mean=group['uncertified_advantage'] / uncertified if uncertified else None))
        priority = [row for row in rows if row['kind'] == kind_name(PRIORITY)]

        def total(field, **match):
            return sum(row[field] for row in priority if all(row[key] == value for key, value in match.items()))
        certified = total('certified')
        summary = dict(
            certified=certified, uncertified=total('uncertified'),
            certified_with_mana_option=total('certified', menu_offers_mana_ability=True),
            uncertified_with_mana_option=total('uncertified', menu_offers_mana_ability=True),
            certified_pass_share=total('certified', variant='PassPriority') / certified if certified else None,
            pass_advantage_sum=total('advantage_sum', variant='PassPriority'),
            pass_normalized_advantage_sum=total('normalized_advantage_sum', variant='PassPriority'))
        return dict(groups=rows, priority=summary,
                    columns='encoder 4 Priority action columns (policy_training4.breakdown)')
