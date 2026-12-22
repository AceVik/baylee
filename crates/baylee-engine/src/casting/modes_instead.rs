//! "Choose one. If you control a commander as you cast this spell, you may
//! choose both instead" (`FaceDef::modes_instead`).
//!
//! How many modes the spell chooses is settled as they are announced (CR
//! 601.2b): with the condition true then, every set the higher count allows is
//! offered as a set, a single mode among them, exactly as a card that prints
//! that count offers them. Nothing asks again later, so losing the commander in
//! response changes nothing, and a copy has the modes the spell has (CR 700.2g).

use crate::state::GameState;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{Condition, FaceDef, ModeCount};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;

/// The count `player` chooses modes by, casting this face of `card` now:
/// `printed`, or what the face says instead.
pub(crate) fn modes_now(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &FaceDef,
    printed: ModeCount,
) -> ModeCount {
    let holds = |condition| match condition {
        // Its modes are chosen with the card on the stack (CR 601.2a), so one
        // cast from the graveyard is not among the cards there.
        Condition::GraveyardTypesAtLeast(least) => {
            state
                .zones
                .list(ZoneLocation::Graveyard(player))
                .iter()
                .filter(|&&id| id != card)
                .filter_map(|&id| state.object(id).filter(|object| object.is_card()))
                .fold(TypeSet::EMPTY, |types, object| {
                    types.union(object.characteristics().types)
                })
                .bits()
                .count_ones()
                >= u32::from(least)
        }
        condition => crate::eval::condition_holds(state, player, card, condition),
    };
    face.modes_instead
        .filter(|instead| holds(instead.condition))
        .map_or(printed, |instead| instead.choose)
}
