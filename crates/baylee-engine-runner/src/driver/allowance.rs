//! What a seat of a ranked duel has left for the question it owes.
//!
//! A ranked clock counts across a reconnect: a player who comes back to the
//! question they left is on what is left of its time, and one who goes again
//! is waited for as long as is left of the window. Both start whole with the
//! next question. A match two hosts run together has Baylee Central's clocks
//! and not these. Every other table arms both clocks whole each time
//! (`docs/protocol/ranked.md` §"Gateway-hosted ranked duels").
use crate::{Clock, Deadline, EngineRunner, LoopDetection, PlayerId, Session, SessionRegistry};

/// The least a player has who comes back to a question they still owe, in
/// seconds: time to see it and press something. Once for each question.
pub(crate) const BACK_SECS: u32 = 15;

/// The time a ranked duel keeps for its seats.
#[derive(Debug, Default)]
pub(crate) struct Allowances {
    /// Since when the caller waits with the clocks armed, on its own
    /// monotonic clock ([`EngineRunner::wait_from`]).
    waiting_since: Option<u64>,
    /// At most one for each seat; good only for the question it names.
    seats: Vec<Allowance>,
}

/// What is left to one seat for one question, in milliseconds. Exact, so
/// that a clock armed in whole seconds never gives time back.
#[derive(Clone, Copy, Debug)]
struct Allowance {
    seat: PlayerId,
    /// The question ([`Session::asked_at`]).
    question: u64,
    /// Of the decision clock, or of the idle guard where the seat is on it.
    deciding_ms: u64,
    /// Of the reconnect window.
    away_ms: u64,
    /// The seconds the decision clock was armed with at the last return.
    /// Kept, because the caller arms a [`Clock`] anew whenever it changes.
    armed: Option<u32>,
    /// Whether [`BACK_SECS`] were given for this question.
    helped: bool,
}

/// Whole seconds, rounded up; zero only when nothing is left.
fn whole_secs(ms: u64) -> u32 {
    u32::try_from(ms.div_ceil(1_000)).unwrap_or(u32::MAX)
}

impl<D: LoopDetection, R: SessionRegistry, T: crate::recording::Transport> EngineRunner<D, R, T> {
    /// `seat`'s allowance for the question it owes; `None` when it owes none,
    /// and at every table but a ranked duel's.
    fn allowance(&self, session: &Session<D, R>, seat: PlayerId) -> Option<Allowance> {
        if !self.ranked_duel {
            return None;
        }
        let question = session.asked_at(seat)?;
        let mut kept = self.allowances.seats.iter();
        let kept = kept.find(|kept| kept.seat == seat && kept.question == question);
        Some(kept.copied().unwrap_or_else(|| Allowance {
            seat,
            question,
            deciding_ms: u64::from(Self::deciding_on(session, seat).1) * 1_000,
            away_ms: u64::from(session.reconnect_window_secs()) * 1_000,
            armed: None,
            helped: false,
        }))
    }

    fn keep(&mut self, allowance: Allowance) {
        let seats = &mut self.allowances.seats;
        seats.retain(|kept| kept.seat != allowance.seat);
        seats.push(allowance);
    }

    /// The caller waits from here on, with [`Self::clocks`] armed.
    pub(crate) fn allowances_from(&mut self, elapsed_ms: u64) {
        self.allowances.waiting_since = self.ranked_duel.then_some(elapsed_ms);
    }

    /// The caller has waited until here. Nothing moved meanwhile, so the
    /// clocks that run now ran all along, and each takes the wait from its
    /// seat's allowance. The time after a restart ([`super::Returning`]) is
    /// not the player's: they did not go away.
    pub(crate) fn allowances_until(&mut self, elapsed_ms: u64) {
        let Some(since) = self.allowances.waiting_since.take() else {
            return;
        };
        let waited = elapsed_ms.saturating_sub(since);
        for Clock { seat, what, .. } in self.clocks() {
            let session = self.session.as_ref();
            let Some(mut left) = session.and_then(|session| self.allowance(session, seat)) else {
                continue;
            };
            let counted = match what {
                Deadline::Decide | Deadline::Idle => &mut left.deciding_ms,
                Deadline::StandIn if self.returns_within(seat).is_none() => &mut left.away_ms,
                Deadline::StandIn | Deadline::Hold => continue,
            };
            *counted = counted.saturating_sub(waited);
            self.keep(left);
        }
    }

    /// `seat`'s socket is gone, said while the seat still counts as here. The
    /// deadline the caller armed also ran while the engine was at work, so
    /// no more is left than the caller read off it.
    pub(crate) fn allowance_gone(&mut self, seat: PlayerId) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let Some(mut left) = self.allowance(session, seat) else {
            return;
        };
        let clock = self.clock_for(session, seat);
        let mut readings = self.readings.iter();
        if let Some((_, ms)) = readings.find(|(armed, _)| Some(*armed) == clock) {
            left.deciding_ms = left.deciding_ms.min(u64::from(*ms));
            self.keep(left);
        }
    }

    /// `seat`'s socket is open again: fixes what its decision clock is armed
    /// with. Said after the seat counts as here, before any view is built.
    pub(crate) fn allowance_back(&mut self, seat: PlayerId) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let Some(mut left) = self.allowance(session, seat) else {
            return;
        };
        let whole = Self::deciding_on(session, seat).1;
        let least = u64::from(BACK_SECS.min(whole)) * 1_000;
        if left.deciding_ms < least && !left.helped {
            left.deciding_ms = least;
            left.helped = true;
        }
        left.armed = Some(whole_secs(left.deciding_ms));
        self.keep(left);
    }

    /// The seconds `seat`'s decision clock is armed with, of `whole`.
    pub(crate) fn deciding_secs(&self, session: &Session<D, R>, seat: PlayerId, whole: u32) -> u32 {
        self.allowance(session, seat)
            .and_then(|left| left.armed)
            .unwrap_or(whole)
    }

    /// The seconds `seat` may be away from now on: the table's reconnect
    /// window, or what is left of it for the question a ranked duel's seat
    /// owes.
    pub(crate) fn away_secs(&self, session: &Session<D, R>, seat: PlayerId) -> u32 {
        self.allowance(session, seat).map_or_else(
            || session.reconnect_window_secs(),
            |left| whole_secs(left.away_ms),
        )
    }
}
