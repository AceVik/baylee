//! Two devices never keep the same time. The echo filter has to know which
//! sample of the loudspeaker belongs to which of the microphone, for hours,
//! so each device's clock is measured against the machine's.

#![expect(
    clippy::cast_precision_loss,
    reason = "counts of samples and microseconds, hours of them at most"
)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Bits of a stamp that count samples; the rest count microseconds.
const COUNT: u32 = 28;
/// How long the past counts, in seconds.
const MEMORY: f64 = 60.0;
/// After so long the measure is better than the device's word, in seconds.
const KNOWN: f64 = 4.0;
/// A device that is so far from where it should be has stood still, in
/// seconds.
const STOOD: f64 = 0.08;
/// No clock is so far off.
const OFF: f64 = 0.005;

/// How many samples a device had taken or given, and when.
#[derive(Default)]
pub struct Stamp(AtomicU64);

impl Stamp {
    /// The device's side: so many more samples, `since` the call's beginning.
    pub fn add(&self, samples: usize, since: Duration) {
        let count = (self.0.load(Ordering::Relaxed) + samples as u64) & ((1 << COUNT) - 1);
        let micros = since.as_micros() as u64;
        self.0.store(micros << COUNT | count, Ordering::Release);
    }

    fn read(&self) -> u64 {
        self.0.load(Ordering::Acquire)
    }
}

/// The straight line a device's count follows over time.
pub struct Clock {
    rate: f64,
    last: u64,
    /// Unwrapped, in seconds and samples.
    time: f64,
    count: f64,
    /// Since when, and the sums of a line through points that fade.
    began: f64,
    weight: f64,
    middle: (f64, f64),
    spread: f64,
    along: f64,
}

impl Clock {
    /// Of a device that says it has this rate.
    pub fn new(rate: u32) -> Self {
        Self {
            rate: f64::from(rate),
            last: 0,
            time: 0.0,
            count: 0.0,
            began: 0.0,
            weight: 0.0,
            middle: (0.0, 0.0),
            spread: 0.0,
            along: 0.0,
        }
    }

    /// Looks at the device's stamp.
    pub fn look(&mut self, stamp: &Stamp) {
        let now = stamp.read();
        if now == self.last {
            return;
        }
        let micros = (now >> COUNT).wrapping_sub(self.last >> COUNT) & (u64::MAX >> COUNT);
        let samples = now.wrapping_sub(self.last) & ((1 << COUNT) - 1);
        self.last = now;
        self.time += micros as f64 / 1e6;
        self.count += samples as f64;
        if self.weight > 0.0 && (self.count - self.at(self.time)).abs() > STOOD * self.rate {
            self.weight = 0.0;
        }
        if self.weight == 0.0 {
            self.began = self.time;
            self.weight = 1.0;
            self.middle = (self.time, self.count);
            (self.spread, self.along) = (0.0, 0.0);
            return;
        }
        let keep = (-(micros as f64 / 1e6) / MEMORY).exp();
        self.weight = self.weight * keep + 1.0;
        let (time, count) = (self.time - self.middle.0, self.count - self.middle.1);
        self.middle.0 += time / self.weight;
        self.middle.1 += count / self.weight;
        self.spread = self.spread * keep + time * (self.time - self.middle.0);
        self.along = self.along * keep + time * (self.count - self.middle.1);
    }

    /// Samples a second, by the machine's clock.
    pub fn speed(&self) -> f64 {
        if self.time - self.began < KNOWN || self.spread <= 0.0 {
            return self.rate;
        }
        (self.along / self.spread).clamp(self.rate * (1.0 - OFF), self.rate * (1.0 + OFF))
    }

    /// Whether the device has run at all.
    pub fn runs(&self) -> bool {
        self.weight > 0.0
    }

    /// The count at a time.
    pub fn at(&self, time: f64) -> f64 {
        self.middle.1 + (time - self.middle.0) * self.speed()
    }

    /// The time of a count.
    pub fn when(&self, count: f64) -> f64 {
        self.middle.0 + (count - self.middle.1) / self.speed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device with this true rate that works in blocks, each told a little
    /// late, by a different bit every time.
    fn run(
        clock: &mut Clock,
        stamp: &Stamp,
        true_rate: f64,
        block: usize,
        blocks: std::ops::Range<u32>,
    ) {
        for at in blocks {
            let late = f64::from(at % 1000 * 7919 % 1000) / 1e6;
            let time = f64::from(at + 1) * block as f64 / true_rate + late;
            stamp.add(block, Duration::from_secs_f64(time));
            clock.look(stamp);
        }
    }

    #[test]
    fn a_clock_is_known_to_a_few_millionths() {
        for off in [-180.0, 0.0, 40.0, 210.0] {
            let (mut clock, stamp) = (Clock::new(48_000), Stamp::default());
            let rate = 48_000.0 * (1.0 + off / 1e6);
            run(&mut clock, &stamp, rate, 512, 0..940);
            let found = (clock.speed() / 48_000.0 - 1.0) * 1e6;
            assert!((found - off).abs() < 15.0, "{off} after 10 s: {found}");
            run(&mut clock, &stamp, rate, 512, 940..5600);
            let found = (clock.speed() / 48_000.0 - 1.0) * 1e6;
            assert!((found - off).abs() < 2.0, "{off} after a minute: {found}");
        }
    }

    #[test]
    fn hours_do_not_wear_it_out() {
        let (mut clock, stamp) = (Clock::new(44_100), Stamp::default());
        let rate = 44_100.0 * (1.0 + 90e-6);
        // 441 samples at a time, for three hours: the stamp wraps its count.
        run(&mut clock, &stamp, rate, 441, 0..1_080_000);
        let found = (clock.speed() / 44_100.0 - 1.0) * 1e6;
        assert!((found - 90.0).abs() < 2.0, "{found}");
        assert_eq!(clock.count, 441.0 * 1_080_000.0);
    }

    #[test]
    fn a_device_that_stood_still_is_measured_anew() {
        let (mut clock, stamp) = (Clock::new(48_000), Stamp::default());
        run(&mut clock, &stamp, 48_000.0, 480, 0..1000);
        stamp.add(480, Duration::from_secs_f64(11.5));
        clock.look(&stamp);
        assert!((clock.at(11.5) - 1001.0 * 480.0).abs() < 1.0);
        assert!((clock.speed() - 48_000.0).abs() < f64::EPSILON);
    }
}
