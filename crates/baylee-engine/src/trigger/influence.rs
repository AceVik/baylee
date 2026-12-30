//! Which participants are part of the trigger event (CR 801.7).
use super::{event_groups, events, matching::trigger_looks_back};
use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::state::GameState;
use baylee_cards_dsl::Trigger;
use baylee_core::ids::{PlayerId, SeatSet};

pub(crate) fn observes(
    state: &GameState,
    you: PlayerId,
    seats: SeatSet,
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
) -> bool {
    let entry = || event_groups::index_of_event(event, batch).map(|i| &batch[i]);
    let sees = |id| state.object_in_range(you, id);
    match *event {
        GameEvent::ZoneChanged { object, .. } => {
            if trigger_looks_back(trigger)
                && let Some(departure) = entry().and_then(|e| e.departure.as_ref())
            {
                return seats.contains(departure.controller);
            }
            sees(object)
        }
        GameEvent::ObjectTapped { object, .. } | GameEvent::ObjectUntapped { object, .. } => {
            entry()
                .and_then(|e| e.tap_observation.as_ref())
                .map_or_else(|| sees(object), |tap| seats.contains(tap.controller))
        }
        // A creature becoming blocked is one event, even when none
        // of the creatures blocking it can be seen by the observer.
        GameEvent::BecameBlocker { object, attacker } => match trigger {
            Trigger::BecomesBlocked | Trigger::ControlledBecomesBlocked(_) => sees(attacker),
            Trigger::Blocks(_) => sees(object),
            _ => sees(attacker) && sees(object),
        },
        GameEvent::DamageDealt { source, target, .. } => {
            let from = source.is_none_or(|id| {
                state
                    .damage_source(id, entry().and_then(|e| e.damage_source_version))
                    .is_some_and(|o| seats.contains(o.controller))
            });
            from && match target {
                DamageTarget::Player(p) => seats.contains(p),
                DamageTarget::Object(id) => sees(id),
            }
        }
        GameEvent::BecameAttacker { object, .. } if matches!(trigger, Trigger::Attacks(_)) => {
            sees(object)
        }
        _ => {
            events::event_player_of(event).is_none_or(|p| seats.contains(p))
                && events::event_object_of(event).is_none_or(sees)
        }
    }
}
