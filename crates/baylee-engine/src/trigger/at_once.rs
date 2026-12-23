//! Triggers about what several objects do at one time ([`Trigger::AtOnce`]),
//! and about a mana ability that resolves: events that need more than one
//! journal row to tell them apart.

use super::event_groups::{defender_matches, index_of_event};
use crate::event::{GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{AtOnce, Filter, Trigger};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// Whether `event` sets off one of this module's triggers. A group answers on
/// its first matching row.
pub(super) fn matches(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match (trigger, event) {
        (Trigger::AtOnce { .. }, _) => group(trigger, event, batch, state, you, context).is_some(),
        (
            Trigger::ManaAbilityResolves(filter),
            GameEvent::ManaProduced {
                source: Some(source),
                ..
            },
        ) => {
            mana_of_ability(event, batch, state).is_some()
                && fits(filter, *source, state, you, context)
        }
        _ => false,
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
        Trigger::AtOnce { .. } => group(trigger, event, batch, state, you, context)
            .map(|found| u32::try_from(found.len()).unwrap_or(u32::MAX)),
        Trigger::ManaAbilityResolves(_) => mana_of_ability(event, batch, state),
        _ => None,
    }
}

/// The player whose creatures attack, of [`Trigger::AtOnce`].
pub(super) fn player(entry: &JournalEntry, state: &GameState) -> Option<PlayerId> {
    let (GameEvent::AttackerUnblocked { object } | GameEvent::BecameAttacker { object, .. }) =
        entry.event
    else {
        return None;
    };
    state
        .object_or_departed(object)
        .map(|attacker| attacker.controller)
        .or(Some(state.turn.active))
}

/// "Those creatures": every object of the group, where `event` is the row of
/// the first of them (CR 603.2c).
pub(super) fn group(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<Vec<DamageSourceRef>> {
    let Trigger::AtOnce { what, filter } = trigger else {
        return None;
    };
    let member = |entry: &JournalEntry| {
        let attacker = attacker_of(*what, &entry.event, state, you, context)?;
        fits(filter, attacker, state, you, context)
            .then(|| state.source_identity(attacker))
            .flatten()
    };
    let at = index_of_event(event, batch)?;
    member(&batch[at])?;
    let whose = player(&batch[at], state);
    let mut found: Vec<DamageSourceRef> = Vec::new();
    // A declaration fills its batch alone, but for what a later step adds.
    for index in declaration_around(batch, at) {
        let Some(creature) = member(&batch[index]) else {
            continue;
        };
        if player(&batch[index], state) != whose {
            continue;
        }
        if index < at {
            return None;
        }
        if !found.contains(&creature) {
            found.push(creature);
        }
    }
    Some(found)
}

/// The attacker `event` says this of, where it attacks what `what` names.
fn attacker_of(
    what: AtOnce,
    event: &GameEvent,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<ObjectId> {
    let (whom, object, defending) = match (what, event) {
        (AtOnce::Attack(whom), GameEvent::BecameAttacker { object, defending }) => {
            (whom, *object, *defending)
        }
        (AtOnce::AttackUnblocked(whom), GameEvent::AttackerUnblocked { object }) => {
            (whom, *object, state.combat.defender_of(*object)?)
        }
        _ => return None,
    };
    defender_matches(whom, defending, state, you, context.source).then_some(object)
}

/// The rows of one declaration around `at`.
fn declaration_around(batch: &[JournalEntry], at: usize) -> std::ops::Range<usize> {
    let ends = |entry: &JournalEntry| {
        matches!(
            entry.event,
            GameEvent::StackObjectResolved { .. } | GameEvent::StepChanged { .. }
        )
    };
    let start = batch[..at].iter().rposition(ends).map_or(0, |end| end + 1);
    let end = batch[at + 1..]
        .iter()
        .position(ends)
        .map_or(batch.len(), |after| at + 1 + after);
    start..end
}

fn fits(
    filter: &Filter,
    object: ObjectId,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    state
        .object_or_departed(object)
        .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context))
}

/// The mana one resolution of a mana ability made, where `event` is the first
/// of its rows. Mana that a spell or an ability on the stack makes is none
/// (CR 605.1).
fn mana_of_ability(event: &GameEvent, batch: &[JournalEntry], state: &GameState) -> Option<u32> {
    let GameEvent::ManaProduced {
        source: Some(source),
        ..
    } = *event
    else {
        return None;
    };
    let made_by = |entry: &JournalEntry| match entry.event {
        GameEvent::ManaProduced {
            source: Some(other),
            amount,
            ..
        } if other == source => Some(u32::from(amount)),
        _ => None,
    };
    let at = index_of_event(event, batch)?;
    if at > 0 && made_by(&batch[at - 1]).is_some() {
        return None;
    }
    let entries = state.journal.entries();
    let before = &entries[..entries.partition_point(|entry| entry.seq < batch[at].seq)];
    // The last ability activated before the mana was made: a mana ability
    // resolves at once (CR 605.3b), any other waits on the stack.
    let of_a_mana_ability = before.iter().rev().find_map(|entry| match entry.event {
        GameEvent::AbilityActivated { mana_ability, .. } => Some(mana_ability),
        GameEvent::StackObjectResolved { .. } | GameEvent::StepChanged { .. } => Some(false),
        _ => None,
    });
    (of_a_mana_ability == Some(true)).then(|| {
        batch[at..]
            .iter()
            .map_while(made_by)
            .fold(0, u32::saturating_add)
    })
}
