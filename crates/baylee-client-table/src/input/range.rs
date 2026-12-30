//! Explain a rejected target using only the public reach of the chooser.
//! The engine's offer remains the authority on what may be chosen.
use super::{Duel, ObjectId, Phrase, Refusal, SelectionOutcome};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;

fn reach(duel: &Duel) -> Option<(baylee_view::EmperorTable, PlayerId)> {
    let choice = duel.interaction.as_ref()?;
    let Pending::ChooseTargets { player, .. } = choice.pending() else {
        return None;
    };
    if !choice.is_mine() {
        return None;
    }
    let ring = duel.view.as_ref()?.table?.emperor?;
    ring.limited.then_some((ring, *player))
}

pub(super) fn rejected_card(duel: &Duel, object: ObjectId) -> Option<Phrase> {
    let (ring, player) = reach(duel)?;
    let card = duel.view.as_ref()?.object(object)?;
    (!ring.in_range(player, card.controller)
        && !card
            .battle_protector
            .is_some_and(|p| ring.in_range(player, p)))
    .then_some(Phrase::EmperorOutOfRange)
}

/// Keep a rejected target press from moving the camera.
pub(super) fn aim_at(duel: &mut Duel, player: PlayerId) -> bool {
    let Some(choice) = duel.interaction.as_mut() else {
        return false;
    };
    if choice.toggle_player(player) != SelectionOutcome::Rejected {
        if duel.last_error == Some(Refusal::Said(Phrase::EmperorOutOfRange)) {
            duel.last_error = None;
        }
        return true;
    }
    if !matches!(choice.pending(), Pending::ChooseTargets { .. }) {
        return false;
    }
    if let Some((ring, chooser)) = reach(duel)
        && !ring.in_range(chooser, player)
    {
        duel.last_error = Some(Refusal::Said(Phrase::EmperorOutOfRange));
    }
    true
}
