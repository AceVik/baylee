//! Effects of the lane "mixed2".

use super::{Resolution, players_of};
use crate::state::GameState;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{PlayerRel, SearchDest};
use baylee_core::ids::{ObjectId, PlayerId};

/// "Exile all but the bottom card of target player's library": the cards are
/// fixed for every library before the first of them moves, and a library with
/// no more than `keep` cards loses none.
pub(super) fn exile_all_but_bottom(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    keep: u32,
    face_down: bool,
) {
    let keep = usize::try_from(keep).unwrap_or(usize::MAX);
    let cards: Vec<(PlayerId, ObjectId)> = players_of(who, state, res.controller, res)
        .into_iter()
        .flat_map(|player| {
            let library = state.zones.list(ZoneLocation::Library(player));
            // The top of a library is the end of its list.
            library
                .iter()
                .skip(keep)
                .rev()
                .map(move |&card| (player, card))
                .collect::<Vec<_>>()
        })
        .collect();
    for (player, card) in cards {
        if face_down {
            super::hidden_exile::exile_unseen(state, res, card);
        } else {
            super::search::put_found(state, player, card, SearchDest::Exile);
        }
    }
}

/// "Activate only if …" on a loyalty ability (CR 602.5b): whether what its first
/// effect asks for holds.
pub(crate) fn activation_allowed(
    state: &GameState,
    you: PlayerId,
    source: ObjectId,
    effects: &[baylee_cards_dsl::Effect],
) -> bool {
    match effects.first() {
        Some(baylee_cards_dsl::Effect::ActivateOnlyIf { condition }) => {
            crate::eval::condition_holds(state, you, source, *condition)
        }
        _ => true,
    }
}
