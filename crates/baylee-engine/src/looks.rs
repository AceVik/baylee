//! Who may look at a face-down permanent besides its controller (CR 708.5).

use crate::object::GameObject;
use crate::state::GameState;
use baylee_cards_dsl::Modifier;
use baylee_core::ids::PlayerId;

/// Whether an effect lets `viewer` look at the face-down permanent `object`:
/// "you may look at face-down creatures you don't control any time" (*Keeper
/// of the Lens*), or "look at target face-down creature" before (*Smoke
/// Teller*). Nobody but the effect's own controller learns anything from it.
#[must_use]
pub fn face_down_shown_to(state: &GameState, object: &GameObject, viewer: PlayerId) -> bool {
    object.zone == crate::zone::Zone::Battlefield
        && state.effects.iter().any(|fx| {
            matches!(fx.modifier, Modifier::MayLookAtFaceDown)
                && fx.controller == viewer
                && crate::effects::applies_to(state, fx, object)
        })
}
