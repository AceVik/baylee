//! How long the way to the table and back takes while something is downloaded
//! over the same line.
//!
//! It is the WebSocket's own ping. The gateway answers it by itself, behind
//! whatever frames of the game are still on their way, at an ordinary table and
//! through Central's relay, which carries a ping both ways, at a ranked one. The clock probe would not do: two
//! engines that mirror a ranked game answer none.

use super::NetworkHost;
use ewebsock::WsMessage;
use std::collections::VecDeque;

/// Between two pings.
const EVERY_MS: u64 = 1_000;
/// A ping unanswered for this long is late by itself.
const OVERDUE_MS: u64 = 2_000;
/// The answers the quickest is taken from: a minute's, so that a player who
/// changes to a slower line is measured against that one before long.
const KEPT: usize = 60;
/// How many answers make a measure.
const ENOUGH: usize = 2;
/// How long to wait for those. A server that answers no ping holds nothing up.
const PATIENCE_MS: u64 = 5_000;

#[derive(Default)]
pub(super) struct Pulse {
    /// Whether it is asked for ([`super::DuelHost::measure`]).
    pub(super) wanted: bool,
    /// Since when this connection is measured.
    since: Option<u64>,
    next: u64,
    /// When the pings without an answer left.
    out: VecDeque<u64>,
    /// How long the last answers took, the newest last.
    took: VecDeque<u64>,
}

impl Pulse {
    /// Measures from now on, or no more, and says when a ping is due.
    fn beat(&mut self, on: bool, now: u64) -> bool {
        if !on {
            if self.since.is_some() {
                *self = Self {
                    wanted: self.wanted,
                    ..Self::default()
                };
            }
            return false;
        }
        self.since.get_or_insert(now);
        if now < self.next {
            return false;
        }
        self.next = now.saturating_add(EVERY_MS);
        if self.out.len() == KEPT {
            self.out.pop_front();
        }
        self.out.push_back(now);
        true
    }

    #[cfg(test)]
    pub(super) fn waits(&self) -> bool {
        !self.out.is_empty()
    }

    /// The answer to the ping that left at `sent`. They come in order, so none
    /// comes any more for the ones before it.
    fn answered(&mut self, sent: u64, now: u64) {
        let Some(nth) = self.out.iter().position(|at| *at == sent) else {
            return;
        };
        self.out.drain(..=nth);
        if self.took.len() == KEPT {
            self.took.pop_front();
        }
        self.took.push_back(now.saturating_sub(sent));
    }

    /// How much longer than at its quickest the way takes now, in
    /// milliseconds; `None` while that is not known yet. A single late answer
    /// may be a frame of this client's that stood still, so two in a row count,
    /// or one that is overdue.
    pub(super) fn late(&self, now: u64) -> Option<u64> {
        let Some(since) = self.since else {
            return Some(0);
        };
        let waited = self.out.front().map_or(0, |at| now.saturating_sub(*at));
        let quickest = self.took.iter().min();
        let Some(quickest) = quickest.filter(|_| self.took.len() >= ENOUGH) else {
            return (now.saturating_sub(since) >= PATIENCE_MS).then_some(0);
        };
        let took = if waited >= OVERDUE_MS {
            waited
        } else {
            self.took.iter().rev().take(2).min().copied().unwrap_or(0)
        };
        Some(took.saturating_sub(*quickest))
    }
}

impl NetworkHost {
    pub(super) fn now_ms(&self) -> u64 {
        self.clock_origin.elapsed().as_millis() as u64
    }

    /// Sends the next ping when it is due. Not before the seat is attached: at
    /// a ranked table the ticket goes first, and a gateway still waiting for
    /// its engine answers late for a reason of its own. A party's line is this
    /// network's, which no download crowds.
    pub(super) fn measure_the_line(&mut self) {
        let on = self.pulse.wanted
            && self.connection.open
            && !self.connection.lost
            && self.party.is_none()
            && !self.read_only()
            && self.heartbeat.attached();
        let now = self.now_ms();
        if self.pulse.beat(on, now)
            && let Some(link) = self
                .link
                .get_mut()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .as_mut()
        {
            link.sender.ping(now.to_be_bytes().to_vec());
        }
    }

    /// Takes a ping's answer. Says whether the message was one: it speaks for
    /// the gateway alone, never for the engine behind it.
    pub(super) fn take_pong(&mut self, message: &WsMessage) -> bool {
        let WsMessage::Pong(body) = message else {
            return false;
        };
        if let Ok(sent) = body.as_slice().try_into() {
            let now = self.now_ms();
            self.pulse.answered(u64::from_be_bytes(sent), now);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pings every second from `from`, each answered after what `took` says.
    fn beats(pulse: &mut Pulse, from: u64, took: &[u64]) -> u64 {
        for (second, took) in (from / 1_000..).zip(took) {
            let at = second * 1_000;
            assert!(pulse.beat(true, at));
            assert!(!pulse.beat(true, at + 999), "once a second");
            pulse.answered(at, at + took);
        }
        from + took.len() as u64 * 1_000
    }

    #[test]
    fn two_late_answers_in_a_row_say_that_the_line_is_crowded() {
        let mut pulse = Pulse::default();
        assert_eq!(pulse.late(0), Some(0), "nothing is measured");
        let now = beats(&mut pulse, 1_000, &[40]);
        assert_eq!(pulse.late(now), None, "one answer is no measure");
        let now = beats(&mut pulse, now, &[30, 900]);
        assert_eq!(pulse.late(now), Some(0), "a frame that stood still");
        let now = beats(&mut pulse, now, &[700]);
        assert_eq!(pulse.late(now), Some(670));
        let now = beats(&mut pulse, now, &[35]);
        assert_eq!(pulse.late(now), Some(5), "well again");
    }

    #[test]
    fn an_answer_that_does_not_come_is_late_by_itself() {
        let mut pulse = Pulse::default();
        let now = beats(&mut pulse, 0, &[40, 40]);
        for second in 0..3 {
            assert!(pulse.beat(true, now + second * 1_000));
        }
        assert_eq!(pulse.late(now + 1_999), Some(0));
        assert_eq!(pulse.late(now + 2_500), Some(2_460));
        pulse.answered(now, now + 2_600);
        assert_eq!(pulse.late(now + 2_600), Some(0), "the next is not overdue");
        assert_eq!(pulse.late(now + 3_000), Some(1_960), "and now it is");
        // An answer to nothing that was asked changes nothing.
        pulse.answered(7, now + 3_000);
        assert_eq!(pulse.late(now + 3_000), Some(1_960));
        assert!(!pulse.beat(false, now + 3_000));
        assert_eq!(pulse.late(now + 9_000), Some(0), "not measured any more");
        assert!(pulse.took.is_empty() && pulse.out.is_empty());
    }

    #[test]
    fn a_slower_line_is_its_own_measure_after_a_minute() {
        let mut pulse = Pulse::default();
        let now = beats(&mut pulse, 0, &[20; 5]);
        let now = beats(&mut pulse, now, &[600; 59]);
        assert_eq!(pulse.late(now), Some(580));
        let now = beats(&mut pulse, now, &[600]);
        assert_eq!(pulse.late(now), Some(0));
    }

    #[test]
    fn a_server_that_answers_no_ping_holds_nothing_up() {
        let mut pulse = Pulse::default();
        for second in 0..5 {
            assert!(pulse.beat(true, second * 1_000));
            assert_eq!(pulse.late(second * 1_000), None);
        }
        assert_eq!(pulse.late(5_000), Some(0));
    }
}
