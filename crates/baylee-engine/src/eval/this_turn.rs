//! What an object did, or had done to it, this turn, read off the records the
//! turn keeps anyway.

use baylee_core::ids::{ObjectId, PlayerId};

use crate::event::{DamageTarget, GameEvent};
use crate::object::GameObject;
use crate::state::GameState;

/// Whether `obj`, as the object it is (CR 400.7), was exerted this turn.
pub(super) fn exerted(state: &GameState, obj: &GameObject) -> bool {
    state
        .journal
        .entries()
        .iter()
        .rev()
        .take_while(|entry| match entry.event {
            GameEvent::TurnStarted { .. } => false,
            // What came before it moved here was another object.
            GameEvent::ZoneChanged { object, .. } => object != obj.id,
            _ => true,
        })
        .any(|entry| {
            matches!(entry.event, GameEvent::PermanentExerted { object, .. } if object == obj.id)
        })
}

/// Whether `source`, as the object it is or last was on the battlefield, dealt
/// combat damage to `player` this turn.
pub(super) fn source_hit(state: &GameState, source: ObjectId, player: PlayerId) -> bool {
    super::last_battlefield_version(state, source).is_some_and(|version| {
        state.per_turn.damage_log.iter().any(|entry| {
            entry.combat
                && entry.amount > 0
                && entry.source.object == source
                && entry.source.version == version
                && entry.to == DamageTarget::Player(player)
        })
    })
}
