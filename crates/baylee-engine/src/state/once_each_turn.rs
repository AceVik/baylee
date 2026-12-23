//! Whether a player has taken the action a triggered ability limits with "Do
//! this only once each turn." (CR 603.2h).

use baylee_core::ids::{DamageSourceRef, PlayerId};

use super::GameState;

impl GameState {
    /// Whether `player` has taken the action of the ability `key` names this
    /// turn. The rule asks about its source's controller, so a permanent that
    /// changed sides offers its new controller the action once more.
    pub(crate) fn once_each_turn_taken(
        &self,
        key: (DamageSourceRef, u32),
        player: PlayerId,
    ) -> bool {
        self.ability_fires.get(&key).is_some_and(|taken| {
            // COMPAT(rules_revision 6): below it the action was taken for
            // whoever controls the permanent.
            self.rules_revision < 6 || taken & Self::once_each_turn_bit(player) != 0
        })
    }

    /// Records that `player` takes that action now.
    pub(crate) fn take_once_each_turn(&mut self, key: (DamageSourceRef, u32), player: PlayerId) {
        // COMPAT(rules_revision 6): below it the tally is a plain 1.
        let bit = if self.rules_revision < 6 {
            1
        } else {
            Self::once_each_turn_bit(player)
        };
        *self.ability_fires.entry(key).or_insert(0) |= bit;
    }

    /// The seat's place in the tally, which holds one bit a player.
    const fn once_each_turn_bit(player: PlayerId) -> u32 {
        1 << player.get()
    }
}
