//! "Whenever you tap an untapped creature an opponent controls"
//! (*Solitary Sanctuary*): who tapped it, and what it was as they did; and
//! where a land was played from.

use super::{event_groups, events, lane_triggers};
use crate::event::{GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::filter::ZoneRef;
use baylee_cards_dsl::{Filter, PlayerRel};
use baylee_core::ids::{ObjectId, PlayerId};

/// Whether `event`, `object` becoming tapped, is `who` tapping something that
/// matches `filter`: only where an effect told a player to.
#[allow(clippy::too_many_arguments)]
pub(super) fn matches(
    who: PlayerRel,
    filter: &Filter,
    object: ObjectId,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let Some(index) = event_groups::index_of_event(event, batch) else {
        return false;
    };
    let by = batch[index].tap_observation.and_then(|tap| tap.by);
    if !by.is_some_and(|by| lane_triggers::names(who, by, state, you, context)) {
        return false;
    }
    events::tap_subject_at_event(state, object, batch, index).is_some_and(
        |(subject, controller)| {
            if subject.controller == controller {
                return crate::eval::matches_with_context(filter, state, subject, you, context);
            }
            let mut subject = subject.clone();
            subject.controller = controller;
            crate::eval::matches_with_context(filter, state, &subject, you, context)
        },
    )
}

/// Whether the land `object`, whose playing is `event`, was in one of the
/// zones `from` as it was played, or anywhere where none is named. Playing it
/// put it onto the battlefield just before (CR 305.1).
pub(super) fn played_from(
    from: &[ZoneRef],
    object: ObjectId,
    event: &GameEvent,
    batch: &[JournalEntry],
) -> bool {
    if from.is_empty() {
        return true;
    }
    let played = event_groups::index_of_event(event, batch).unwrap_or(batch.len());
    let origin = batch[..played]
        .iter()
        .rev()
        .find_map(|entry| match entry.event {
            GameEvent::ZoneChanged {
                object: moved,
                from,
                to: Zone::Battlefield,
                ..
            } if moved == object => Some(from),
            _ => None,
        });
    origin.is_some_and(|zone| {
        from.iter()
            .any(|&named| event_groups::zone_ref_matches(named, zone))
    })
}
