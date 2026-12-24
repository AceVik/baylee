//! Candidate selection for a diagnostic only. Both options are matched
//! before inspecting the subtype relations to any remaining cards.
use super::{CardIndex, Input, compare, list};
use crate::synergy::{TrainingMain, zones::Zones};
use anyhow::{Context as _, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

mod partition;
mod printed;
mod reconstruction;
mod survey;
mod tests;

#[test]
#[ignore = "read only the learning side of the pinned partition"]
fn training_sacrifice_coverage() -> Result<()> {
    let rows = partition::pinned()?.learn;
    crate::design::report_sacrifice_coverage(rows.iter().map(|(deck, _)| deck))
}

// Whole name first, with CardIndex as the stable final tie-breaker.
// Multiple copies or registrations in a family cannot increase its weight.
type Names = BTreeMap<(&'static str, CardIndex), BTreeSet<u64>>;

#[derive(Default)]
struct Pool {
    groups: BTreeMap<(String, u32, u8), Names>,
}

#[derive(Debug, PartialEq, Eq)]
enum Choice {
    Ineligible,
    Unmatched,
    Matched(CardIndex),
}

// Keep every other physical copy. The comparison removes exactly the
// observed slot before evaluating either option against the residual list.
fn contrast(target: &TrainingMain, observed: CardIndex, alternative: CardIndex) -> Result<Input> {
    ensure!(target.main.get(&observed) == Some(&1));
    ensure!(!target.main.contains_key(&alternative));
    let mut main = Vec::new();
    for (&id, &copies) in &target.main {
        ensure!(copies > 0);
        main.extend(std::iter::repeat_n(id, usize::try_from(copies)?));
    }
    let slot = main
        .iter()
        .position(|&id| id == observed)
        .context("missing observed slot")?;
    compare(&list(&main), slot, observed, alternative)
}

impl Pool {
    fn insert(&mut self, source: &TrainingMain) {
        for &card in source.main.keys() {
            if let Some((mana, colors, name)) = printed::key(card) {
                self.groups
                    .entry((source.format.clone(), mana, colors))
                    .or_default()
                    .entry((name, card))
                    .or_default()
                    .insert(source.family);
            }
        }
    }

    fn choose(&self, target: &TrainingMain, zones: &Zones, observed: CardIndex) -> Choice {
        if target.main.get(&observed) != Some(&1)
            || zones.outside_main.contains(&observed)
            || !zones.occupied.contains(&observed)
        {
            return Choice::Ineligible;
        }
        let Some((mana, colors, _)) = printed::key(observed) else {
            return Choice::Ineligible;
        };
        let Some(group) = self.groups.get(&(target.format.clone(), mana, colors)) else {
            return Choice::Unmatched;
        };
        for (&(_, candidate), families) in group {
            if !zones.occupied.contains(&candidate)
                && families.iter().any(|&family| family != target.family)
            {
                return Choice::Matched(candidate);
            }
        }
        Choice::Unmatched
    }
}
