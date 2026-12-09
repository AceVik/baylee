//! One payment situation: the payments the planner accepts, each one's
//! afterstate as a vector no weight enters, and who is dominated.
//!
//! A **candidate** is a set of permanents the planner pays the cost with,
//! using every one of them. Permanents of one class (same card, same body,
//! same reading as a source) are interchangeable, so the sets are enumerated
//! as counts per class. What a set leaves is read by taking its permanents
//! off the engine's offer and asking the planner again, never by a second
//! reading of the rules; the planner under-counts by design, and so does
//! this.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::time::Instant;

use baylee_client_core::manaplan::{self, Plan, Source};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::{ManaColor, ManaCost};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeKind, LegalActions, Spend};
use baylee_gamehost::Session;
use baylee_view::{HandObject, ManaPoolView, PlayerView};

use super::rollout;
use super::stats::Stats;

/// Planner calls one situation may spend on enumeration.
const ENUMERATION_CAP: usize = 1_500;
/// Candidates kept; the plan's fixed shape holds 64.
const CANDIDATE_CAP: usize = 64;

/// Every permanent the engine offers the seat a mana tap on.
pub(super) fn source_ids(view: &PlayerView, legal: &LegalActions) -> BTreeSet<ObjectId> {
    baylee_ai::seat_mana_sources(view, legal)
        .iter()
        .map(|source| source.id)
        .chain(
            legal
                .restricted_taps
                .iter()
                .flat_map(|named| named.taps.iter().map(|&(id, _)| id)),
        )
        .collect()
}

/// `legal` without any mana tap on `removed`.
fn without(legal: &LegalActions, removed: &BTreeSet<ObjectId>) -> LegalActions {
    let mut out = legal.clone();
    out.mana_abilities.retain(|id| !removed.contains(id));
    out.abilities.retain(|(id, _)| !removed.contains(id));
    for named in &mut out.restricted_taps {
        named.taps.retain(|(id, _)| !removed.contains(id));
    }
    out
}

fn price_of(
    view: &PlayerView,
    legal: &LegalActions,
    hand: &HandObject,
) -> Option<(ManaCost, bool)> {
    let def = baylee_cards::by_index(hand.card.index)?;
    let face = def.faces.get(usize::from(hand.card.face))?;
    let printed = face.mana_cost;
    let variable = printed.has_variable();
    let printed = printed.with_x(u32::from(variable));
    Some((
        baylee_ai::spell_price(
            view,
            hand.id,
            Some(hand.card),
            legal,
            CastModeKind::Normal,
            printed,
        ),
        variable,
    ))
}

struct Candidate {
    set: BTreeSet<ObjectId>,
    counts: Vec<usize>,
    plan: Plan,
    vector: Vec<i32>,
}

/// The vector's parts, in order, for the tally of what a dominator gains.
#[derive(Default)]
struct Parts {
    demands: usize,
}

const PART_NAMES: [&str; 6] = ["demand", "creature", "utility", "priced", "taps", "colour"];

impl Parts {
    /// Which part component `index` of a vector belongs to.
    const fn part(&self, index: usize) -> usize {
        if index < self.demands {
            0
        } else {
            match index - self.demands {
                0 | 1 => 1,
                2 => 2,
                3 => 3,
                4 => 4,
                _ => 5,
            }
        }
    }
}

fn dominates(a: &[i32], b: &[i32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y) && a.iter().zip(b).any(|(x, y)| x > y)
}

/// Analyses the situation at `view` where the seat went on to cast `card`
/// with `recorded` tapped. Returns whether it was played out in forks.
#[allow(
    clippy::too_many_lines,
    reason = "One situation read top to bottom: price, classes, candidates, vectors, tallies"
)]
pub(super) fn analyse(
    session: &Session,
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    recorded: &BTreeSet<ObjectId>,
    roll: Option<usize>,
    stats: &mut Stats,
) -> bool {
    let actor = view.decision_player.unwrap_or(view.seat);
    let Some(hand) = view.hand.iter().find(|hand| hand.id == card) else {
        stats.bump("skip_not_cast_from_hand");
        return false;
    };
    let Some((price, variable)) = price_of(view, legal, hand) else {
        stats.bump("skip_no_card_definition");
        return false;
    };
    if variable {
        stats.bump("skip_x_cost");
        return false;
    }
    let Some(pool) = view.seat(actor).map(|seat| seat.mana_pool) else {
        return false;
    };
    let started = Instant::now();
    let mut calls = 0_usize;
    let plan_with = |legal: &LegalActions, calls: &mut usize| {
        *calls += 1;
        baylee_ai::plan_for_spell(&price, &pool, view, legal, card, CastModeKind::Normal)
    };
    let Some(plan0) = plan_with(legal, &mut calls) else {
        stats.bump("skip_planner_has_no_plan");
        return false;
    };
    let set_of =
        |plan: &Plan| -> BTreeSet<ObjectId> { plan.steps.iter().map(|step| step.source).collect() };
    let planner_set = set_of(&plan0);
    if planner_set.is_empty() {
        stats.bump("skip_nothing_to_tap");
        return false;
    }
    stats.bump("analysed");

    // Classes of interchangeable permanents.
    let sources = baylee_ai::seat_mana_sources(view, legal);
    let universe = source_ids(view, legal);
    let spend = Spend::cast(card, CastModeKind::Normal);
    let restricted: BTreeSet<ObjectId> = legal
        .restricted_taps_for(spend)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let mut by_key: BTreeMap<String, Vec<ObjectId>> = BTreeMap::new();
    for &id in &universe {
        let object = view.object(id);
        let mut key = format!(
            "{}|{:?}|{:?}|{}",
            object.map_or("", |o| &*o.name),
            object.and_then(|o| o.power),
            object.and_then(|o| o.toughness),
            restricted.contains(&id),
        );
        for source in sources.iter().filter(|source| source.id == id) {
            let _ = write!(
                key,
                "|{:?}{:?}{}{}{}{}{}{:?}{:?}{:?}",
                source.tap,
                source.colors,
                source.amount,
                source.bundle,
                source.priced,
                source.preserve,
                source.snow,
                source.dear,
                source.converter,
                source.bonus
            );
        }
        by_key.entry(key).or_default().push(id);
    }
    let classes: Vec<Vec<ObjectId>> = by_key.into_values().collect();
    stats.sum_count("classes", classes.len());
    stats.sum_count("sources", universe.len());
    if classes.len() > 32 {
        stats.bump("classes_over_32");
    }

    // Candidates: count vectors up to one tap more than the planner's.
    let most = planner_set.len() + 1;
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut counts = vec![0_usize; classes.len()];
    let mut overflow = false;
    enumerate(&classes, 0, most, &mut counts, &mut |counts| {
        if calls >= ENUMERATION_CAP || candidates.len() >= CANDIDATE_CAP {
            overflow = true;
            return false;
        }
        let set: BTreeSet<ObjectId> = classes
            .iter()
            .zip(counts)
            .flat_map(|(class, &count)| class[..count].iter().copied())
            .collect();
        if set.is_empty() {
            return true;
        }
        let rest: BTreeSet<ObjectId> = universe.difference(&set).copied().collect();
        if let Some(plan) = plan_with(&without(legal, &rest), &mut calls)
            && set_of(&plan) == set
        {
            candidates.push(Candidate {
                set,
                counts: counts.to_vec(),
                plan,
                vector: Vec::new(),
            });
        }
        true
    });
    if overflow {
        stats.bump("enumeration_overflow");
    }
    let bucket = match candidates.len() {
        0 => "0",
        1 => "1",
        2 => "2",
        3..=4 => "3-4",
        5..=8 => "5-8",
        9..=16 => "9-16",
        17..=63 => "17-63",
        _ => "64+",
    };
    stats.bump(&format!("candidates_{bucket}"));

    // Afterstate vectors.
    let demands: Vec<(ObjectId, ManaCost)> = view
        .hand
        .iter()
        .filter(|other| other.id != card && !other.types.contains(TypeSet::LAND))
        .filter_map(|other| Some((other.id, price_of(view, legal, other)?.0)))
        .collect();
    let claims = baylee_ai::board_claims(view, legal);
    let parts = Parts {
        demands: demands.len() + claims.len(),
    };
    let empty = ManaPoolView::default();
    for candidate in &mut candidates {
        let rest = without(legal, &candidate.set);
        let left = baylee_ai::seat_mana_sources(view, &rest);
        let mut vector = Vec::with_capacity(parts.demands + 11);
        for (id, cost) in &demands {
            calls += 1;
            vector.push(i32::from(
                baylee_ai::plan_for_spell(cost, &empty, view, &rest, *id, CastModeKind::Normal)
                    .is_some(),
            ));
        }
        for cost in &claims {
            calls += 1;
            vector.push(i32::from(manaplan::plan(cost, &empty, &left).is_some()));
        }
        let kept = |id: &&ObjectId| !candidate.set.contains(id);
        let creatures: Vec<i32> = universe
            .iter()
            .filter(kept)
            .filter_map(|&id| view.object(id))
            .filter(|object| object.types.contains(TypeSet::CREATURE))
            .map(|object| i32::from(object.power.unwrap_or(0)).max(0))
            .collect();
        vector.push(i32::try_from(creatures.len()).unwrap_or(i32::MAX));
        vector.push(creatures.iter().sum());
        let utility = sources
            .iter()
            .filter(|source| !candidate.set.contains(&source.id))
            .filter(|source| (10_000..20_000).contains(&source.preserve))
            .count();
        vector.push(i32::try_from(utility).unwrap_or(i32::MAX));
        let priced = candidate
            .plan
            .steps
            .iter()
            .filter(|step| {
                sources.iter().any(|source: &Source| {
                    source.id == step.source
                        && (source.priced
                            || source
                                .dear
                                .as_ref()
                                .is_some_and(|dear| dear.tap == step.tap))
                })
            })
            .count();
        vector.push(-i32::try_from(priced).unwrap_or(i32::MAX));
        vector.push(-i32::try_from(candidate.set.len()).unwrap_or(i32::MAX));
        for color in ManaColor::ALL {
            let makes = left
                .iter()
                .filter(|source| source.colors.contains(&color))
                .count();
            vector.push(i32::try_from(makes).unwrap_or(i32::MAX));
        }
        candidate.vector = vector;
    }
    stats.sum("enumeration_seconds", started.elapsed().as_secs_f64());
    stats.sum_count("planner_calls", calls);

    let distinct: BTreeSet<&Vec<i32>> = candidates.iter().map(|c| &c.vector).collect();
    if distinct.len() < 2 {
        stats.bump("trivial");
        return false;
    }
    stats.bump("nontrivial");
    let front: BTreeSet<&Vec<i32>> = candidates
        .iter()
        .filter(|c| !candidates.iter().any(|d| dominates(&d.vector, &c.vector)))
        .map(|c| &c.vector)
        .collect();
    if front.len() > 1 {
        stats.bump("pareto_front_over_1");
    }
    stats.sum_count("pareto_front", front.len());

    let planner = candidates.iter().position(|c| c.set == planner_set);
    let recorded_counts: Vec<usize> = classes
        .iter()
        .map(|class| class.iter().filter(|id| recorded.contains(id)).count())
        .collect();
    let played = candidates.iter().position(|c| c.counts == recorded_counts);
    match played {
        Some(at) => {
            stats.bump("recorded_is_candidate");
            if candidates
                .iter()
                .any(|d| dominates(&d.vector, &candidates[at].vector))
            {
                stats.bump("recorded_dominated");
            }
            if planner.is_some_and(|p| candidates[p].counts == recorded_counts) {
                stats.bump("recorded_equals_planner");
            }
        }
        None => stats.bump("recorded_not_a_candidate"),
    }
    let Some(planner) = planner else {
        stats.bump("planner_not_a_candidate");
        return false;
    };
    let dominators: Vec<usize> = (0..candidates.len())
        .filter(|&at| dominates(&candidates[at].vector, &candidates[planner].vector))
        .collect();
    if let Some(&best) = dominators.first() {
        stats.bump("planner_dominated");
        let mut gained = [false; 6];
        for (index, (a, b)) in candidates[best]
            .vector
            .iter()
            .zip(&candidates[planner].vector)
            .enumerate()
        {
            if a > b {
                gained[parts.part(index)] = true;
            }
        }
        for (name, gained) in PART_NAMES.iter().zip(gained) {
            if gained {
                stats.bump(&format!("planner_dominated_gain_{name}"));
            }
        }
    }

    let Some(alternatives) = roll else {
        return false;
    };
    // Dominators first, then the rest of the front with another vector.
    let mut chosen: Vec<(usize, bool)> = dominators.iter().map(|&at| (at, true)).collect();
    let mut seen: BTreeSet<&Vec<i32>> = chosen
        .iter()
        .map(|&(at, _)| &candidates[at].vector)
        .collect();
    seen.insert(&candidates[planner].vector);
    for (at, candidate) in candidates.iter().enumerate() {
        if front.contains(&candidate.vector) && seen.insert(&candidate.vector) {
            chosen.push((at, false));
        }
    }
    chosen.truncate(alternatives);
    let plans: Vec<(&Plan, bool)> = chosen
        .iter()
        .map(|&(at, dominating)| (&candidates[at].plan, dominating))
        .collect();
    // The planner's payment with other permanents of the same classes: the
    // pair that must merge if any does.
    let twin_set: BTreeSet<ObjectId> = classes
        .iter()
        .zip(&candidates[planner].counts)
        .flat_map(|(class, &count)| class[class.len() - count..].iter().copied())
        .collect();
    let twin = (twin_set != candidates[planner].set)
        .then(|| {
            let rest: BTreeSet<ObjectId> = universe.difference(&twin_set).copied().collect();
            plan_with(&without(legal, &rest), &mut calls)
        })
        .flatten()
        .filter(|plan| set_of(plan) == twin_set);
    rollout::paired(
        &rollout::At {
            session,
            view,
            player: PlayerId::new(actor.get()),
            card,
        },
        &candidates[planner].plan,
        &plans,
        twin.as_ref(),
        stats,
    );
    true
}

/// Every count vector over `classes` with at most `left` permanents in all;
/// `visit` returns whether to go on.
fn enumerate(
    classes: &[Vec<ObjectId>],
    at: usize,
    left: usize,
    counts: &mut Vec<usize>,
    visit: &mut dyn FnMut(&[usize]) -> bool,
) -> bool {
    if at == classes.len() {
        return visit(counts);
    }
    for count in 0..=classes[at].len().min(left) {
        counts[at] = count;
        if !enumerate(classes, at + 1, left - count, counts, visit) {
            counts[at] = 0;
            return false;
        }
    }
    counts[at] = 0;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_vectors_respect_class_sizes_and_the_total() {
        let id = |slot| ObjectId::new(slot, 0);
        let classes = vec![vec![id(1), id(2)], vec![id(3)]];
        let mut seen = Vec::new();
        let mut counts = vec![0; 2];
        enumerate(&classes, 0, 2, &mut counts, &mut |counts| {
            seen.push(counts.to_vec());
            true
        });
        assert_eq!(
            seen,
            vec![vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1], vec![2, 0]]
        );
    }

    #[test]
    fn dominance_needs_no_loss_and_one_gain() {
        assert!(dominates(&[1, 0, 2], &[1, 0, 1]));
        assert!(!dominates(&[1, 0, 2], &[1, 0, 2]));
        assert!(!dominates(&[2, 0, 0], &[1, 0, 1]));
    }
}
