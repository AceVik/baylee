//! `Effect::SecretlyChooseSacrifice`: "you and target opponent each secretly
//! choose a creature that player controls. Then those choices are revealed,
//! and that player sacrifices those creatures."
//!
//! The players choose one after the other (CR 101.4), and what an earlier one
//! chose stays in the suspended operation: `Resolution::held_choices`, which
//! every seat is shown for an open choice, leaves this one out, and the
//! journal learns every choice only once the last one is made. A player who
//! has to choose is offered the same permanents whatever was chosen before.

use baylee_cards_dsl::{Filter, PlayerRel};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::{AwaitingOp, Resolution, chosen, players_of};
use crate::choice::{ChoicePrompt, Pending};
use crate::event::{ChosenAction, GameEvent};
use crate::state::GameState;

/// A round of secret choices that waits for its next player.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SecretSacrifice {
    /// Whose permanents they are, and who sacrifices them.
    from: PlayerId,
    /// What may be chosen.
    filter: &'static Filter,
    /// Who is asked now.
    asked: PlayerId,
    /// Who is asked after that.
    remaining: Vec<PlayerId>,
    /// What was chosen so far, by whom. Told to nobody.
    chosen: Vec<(PlayerId, DamageSourceRef)>,
}

/// Asks the first of `choosers`. Nothing happens where `from` controls
/// nothing the filter matches. What can't be sacrificed may still be chosen:
/// the choice is not part of the sacrifice, as it is in "sacrifices a
/// creature of their choice", and the permanent then stays.
pub(super) fn start(
    state: &GameState,
    res: &mut Resolution,
    choosers: PlayerRel,
    from: PlayerRel,
    filter: &'static Filter,
) -> Option<Pending> {
    let from = *players_of(from, state, res.controller, res).first()?;
    let mut remaining = players_of(choosers, state, res.controller, res);
    chosen::order_apnap(state, &mut remaining);
    ask(state, res, from, filter, remaining, &mut Vec::new())
}

/// The question to the next chooser, which takes `chosen` with it; `None`
/// leaves it when nobody is left to ask.
fn ask(
    state: &GameState,
    res: &mut Resolution,
    from: PlayerId,
    filter: &'static Filter,
    mut remaining: Vec<PlayerId>,
    chosen: &mut Vec<(PlayerId, DamageSourceRef)>,
) -> Option<Pending> {
    remaining.retain(|seat| !state.has_left(*seat));
    if remaining.is_empty() {
        return None;
    }
    let options = chosen::options(state, from, filter, res.controller, res.source);
    if options.is_empty() {
        return None;
    }
    let asked = remaining.remove(0);
    res.awaiting = Some(AwaitingOp::SecretSacrifice(Box::new(SecretSacrifice {
        from,
        filter,
        asked,
        remaining,
        chosen: std::mem::take(chosen),
    })));
    Some(Pending::ChooseCards {
        player: asked,
        options,
        min: 1,
        max: 1,
        prompt: ChoicePrompt::SacrificeFor { player: from },
        total: None,
    })
}

/// Keeps one player's choice and asks the next; after the last one reveals
/// them all and has the permanents sacrificed together.
pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    round: SecretSacrifice,
    picked: &[ObjectId],
) -> Option<Pending> {
    let SecretSacrifice {
        from,
        filter,
        asked,
        remaining,
        chosen: mut held,
    } = round;
    if let Some(pick) = picked.first().and_then(|id| state.source_identity(*id)) {
        held.push((asked, pick));
    }
    if let Some(next) = ask(state, res, from, filter, remaining, &mut held) {
        return Some(next);
    }
    let mut victims: Vec<ObjectId> = Vec::new();
    for (player, pick) in held {
        state.journal.record(GameEvent::CardsChosen {
            player,
            cards: vec![pick.object],
            action: ChosenAction::Sacrifice,
        });
        let still = state.object(pick.object).is_some_and(|object| {
            object.version == pick.version
                && object.zone == crate::zone::Zone::Battlefield
                && object.controller == from
        });
        if still && !victims.contains(&pick.object) {
            victims.push(pick.object);
        }
    }
    let _ = super::sacrifice_in_resolution(state, res, &victims, Some(res.controller));
    None
}
