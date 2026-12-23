//! Trigger conditions made of others: one ability for two events
//! ([`Trigger::AnyOf`]), one that triggers only once
//! ([`Trigger::OnlyOnce`]), and one trigger for permanents that become tapped
//! together ([`Trigger::OneOrMoreBecomeTapped`]) or get counters together
//! ([`Trigger::CountersPutTogether`]).
use baylee_cards_dsl::{Filter, Trigger};
use baylee_core::ids::{DamageSourceRef, PlayerId};

use super::matching;
use crate::event::{Cause, GameEvent, JournalEntry};
use crate::object::{GameObject, Rider};
use crate::state::GameState;
use crate::text_changes::RuleContext;

/// The alternative of [`Trigger::AnyOf`] this event is, so that everything
/// read off the event is read as that alternative reads it. Any other trigger
/// is its own only alternative.
pub(super) fn alternative<'a>(
    trigger: &'a Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> Option<&'a Trigger> {
    let Trigger::AnyOf(alternatives) = trigger else {
        return Some(trigger);
    };
    alternatives.iter().find(|alternative| {
        matching::hits_with_context(alternative, event, batch, state, context, you) > 0
    })
}

/// Whether the ability prints "this ability triggers only once".
pub(crate) const fn only_once(ability: &baylee_cards_dsl::AbilityDef) -> bool {
    use baylee_cards_dsl::AbilityDef;
    matches!(
        ability,
        AbilityDef::Triggered {
            trigger: Trigger::OnlyOnce(_),
            ..
        } | AbilityDef::ModalTriggered {
            trigger: Trigger::OnlyOnce(_),
            ..
        }
    )
}

const fn mark_of(ability_index: u32) -> (u16, u64) {
    let word = ability_index / 64;
    let word = if word > u16::MAX as u32 {
        u16::MAX
    } else {
        word as u16
    };
    (word, 1 << (ability_index % 64))
}

/// Whether the permanent's ability has had its one go. The mark is the one an
/// activated ability's "activate only once" leaves, on this permanent and
/// gone with it (CR 400.7).
pub(crate) fn had_its_go(object: &GameObject, ability_index: u32) -> bool {
    let (at, bit) = mark_of(ability_index);
    object.riders.iter().any(
        |rider| matches!(*rider, Rider::OncePerPermanentUsedMask { word, mask } if word == at && mask & bit != 0),
    )
}

/// Marks that go.
pub(crate) fn take_its_go(object: &mut GameObject, ability_index: u32) {
    let (at, bit) = mark_of(ability_index);
    let mark = object.riders.iter_mut().find_map(|rider| match rider {
        Rider::OncePerPermanentUsedMask { word, mask } if *word == at => Some(mask),
        _ => None,
    });
    if let Some(mask) = mark {
        *mask |= bit;
    } else {
        object.riders.push(Rider::OncePerPermanentUsedMask {
            word: at,
            mask: bit,
        });
    }
}

/// Whether `event` is the first permanent matching `filter` that becomes
/// tapped in its group: the taps of one cause with nothing between them but
/// what a declaration of attackers journals for each creature.
///
/// Two instructions that tap one after the other with nothing journalled in
/// between read as one, the limit the zone moves of a batch have as well.
pub(super) fn first_tapped_together(
    filter: &Filter,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> bool {
    let GameEvent::ObjectTapped { cause, .. } = *event else {
        return false;
    };
    let hit = |event: &GameEvent| {
        matching::becomes_tapped_matches(filter, event, batch, state, context, you)
    };
    if !hit(event) {
        return false;
    }
    let Some(at) = super::event_groups::index_of_event(event, batch) else {
        return true;
    };
    !batch[..at]
        .iter()
        .rev()
        .take_while(|entry| same_tapping(&entry.event, cause))
        .any(|entry| hit(&entry.event))
}

fn same_tapping(event: &GameEvent, cause: Cause) -> bool {
    match event {
        GameEvent::ObjectTapped { cause: why, .. } => *why == cause,
        GameEvent::BecameAttacker { .. } | GameEvent::PermanentExerted { .. } => true,
        _ => false,
    }
}

/// How many counters [`Trigger::CountersPutTogether`] hears where `event` is
/// the first of them, and nothing for the others put at the same time or for
/// any other trigger.
///
/// Together are counters of one kind with nothing journalled in between; a
/// permanent that gets that kind a second time gets it from the next
/// instruction.
///
/// Known limit: two instructions of one ability that follow each other and put
/// counters of the same kind on different permanents are two events (CR 608.2c)
/// and are heard here as one. The journal does not say where an instruction
/// ends, and the effects of the ability do not either: one printed instruction
/// can be several of them.
pub(super) fn counters_put_together(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> Option<u32> {
    let Trigger::CountersPutTogether { kind, by, filter } = trigger else {
        return None;
    };
    let is_counter = |event: &GameEvent| matches!(event, GameEvent::CounterChanged { .. });
    if !is_counter(event) {
        return None;
    }
    let at = super::event_groups::index_of_event(event, batch)?;
    let start = batch[..at]
        .iter()
        .rposition(|entry| !is_counter(&entry.event))
        .map_or(0, |before| before + 1);
    let mut reached: smallvec::SmallVec<[DamageSourceRef; 8]> = smallvec::SmallVec::new();
    let (mut first, mut sum) = (None, 0_u32);
    for (index, entry) in batch.iter().enumerate().skip(start) {
        let GameEvent::CounterChanged {
            object,
            version,
            by: placer,
            kind: what,
            old,
            new,
            ..
        } = entry.event
        else {
            break;
        };
        let Some(placer) = placer.filter(|_| what == *kind && new > old) else {
            continue;
        };
        let receiver = DamageSourceRef { object, version };
        if reached.contains(&receiver) {
            if index > at {
                break;
            }
            reached.clear();
            (first, sum) = (None, 0);
        }
        reached.push(receiver);
        let heard = crate::eval::players_for_source(*by, state, you, Some(context.source))
            .is_some_and(|seats| seats.contains(&placer))
            && state.source_object(receiver).is_some_and(|object| {
                crate::eval::matches_with_context(filter, state, object, you, context)
            });
        if heard {
            first = first.or(Some(index));
            sum = sum.saturating_add(u32::from(new - old));
        }
    }
    (first == Some(at)).then_some(sum)
}
