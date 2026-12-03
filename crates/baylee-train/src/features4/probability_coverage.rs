//! Which of a learner's own single choices keep a behaviour probability, and
//! why the others do not: a measurement over a conversion's replay
//! (`convert4 --probability-coverage`), never an input to training.
//!
//! Each net decision of two or more entries is counted once, under the
//! contract the collector certifies with now
//! ([`ProbabilityContract::COLLECTED`]), by the first reason
//! ([`SingleExclusion4`]) its menu keeps none, and by its question's kind.
//! Beside the count: how many of those menus offer two or more distinct
//! actions, and how many round-trip ([`single_menu_round_trips4`]), that is,
//! would keep their probability were their reason alone lifted.

use std::collections::BTreeMap;

use baylee_engine::choice::{Pending, PlayerAction};
use baylee_train_ops::admission::ProbabilityContract;
use baylee_view::PlayerView;
use serde::Serialize;

use super::{
    EncodedCandidates4, HeadKind4, MenuAlias4, PendingKind4, SingleExclusion4,
    certifies_behavior_probability4, single_choice_exclusion4, single_menu_alias4,
    single_menu_round_trips4,
};

/// The counts of one (reason, question kind) cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CoverageCounts4 {
    /// The learner's own stochastic single choices of two or more entries.
    pub decisions: u64,
    /// Those whose menu offers two or more distinct actions.
    pub with_choice: u64,
    /// Those whose every entry re-encodes to itself alone.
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
    /// In menus a mana shortcut aliases: each colliding (relation, source
    /// name, ability index), once per menu.
    shortcuts: BTreeMap<String, u64>,
}

impl ProbabilityCoverage4 {
    /// Counts one net decision: nothing unless it is a single choice of two
    /// or more entries.
    pub fn record(&mut self, cands: &EncodedCandidates4, view: &PlayerView, pending: &Pending) {
        if cands.head != HeadKind4::SingleChoice || cands.candidates.len() < 2 {
            return;
        }
        let reason = if certifies_behavior_probability4(
            ProbabilityContract::COLLECTED,
            cands,
            view,
            pending,
        ) {
            "certified".to_owned()
        } else {
            match single_choice_exclusion4(cands, view, pending) {
                Some(SingleExclusion4::Payment) => "payment".to_owned(),
                Some(SingleExclusion4::Casting) => "casting".to_owned(),
                Some(SingleExclusion4::Prompt) => "prompt".to_owned(),
                Some(SingleExclusion4::Alias) => match single_menu_alias4(cands, pending) {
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
                },
                None => "other".to_owned(),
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
        let round_trips = single_menu_round_trips4(cands, pending);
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

    /// Adds another tally to this one.
    pub fn merge(&mut self, other: &Self) {
        for (key, counts) in &other.cells {
            self.cells.entry(key.clone()).or_default().add(counts);
        }
        for (collision, count) in &other.shortcuts {
            *self.shortcuts.entry(collision.clone()).or_default() += count;
        }
    }

    /// The tally as JSON: the contract, the totals by reason, and every
    /// (reason, kind) cell, largest first.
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
        serde_json::json!({
            "contract": ProbabilityContract::COLLECTED.name(),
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
/// shortcut check reads them (`single_menu_alias4`): the relation (the same
/// object, or through a group), the source's name and the ability index.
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
                "same"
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
