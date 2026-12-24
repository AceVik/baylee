//! Which of a learner's own single choices keep a behaviour probability, and
//! why the others do not: a measurement over a conversion's replay
//! (`convert4 --probability-coverage`), never an input to training.
//!
//! Each net decision of two or more entries is counted once, under the
//! contract the collector certifies with now
//! ([`ProbabilityContract::COLLECTED`]), by the first reason
//! ([`SingleExclusion4`]) its menu keeps none, and by its question's kind.
//! Beside the count: how many of those menus offer two or more distinct
//! actions, and how many have no alias under that contract
//! ([`single_menu_alias_under4`]), that is, would keep their probability
//! were their reason alone lifted. Beside the cells: how many of the same
//! decisions each contract certifies, the games they came from, and how many
//! priority decisions offer an intrinsic mana ability, in all and certified
//! under each contract (where tapping a land or passing is decided).

use std::collections::BTreeMap;

use baylee_engine::choice::{Pending, PlayerAction};
use baylee_train_ops::admission::ProbabilityContract;
use baylee_view::PlayerView;
use serde::Serialize;

use super::{
    EncodedCandidates4, HeadKind4, MenuAlias4, PendingKind4, SingleExclusion4,
    certifies_behavior_probability4, single_choice_exclusion_under4, single_menu_alias_under4,
    single_menu_alias4,
};

/// Every contract, oldest first: the certified counts are kept under each.
const CONTRACTS: [ProbabilityContract; 3] = [
    ProbabilityContract::Categorical,
    ProbabilityContract::Combat,
    ProbabilityContract::CombatMana,
];

/// The counts of one (reason, question kind) cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CoverageCounts4 {
    /// The learner's own stochastic single choices of two or more entries.
    pub decisions: u64,
    /// Those whose menu offers two or more distinct actions.
    pub with_choice: u64,
    /// Those whose every entry re-encodes to itself alone, with no alias
    /// the collector's contract leaves out.
    pub round_trips: u64,
    /// Those that both offer a choice and round-trip.
    pub round_trips_with_choice: u64,
}

impl CoverageCounts4 {
    fn add(&mut self, other: &Self) {
        self.decisions += other.decisions;
        self.with_choice += other.with_choice;
        self.round_trips += other.round_trips;
        self.round_trips_with_choice += other.round_trips_with_choice;
    }
}

/// The learner's single choices by the reason they keep no probability
/// (`certified` where they keep it) and by question kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProbabilityCoverage4 {
    cells: BTreeMap<(String, PendingKind4), CoverageCounts4>,
    /// In menus the categorical contract leaves out for the mana shortcut:
    /// each colliding (relation, source name, ability index), once per menu.
    shortcuts: BTreeMap<String, u64>,
    /// The same decisions each contract certifies, by contract name.
    certified: BTreeMap<&'static str, u64>,
    /// The certified decisions under the collector's contract, by question
    /// kind.
    certified_kinds: BTreeMap<PendingKind4, u64>,
    /// Priority decisions, and those whose menu offers an intrinsic mana
    /// ability (`ActivateManaAbility`): where tapping or passing is decided.
    priority: PriorityMana4,
    /// The same, certified under each contract, by contract name.
    certified_priority: BTreeMap<&'static str, PriorityMana4>,
    /// Games whose learner's decisions were counted.
    games: u64,
}

/// Priority decisions, and how many of them offer an intrinsic mana ability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PriorityMana4 {
    /// The learner's own stochastic priority decisions of two or more entries.
    pub decisions: u64,
    /// Those whose menu offers at least one `ActivateManaAbility`.
    pub with_mana_ability: u64,
}

impl PriorityMana4 {
    fn count(&mut self, mana: bool) {
        self.decisions += 1;
        self.with_mana_ability += u64::from(mana);
    }

    fn add(&mut self, other: &Self) {
        self.decisions += other.decisions;
        self.with_mana_ability += other.with_mana_ability;
    }
}

impl ProbabilityCoverage4 {
    /// Counts one net decision: nothing unless it is a single choice of two
    /// or more entries.
    pub fn record(&mut self, cands: &EncodedCandidates4, view: &PlayerView, pending: &Pending) {
        if cands.head != HeadKind4::SingleChoice || cands.candidates.len() < 2 {
            return;
        }
        let collected = ProbabilityContract::COLLECTED;
        let priority = matches!(pending, Pending::Priority { .. });
        let mana = priority
            && cands.candidates.iter().any(|candidate| {
                matches!(
                    candidate.action,
                    Some(PlayerAction::ActivateManaAbility { .. })
                )
            });
        if priority {
            self.priority.count(mana);
        }
        for contract in CONTRACTS {
            let certified = certifies_behavior_probability4(contract, cands, view, pending);
            *self.certified.entry(contract.name()).or_default() += u64::from(certified);
            if priority && certified {
                self.certified_priority
                    .entry(contract.name())
                    .or_default()
                    .count(mana);
            }
        }
        let reason = match single_choice_exclusion_under4(collected, cands, view, pending) {
            None => {
                *self
                    .certified_kinds
                    .entry(PendingKind4::of(pending))
                    .or_default() += 1;
                "certified".to_owned()
            }
            Some(SingleExclusion4::Payment) => "payment".to_owned(),
            Some(SingleExclusion4::Casting) => "casting".to_owned(),
            Some(SingleExclusion4::Prompt) => "prompt".to_owned(),
            Some(SingleExclusion4::Alias) => {
                match single_menu_alias_under4(collected, cands, pending) {
                    // The first entry that does not map onto its own action, and
                    // the kind of action it is.
                    Some((index, alias)) => format!(
                        "alias/{alias:?}/{}",
                        cands.candidates[index]
                            .action
                            .as_ref()
                            .map_or_else(|| "none".to_owned(), action_kind)
                    ),
                    None => "alias".to_owned(),
                }
            }
        };
        if matches!(
            single_menu_alias4(cands, pending),
            Some((_, MenuAlias4::ManaShortcut))
        ) {
            for collision in mana_shortcut_collisions(cands, view) {
                *self.shortcuts.entry(collision).or_default() += 1;
            }
        }
        let with_choice = distinct_actions(cands) >= 2;
        let round_trips = single_menu_alias_under4(collected, cands, pending).is_none();
        self.cells
            .entry((reason, PendingKind4::of(pending)))
            .or_default()
            .add(&CoverageCounts4 {
                decisions: 1,
                with_choice: u64::from(with_choice),
                round_trips: u64::from(round_trips),
                round_trips_with_choice: u64::from(with_choice && round_trips),
            });
    }

    /// Counts one game whose learner's decisions were recorded.
    pub fn game(&mut self) {
        self.games += 1;
    }

    /// Adds another tally to this one.
    pub fn merge(&mut self, other: &Self) {
        for (key, counts) in &other.cells {
            self.cells.entry(key.clone()).or_default().add(counts);
        }
        for (collision, count) in &other.shortcuts {
            *self.shortcuts.entry(collision.clone()).or_default() += count;
        }
        for (contract, count) in &other.certified {
            *self.certified.entry(contract).or_default() += count;
        }
        for (kind, count) in &other.certified_kinds {
            *self.certified_kinds.entry(*kind).or_default() += count;
        }
        self.priority.add(&other.priority);
        for (contract, counts) in &other.certified_priority {
            self.certified_priority
                .entry(contract)
                .or_default()
                .add(counts);
        }
        self.games += other.games;
    }

    /// The tally as JSON: the contract, the certified counts under every
    /// contract (in all and per game), the certified decisions' share by
    /// question kind, the totals by reason, and every (reason, kind) cell,
    /// largest first.
    #[must_use]
    pub fn report(&self) -> serde_json::Value {
        let mut by_reason: BTreeMap<&str, CoverageCounts4> = BTreeMap::new();
        for ((reason, _), counts) in &self.cells {
            let bucket = reason.split('/').next().unwrap_or(reason);
            by_reason.entry(bucket).or_default().add(counts);
        }
        let mut collisions: Vec<_> = self.shortcuts.iter().collect();
        collisions.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        collisions.truncate(60);
        let mut cells: Vec<_> = self.cells.iter().collect();
        cells.sort_by(|a, b| b.1.decisions.cmp(&a.1.decisions).then(a.0.cmp(b.0)));
        #[allow(clippy::cast_precision_loss, reason = "counts far below 2^52")]
        let per_game = |count: u64| (self.games > 0).then_some(count as f64 / self.games as f64);
        let certified_total: u64 = self.certified_kinds.values().sum();
        #[allow(clippy::cast_precision_loss, reason = "counts far below 2^52")]
        let share =
            |count: u64| (certified_total > 0).then_some(count as f64 / certified_total as f64);
        serde_json::json!({
            "contract": ProbabilityContract::COLLECTED.name(),
            "games": self.games,
            "certified_by_contract": self.certified.iter().map(|(contract, &count)| (
                (*contract).to_owned(),
                serde_json::json!({"decisions": count, "per_game": per_game(count)}),
            )).collect::<serde_json::Map<_, _>>(),
            "certified_by_kind": self.certified_kinds.iter().map(|(kind, &count)| serde_json::json!({
                "kind": format!("{kind:?}"), "decisions": count, "share": share(count),
            })).collect::<Vec<_>>(),
            "priority": self.priority,
            "certified_priority_by_contract": self.certified_priority.iter().map(|(contract, counts)| (
                (*contract).to_owned(),
                serde_json::json!(counts),
            )).collect::<serde_json::Map<_, _>>(),
            "by_reason": by_reason,
            "mana_shortcut_collisions": collisions,
            "cells": cells
                .into_iter()
                .map(|((reason, kind), counts)| serde_json::json!({
                    "reason": reason,
                    "kind": format!("{kind:?}"),
                    "counts": counts,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

/// How many distinct actions a menu's entries execute.
fn distinct_actions(cands: &EncodedCandidates4) -> usize {
    let mut seen: Vec<&PlayerAction> = Vec::new();
    for action in cands.candidates.iter().filter_map(|c| c.action.as_ref()) {
        if !seen.contains(&action) {
            seen.push(action);
        }
    }
    seen.len()
}

/// An action's variant name (`ActivateManaAbility`, `CastSpell`, ...).
fn action_kind(action: &PlayerAction) -> String {
    let debug = format!("{action:?}");
    debug
        .split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Each intrinsic mana entry and indexed activation that collide as the
/// categorical contract's shortcut check reads them (`single_menu_alias4`):
/// the relation (`same-lands`: one land or one group of lands, the pair the
/// combat-mana contract keeps; `same-source`: one land at the head of
/// different groups; or another copy through a group), the source's name
/// and the ability index.
fn mana_shortcut_collisions(cands: &EncodedCandidates4, view: &PlayerView) -> Vec<String> {
    let name = |id| {
        view.battlefield
            .iter()
            .find(|object| object.id == id)
            .map_or_else(|| "?".to_owned(), |object| object.name.to_string())
    };
    let mut out = Vec::new();
    for candidate in &cands.candidates {
        let Some(PlayerAction::ActivateManaAbility { source }) = candidate.action else {
            continue;
        };
        for other in &cands.candidates {
            let Some(PlayerAction::ActivateAbility {
                source: indexed,
                ability_index,
            }) = other.action
            else {
                continue;
            };
            let relation = if indexed == source {
                if candidate.group_object_ids == other.group_object_ids {
                    "same-lands"
                } else {
                    "same-source"
                }
            } else if candidate.group_object_ids.contains(&indexed) {
                "mana-group"
            } else if other.group_object_ids.contains(&source) {
                "ability-group"
            } else {
                continue;
            };
            let entry = format!("{relation}/{}/{ability_index}", name(indexed));
            if !out.contains(&entry) {
                out.push(entry);
            }
        }
    }
    out
}
