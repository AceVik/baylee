//! The moment the Ring tempts somebody (CR 701.54a), read off two views.
//!
//! The engine sends whole views and no events, so a temptation is a seat's
//! count that rose between two of them, as a life total's change is
//! ([`crate::lifeflash`], which says why the clock lives beside the view and
//! not in the plate it is drawn on). The count is the raw one, which goes on
//! past the fourth ability: a fifth temptation chooses a bearer too and is
//! shown like the first.
//!
//! One quiet sign: a ring that grows once out of the seat's own mark, or,
//! where the player wants nothing to move, the number tinted for a moment.

use baylee_core::ids::PlayerId;
use baylee_view::SeatView;

/// How long the ring grows, in seconds.
pub const GROWTH: f32 = 0.6;
/// How long the number stands tinted where nothing may move, in seconds.
pub const TINTED: f32 = 1.2;
/// How long the next seat's sign waits for the one before it, where one view
/// brought several.
pub const APART: f32 = 0.15;
/// The ring's size when it starts, that of the mark it leaves, and at the
/// end, in interface pixels.
pub const SIZE: [f32; 2] = [12.0, 48.0];
/// How strong the ring is when it starts.
pub const ALPHA: f32 = 0.55;
/// How strong the tint under the number is.
pub const TINT: f32 = 0.20;

/// A seat the Ring has just tempted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sign {
    /// Whose Ring.
    pub seat: PlayerId,
    /// Seconds since it began; below zero while it waits its turn.
    age: f32,
}

impl Sign {
    /// The growing ring now: its size in interface pixels and its alpha.
    /// `None` before it begins and once it has faded.
    #[must_use]
    pub fn ring(&self) -> Option<(f32, f32)> {
        let t = self.age / GROWTH;
        (0.0..1.0).contains(&t).then(|| {
            // Fast out of the mark and slow at the end, as it fades.
            let out = 1.0 - (1.0 - t) * (1.0 - t);
            (SIZE[0] + (SIZE[1] - SIZE[0]) * out, ALPHA * (1.0 - t))
        })
    }

    /// Whether the number stands tinted now, which is the whole sign where
    /// the player wants nothing to move.
    #[must_use]
    pub fn tinted(&self) -> bool {
        (0.0..TINTED).contains(&self.age)
    }
}

/// The count last seen of every seat, and the signs standing.
#[derive(Clone, Default, Debug)]
pub struct Ledger {
    last: Vec<(PlayerId, u8)>,
    signs: Vec<Sign>,
}

impl Ledger {
    /// Takes a new view of the table. A seat seen for the first time is
    /// remembered and shows nothing: a game joined late, a reconnect and a
    /// jump in a replay are no temptation.
    pub fn read(&mut self, seats: &[SeatView]) {
        let mut wait = 0.0;
        for seat in seats {
            let count = seat.ring_temptations;
            let Some((_, last)) = self.last.iter_mut().find(|(who, _)| *who == seat.player) else {
                self.last.push((seat.player, count));
                continue;
            };
            let tempted = count > *last;
            *last = count;
            if tempted {
                self.signs.retain(|sign| sign.seat != seat.player);
                self.signs.push(Sign {
                    seat: seat.player,
                    age: -wait,
                });
                wait += APART;
            }
        }
    }

    /// Moves every sign `dt` seconds on and drops the ones that are over.
    pub fn tick(&mut self, dt: f32) {
        for sign in &mut self.signs {
            sign.age += dt;
        }
        self.signs.retain(|sign| sign.age < TINTED);
    }

    /// Whether nothing is shown.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.signs.is_empty()
    }

    /// `seat`'s sign, if one stands.
    #[must_use]
    pub fn of(&self, seat: PlayerId) -> Option<&Sign> {
        self.signs.iter().find(|sign| sign.seat == seat)
    }

    /// Every sign standing.
    pub fn signs(&self) -> impl Iterator<Item = &Sign> {
        self.signs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ViewBuilder;

    fn table(counts: [u8; 3]) -> Vec<SeatView> {
        let mut seats = ViewBuilder::new(3).build().seats;
        for (seat, count) in seats.iter_mut().zip(counts) {
            seat.ring_temptations = count;
        }
        seats
    }

    #[test]
    fn a_risen_count_shows_once_and_the_fifth_like_the_first() {
        let mut ledger = Ledger::default();
        ledger.read(&table([4, 0, 0]));
        assert!(ledger.is_empty(), "the first view is no temptation");
        ledger.read(&table([4, 0, 0]));
        assert!(ledger.is_empty());
        ledger.read(&table([5, 0, 0]));
        let me = PlayerId::new(0);
        let start = ledger.of(me).expect("shown").ring().expect("growing");
        assert!((start.0 - SIZE[0]).abs() < 1e-4 && (start.1 - ALPHA).abs() < 1e-4);
        ledger.tick(GROWTH * 0.5);
        let half = ledger.of(me).unwrap().ring().expect("still growing");
        assert!(half.0 > start.0 && half.0 < SIZE[1] && half.1 < start.1);
        ledger.tick(GROWTH * 0.6);
        let after = ledger.of(me).expect("the tint outlasts the ring");
        assert_eq!((after.ring(), after.tinted()), (None, true));
        ledger.tick(TINTED);
        assert!(ledger.is_empty());
    }

    #[test]
    fn several_seats_go_one_after_the_other() {
        let mut ledger = Ledger::default();
        ledger.read(&table([0; 3]));
        ledger.read(&table([1, 0, 1]));
        let growing = |ledger: &Ledger, seat| {
            ledger
                .of(PlayerId::new(seat))
                .is_some_and(|sign| sign.ring().is_some())
        };
        assert!(growing(&ledger, 0) && !growing(&ledger, 2) && !growing(&ledger, 1));
        ledger.tick(APART + 0.01);
        assert!(growing(&ledger, 0) && growing(&ledger, 2));
    }
}
