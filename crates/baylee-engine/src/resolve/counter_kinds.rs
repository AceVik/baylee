//! Instructions about kinds of counters: one more counter for each kind there
//! is (`Effect::CounterForEachKind`), a kind passed on to others
//! (`Effect::SpreadCounterKind`), and counters by a number of each
//! permanent's own (`Effect::PutCountersByOwnNumber`).
//!
//! Package d2-3.

use baylee_cards_dsl::{CounterKind, CountersOn, Filter, OwnNumber};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::asking::{Answer, Asking};
use super::{AwaitingOp, Resolution, matches_in_resolution, resolving_ability, subjects};
use crate::choice::{ChoicePrompt, Pending, YesNoPrompt};
use crate::object::GameObject;
use crate::replacement::counter_order;
use crate::state::GameState;

/// The kinds of counters on these permanents, each once, in the order they
/// are met (CR 122.1).
pub(crate) fn kinds_on<'a>(objects: impl Iterator<Item = &'a GameObject>) -> Vec<CounterKind> {
    let mut kinds = Vec::new();
    for object in objects {
        for (kind, count) in object.counters.iter() {
            if count > 0 && !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    kinds
}

fn matching(state: &GameState, res: &Resolution, filter: &Filter) -> Vec<ObjectId> {
    state
        .battlefield_seen()
        .filter(|&id| {
            state
                .object(id)
                .is_some_and(|o| matches_in_resolution(filter, state, o, res.controller, res, None))
        })
        .collect()
}

/// One counter plan for each permanent, all of them one instruction.
fn put(state: &mut GameState, by: PlayerId, counters: Vec<(ObjectId, Vec<(CounterKind, u16)>)>) {
    let plans: Vec<_> = counters
        .into_iter()
        .filter_map(|(id, counters)| counter_order::plan(state, by, id, counters, true, None))
        .collect();
    if !plans.is_empty() {
        counter_order::enqueue_batch(state, plans, Vec::new());
    }
}

/// The kinds still to be asked about and what was decided so far.
#[derive(Clone, Debug, Hash)]
pub struct ForEachKind {
    on: DamageSourceRef,
    or: CounterKind,
    /// The kind in question is the last one.
    left: Vec<CounterKind>,
    put: Vec<(CounterKind, u16)>,
}

pub(super) fn start_for_each(
    state: &mut GameState,
    res: &mut Resolution,
    among: &'static Filter,
    or: CounterKind,
) -> Option<Pending> {
    let on = subjects::this(state, res).filter(|&on| subjects::is_current(state, on))?;
    let mut left = kinds_on(
        matching(state, res, among)
            .into_iter()
            .filter_map(|id| state.object(id)),
    );
    left.reverse();
    next_kind(
        state,
        res,
        ForEachKind {
            on,
            or,
            left,
            put: Vec::new(),
        },
    )
}

fn next_kind(state: &mut GameState, res: &mut Resolution, kinds: ForEachKind) -> Option<Pending> {
    if kinds.left.is_empty() {
        if !kinds.put.is_empty() && subjects::is_current(state, kinds.on) {
            put(state, res.controller, vec![(kinds.on.object, kinds.put)]);
        }
        return None;
    }
    res.awaiting = Some(AwaitingOp::Asking(Box::new(Asking::CounterForEachKind(
        kinds,
    ))));
    Some(Pending::YesNo {
        player: res.controller,
        prompt: YesNoPrompt::MayDo,
        source: resolving_ability(state, res),
    })
}

pub(super) fn resume_for_each(
    state: &mut GameState,
    res: &mut Resolution,
    mut kinds: ForEachKind,
    answer: Answer<'_>,
) -> Option<Pending> {
    let kind = *kinds.left.last()?;
    let chosen = match answer {
        Answer::YesNo(true) if kind != kinds.or => {
            let choices = vec![kinds.or, kind];
            res.awaiting = Some(AwaitingOp::Asking(Box::new(Asking::CounterForEachKind(
                kinds,
            ))));
            return Some(Pending::ChooseCounterKind {
                player: res.controller,
                choices,
            });
        }
        Answer::YesNo(true) => Some(kind),
        Answer::Counter(chosen) => Some(chosen),
        _ => None,
    };
    kinds.left.pop();
    if let Some(chosen) = chosen {
        match kinds.put.iter_mut().find(|(kind, _)| *kind == chosen) {
            Some((_, count)) => *count = count.saturating_add(1),
            None => kinds.put.push((chosen, 1)),
        }
    }
    next_kind(state, res, kinds)
}

/// Whose counter kind is chosen, once that is settled, and who gets one.
#[derive(Clone, Debug, Hash)]
pub struct Spread {
    from: Option<DamageSourceRef>,
    to: &'static Filter,
}

pub(super) fn start_spread(
    state: &mut GameState,
    res: &mut Resolution,
    from: &'static Filter,
    to: &'static Filter,
) -> Option<Pending> {
    let mut options = matching(state, res, from);
    options.retain(|&id| {
        state
            .object(id)
            .is_some_and(|o| !kinds_on(std::iter::once(o)).is_empty())
    });
    match options[..] {
        [] => None,
        [only] => choose_kind(state, res, only, to),
        _ => {
            res.awaiting = Some(AwaitingOp::Asking(Box::new(Asking::SpreadCounterKind(
                Spread { from: None, to },
            ))));
            Some(Pending::ChooseCards {
                player: res.controller,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
    }
}

fn choose_kind(
    state: &mut GameState,
    res: &mut Resolution,
    from: ObjectId,
    to: &'static Filter,
) -> Option<Pending> {
    let reference = state.source_identity(from)?;
    let choices = kinds_on(state.object(from).into_iter());
    match choices[..] {
        [] => None,
        [only] => {
            spread(state, res, reference, to, only);
            None
        }
        _ => {
            res.awaiting = Some(AwaitingOp::Asking(Box::new(Asking::SpreadCounterKind(
                Spread {
                    from: Some(reference),
                    to,
                },
            ))));
            Some(Pending::ChooseCounterKind {
                player: res.controller,
                choices,
            })
        }
    }
}

pub(super) fn resume_spread(
    state: &mut GameState,
    res: &mut Resolution,
    spreading: &Spread,
    answer: Answer<'_>,
) -> Option<Pending> {
    match (answer, spreading.from) {
        (Answer::Objects(&[from]), None) => choose_kind(state, res, from, spreading.to),
        (Answer::Counter(kind), Some(from)) => {
            spread(state, res, from, spreading.to, kind);
            None
        }
        _ => None,
    }
}

fn spread(
    state: &mut GameState,
    res: &Resolution,
    from: DamageSourceRef,
    to: &'static Filter,
    kind: CounterKind,
) {
    let each = matching(state, res, to)
        .into_iter()
        .filter(|&id| id != from.object)
        .map(|id| (id, vec![(kind, 1)]))
        .collect();
    put(state, res.controller, each);
}

pub(super) fn by_own_number(
    state: &mut GameState,
    res: &Resolution,
    on: CountersOn,
    kind: CounterKind,
    number: OwnNumber,
) {
    let objects: Vec<ObjectId> = match on {
        CountersOn::Each(filter) => matching(state, res, filter),
        CountersOn::Targets => res
            .targets
            .iter()
            .filter_map(|&id| subjects::target(state, res, id))
            .filter(|&target| subjects::is_current(state, target))
            .map(|target| target.object)
            .collect(),
    };
    let counters = objects
        .into_iter()
        .filter_map(|id| {
            let c = state.object(id)?.characteristics();
            let n = match number {
                OwnNumber::Toughness => i32::from(c.toughness.unwrap_or(0)),
                OwnNumber::PowerAboveBase => {
                    i32::from(c.power.unwrap_or(0)) - i32::from(c.base_power().unwrap_or(0))
                }
                OwnNumber::Colors => i32::from(c.colors.len()),
            };
            let n = u16::try_from(n.max(0)).unwrap_or(u16::MAX);
            (n > 0).then(|| (id, vec![(kind, n)]))
        })
        .collect();
    put(state, res.controller, counters);
}
