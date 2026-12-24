//! Propose a small number of distinct swaps. Compare entrants to the deck
//! *after* removal so they cannot profit from a partner they would displace.

use super::{
    BTreeMap, BTreeSet, CardIndex, CardProfile, Designer, Edit, Format, List, Roles, name, strategy,
};
use crate::series::Series;
use anyhow::{Result, ensure};
use baylee_cards::deckgen::Rng;

fn compatible(old: &CardProfile, new: &CardProfile) -> bool {
    old.card != new.card
        && old.creature == new.creature
        && old.mana_value.abs_diff(new.mana_value) <= 1
        && new.identity.bits() & !old.identity.bits() == 0
        && old
            .pips
            .iter()
            .zip(new.pips)
            .all(|(available, required)| required <= *available)
}

fn structural_choices(
    cards: &BTreeMap<CardIndex, &CardProfile>,
    counts: &BTreeMap<CardIndex, u32>,
    roles: Roles,
    cut: CardIndex,
    proposed: CardIndex,
    max_copies: u32,
) -> Vec<CardIndex> {
    let mut choices = Vec::new();
    for (&id, &card) in cards {
        if id == proposed
            || card.land
            || card.mana_value != cards[&proposed].mana_value
            || !compatible(cards[&cut], card)
            || card.named_partners.contains(&cut)
            || (card.has_external_named_dependency
                && !card.named_partners.iter().any(|a| counts.contains_key(a)))
            || counts.get(&id).copied().unwrap_or(0) >= max_copies
        {
            continue;
        }
        let mut after = roles;
        after.add(cards[&cut], -1);
        after.add(card, 1);
        if after.preserves(roles) {
            choices.push(id);
        }
    }
    choices
}

impl Designer<'_> {
    /// Ordered candidates before the seeded draw. The caller must still check
    /// the complete replacement list with the ranked checker.
    pub(in super::super) fn structural_controls(
        &self,
        parent: &List,
        cut: CardIndex,
        proposed: CardIndex,
    ) -> Vec<CardIndex> {
        let roles = self.roles(&self.spells(parent));
        let counts = strategy::compute_multiset(&parent.main, &parent.leaders);
        structural_choices(
            &self.cards,
            &counts,
            roles,
            cut,
            proposed,
            self.max_copies(),
        )
    }

    /// Replace the very same copy with another legal card at the proposed
    /// mana value. Draw without replacement, independently of affinity scores.
    pub(in super::super) fn control(
        &self,
        parent: &List,
        child: &List,
        seed: u64,
    ) -> Result<(List, String)> {
        let changed: Vec<_> = parent
            .main
            .iter()
            .zip(&child.main)
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .collect();
        ensure!(
            parent.leaders == child.leaders
                && parent.main.len() == child.main.len()
                && changed.len() == 1,
            "a matched control needs exactly one swap"
        );
        let (slot, (&cut, &proposed)) = changed[0];
        let mut choices = self.structural_controls(parent, cut, proposed);
        let mut rng = Rng::new(seed ^ 0x5bad_f039_a94e_02fc);
        let mut control = parent.clone();
        while !choices.is_empty() {
            let id = choices.swap_remove(rng.below(choices.len()));
            control.main[slot] = id;
            if self
                .checker
                .check(self.format, &control.rows(), self.now)
                .passed()
            {
                return Ok((control, name(id)));
            }
        }
        anyhow::bail!("no distinct legal matched control for {}", name(cut))
    }

    fn max_copies(&self) -> u32 {
        if self.format == Format::Standard {
            4
        } else {
            1
        }
    }

    fn best_edit(
        &self,
        list: &List,
        touched: &BTreeSet<CardIndex>,
        early: bool,
        series: &Series,
    ) -> Option<(CardIndex, CardIndex, Edit)> {
        let spells = self.spells(list);
        let counts = strategy::compute_multiset(&list.main, &list.leaders);
        let roles = self.roles(&spells);
        let allowed = self.max_copies();
        let cuts: Vec<_> = counts
            .keys()
            .copied()
            .filter(|id| {
                !self.cards[id].land
                    && !list.leaders.contains(id)
                    && !touched.contains(id)
                    && !spells
                        .iter()
                        .any(|other| self.cards[other].named_partners.contains(id))
            })
            .map(|id| (self.cards[&id], self.links(id, &spells)))
            .collect();
        let mut best = None;
        let mut threshold = 0.0;
        for (&id, &add) in &self.cards {
            if add.land
                || touched.contains(&id)
                || counts.get(&id).copied().unwrap_or(0) >= allowed
                || (add.has_external_named_dependency
                    && !add.named_partners.iter().any(|a| counts.contains_key(a)))
            {
                continue;
            }
            let mut links = None;
            for &(cut, old) in &cuts {
                if !compatible(cut, add) || add.named_partners.contains(&cut.card) {
                    continue;
                }
                let mut after = roles;
                after.add(cut, -1);
                after.add(add, 1);
                if !after.preserves(roles) {
                    continue;
                }
                let all = links.get_or_insert_with(|| self.links(id, &spells));
                let lost = self.pair(id, cut.card);
                let learned_delta = all.learned - lost.learned - old.learned;
                let role_delta = all.roles - lost.roles - old.roles;
                let mechanical_delta = all.mechanical - lost.mechanical - old.mechanical;
                let package_delta = after.packages() - roles.packages();
                let early_answer_delta = if early {
                    f64::from(after.early - roles.early) * 2.0
                } else {
                    0.0
                };
                let gain = learned_delta
                    + role_delta
                    + mechanical_delta
                    + package_delta
                    + early_answer_delta;
                if gain <= threshold || series.tried(&name(cut.card), &name(id)) {
                    continue;
                }
                threshold = gain;
                best = Some((
                    cut.card,
                    id,
                    Edit {
                        remove: name(cut.card),
                        add: name(id),
                        learned_delta,
                        role_delta,
                        mechanical_delta,
                        package_delta,
                        early_answer_delta,
                        strongest_partner: None,
                        pair_affinity: 0.0,
                    },
                ));
            }
        }
        let (cut, id, mut edit) = best?;
        let partner = spells
            .iter()
            .copied()
            .filter(|a| *a != cut && *a != id)
            .map(|other| (other, self.pair(id, other).value()))
            .filter(|(_, v)| *v > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = partner {
            edit.strongest_partner = Some(name(p));
            edit.pair_affinity = self.model.affinity(id, p);
        }
        Some((cut, id, edit))
    }

    pub(in super::super) fn improve(
        &self,
        base: &List,
        limit: u32,
        early: bool,
        series: &Series,
    ) -> Result<(List, Vec<Edit>)> {
        let mut touched = BTreeSet::new();
        let mut list = base.clone();
        let mut edits = Vec::new();
        while edits.len() < limit as usize {
            let Some((cut, add, edit)) = self.best_edit(&list, &touched, early, series) else {
                break;
            };
            let mut candidate = list.clone();
            let Some(slot) = candidate.main.iter_mut().find(|c| **c == cut) else {
                anyhow::bail!("missing cut")
            };
            *slot = add;
            touched.insert(add);
            if !self
                .checker
                .check(self.format, &candidate.rows(), self.now)
                .passed()
            {
                continue;
            }
            list = candidate;
            touched.insert(cut);
            edits.push(edit);
        }
        Ok((list, edits))
    }
}

#[cfg(test)]
mod control_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::decks::by_name;
    fn profile(s: &str) -> CardProfile {
        CardProfile::from_def(baylee_cards::by_index(by_name(s).unwrap()).unwrap())
    }

    #[test]
    fn swapping_cannot_raise_coloured_costs_or_change_creature_count() {
        let a = profile("Grizzly Bears");
        let mut b = a.clone();
        b.card = by_name("Forest").unwrap();
        assert!(compatible(&a, &b));
        b.pips[4] += 1;
        assert!(!compatible(&a, &b));
        b.pips = a.pips;
        b.creature = false;
        assert!(!compatible(&a, &b));
    }

    #[test]
    fn extra_pair_score_cannot_buy_away_a_package_bottleneck() {
        let before = Roles {
            tokens: 12,
            outlet: 3,
            death: 5,
            fill: 2,
            payoff: 2,
            ..Roles::default()
        };
        assert!(
            !Roles {
                outlet: 2,
                death: 6,
                ..before
            }
            .preserves(before)
        );
        assert!(
            !Roles {
                payoff: 1,
                fill: 3,
                ..before
            }
            .preserves(before)
        );
        assert!(
            Roles {
                tokens: 11,
                ..before
            }
            .preserves(before)
        );
    }

    #[test]
    fn the_missing_piece_is_worth_more_than_an_extra_payoff() {
        let two = Roles {
            tokens: 2,
            death: 1,
            ..Roles::default()
        };
        let extra = Roles { death: 2, ..two };
        let complete = Roles { outlet: 1, ..two };
        assert_eq!(
            two.packages().total_cmp(&extra.packages()),
            std::cmp::Ordering::Equal
        );
        assert!(complete.packages() > extra.packages());
    }
}
