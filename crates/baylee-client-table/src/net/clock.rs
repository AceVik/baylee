//! Lowest-RTT server clock estimate, measured against a monotonic local clock,
//! and from the same answers how much else is on the line.

/// An answer older than this says nothing about the line now.
const FRESH_MS: u64 = 5_000;
/// A question unanswered for this long is late by itself.
const OVERDUE_MS: u64 = 2_000;

#[derive(Default)]
pub(super) struct Clock {
    best: Option<(u64, f64)>,
    /// The last two answers' round trips, the newest first. A single late one
    /// may be this client's own frame that stood still.
    last: [u64; 2],
    /// When the last answer came.
    heard: u64,
    /// The oldest question without an answer.
    asked: Option<u64>,
}

impl Clock {
    pub(super) fn sample(&mut self, sent: u64, received: u64, server: u64) {
        if server == 0 || sent > received {
            return;
        }
        let rtt = received - sent;
        self.last = [rtt, self.last[0]];
        self.heard = received;
        if self.asked.is_some_and(|asked| asked <= sent) {
            self.asked = None;
        }
        if self.best.is_none_or(|(best, _)| rtt < best) {
            self.best = Some((rtt, server as f64 - (sent as f64 + rtt as f64 * 0.5)));
        }
    }

    pub(super) fn ready(&self) -> bool {
        self.best.is_some()
    }

    /// A question leaves now.
    pub(super) fn asks(&mut self, now: u64) {
        self.asked.get_or_insert(now);
    }

    /// Nothing is asked any more.
    pub(super) fn silent(&mut self) {
        self.asked = None;
        self.last = [0; 2];
    }

    /// How much longer than the quickest the table's answers take now, in
    /// milliseconds: the lesser of the last two, or what a question overdue
    /// has waited. Nothing when nothing was asked lately.
    pub(super) fn late(&self, now: u64) -> u64 {
        let Some((best, _)) = self.best else {
            return 0;
        };
        let waited = self.asked.map_or(0, |asked| now.saturating_sub(asked));
        let took = if waited >= OVERDUE_MS {
            waited
        } else if now.saturating_sub(self.heard) <= FRESH_MS {
            self.last[0].min(self.last[1])
        } else {
            0
        };
        took.saturating_sub(best)
    }

    pub(super) fn until(&self, local: u64, server: u64) -> Option<f64> {
        self.best
            .map(|(_, offset)| (server as f64 - local as f64 - offset) / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_clocks_depart_together_and_ignore_slower_samples() {
        let mut a = Clock::default();
        let mut b = Clock::default();
        a.sample(100, 140, 10_020);
        b.sample(8100, 8180, 10_040);
        assert_eq!(a.until(600, 11_500), Some(1.0));
        assert_eq!(b.until(8600, 11_500), Some(1.0));
        a.sample(200, 1200, 10_220);
        assert_eq!(a.until(600, 11_500), Some(1.0));
    }

    /// Two answers in a row, or one that does not come: the line is in
    /// trouble. A single late one is a frame that stood still, and an old one
    /// says nothing.
    #[test]
    fn the_answers_say_how_late_the_line_is_now() {
        let mut clock = Clock::default();
        assert_eq!(clock.late(0), 0);
        clock.sample(100, 140, 10_020);
        clock.asks(1_000);
        clock.sample(1_000, 2_000, 11_000);
        assert_eq!(clock.late(2_000), 0, "one");
        clock.asks(2_000);
        clock.sample(2_000, 2_900, 12_000);
        assert_eq!(clock.late(2_900), 860, "two");
        assert_eq!(clock.late(2_900 + FRESH_MS), 860);
        assert_eq!(clock.late(2_901 + FRESH_MS), 0, "long ago");
        clock.asks(20_000);
        clock.asks(21_000);
        assert_eq!(clock.late(21_999), 0);
        assert_eq!(clock.late(23_000), 2_960, "still no answer to the first");
        clock.sample(20_000, 23_100, 30_000);
        assert_eq!(clock.late(23_100), 860, "it came, the second late one");
        clock.sample(21_000, 23_200, 31_000);
        clock.sample(23_150, 23_190, 32_000);
        clock.sample(23_160, 23_200, 32_000);
        assert_eq!(clock.late(23_200), 0, "well again");
        clock.asks(30_000);
        clock.silent();
        assert_eq!(clock.late(60_000), 0);
    }

    #[test]
    fn invalid_samples_cannot_enable_readiness() {
        let mut clock = Clock::default();
        clock.sample(5, 4, 900);
        clock.sample(4, 5, 0);
        assert!(!clock.ready());
        assert_eq!(clock.until(100, 100), None);
    }
}
