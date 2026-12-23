//! "If that spell would be put into a graveyard, … instead"
//! ([`Effect::InsteadOfGraveyard`]): the spell carries where its card goes,
//! and every way from the stack to a graveyard reads it.
//!
//! [`Effect::InsteadOfGraveyard`]: baylee_cards_dsl::Effect::InsteadOfGraveyard

use super::{GameState, Resolution, TargetSpec, zones};
use crate::object::Rider;
use baylee_cards_dsl::SpellDetour;

pub(super) fn exec(state: &mut GameState, res: &Resolution, spell: TargetSpec, to: SpellDetour) {
    let rider = match to {
        SpellDetour::Exile => Rider::ExileInsteadOfGraveyard,
        SpellDetour::LibraryBottom => Rider::BottomInsteadOfGraveyard,
    };
    for id in zones::moving_objects(state, res, spell) {
        if let Some(object) = state.object_mut(id)
            && object.zone == crate::zone::Zone::Stack
            && !object.riders.contains(&rider)
        {
            object.riders.push(rider);
        }
    }
}
