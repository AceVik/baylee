//! When a picture of the other side is to be seen.
//!
//! Pictures leave a camera evenly and arrive unevenly: one weighs more, one
//! was lost and sent again, and Wi-Fi keeps some back. Shown as they come they
//! would stutter. So each one waits a moment, just as long as nearly all of
//! the last ones would have needed to come in time. That moment gets longer
//! and shorter so slowly that nobody sees it. Whatever comes even later is
//! shown at once, and of several of those only the newest.
#![forbid(unsafe_code)]

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// Pictures that are looked back at: about ten seconds.
const LAST: usize = 300;
/// So many of a hundred are to be in time. Silences of a line come with one
/// or two, and are not waited for.
const IN_TIME: usize = 96;
/// What a screen and a thread need to get to it.
const SPARE: f64 = 0.004;
/// Later than this is not waited for: the voice would be far ahead.
const MOST: f64 = 0.25;
/// Seconds that the moment gets longer in a second, and shorter.
const LONGER: f64 = 0.15;
const SHORTER: f64 = 0.02;
/// The quickest way is looked for in so many seconds, twice.
const WAY: f64 = 15.;
/// A time that is so far from the one expected is another clock's.
const ELSEWHERE: f64 = 2.;

/// The times of a camera's clock, in 1/90 000 s.
const TICKS: f64 = 90_000.;

/// Finds out when each picture is due.
#[derive(Clone, Debug, Default)]
pub struct Clock {
    /// The first picture: when it was there, and its own time.
    first: Option<(Instant, u64)>,
    /// How much longer each one took than the first, in seconds.
    took: VecDeque<f64>,
    /// The least of that in the last stretch and in this one, and since when.
    quickest: (f64, f64, f64),
    /// How long a picture waits if it came the quickest way.
    wait: f64,
    /// When the last one came, and its own time.
    last: (f64, u64),
    least: f64,
}

impl Clock {
    /// Pictures never come earlier than the quickest one could have been so
    /// much later: for a voice that waits itself.
    pub fn least(&mut self, least: Duration) {
        self.least = least.as_secs_f64().min(MOST);
    }

    /// A picture with this time can be shown from now on. If it is the first
    /// one of another clock this says what to add to the times of the one
    /// before, so that they are times of the new one.
    pub fn came(&mut self, now: Instant, at: u64) -> Option<u64> {
        let mut apart = None;
        if let Some((began, first)) = self.first {
            let passed = now.saturating_duration_since(began).as_secs_f64();
            let took = passed - ticks(at, first);
            let (before, last) = (passed - self.last.0, ticks(at, self.last.1));
            if (before - last).abs() < ELSEWHERE && last > 0. {
                self.add(passed, took);
                self.last = (passed, at);
                return None;
            }
            // As if it had been taken when it came.
            let would = self.last.1.wrapping_add((before * TICKS).round() as u64);
            apart = Some(at.wrapping_sub(would));
        }
        *self = Self {
            first: Some((now, at)),
            took: VecDeque::from([0.]),
            last: (0., at),
            wait: self.wait,
            least: self.least,
            ..Self::default()
        };
        apart
    }

    fn add(&mut self, passed: f64, took: f64) {
        let (last, this, since) = &mut self.quickest;
        if passed - *since > WAY {
            (*last, *this, *since) = (*this, took, passed);
        }
        *this = this.min(took);
        let quickest = last.min(*this);
        if self.took.len() == LAST {
            self.took.pop_front();
        }
        self.took.push_back(took);
        let mut all: Vec<f64> = self.took.iter().copied().collect();
        let place = (all.len() - 1) * IN_TIME / 100;
        let (_, most, _) = all.select_nth_unstable_by(place, f64::total_cmp);
        let wanted = (*most - quickest + SPARE).clamp(self.least, MOST.max(self.least));
        let since = (passed - self.last.0).clamp(0., 1.);
        self.wait = if wanted > self.wait {
            wanted.min(self.wait + LONGER * since)
        } else {
            wanted.max(self.wait - SHORTER * since)
        };
    }

    /// When the picture with this time is to be seen.
    #[must_use]
    pub fn due(&self, now: Instant, at: u64) -> Instant {
        let Some((began, first)) = self.first else {
            return now;
        };
        let quickest = self.quickest.0.min(self.quickest.1);
        let due = ticks(at, first) + quickest + self.wait;
        began + Duration::from_secs_f64(due.max(0.))
    }

    /// How much later than it could be what is seen now is: what pictures
    /// wait, and longer while the next one does not come.
    #[must_use]
    pub fn late(&self, now: Instant, shown: u64) -> Duration {
        // A picture stays until the next one, a tenth of a second at most.
        let stays = self.due(now, shown) + Duration::from_millis(100);
        Duration::from_secs_f64(self.wait) + now.saturating_duration_since(stays)
    }
}

/// From one time of a camera to another one, in seconds.
fn ticks(to: u64, from: u64) -> f64 {
    let apart = to.wrapping_sub(from).cast_signed();
    apart as f64 / TICKS
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u64 = 30;

    fn noise(seed: &mut u64) -> f64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        (*seed >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// What a screen of 120 pictures a second showed: the times between two
    /// new ones in milliseconds, and how late the newest one was on average.
    struct Seen {
        gaps: Vec<f64>,
        late: f64,
        left: usize,
    }

    impl Seen {
        /// The share of gaps that are about as long as they should be.
        fn even(&self) -> f64 {
            let even = self.gaps.iter().filter(|gap| (24.0..43.).contains(*gap));
            even.count() as f64 / self.gaps.len() as f64
        }
    }

    /// `took` says how long picture number so and so is on its way, in
    /// seconds. None overtakes another one.
    fn watch(seconds: u64, mut took: impl FnMut(u64) -> f64) -> Seen {
        let begin = Instant::now();
        let mut clock = Clock::default();
        let (mut before, mut pictures) = (0_f64, VecDeque::new());
        for number in 0..seconds * RATE {
            let taken = number as f64 / RATE as f64;
            before = before.max(taken + 0.05 + took(number));
            pictures.push_back((before, number * 90_000 / RATE));
        }
        let (mut shelf, mut last, mut gaps) = (VecDeque::new(), None, Vec::new());
        let (mut late, mut shown, mut left) = (0., 0, 0);
        for frame in 0..seconds * 120 {
            let time = frame as f64 / 120.;
            let now = begin + Duration::from_secs_f64(time);
            while let Some((came, at)) = pictures.pop_front_if(|(came, _)| *came <= time) {
                clock.came(begin + Duration::from_secs_f64(came), at);
                shelf.push_back(at);
            }
            let mut next = None;
            while let Some(at) = shelf.pop_front_if(|at| clock.due(now, *at) <= now) {
                left += usize::from(next.replace(at).is_some());
            }
            // The first seconds are for getting to know the line.
            if let Some(at) = next
                && let Some(last) = last.replace(time)
                && time > 5.
            {
                gaps.push((time - last) * 1000.);
                late += time - at as f64 / 90_000.;
                shown += 1;
            }
        }
        Seen {
            gaps,
            late: late / f64::from(shown),
            left,
        }
    }

    #[test]
    fn what_comes_evenly_is_shown_at_once() {
        let seen = watch(60, |_| 0.);
        assert!(seen.even() > 0.99 && seen.left == 0);
        assert!(seen.late < 0.07, "{}", seen.late);
    }

    #[test]
    fn what_comes_unevenly_is_shown_evenly() {
        let mut seed = 77;
        let seen = watch(120, |_| noise(&mut seed) * 0.04);
        assert!(seen.even() > 0.95, "{}", seen.even());
        assert!(seen.late < 0.11, "{}", seen.late);
        // Without a moment to wait it would stutter.
        let mut seed = 77;
        let raw: Vec<f64> = (0..3000).map(|_| noise(&mut seed) * 40.).collect();
        let even = raw.windows(2).filter(|two| (two[1] - two[0]).abs() < 9.5);
        assert!((even.count() as f64) < 0.5 * 3000.);
    }

    #[test]
    fn what_is_sent_again_is_waited_for() {
        // One of twenty is lost and comes a trip later, and all behind it.
        let seen = watch(120, |number| if number % 20 == 7 { 0.08 } else { 0. });
        assert!(seen.even() > 0.95, "{}", seen.even());
        assert!(seen.late < 0.16, "{}", seen.late);
    }

    #[test]
    fn after_a_silence_comes_the_newest_one() {
        // Half a second of nothing every ten.
        let silent = |number: u64| {
            let into = number % 300;
            if (200..215).contains(&into) {
                (215 - into) as f64 / RATE as f64
            } else {
                0.
            }
        };
        let seen = watch(120, silent);
        // It stands once each time, and never runs after it.
        let long = seen.gaps.iter().filter(|gap| **gap > 300.).count();
        assert!((10..=12).contains(&long), "{long}");
        assert!(seen.left > 90, "{}", seen.left);
        assert!(seen.even() > 0.98, "{}", seen.even());
        assert!(seen.late < 0.2, "{}", seen.late);
    }

    #[test]
    fn a_way_that_gets_longer_or_shorter_is_followed() {
        let seen = watch(120, |number| if number < 1500 { 0. } else { 0.1 });
        assert!(seen.even() > 0.98, "{}", seen.even());
        let seen = watch(120, |number| if number < 1500 { 0.1 } else { 0. });
        assert!(seen.even() > 0.98, "{}", seen.even());
        assert!(seen.late < 0.13, "{}", seen.late);
    }

    #[test]
    fn another_camera_has_another_clock() {
        let begin = Instant::now();
        let mut clock = Clock::default();
        for at in 0..30 {
            clock.came(
                begin + Duration::from_millis(at * 33),
                5_000_000 + at * 2970,
            );
        }
        let now = begin + Duration::from_secs(2);
        for first in [70_u64, u64::MAX - 80] {
            assert!(clock.came(now, first).is_some());
            let due = clock.due(now, first).saturating_duration_since(now);
            assert!(due < Duration::from_millis(50), "{due:?}");
        }
        let late = clock.late(now + Duration::from_secs(1), u64::MAX - 80);
        assert!(late > Duration::from_millis(800), "{late:?}");
        clock.least(Duration::from_millis(90));
        for at in 1..90 {
            // The same clock, which has gone past its end.
            let came = clock.came(now + Duration::from_millis(at * 33), 9_000 + at * 2970);
            assert_eq!(came, None);
        }
        let due = clock.due(now, 9_000 + 89 * 2970);
        let waits = due.saturating_duration_since(now + Duration::from_millis(89 * 33));
        assert!(waits > Duration::from_millis(80), "{waits:?}");
    }
}
