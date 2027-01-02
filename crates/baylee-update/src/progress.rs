//! How far a check has got with staging a newer release, as the service
//! reports it while it works.
//!
//! A check that finds a newer release says what it is first
//! ([`Stage::Offered`]: version, notes, size), whether or not it may install
//! it. One it may install it says so ([`Stage::Found`], with the archive's
//! size), then how much of the archive has arrived ([`Stage::Downloading`]),
//! any connection it had to try again ([`Stage::Retrying`]), then that it
//! checks the signature ([`Stage::Verifying`]) and unpacks it
//! ([`Stage::Unpacking`]); its end is the [`Outcome`](crate::check::Outcome)
//! as before. The bytes arrive in reads of up to a few hundred KiB, a few
//! thousand a second on a fast line, so a [`Meter`] turns them into a few
//! readings a second: the first, then at most one every [`Meter::EVERY`], and
//! always the last, so the readings a client sees add up to the whole archive
//! whatever the timing.
//!
//! Besides the bytes, every reading carries what a player may want to see
//! about the line: the smoothed rate and the time left at it, the average
//! and the peak rate, how many connections share the download, how much of
//! it was already on disk from an earlier attempt, how often a connection
//! was retried. A client keeps the last few seconds of the rate in a
//! [`History`] ([`History::record`]) to draw as a small graph.
//!
//! Everything is whole numbers: a client compares readings to decide whether
//! anything it draws has changed, and a float compares badly.

use crate::release::Details;
use std::time::Duration;

/// Where staging a newer release is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// A newer release exists: what it is, whether or not this build may
    /// install it. Said once per check, before anything is downloaded.
    Offered(Details),
    /// A newer release will be downloaded and installed: nothing stands in
    /// the way any more but the download itself.
    Found {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
        /// The archive's size, in bytes, as the release lists it.
        size: u64,
    },
    /// Part of the archive has arrived.
    Downloading(Transfer),
    /// A connection failed and is tried again after a pause.
    Retrying(Retry),
    /// The archive is whole; its checksum and signature are being checked.
    Verifying,
    /// Verified; it is being unpacked beside the installation.
    Unpacking,
    /// Whether the signed staging index is over 30 days old or undated.
    OldStagingIndex(bool),
}

impl Stage {
    /// Which step of the whole update this is, as a client's step indicator
    /// shows it.
    #[must_use]
    pub fn phase(&self) -> Phase {
        match self {
            Self::Offered(_) | Self::OldStagingIndex(_) => Phase::Checking,
            Self::Found { .. } | Self::Downloading(_) | Self::Retrying(_) => Phase::Downloading,
            Self::Verifying => Phase::Verifying,
            Self::Unpacking => Phase::Extracting,
        }
    }
}

/// The steps of an update, from the player's side: what a step indicator
/// lights. [`Stage::phase`] names the step of a report; a check's end, a
/// pause, a failure and the install on exit are the client's to name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Phase {
    /// Asking for releases.
    Checking,
    /// The archive is arriving.
    Downloading,
    /// Its checksum and signature are being checked.
    Verifying,
    /// It is being unpacked beside the installation.
    Extracting,
    /// It replaces the installation (on exit, or on "Restart now").
    Installing,
    /// Staged and verified: it installs when the client quits.
    Ready,
    /// The player paused the download; what has arrived is kept.
    Paused,
    /// The download, the verification or the unpacking failed.
    Failed,
}

/// A connection that is tried again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retry {
    /// Which attempt comes next, from 2.
    pub attempt: u32,
    /// How many attempts a connection gets in all.
    pub of: u32,
    /// Whole seconds until it is tried, rounded up.
    pub wait_secs: u64,
    /// What went wrong, in a few words (`HTTP 503`, `timed out`): never a
    /// header or an address, so it can be logged and shown as it is.
    pub why: String,
}

/// How many rate samples a [`History`] keeps.
pub const HISTORY: usize = 32;

/// The last [`HISTORY`] samples of a download's rate, one every
/// [`History::SAMPLE`], oldest first: about the last sixteen seconds, for a
/// small graph. Fixed size and `Copy`, so a client compares it cheaply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct History {
    samples: [u64; HISTORY],
    len: u8,
    head: u8,
    /// The reading time of the last sample, in milliseconds.
    sampled: Option<u64>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            samples: [0; HISTORY],
            len: 0,
            head: 0,
            sampled: None,
        }
    }
}

impl History {
    /// How often [`Self::record`] takes a sample.
    pub const SAMPLE: Duration = Duration::from_millis(500);

    /// Takes `reading`'s rate as a sample when one is due: it has a rate
    /// and [`Self::SAMPLE`] has passed since the last. A reading from a new
    /// attempt (its time earlier than the last sample's) starts the
    /// history again. Whether it took one.
    pub fn record(&mut self, reading: &Transfer) -> bool {
        if self.sampled.is_some_and(|at| reading.elapsed_ms < at) {
            *self = Self::default();
        }
        let Some(rate) = reading.rate else {
            return false;
        };
        let every = Self::SAMPLE.as_millis() as u64;
        if self
            .sampled
            .is_some_and(|at| reading.elapsed_ms.saturating_sub(at) < every)
        {
            return false;
        }
        self.sampled = Some(reading.elapsed_ms);
        self.push(rate);
        true
    }

    /// Adds a sample, dropping the oldest once full.
    pub fn push(&mut self, rate: u64) {
        let at = (usize::from(self.head) + usize::from(self.len)) % HISTORY;
        self.samples[at] = rate;
        if usize::from(self.len) < HISTORY {
            self.len += 1;
        } else {
            self.head = u8::try_from((usize::from(self.head) + 1) % HISTORY).unwrap_or(0);
        }
    }

    /// How many samples it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        usize::from(self.len)
    }

    /// Whether it holds none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The samples, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
        (0..usize::from(self.len))
            .map(move |n| self.samples[(usize::from(self.head) + n) % HISTORY])
    }

    /// The largest sample, 0 when empty.
    #[must_use]
    pub fn peak(&self) -> u64 {
        self.iter().max().unwrap_or(0)
    }
}

/// One reading of a download.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Transfer {
    /// Bytes received so far, what was on disk from before included.
    pub received: u64,
    /// Bytes the release lists.
    pub total: u64,
    /// Bytes a second, smoothed; `None` until there has been enough of the
    /// download to say.
    pub rate: Option<u64>,
    /// Whole seconds left at that rate; `None` without a rate.
    pub left: Option<u64>,
    /// Bytes a second over the whole of this attempt, once it has settled.
    pub average: Option<u64>,
    /// The highest smoothed rate so far, once it has settled.
    pub peak: Option<u64>,
    /// Milliseconds since this attempt began.
    pub elapsed_ms: u64,
    /// How many connections share the download right now (0 before the
    /// first answer).
    pub streams: u8,
    /// Bytes that were not downloaded again: already on disk from an
    /// earlier attempt (a resumed download), or, once updates come in
    /// parts, reused from the installed copy. 0 for a fresh download.
    pub reused_bytes: u64,
    /// How many times a connection was tried again in this attempt.
    pub retries: u32,
}

impl Transfer {
    /// A reading of `received` of `total` bytes and nothing else known.
    #[must_use]
    pub fn new(received: u64, total: u64) -> Self {
        Self {
            received,
            total,
            ..Self::default()
        }
    }

    /// How much has arrived, from 0 to 1.
    #[must_use]
    pub fn fraction(&self) -> f64 {
        if self.total == 0 {
            return 1.0;
        }
        #[allow(clippy::cast_precision_loss)] // a fraction of a download
        let fraction = self.received as f64 / self.total as f64;
        fraction.clamp(0.0, 1.0)
    }
}

/// Turns the bytes of a download, as they arrive, into a few readings a
/// second, with a rate that does not jump about and a time left that
/// follows it.
///
/// It is fed the time since the download began, never a clock of its own,
/// so a test can say exactly when every byte arrived.
#[derive(Clone, Debug)]
pub struct Meter {
    total: u64,
    /// Bytes on disk before this attempt began.
    resumed: u64,
    /// When the last reading went out, `None` before the first.
    said: Option<Duration>,
    /// The start of the window the rate is measured over: when, and how many
    /// bytes had arrived by then.
    window: (Duration, u64),
    /// The smoothed rate, bytes a second, once there is one.
    rate: Option<f64>,
    /// How long the rate has been measured over.
    measured: Duration,
    /// The highest settled smoothed rate.
    peak: f64,
    streams: u8,
    retries: u32,
}

impl Meter {
    /// The most often a reading goes out: four a second.
    pub const EVERY: Duration = Duration::from_millis(250);

    /// How long a download is measured before its rate is said: a rate
    /// from the first quarter second is mostly the connection's start.
    pub const SETTLE: Duration = Duration::from_millis(750);

    /// How quickly the smoothed rate follows a change: after this long a
    /// new speed counts for about two thirds.
    pub const FOLLOW: Duration = Duration::from_secs(3);

    /// A meter for a download of `total` bytes.
    #[must_use]
    pub fn new(total: u64) -> Self {
        Self::resuming(total, 0)
    }

    /// A meter for a download of `total` bytes of which `resumed` are on
    /// disk already: the rate counts only what arrives from now on.
    #[must_use]
    pub fn resuming(total: u64, resumed: u64) -> Self {
        Self {
            total,
            resumed,
            said: None,
            window: (Duration::ZERO, resumed),
            rate: None,
            measured: Duration::ZERO,
            peak: 0.0,
            streams: 0,
            retries: 0,
        }
    }

    /// How many connections share the download now.
    pub fn set_streams(&mut self, streams: u8) {
        self.streams = streams;
    }

    /// How many times a connection was tried again so far.
    pub fn set_retries(&mut self, retries: u32) {
        self.retries = retries;
    }

    /// `received` bytes have arrived `at` this long after the download
    /// began. A reading when one is due: the first, then at most one every
    /// [`Self::EVERY`], and always the last (all of it received).
    pub fn feed(&mut self, at: Duration, received: u64) -> Option<Transfer> {
        let (since, before) = self.window;
        let span = at.saturating_sub(since);
        if span >= Self::EVERY {
            #[allow(clippy::cast_precision_loss)] // a rate in bytes a second
            let now = received.saturating_sub(before) as f64 / span.as_secs_f64();
            // A time constant, not a fixed weight, so a late window (a slow
            // frame of the reading thread) counts for its whole length.
            let weight = 1.0 - (-span.as_secs_f64() / Self::FOLLOW.as_secs_f64()).exp();
            let rate = match self.rate {
                Some(rate) => rate + (now - rate) * weight,
                None => now,
            };
            self.rate = Some(rate);
            self.measured += span;
            self.window = (at, received);
            if self.measured >= Self::SETTLE {
                self.peak = self.peak.max(rate);
            }
        }
        let last = received >= self.total;
        let due = match self.said {
            None => true,
            Some(said) => at.saturating_sub(said) >= Self::EVERY,
        };
        if !(due || last) {
            return None;
        }
        self.said = Some(at);
        Some(self.reading(at, received))
    }

    fn reading(&self, at: Duration, received: u64) -> Transfer {
        let settled = self.measured >= Self::SETTLE;
        let rate = self.rate.filter(|rate| *rate >= 1.0 && settled);
        #[allow(clippy::cast_precision_loss)] // bytes left of a download
        let rest = self.total.saturating_sub(received) as f64;
        #[allow(clippy::cast_precision_loss)] // bytes of this attempt
        let fetched = received.saturating_sub(self.resumed) as f64;
        let average = (settled && at > Duration::ZERO)
            .then_some(fetched / at.as_secs_f64())
            .filter(|average| *average >= 1.0);
        Transfer {
            received,
            total: self.total,
            // Positive and far below `u64::MAX`: the casts cannot wrap.
            rate: rate.map(|rate| rate.round() as u64),
            left: rate.map(|rate| (rest / rate).ceil() as u64),
            average: average.map(|average| average.round() as u64),
            peak: (settled && self.peak >= 1.0).then(|| self.peak.round() as u64),
            elapsed_ms: u64::try_from(at.as_millis()).unwrap_or(u64::MAX),
            streams: self.streams,
            reused_bytes: self.resumed,
            retries: self.retries,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// A steady 2 MB/s, fed in 64 KiB reads: a reading at the start, then
    /// four a second and never more, the last one whole, the bytes only ever
    /// growing, and the rate and time left true once the meter has settled.
    #[test]
    fn a_steady_download_reads_four_times_a_second_and_ends_whole() {
        let total = 10_000_000_u64;
        let rate = 2_000_000_u64;
        let mut meter = Meter::new(total);
        let mut readings = Vec::new();
        let mut received = 0;
        while received < total {
            received = (received + 65_536).min(total);
            let at = Duration::from_micros(received * 1_000_000 / rate);
            if let Some(reading) = meter.feed(at, received) {
                readings.push((at, reading));
            }
        }
        // 5 s at four a second, the first and the last.
        assert!((20..=22).contains(&readings.len()), "{}", readings.len());
        for pair in readings.windows(2) {
            let ((a, ra), (b, rb)) = (pair[0], pair[1]);
            assert!(rb.received >= ra.received, "monotone");
            assert!(
                b.saturating_sub(a) >= Meter::EVERY || rb.received == total,
                "throttled: {a:?} {b:?}"
            );
        }
        let mut history = History::default();
        for (_, reading) in &readings {
            history.record(reading);
        }
        let (_, last) = readings.last().unwrap();
        assert_eq!(last.received, total);
        assert_eq!(last.left, Some(0));
        // Settled: the rate is the line's, and the time left follows it.
        let (_, middle) = readings
            .iter()
            .find(|(at, _)| *at >= Duration::from_secs(2))
            .unwrap();
        let said = middle.rate.unwrap();
        assert!(said.abs_diff(rate) < rate / 50, "{said}");
        let left = middle.left.unwrap();
        let truly = (total - middle.received).div_ceil(rate);
        assert!(left.abs_diff(truly) <= 1, "{left} against {truly}");
        // The statistics a details panel shows.
        let average = last.average.unwrap();
        assert!(average.abs_diff(rate) < rate / 50, "{average}");
        assert!(last.peak.unwrap() >= said);
        assert!(last.elapsed_ms >= 4_900, "{}", last.elapsed_ms);
        // A sample every half second once the rate is said.
        assert!((7..=HISTORY).contains(&history.len()), "{}", history.len());
        assert!(
            history.iter().all(|s| s.abs_diff(rate) < rate / 10),
            "{history:?}"
        );
    }

    /// Nothing is said about the rate in the first moments: one window in,
    /// the reading carries no rate and no time left; once settled it does.
    #[test]
    fn the_rate_waits_until_the_download_has_settled() {
        let mut meter = Meter::new(1_000_000);
        let first = meter.feed(ms(0), 1_000).unwrap();
        assert_eq!((first.rate, first.left), (None, None));
        let early = meter.feed(ms(300), 30_000).unwrap();
        assert_eq!((early.rate, early.left), (None, None));
        assert_eq!((early.average, early.peak), (None, None));
        assert!(meter.feed(ms(400), 40_000).is_none(), "throttled");
        let _ = meter.feed(ms(600), 60_000);
        let settled = meter.feed(ms(900), 90_000).unwrap();
        assert_eq!(settled.rate, Some(100_000));
        assert_eq!(settled.left, Some(10));
    }

    /// `windows` quarter seconds of `per_window` bytes each; the rate of
    /// the last reading.
    fn quarters(
        meter: &mut Meter,
        at: &mut Duration,
        received: &mut u64,
        windows: u64,
        per_window: u64,
    ) -> u64 {
        let mut last = None;
        for _ in 0..windows {
            *at += ms(250);
            *received += per_window;
            last = meter.feed(*at, *received).or(last);
        }
        last.unwrap().rate.unwrap()
    }

    /// A line that halves its speed: the rate follows within a few
    /// seconds, without leaping there on the first slow window.
    #[test]
    fn the_rate_follows_a_change_smoothly() {
        let mut meter = Meter::new(u64::MAX);
        let (mut at, mut received) = (Duration::ZERO, 0);
        let fast = quarters(&mut meter, &mut at, &mut received, 16, 500_000);
        assert!(fast.abs_diff(2_000_000) < 10_000, "{fast}");
        let one_window = quarters(&mut meter, &mut at, &mut received, 1, 250_000);
        assert!(one_window > 1_800_000, "no leap: {one_window}");
        let slow = quarters(&mut meter, &mut at, &mut received, 40, 250_000);
        assert!(slow.abs_diff(1_000_000) < 50_000, "followed: {slow}");
        // The peak remembers the fast part.
        let reading = meter.feed(at + ms(250), received + 250_000).unwrap();
        assert!(reading.peak.unwrap().abs_diff(2_000_000) < 20_000);
    }

    /// A stalled line says no time left rather than "forever", and a
    /// download listed at zero bytes is whole at once.
    #[test]
    fn a_stall_has_no_time_left_and_an_empty_download_is_whole() {
        let mut meter = Meter::new(1_000_000);
        let _ = meter.feed(ms(0), 0);
        for n in 1..=8 {
            let _ = meter.feed(ms(250 * n), 0);
        }
        let stalled = meter.feed(ms(2_500), 0).unwrap();
        assert_eq!((stalled.rate, stalled.left), (None, None));
        let mut empty = Meter::new(0);
        let whole = empty.feed(ms(0), 0).unwrap();
        assert!((whole.fraction() - 1.0).abs() < f64::EPSILON);
    }

    /// A resumed download counts only what arrives now: the bytes already
    /// on disk are neither a leap in the rate nor part of the average.
    #[test]
    fn a_resumed_download_measures_only_what_arrives_now() {
        let mut meter = Meter::resuming(10_000_000, 6_000_000);
        meter.set_streams(4);
        meter.set_retries(1);
        let first = meter.feed(ms(0), 6_000_000).unwrap();
        assert_eq!(first.reused_bytes, 6_000_000);
        assert_eq!(first.streams, 4);
        assert_eq!(first.retries, 1);
        let mut last = first;
        for n in 1..=8 {
            if let Some(reading) = meter.feed(ms(250 * n), 6_000_000 + n * 250_000) {
                last = reading;
            }
        }
        assert_eq!(last.rate, Some(1_000_000));
        assert_eq!(last.average, Some(1_000_000));
        assert_eq!(last.left, Some(2));
    }

    /// The history keeps the newest samples, oldest first.
    #[test]
    fn the_history_rolls_over_keeping_the_newest() {
        let mut history = History::default();
        assert!(history.is_empty());
        for n in 0..(HISTORY as u64 + 5) {
            history.push(n);
        }
        assert_eq!(history.len(), HISTORY);
        let samples: Vec<u64> = history.iter().collect();
        assert_eq!(samples.first(), Some(&5));
        assert_eq!(samples.last(), Some(&(HISTORY as u64 + 4)));
        assert_eq!(history.peak(), HISTORY as u64 + 4);
        // Sampled no more often than every half second, and only with a
        // rate; a new attempt starts over.
        let mut history = History::default();
        let at = |ms, rate| Transfer {
            rate,
            elapsed_ms: ms,
            ..Transfer::default()
        };
        assert!(!history.record(&at(0, None)));
        assert!(history.record(&at(250, Some(10))));
        assert!(!history.record(&at(500, Some(20))));
        assert!(history.record(&at(750, Some(30))));
        assert_eq!(history.iter().collect::<Vec<_>>(), [10, 30]);
        assert!(history.record(&at(100, Some(5))));
        assert_eq!(history.iter().collect::<Vec<_>>(), [5]);
    }

    #[test]
    fn every_stage_names_its_step() {
        assert_eq!(Stage::Verifying.phase(), Phase::Verifying);
        assert_eq!(Stage::Unpacking.phase(), Phase::Extracting);
        assert_eq!(
            Stage::Downloading(Transfer::new(1, 2)).phase(),
            Phase::Downloading
        );
        assert!(Phase::Downloading < Phase::Verifying);
        assert!(Phase::Verifying < Phase::Extracting);
    }
}
