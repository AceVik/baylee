//! Triggers about one thing a player or several objects did at once: a
//! keyword action, counters put on a permanent, and damage dealt at one time.

use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{DealtTo, Filter, KeywordAction, OncePer, PlayerRel, Trigger};
use baylee_core::ids::{DamageSourceRef, PlayerId};

/// Whether `event` sets off one of this module's triggers. An event of
/// several journal rows answers on its first matching one.
pub(super) fn matches(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match (trigger, event) {
        (
            Trigger::Performs {
                action,
                who,
                filter,
            },
            _,
        ) => performed(event, state).is_some_and(|(done, player, object)| {
            done == *action
                && names(*who, player, state, you, context)
                && (matches!(filter, Filter::Any)
                    || object
                        .and_then(|object| state.source_object(object))
                        .is_some_and(|o| {
                            crate::eval::matches_with_context(filter, state, o, you, context)
                        }))
        }),
        (
            Trigger::CountersPut { by, filter },
            GameEvent::CounterChanged {
                object,
                version,
                by: Some(placer),
                ..
            },
        ) => {
            counters_put(event, batch).is_some()
                && names(*by, *placer, state, you, context)
                && state
                    .source_object(DamageSourceRef {
                        object: *object,
                        version: *version,
                    })
                    .is_some_and(|o| {
                        crate::eval::matches_with_context(filter, state, o, you, context)
                    })
        }
        (Trigger::DamageAtOnce { .. }, GameEvent::DamageDealt { .. }) => {
            damage_at_once(trigger, event, batch, state, you, context).is_some()
        }
        _ => false,
    }
}

/// What `event` says was done, by whom, and by which permanent.
pub(super) fn performed(
    event: &GameEvent,
    state: &GameState,
) -> Option<(KeywordAction, PlayerId, Option<DamageSourceRef>)> {
    match *event {
        GameEvent::Performed {
            action,
            player,
            object,
        }
        | GameEvent::PerformedWith {
            action,
            player,
            object,
            ..
        } => Some((action, player, object)),
        GameEvent::CreatureMutated { object } => {
            let creature = state.object_or_departed(object)?;
            Some((
                KeywordAction::Mutate,
                creature.controller,
                Some(DamageSourceRef {
                    object,
                    version: creature.version,
                }),
            ))
        }
        GameEvent::Connived { object, player } => {
            Some((KeywordAction::Connive, player, Some(object)))
        }
        _ => None,
    }
}

/// "That many" and "that much" of this module's triggers.
pub(super) fn amount(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    match trigger {
        Trigger::CountersPut { .. } => counters_put(event, batch),
        Trigger::Performs { .. } => match event {
            GameEvent::PerformedWith { amount, .. } => Some(*amount),
            _ => None,
        },
        Trigger::DamageAtOnce { .. } => {
            damage_at_once(trigger, event, batch, state, you, context).map(|(sum, _)| sum)
        }
        _ => None,
    }
}

/// The sources of the damage: "those creatures".
pub(super) fn found(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<std::sync::Arc<Vec<DamageSourceRef>>> {
    damage_at_once(trigger, event, batch, state, you, context)
        .map(|(_, sources)| std::sync::Arc::new(sources))
}

pub(super) fn names(
    who: PlayerRel,
    player: PlayerId,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    crate::eval::players_for_source(who, state, you, Some(context.source))
        .is_some_and(|seats| seats.contains(&player))
}

/// How many counters the placement `event` begins puts on its permanent, or
/// nothing where `event` is a later row of it. One instruction that puts
/// counters of several kinds on a permanent writes a row for each kind, with
/// nothing but counters in between; a kind that comes a second time belongs
/// to the next placement.
pub(super) fn counters_put(event: &GameEvent, batch: &[JournalEntry]) -> Option<u32> {
    let GameEvent::CounterChanged {
        object, version, ..
    } = *event
    else {
        return None;
    };
    let at = super::event_groups::index_of_event(event, batch)?;
    let start = batch[..at]
        .iter()
        .rposition(|entry| !matches!(entry.event, GameEvent::CounterChanged { .. }))
        .map_or(0, |before| before + 1);
    let mut kinds: smallvec::SmallVec<[baylee_cards_dsl::CounterKind; 4]> =
        smallvec::SmallVec::new();
    let mut first = start;
    let mut sum = 0_u32;
    for (index, entry) in batch.iter().enumerate().skip(start) {
        let GameEvent::CounterChanged {
            object: other,
            version: incarnation,
            by: Some(_),
            kind,
            old,
            new,
            ..
        } = entry.event
        else {
            if matches!(entry.event, GameEvent::CounterChanged { .. }) {
                continue;
            }
            break;
        };
        if (other, incarnation) != (object, version) || new <= old {
            continue;
        }
        if kinds.is_empty() || kinds.contains(&kind) {
            if index > at {
                break;
            }
            kinds.clear();
            first = index;
            sum = 0;
        }
        kinds.push(kind);
        sum = sum.saturating_add(u32::from(new - old));
    }
    (first == at && sum > 0).then_some(sum)
}

/// The damage dealt at one time that `event` is the first matching row of:
/// its sum and its sources (CR 510.2, 120.3).
fn damage_at_once(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<(u32, Vec<DamageSourceRef>)> {
    let Trigger::DamageAtOnce {
        source: filter,
        to,
        combat,
        once,
    } = trigger
    else {
        return None;
    };
    let GameEvent::DamageDealt {
        source: here_source,
        target: here_target,
        is_combat,
        ..
    } = *event
    else {
        return None;
    };
    if combat.is_some_and(|wanted| wanted != is_combat) {
        return None;
    }
    let seats = match to {
        DealtTo::Player(who) => {
            crate::eval::players_for_source(*who, state, you, Some(context.source))?
        }
        DealtTo::PlayerOrPermanent(who, _) => {
            crate::eval::players_for_source(*who, state, you, Some(context.source))
                .unwrap_or_default()
        }
        // The damage was dealt a moment ago: the attacker's combat is still
        // on record, also when it has died of the same damage (CR 508.5).
        DealtTo::DefendingPlayer => here_source
            .and_then(|attacker| crate::combat::historical_defending_player(state, attacker))
            .into_iter()
            .collect(),
        DealtTo::Anything | DealtTo::Permanent(_) => Vec::new(),
    };
    let counts = |target: DamageTarget| match (to, target) {
        (DealtTo::Anything, _) => true,
        (
            DealtTo::Player(_) | DealtTo::PlayerOrPermanent(..) | DealtTo::DefendingPlayer,
            DamageTarget::Player(player),
        ) => seats.contains(&player),
        (
            DealtTo::Permanent(filter) | DealtTo::PlayerOrPermanent(_, filter),
            DamageTarget::Object(object),
        ) => state
            .object(object)
            .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context)),
        _ => false,
    };
    if !counts(here_target) {
        return None;
    }
    let at = super::event_groups::index_of_event(event, batch)?;
    let whose = match once {
        OncePer::SourceController => Some(
            super::matching::damage_source_at_event(state, batch.get(at), batch, here_source?)?
                .controller,
        ),
        _ => None,
    };
    let mut first = None;
    let mut sum = 0_u32;
    let mut sources = Vec::new();
    for index in dealt_together(batch, at, is_combat) {
        let entry = &batch[index];
        let GameEvent::DamageDealt {
            source: Some(source),
            target,
            amount,
            ..
        } = entry.event
        else {
            continue;
        };
        let same_group = match once {
            OncePer::Time | OncePer::SourceController => true,
            OncePer::Recipient => target == here_target,
            OncePer::Source => Some(source) == here_source,
            OncePer::Deal => Some(source) == here_source && target == here_target,
        };
        if amount == 0 || !same_group || !counts(target) {
            continue;
        }
        let Some(dealer) =
            super::matching::damage_source_at_event(state, Some(entry), batch, source).filter(
                |object| {
                    matches!(filter, Filter::Any)
                        || crate::eval::matches_damage_source_with_context(
                            filter, state, object, you, context,
                        )
                },
            )
        else {
            continue;
        };
        if whose.is_some_and(|controller| dealer.controller != controller) {
            continue;
        }
        if *first.get_or_insert(index) != at {
            return None;
        }
        sum = sum.saturating_add(amount);
        let dealer = DamageSourceRef {
            object: source,
            version: dealer.version,
        };
        if !sources.contains(&dealer) {
            sources.push(dealer);
        }
    }
    first.map(|_| (sum, sources))
}

/// The rows of the damage dealt at the same time as the one at `at`: a
/// step's combat damage (CR 510.2), or what one instruction dealt.
fn dealt_together(batch: &[JournalEntry], at: usize, combat: bool) -> Vec<usize> {
    let rows: Vec<usize> = batch
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            matches!(entry.event, GameEvent::DamageDealt { is_combat, .. } if is_combat == combat)
        })
        .map(|(index, _)| index)
        .collect();
    if combat {
        return rows;
    }
    let here = rows.iter().position(|&index| index == at).unwrap_or(0);
    let start = (0..=here)
        .rev()
        .find(|&row| !batch[rows[row]].same_damage)
        .unwrap_or(0);
    let end = (here + 1..rows.len())
        .find(|&row| !batch[rows[row]].same_damage)
        .unwrap_or(rows.len());
    rows[start..end].to_vec()
}
