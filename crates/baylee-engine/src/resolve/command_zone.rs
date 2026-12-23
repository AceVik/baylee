//! Objects an instruction puts into their owners' command zones
//! (`Effect::ToCommandZone`).

use super::{Resolution, wave15b};
use crate::event::Cause;
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::{ZoneLocation, ZonePosition};
use baylee_cards_dsl::DefinedObjects;

/// Every one of `cards` is found before the first one moves. No owner is
/// asked anything: only a hand or a library is replaced by the command zone
/// (CR 903.9b).
pub(super) fn send(state: &mut GameState, res: &Resolution, cards: DefinedObjects) {
    for card in wave15b::resolve_defined_objects(state, res, cards) {
        let Some(object) = state.object_mut(card.object) else {
            continue;
        };
        let owner = object.owner;
        object.kind = ObjectKind::Card;
        let _ = state.move_object(
            card.object,
            ZoneLocation::Command(owner),
            ZonePosition::Top,
            Cause::Effect,
        );
    }
}
