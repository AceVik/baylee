//! What the state remembers for the cards of the lane "mixed2".

use super::GameState;
use baylee_core::ids::PlayerId;
use baylee_core::types::TypeSet;

impl GameState {
    /// Writes down the total power each player's creatures attack with, once
    /// for a declaration of attackers and with everything that attacking itself
    /// changed about them. Nothing where no card asks.
    pub(crate) fn record_attack_power(&mut self) {
        if !self.per_turn.attack_powers.tracked {
            return;
        }
        let mut totals: smallvec::SmallVec<[(PlayerId, i32); 2]> = smallvec::SmallVec::new();
        for info in self.combat.attackers() {
            let Some(object) = self.object(info.creature) else {
                continue;
            };
            let traits = object.characteristics();
            if !traits.types.contains(TypeSet::CREATURE) {
                continue;
            }
            let power = i32::from(traits.power.unwrap_or(0));
            match totals
                .iter_mut()
                .find(|(player, _)| *player == object.controller)
            {
                Some((_, total)) => *total = total.saturating_add(power),
                None => totals.push((object.controller, power)),
            }
        }
        self.per_turn.attack_powers.items.extend(totals);
    }

    /// Whether the attack just declared is the first this turn in which the
    /// creatures of `player` had at least this total power.
    pub(crate) fn first_attack_of_power(&self, player: PlayerId, least: u32) -> bool {
        let mut enough = self
            .per_turn
            .attack_powers
            .items
            .iter()
            .filter(|(who, _)| *who == player)
            .map(|(_, total)| i64::from(*total) >= i64::from(least))
            .rev();
        enough.next() == Some(true) && !enough.any(|earlier| earlier)
    }
}
