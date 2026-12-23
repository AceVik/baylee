//! "Whenever [a permanent] becomes tapped …, if it's the first time that
//! [permanent] has become tapped this turn"
//! ([`Trigger::BecomesTappedFirstTimeEachTurn`]).
//!
//! [`Trigger::BecomesTappedFirstTimeEachTurn`]: baylee_cards_dsl::Trigger::BecomesTappedFirstTimeEachTurn

use baylee_core::ids::DamageSourceRef;

use crate::event::{GameEvent, JournalEntry};
use crate::state::GameState;

/// The permanent that became tapped in entry `index`, as the object it was
/// then: one that left and came back is another (CR 400.7).
fn tapped_at(state: &GameState, batch: &[JournalEntry], index: usize) -> Option<DamageSourceRef> {
    let GameEvent::ObjectTapped { object, .. } = batch.get(index)?.event else {
        return None;
    };
    let (tapped, _) = super::events::tap_subject_at_event(state, object, batch, index)?;
    Some(DamageSourceRef {
        object: tapped.id,
        version: tapped.version,
    })
}

/// Whether entry `index` is the first this turn in which its permanent became
/// tapped.
pub(super) fn is_first(state: &GameState, batch: &[JournalEntry], index: usize) -> bool {
    tapped_at(state, batch, index).is_some_and(|tapped| {
        !state.per_turn.tapped_this_turn.items.contains(&tapped)
            && !(0..index).any(|before| tapped_at(state, batch, before) == Some(tapped))
    })
}

/// Remembers what became tapped after `since`, if any card in the game asks.
pub(crate) fn record(state: &mut GameState, since: u64) {
    if !state.per_turn.tapped_this_turn.tracked {
        return;
    }
    let entries = state.journal.entries();
    let batch = &entries[entries.partition_point(|entry| entry.seq <= since)..];
    let tapped: Vec<DamageSourceRef> = (0..batch.len())
        .filter_map(|index| tapped_at(state, batch, index))
        .collect();
    let items = &mut state.per_turn.tapped_this_turn.items;
    for object in tapped {
        if !items.contains(&object) {
            items.push(object);
        }
    }
}
