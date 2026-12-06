//! What a seat has learnt of its own opening mulligans.
//!
//! The question (`Pending::Mulligan`) says how many mulligans the seat has
//! taken and whether the *next* one is free, and nothing about how many cards
//! keeping *this* hand costs. "Keep this hand? (2 taken)" left the player to
//! work out the table's free mulligans themselves, and a ranked duel gives
//! one (owner, 06.12.2026). The engine counts the cost as the mulligans taken
//! less the table's free ones (CR 103.5, `Engine::mulligan_bottom_count`),
//! and the questions themselves spell the free ones out: the next mulligan is
//! free exactly while fewer than that many were taken. A seat that saw every
//! question from its first one has seen each free one say so, which is all
//! the count needs. A seat that joined in the middle (a reconnect) missed
//! some, and says so by knowing nothing.

use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;

/// The opening-mulligan questions one seat has been asked this game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MulliganTally {
    /// The mulligans taken, as the last question said.
    last: Option<u8>,
    /// Whether every question from the first one was seen.
    whole: bool,
    /// How many of them said the next mulligan was free.
    free: u8,
}

impl MulliganTally {
    /// Takes in a question; anything but `seat`'s own mulligan question is
    /// left alone, and the same question sent again counts once.
    pub fn observe(&mut self, pending: &Pending, seat: PlayerId) {
        let Pending::Mulligan {
            player,
            taken,
            next_is_free,
            ..
        } = pending
        else {
            return;
        };
        if *player != seat || self.last == Some(*taken) {
            return;
        }
        if *taken == 0 {
            *self = Self {
                last: None,
                whole: true,
                free: 0,
            };
        } else if self.last != Some(taken - 1) {
            self.whole = false;
        }
        self.last = Some(*taken);
        if *next_is_free {
            self.free = self.free.saturating_add(1);
        }
    }

    /// The cards keeping puts on the bottom with `taken` mulligans taken, or
    /// `None` where a question of this seat's was not seen.
    #[must_use]
    pub fn bottom(&self, taken: u8) -> Option<u8> {
        (self.whole && self.last == Some(taken)).then(|| taken.saturating_sub(self.free))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(taken: u8, next_is_free: bool) -> Pending {
        Pending::Mulligan {
            player: PlayerId::new(0),
            taken,
            next_is_free,
            can_take: true,
        }
    }

    fn seen(free: u8, taken: u8) -> MulliganTally {
        let mut tally = MulliganTally::default();
        for t in 0..=taken {
            let question = asked(t, t < free);
            tally.observe(&question, PlayerId::new(0));
            // A view sent again re-sends its question.
            tally.observe(&question, PlayerId::new(0));
        }
        tally
    }

    /// The count is the engine's: the mulligans taken less the free ones.
    #[test]
    fn keeping_costs_the_mulligans_taken_less_the_free_ones() {
        for free in 0..=3 {
            for taken in 0..=5 {
                assert_eq!(
                    seen(free, taken).bottom(taken),
                    Some(taken.saturating_sub(free)),
                    "{free} free, {taken} taken"
                );
            }
        }
    }

    #[test]
    fn a_missed_question_knows_nothing_and_another_seat_is_not_counted() {
        let mut joined = MulliganTally::default();
        joined.observe(&asked(2, false), PlayerId::new(0));
        assert_eq!(joined.bottom(2), None);
        let mut tally = seen(1, 1);
        tally.observe(
            &Pending::Mulligan {
                player: PlayerId::new(1),
                taken: 2,
                next_is_free: false,
                can_take: true,
            },
            PlayerId::new(0),
        );
        assert_eq!(tally.bottom(1), Some(0));
        assert_eq!(tally.bottom(2), None, "not this seat's question");
    }
}
