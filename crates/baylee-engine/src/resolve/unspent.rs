//! "Target player loses all unspent mana" (Mana Short): each of them chooses
//! what it becomes instead, where more than one effect says so (CR 616.1).

use super::{AwaitingOp, Resolution};
use crate::choice::Pending;
use crate::state::{GameState, ManaTurns};
use baylee_core::ids::PlayerId;

/// `players` lose their unspent mana, the first of them after what they
/// `said`. Stops at the first question.
pub(super) fn lose(
    state: &mut GameState,
    res: &mut Resolution,
    players: Vec<PlayerId>,
    said: ManaTurns,
) -> Option<Pending> {
    let mut left = players.into_iter();
    while let Some(player) = left.next() {
        if let Some(color) = state.mana_turn_in_question(player, false, &said) {
            res.awaiting = Some(AwaitingOp::UnspentMana {
                player,
                color,
                said,
                others: left.collect(),
            });
            return Some(state.mana_turn_question(player, color));
        }
        state.lose_unspent_mana(player, &said);
    }
    None
}

/// The answer to that question; `None` asks it again of who is left in the
/// game, after a departure that may have taken an effect or the player away.
/// `None` when the question out is another one.
pub(super) fn answer(
    state: &mut GameState,
    res: &mut Resolution,
    yes: Option<bool>,
) -> Option<super::Flow> {
    let op = res
        .awaiting
        .take_if(|op| matches!(op, AwaitingOp::UnspentMana { .. }))?;
    let AwaitingOp::UnspentMana {
        player,
        color,
        mut said,
        mut others,
    } = op
    else {
        unreachable!("just matched")
    };
    if let Some(yes) = yes {
        said.say(player, color, yes);
    }
    others.insert(0, player);
    others.retain(|player| !state.has_left(*player));
    if let Some(pending) = lose(state, res, others, said) {
        return Some(super::Flow::Wait(pending));
    }
    res.pc += 1;
    Some(super::run(state, res))
}
