//! "Target player loses all unspent mana" (Mana Short): each of them chooses
//! what it becomes instead, where more than one effect says so (CR 616.1).

use super::{AwaitingOp, Resolution};
use crate::choice::Pending;
use crate::state::GameState;
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;

pub(super) fn lose(
    state: &mut GameState,
    res: &mut Resolution,
    players: Vec<PlayerId>,
) -> Option<Pending> {
    let mut left = players.into_iter();
    while let Some(player) = left.next() {
        if let Some(options) = state.unspent_mana_choice(player, false) {
            res.awaiting = Some(AwaitingOp::UnspentMana {
                player,
                others: left.collect(),
            });
            return Some(Pending::ChooseColor { player, options });
        }
        state.lose_unspent_mana(player, None);
    }
    None
}

pub(super) fn chosen(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    others: Vec<PlayerId>,
    color: ManaColor,
) -> Option<Pending> {
    state.lose_unspent_mana(player, Some(color));
    lose(state, res, others)
}
