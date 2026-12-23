//! The top cards of a library, as an instruction names them again after they
//! were looked at.

use baylee_cards_dsl::Effect;
use baylee_core::ids::{ObjectId, PlayerId};

use super::Resolution;
use super::awaiting::{AwaitingOp, LifePaymentOutcome};
use crate::state::GameState;
use crate::zone::ZoneLocation;

impl Resolution {
    /// The cards a player has just looked at and is offered to put away for
    /// life ("you may pay 1 life, put those cards on the bottom …"): they stay
    /// in view of that player while they decide, the top one last.
    pub(crate) fn at_stake<'a>(
        &self,
        state: &'a GameState,
        asked: Option<PlayerId>,
    ) -> Option<&'a [ObjectId]> {
        let Some(AwaitingOp::PlayerMayPayLife {
            player,
            outcome: LifePaymentOutcome::Then([Effect::TopToBottomInAnyOrder { count }, ..]),
            ..
        }) = &self.awaiting
        else {
            return None;
        };
        if *player != self.controller || asked != Some(*player) {
            return None;
        }
        let library = state.zones.list(ZoneLocation::Library(*player));
        library.get(library.len().saturating_sub(usize::from(*count))..)
    }
}

/// The top `count` cards of `player`'s library, the top one first.
pub(super) fn top(state: &GameState, player: PlayerId, count: u8) -> Vec<ObjectId> {
    let library = state.zones.list(ZoneLocation::Library(player));
    library
        .iter()
        .rev()
        .take(usize::from(count))
        .copied()
        .collect()
}
