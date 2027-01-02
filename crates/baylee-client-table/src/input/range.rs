//! Explain a rejected target from what the chooser can read anyway: the
//! public reach of an Emperor table, and whose permanents the question's own
//! words take. The engine's offer remains the authority on what may be chosen.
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
    out_of_range(duel, object).or_else(|| somebody_elses(duel, object))
}

fn out_of_range(duel: &Duel, object: ObjectId) -> Option<Phrase> {
    let (ring, player) = reach(duel)?;
    let card = duel.view.as_ref()?.object(object)?;
    (!ring.in_range(player, card.controller)
        && !card
            .battle_protector
            .is_some_and(|p| ring.in_range(player, p)))
    .then_some(Phrase::EmperorOutOfRange)
}

/// The card is on the wrong side of the table for what the question says:
/// one's own permanent for Cyclonic Rift's "you don't control".
fn somebody_elses(duel: &Duel, object: ObjectId) -> Option<Phrase> {
    use baylee_client_core::targeting::{Whose, whose};
    let choice = duel.interaction.as_ref()?;
    if !choice.is_mine() || choice.selectable().contains(&object) {
        return None;
    }
    let Pending::ChooseTargets {
        reason: baylee_engine::choice::TargetPrompt::Targets,
        ..
    } = choice.pending()
    else {
        return None;
    };
    let view = duel.view.as_ref()?;
    let card = view.battlefield.iter().find(|card| card.id == object)?;
    let yours = card.controller == baylee_client_core::decision::resource_player(view);
    match whose(view.targeting.as_ref()?)? {
        Whose::Theirs if yours => Some(Phrase::TargetMustBeTheirs),
        Whose::Yours if !yours => Some(Phrase::TargetMustBeYours),
        _ => None,
    }
}

/// Keep a rejected target press from moving the camera.
pub(super) fn aim_at(duel: &mut Duel, player: PlayerId) -> bool {
    let Some(choice) = duel.building() else {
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
