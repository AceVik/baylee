//! What a player leaves to chance ([`KeywordAction::LeaveToChance`]): cards
//! discarded at random, coins flipped (CR 705), dice rolled (CR 706).

use crate::event::GameEvent;
use crate::state::GameState;
use baylee_cards_dsl::{KeywordAction, Trigger};
use baylee_core::ids::PlayerId;

impl GameState {
    /// `player` leaves something to chance, once for however many cards,
    /// coins or dice. Journaled only while something watches for it, and the
    /// answer is whether it was.
    pub(crate) fn note_chance(&mut self, player: PlayerId) -> bool {
        let watched = self.has_trigger_observer(|trigger| {
            matches!(
                trigger,
                Trigger::Performs {
                    action: KeywordAction::LeaveToChance,
                    ..
                }
            )
        });
        if watched {
            self.journal.record(GameEvent::Performed {
                action: KeywordAction::LeaveToChance,
                player,
                object: None,
            });
        }
        watched
    }

    /// Each of these players discards the cards chosen at random for them.
    pub(crate) fn note_random_discards(
        &mut self,
        discards: &[(baylee_core::ids::ObjectId, PlayerId)],
    ) {
        for (at, &(_, player)) in discards.iter().enumerate() {
            if discards[..at].iter().all(|&(_, other)| other != player) {
                self.note_chance(player);
            }
        }
    }
}
