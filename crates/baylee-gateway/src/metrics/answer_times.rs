//! How long the games' answers take, on a fixed scale: counted where they pass
//! ([`super::Traffic`]) and added to the store by the hour, so that a median and
//! a 95th percentile of any period can be told without an answer being kept.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The upper ends of the scale's steps within a factor of ten, in microseconds:
/// each about a third longer than the one before (`10^(k/8)`).
const STEPS_OF_TEN: [u64; 8] = [1000, 1334, 1778, 2371, 3162, 4217, 5623, 7499];
/// How often the scale is ten times as long: from 1 ms to 75 s.
const TENS: usize = 5;
/// How many steps there are.
const STEPS: usize = STEPS_OF_TEN.len() * TENS;
/// How often what was counted is added to the store.
const EVERY: Duration = Duration::from_secs(60);

/// The answers of every game of this process that the store does not have yet.
static ANSWERED: Scale = Scale([const { AtomicU64::new(0) }; STEPS]);

/// How many answers were on each step.
struct Scale([AtomicU64; STEPS]);

/// The upper end of `step`, in microseconds; the last holds whatever is longer.
fn ends_at(step: usize) -> u64 {
    let step = step.min(STEPS - 1);
    STEPS_OF_TEN[step % STEPS_OF_TEN.len()] * 10_u64.pow((step / STEPS_OF_TEN.len()) as u32)
}

/// The step an answer of `nanos` is on: the first that ends no sooner.
pub(super) fn step_of(nanos: u64) -> usize {
    let micros = nanos.div_ceil(1000);
    (0..STEPS - 1)
        .find(|step| ends_at(*step) >= micros)
        .unwrap_or(STEPS - 1)
}

impl Scale {
    fn add(&self, nanos: u64) {
        self.0[step_of(nanos)].fetch_add(1, Ordering::Relaxed);
    }

    /// What was counted since the last time, as the store keeps it.
    fn take(&self) -> Vec<(i16, i64)> {
        (0_i16..)
            .zip(&self.0)
            .map(|(step, count)| (step, count.swap(0, Ordering::Relaxed)))
            .filter(|(_, count)| *count > 0)
            .map(|(step, count)| (step, i64::try_from(count).unwrap_or(i64::MAX)))
            .collect()
    }

    /// Counts `taken` again: the store did not take it.
    fn give_back(&self, taken: &[(i16, i64)]) {
        for (step, count) in taken {
            if let Some(of) = usize::try_from(*step)
                .ok()
                .and_then(|step| self.0.get(step))
            {
                of.fetch_add(count.unsigned_abs(), Ordering::Relaxed);
            }
        }
    }
}

/// An answer took `nanos` nanoseconds.
pub(super) fn answered(nanos: u64) {
    ANSWERED.add(nanos);
}

/// Adds what was counted to the store every [`EVERY`]. A stop loses the last of
/// it.
pub fn spawn_answer_times(state: crate::Shared) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(EVERY);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            interval.tick().await;
            let taken = ANSWERED.take();
            let now = time::OffsetDateTime::now_utc();
            if let Err(e) = baylee_db::manage::tallies::answered(&state.db, now, &taken).await {
                ANSWERED.give_back(&taken);
                tracing::warn!("the answer times of the games: {e}");
            }
        }
    });
}

/// The answers of a period, by the step they are on.
#[derive(Clone, Copy, Debug)]
pub struct Counted([i64; STEPS]);

impl Default for Counted {
    fn default() -> Self {
        Self([0; STEPS])
    }
}

impl Counted {
    /// Adds `answers` on `step`.
    pub fn add(&mut self, step: i16, answers: i64) {
        if let Some(of) = usize::try_from(step)
            .ok()
            .and_then(|step| self.0.get_mut(step))
        {
            *of += answers.max(0);
        }
    }

    /// Adds what `other` counted.
    pub(super) fn join(&mut self, other: &Self) {
        for (of, more) in self.0.iter_mut().zip(other.0) {
            *of += more;
        }
    }

    /// How many there are.
    pub fn all(&self) -> i64 {
        self.0.iter().sum()
    }

    /// The end of the step at which `percent` of a hundred have answered, in
    /// whole milliseconds; `None` for no answer.
    pub fn within(&self, percent: i64) -> Option<u32> {
        u32::try_from(self.within_micros(percent)?.div_ceil(1000)).ok()
    }

    /// The same in microseconds.
    pub(super) fn within_micros(&self, percent: i64) -> Option<u64> {
        let all = self.all();
        let mut left = (all * percent + 99) / 100;
        if left == 0 {
            return None;
        }
        for (step, count) in self.0.iter().enumerate() {
            left -= count;
            if left <= 0 {
                return Some(ends_at(step));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_on_the_first_step_that_is_long_enough() {
        let on = |millis: u64| ends_at(step_of(millis * 1_000_000));
        assert_eq!(ends_at(step_of(0)), 1000);
        assert_eq!(ends_at(step_of(1_000_001)), 1334);
        assert_eq!(on(10), 10_000);
        assert_eq!(on(11), 13_340);
        assert_eq!(on(1000), 1_000_000);
        assert_eq!(on(9_000_000), 74_990_000, "the last holds the rest");
        assert!((1..STEPS).all(|step| ends_at(step - 1) < ends_at(step)));
    }

    #[test]
    fn a_percentile_is_the_step_that_holds_it() {
        let mut counted = Counted::default();
        assert_eq!((counted.all(), counted.within(50)), (0, None));
        counted.add(0, 1);
        assert_eq!((counted.within(50), counted.within(95)), (Some(1), Some(1)));
        counted.add(8, 9);
        counted.add(24, 90);
        counted.add(-1, 5);
        counted.add(400, 5);
        assert_eq!(counted.all(), 100);
        assert_eq!(
            (counted.within(10), counted.within(11)),
            (Some(10), Some(1000))
        );
        assert_eq!(counted.within(100), Some(1000));
    }

    #[test]
    fn what_the_store_did_not_take_is_counted_again() {
        let scale = Scale([const { AtomicU64::new(0) }; STEPS]);
        for nanos in [1, 2, 5_000_000] {
            scale.add(nanos);
        }
        let taken = scale.take();
        assert_eq!(taken, [(0, 2), (6, 1)]);
        assert_eq!(scale.take(), []);
        scale.give_back(&taken);
        scale.add(1);
        assert_eq!(scale.take(), [(0, 3), (6, 1)]);
    }
}
