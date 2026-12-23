//! What a player suffers another way ([`Modifier::DoesInstead`], CR 614.1a),
//! asked where it happens.

use super::GameState;
use baylee_cards_dsl::{DeedInstead, Modifier};
use baylee_core::ids::PlayerId;

impl GameState {
    /// The life `player` loses where they would lose `loss`: twice as much
    /// for each effect that says so.
    pub(crate) fn life_lost_instead(&self, player: PlayerId, loss: i32) -> i32 {
        if !self.effects.may_change_player_or_sba_rules() {
            return loss;
        }
        self.effects
            .iter()
            .filter(|fx| {
                let Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife { who }) = fx.modifier
                else {
                    return false;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|players| players.contains(&player))
            })
            .take(31)
            .fold(loss, |loss, _| loss.saturating_mul(2))
    }
}
