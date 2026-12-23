//! Whom a creature attacks, for filters that ask for the player themself.

use baylee_core::ids::{Defender, PlayerId};

use crate::object::GameObject;
use crate::state::GameState;

/// The player `obj` is attacking, itself and not a planeswalker or a battle
/// (CR 508.1b). `None` for a creature that attacks nothing, attacks one of
/// those, or is another object by now (CR 400.7).
pub(crate) fn attacked_player(state: &GameState, obj: &GameObject) -> Option<PlayerId> {
    let live = state.object(obj.id)?;
    if live.version != obj.version {
        return None;
    }
    match state.combat.defender_of(obj.id)? {
        Defender::Player(player) => Some(player),
        Defender::Planeswalker(_) | Defender::Battle(_) => None,
    }
}
