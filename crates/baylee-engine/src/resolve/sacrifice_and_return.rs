//! "That player simultaneously sacrifices the artifact and returns the artifact
//! card to the battlefield" (`Effect::SacrificeAndReturnTogether`).

use super::{Resolution, reanimation, subjects};
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::Zone;

/// The pair has to be what the targets said, still: a target that became
/// illegal is gone from its list (CR 608.2b), and a permanent that changed
/// hands is not controlled by the player whose graveyard the card is in. Then
/// neither half happens.
pub(super) fn run(state: &mut GameState, res: &Resolution) {
    let (&[permanent], &[card]) = (res.targets.as_slice(), res.second_targets.as_slice()) else {
        return;
    };
    let Some(permanent) = subjects::target(state, res, permanent)
        .filter(|reference| subjects::on_battlefield(state, *reference))
    else {
        return;
    };
    let Some(player) = state.object(permanent.object).map(|o| o.controller) else {
        return;
    };
    let in_their_graveyard = state
        .object(card)
        .is_some_and(|o| o.zone == Zone::Graveyard && o.owner == player && o.is_card());
    if !in_their_graveyard || state.has_left(player) {
        return;
    }
    state.entries.set_putter(player);
    state.entries.stage_simultaneous(&[card]);
    // One half that is impossible leaves the other (CR 101.3).
    if state.can_be_sacrificed(permanent.object, Some(res.controller)) {
        state.entries.sacrifice_as_staged_enter(player, permanent);
    }
    reanimation::return_card(state, card, player, true, None);
    if !state.entries.contains(card) {
        // It can't enter. The entry step after this effect still makes the
        // sacrifice.
        state.entries.unstage(card);
        if let Some(object) = state
            .object_mut(card)
            .filter(|object| object.zone == Zone::Graveyard)
        {
            object.kind = ObjectKind::Card;
        }
    }
}
