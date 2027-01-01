//! When the next look at the releases is due.
//!
//! Without news a client looks once an hour. A gateway restarts into a new
//! version minutes to an hour before the client's packages are published
//! (`docs/releasing.md`), and tells its clients which version it knows; that
//! word is a *hint*. A hint newer than this build starts an **expectation**:
//! a look at once, then after one, two and five minutes, then every ten to
//! fifteen, and after two hours every half an hour, until a release at least
//! that new is found with this platform's own package.
//!
//! A hint is only a reason to look. What is offered, downloaded and installed
//! comes from the signed release alone, so the worst a lying gateway gets is
//! looks, and those are bounded here: an expectation lasts a day at most,
//! another version named meanwhile changes what is awaited, once a minute at
//! most, and nothing about the pace, and one that ended unmet is followed by a
//! day in which no hint is heard. Only an expectation that was met lets the
//! next begin at once. A download that keeps failing is tried again at its own
//! pace, whatever else is awaited.
//!
//! **GitHub's limit.** Without a sign-in GitHub answers sixty requests an hour
//! for an address, and a `304` counts as one: only a request with an
//! `Authorization` header gets it for nothing (GitHub, "Best practices for
//! using the REST API", under [Use conditional requests][conditional], and
//! "Rate limits for the REST API"). Players behind one address share the
//! sixty, so whatever was named,
//! found or broken, [`Pace::most`] is all a client asks by itself in an hour:
//! six of them stay below the limit in the worst one, with some left for a
//! start and a press on "Check for updates".
//!
//! Everything takes the time it is told, so a test runs a whole day through
//! it without waiting.
//!
//! [conditional]: https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api#use-conditional-requests

use crate::version;
use semver::Version;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How often to look. [`Pace::default`] is what a client uses; a test
/// shortens it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// Between two looks without news.
    pub every: Duration,
    /// After the first looks of an expectation, or after downloads that
    /// failed.
    pub first: [Duration; 3],
    /// The shortest and longest pause after those.
    pub steady: (Duration, Duration),
    /// Between looks once an expectation is [`Self::slow_after`] old.
    pub slow: Duration,
    /// When an expectation slows down.
    pub slow_after: Duration,
    /// How long an expectation lasts, and how long none begins after one
    /// that was not met.
    pub lasts: Duration,
    /// How long an awaited version stands before another one named takes its
    /// place.
    pub stands: Duration,
    /// The most looks in [`HOUR`].
    pub most: usize,
}

/// What GitHub counts its requests over.
pub const HOUR: Duration = Duration::from_hours(1);

impl Default for Pace {
    fn default() -> Self {
        let minutes = Duration::from_mins;
        Self {
            every: Duration::from_hours(1),
            first: [minutes(1), minutes(2), minutes(5)],
            steady: (minutes(10), minutes(15)),
            slow: minutes(30),
            slow_after: Duration::from_hours(2),
            lasts: Duration::from_hours(24),
            stands: minutes(1),
            most: 8,
        }
    }
}

impl Pace {
    /// The usual pace, looking `every` so often without news.
    #[must_use]
    pub fn every(every: Duration) -> Self {
        Self {
            every,
            ..Self::default()
        }
    }
}

/// How a look ended, as far as the next one depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look<'a> {
    /// Nothing newer that this platform can have, or no answer.
    Nothing,
    /// A newer release this platform can have, whatever became of it.
    Found(&'a str),
    /// One whose download failed: what arrived is kept, and it is tried
    /// again soon.
    Broken(&'a str),
}

#[derive(Clone, Debug)]
struct Expected {
    version: Version,
    since: Instant,
    looks: usize,
    /// When `version` was taken up.
    named: Instant,
    /// The last word since, not taken up yet.
    next: Option<Version>,
}

/// When the next look is due, and what is awaited.
#[derive(Clone, Debug)]
pub struct Schedule {
    pace: Pace,
    current: Version,
    expected: Option<Expected>,
    /// No hint is heard before this.
    deaf_until: Option<Instant>,
    /// The newest release found.
    found: Option<Version>,
    broken: usize,
    /// The last looks, [`Pace::most`] of them at most.
    recent: VecDeque<Instant>,
}

impl Schedule {
    /// For a build at `current`.
    #[must_use]
    pub fn new(current: Version, pace: Pace) -> Self {
        Self {
            pace,
            current,
            expected: None,
            deaf_until: None,
            found: None,
            broken: 0,
            recent: VecDeque::new(),
        }
    }

    /// A gateway names `version`. Answers whether to look at once.
    pub fn hint(&mut self, version: &Version, now: Instant) -> bool {
        self.settle(now);
        if !version::is_offered(version, &self.current)
            || self.found.as_ref().is_some_and(|found| found >= version)
        {
            return false;
        }
        if let Some(expected) = &mut self.expected {
            expected.next = (expected.version != *version).then(|| version.clone());
            self.settle(now);
            return false;
        }
        if self.deaf_until.is_some_and(|until| now < until) {
            return false;
        }
        self.expected = Some(Expected {
            version: version.clone(),
            since: now,
            looks: 0,
            named: now,
            next: None,
        });
        true
    }

    /// The version awaited, if one is.
    pub fn expected(&mut self, now: Instant) -> Option<String> {
        self.settle(now);
        self.expected.as_ref().map(|e| e.version.to_string())
    }

    /// Nothing is awaited any more: the player switched checking off.
    pub fn forget(&mut self) {
        self.expected = None;
    }

    /// Takes note of a look that ended now.
    pub fn looked(&mut self, look: Look<'_>, now: Instant) {
        self.settle(now);
        self.recent.push_back(now);
        while self.recent.len() > self.pace.most {
            self.recent.pop_front();
        }
        if let Some(expected) = &mut self.expected {
            expected.looks += 1;
        }
        self.broken = match look {
            Look::Broken(_) => self.broken + 1,
            _ => 0,
        };
        let (Look::Found(found) | Look::Broken(found)) = look else {
            return;
        };
        let Ok(found) = Version::parse(found) else {
            return;
        };
        if self.expected.as_ref().is_some_and(|e| found >= e.version) {
            self.expected = None;
        }
        self.found = Some(found);
    }

    /// Staging hints may bring the next lobby check forward, but never
    /// interrupt a retry. Only the installed build sets a floor for hints.
    pub(crate) fn staging_hint(&self, version: &Version, now: Instant) -> Option<Instant> {
        let (current, filming) = crate::staging::build(&self.current.to_string())?;
        let (hint, harness) = crate::staging::build(&version.to_string())?;
        if self.broken > 0 || filming != harness || hint <= current {
            return None;
        }
        Some(
            self.recent
                .back()
                .map_or(now, |last| now.max(*last + self.pace.stands)),
        )
    }

    pub(crate) fn staging_wait(&self) -> Duration {
        self.retry(self.pace.every)
            .unwrap_or(Duration::from_mins(2))
    }

    fn retry(&self, steady: Duration) -> Option<Duration> {
        let step = self.broken.checked_sub(1)?;
        Some(self.pace.first.get(step).copied().unwrap_or(steady))
    }

    /// How long to wait from `now` before the next look. `chance` (0 to 1)
    /// spreads clients that were told the same thing at the same moment;
    /// `held` is how long the server asked for no request at all.
    pub fn wait(&mut self, now: Instant, chance: f64, held: Option<Duration>) -> Duration {
        self.settle(now);
        let pace = &self.pace;
        let spread = |(low, high): (Duration, Duration)| {
            low + high.saturating_sub(low).mul_f64(chance.clamp(0.0, 1.0))
        };
        let ladder = |step: usize| pace.first.get(step).copied();
        let usual = spread((pace.every.mul_f64(0.9), pace.every));
        let wait = if let Some(retry) = self.retry(usual) {
            retry
        } else if let Some(expected) = &self.expected {
            if now.saturating_duration_since(expected.since) >= pace.slow_after {
                spread((pace.slow.mul_f64(0.8), pace.slow))
            } else {
                ladder(expected.looks.saturating_sub(1)).unwrap_or_else(|| spread(pace.steady))
            }
        } else {
            usual
        };
        wait.max(held.unwrap_or_default()).max(self.spared(now))
    }

    /// How long from `now` until another look is within [`Pace::most`].
    #[must_use]
    pub fn spared(&self, now: Instant) -> Duration {
        match self.recent.front() {
            Some(first) if self.recent.len() >= self.pace.most => {
                (*first + HOUR).saturating_duration_since(now)
            }
            _ => Duration::ZERO,
        }
    }

    /// Ends an expectation that has lasted long enough, and takes up the last
    /// version named once the one before it has stood.
    fn settle(&mut self, now: Instant) {
        let lasts = self.pace.lasts;
        if let Some(expected) = &self.expected
            && now.saturating_duration_since(expected.since) >= lasts
        {
            self.deaf_until = Some(expected.since + lasts * 2);
            self.expected = None;
        }
        if let Some(expected) = &mut self.expected
            && now.saturating_duration_since(expected.named) >= self.pace.stands
            && let Some(next) = expected.next.take()
        {
            expected.version = next;
            expected.named = now;
        }
    }
}

/// A share of a pause taken at random, 0 to 1.
pub(crate) fn chance() -> f64 {
    let mut noise = [0u8; 2];
    if getrandom::fill(&mut noise).is_ok() {
        f64::from(u16::from_le_bytes(noise)) / f64::from(u16::MAX)
    } else {
        0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_mins(1);

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn schedule() -> (Schedule, Instant) {
        (Schedule::new(v("0.5.3"), Pace::default()), Instant::now())
    }

    /// Looks in vain until `until`, naming a version before each wait, and
    /// answers when it looked, in minutes from the start.
    fn in_vain(
        schedule: &mut Schedule,
        start: Instant,
        until: Duration,
        mut named: impl FnMut(usize) -> Option<Version>,
    ) -> Vec<u64> {
        let (mut at, mut looks) = (start, Vec::new());
        while at < start + until {
            looks.push((at - start).as_secs() / 60);
            schedule.looked(Look::Nothing, at);
            if let Some(version) = named(looks.len()) {
                schedule.hint(&version, at);
            }
            at += schedule.wait(at, 1.0, None);
        }
        looks
    }

    #[test]
    fn staging_hints_share_a_gap_and_cannot_raise_the_floor_or_cancel_backoff() {
        let build = |n| v(&crate::staging::version(n, false));
        let mut s = Schedule::new(build(3), Pace::default());
        let t = Instant::now();
        s.looked(Look::Nothing, t);
        assert_eq!(s.staging_wait(), 2 * MINUTE);
        assert_eq!(s.staging_hint(&build(3), t), None);
        assert_eq!(s.staging_hint(&v("1.0.0"), t), None);
        assert_eq!(
            s.staging_hint(&v(&crate::staging::version(8, true)), t),
            None
        );
        assert_eq!(s.staging_hint(&build(u64::MAX), t), Some(t + MINUTE));
        s.looked(Look::Nothing, t + MINUTE);
        for n in 4..20 {
            assert_eq!(s.staging_hint(&build(n), t + MINUTE), Some(t + 2 * MINUTE));
        }
        for minutes in [1, 2, 5, 60, 60] {
            s.looked(Look::Broken("0.0.0-staging.4"), t + 2 * MINUTE);
            assert_eq!(s.staging_wait(), minutes * MINUTE);
            assert_eq!(s.staging_hint(&build(5), t + 3 * MINUTE), None);
        }
        s.looked(Look::Found("0.0.0-staging.4"), t + 4 * MINUTE);
        assert_eq!(s.staging_wait(), 2 * MINUTE);
        assert_eq!(
            s.staging_hint(&build(5), t + 6 * MINUTE),
            Some(t + 6 * MINUTE)
        );
    }

    #[test]
    fn without_a_hint_it_looks_every_hour() {
        let (mut s, t) = schedule();
        assert_eq!(
            in_vain(&mut s, t, 4 * 60 * MINUTE, |_| None),
            [0, 60, 120, 180]
        );
        assert_eq!(s.wait(t, 0.0, None), 54 * MINUTE, "and spreads the clients");
    }

    #[test]
    fn a_hint_before_the_release_looks_at_once_and_then_ever_slower() {
        let (mut s, t) = schedule();
        s.looked(Look::Nothing, t);
        assert!(s.hint(&v("0.5.4"), t));
        assert_eq!(s.expected(t).as_deref(), Some("0.5.4"));
        let looks = in_vain(&mut s, t, 3 * 60 * MINUTE, |_| Some(v("0.5.4")));
        assert_eq!(looks[..8], [0, 1, 3, 8, 23, 38, 53, 68]);
        assert_eq!(
            looks[looks.len() - 3..],
            [113, 128, 158],
            "slower after two hours"
        );
        // It is there: the expectation is met, and the next one may begin.
        let later = t + 200 * MINUTE;
        s.looked(Look::Found("0.5.4"), later);
        assert_eq!(s.expected(later), None);
        assert_eq!(s.wait(later, 1.0, None), 60 * MINUTE);
        assert!(!s.hint(&v("0.5.4"), later), "found already");
        assert!(s.hint(&v("0.6.0"), later));
    }

    #[test]
    fn only_a_version_this_build_would_be_offered_is_awaited() {
        let (mut s, t) = schedule();
        for named in ["0.5.3", "0.5.2", "0.5.4-beta.1"] {
            assert!(!s.hint(&v(named), t), "{named}");
        }
        assert_eq!(s.expected(t), None);
    }

    /// A gateway that names a new version every time it is asked gets what
    /// one honest version gets, and after a day nothing for a day.
    #[test]
    fn a_lying_gateway_costs_a_bounded_number_of_looks_and_is_forgotten() {
        let (mut s, t) = schedule();
        let day = 24 * 60 * MINUTE;
        assert!(s.hint(&v("9.0.0"), t));
        let mut patch = 0;
        let lie = |_: usize| {
            patch += 1;
            Some(Version::new(9, 0, patch))
        };
        let looks = in_vain(&mut s, t, 2 * day, lie);
        let first = looks.iter().filter(|m| **m < 24 * 60).count();
        assert!(first <= 57, "{first} looks on the first day");
        let second = looks.len() - first;
        assert!(second <= 25, "{second} looks on the second");
        // And after that it may be believed again.
        assert!(s.hint(&v("9.9.9"), t + 2 * day + MINUTE));
    }

    /// Six clients behind one address, started in the same minute, told of a
    /// version nobody publishes, with a download that keeps breaking: what they
    /// ask in any hour stays below GitHub's sixty.
    #[test]
    fn six_clients_behind_one_address_stay_below_the_limit() {
        let worst_hour = |looks: &[u64]| {
            let after = |from: u64| {
                looks
                    .iter()
                    .filter(|m| **m >= from && **m < from + 60)
                    .count()
            };
            (0..24 * 60).map(after).max().unwrap()
        };
        for broken in [false, true] {
            for chance in [0.0, 0.5, 1.0] {
                let (mut s, t) = schedule();
                let (mut at, mut looks) = (t, Vec::new());
                let mut patch = 0;
                while at < t + 24 * 60 * MINUTE {
                    looks.push((at - t).as_secs() / 60);
                    // The download breaks every other time it is tried.
                    s.looked(
                        if broken && looks.len() % 2 == 0 {
                            Look::Broken("0.5.4")
                        } else {
                            Look::Nothing
                        },
                        at,
                    );
                    patch += 1;
                    if s.hint(&Version::new(9, 0, patch), at) {
                        at += s.spared(at);
                    } else {
                        at += s.wait(at, chance, None);
                    }
                }
                let most = worst_hour(&looks);
                assert!(6 * most < 60, "{most} in an hour ({broken}, {chance})");
            }
        }
    }

    /// A gateway that says something else on every page: the last word counts,
    /// and is taken up once the one before has stood a minute.
    #[test]
    fn what_is_awaited_changes_once_a_minute_at_most() {
        let (mut s, t) = schedule();
        assert!(s.hint(&v("0.5.4"), t));
        let mut said = vec![s.expected(t)];
        for second in 1..=180u32 {
            let now = t + Duration::from_secs(second.into());
            let version = if second % 2 == 0 { "0.5.4" } else { "0.6.0" };
            assert!(!s.hint(&v(version), now));
            let awaited = s.expected(now);
            if said.last() != Some(&awaited) {
                said.push(awaited);
            }
        }
        assert!(said.len() <= 4, "{said:?}");
        // One change of mind is taken up without another word.
        let (mut s, t) = schedule();
        assert!(s.hint(&v("0.5.4"), t));
        s.hint(&v("0.6.0"), t + Duration::from_secs(1));
        assert_eq!(s.expected(t + MINUTE / 2).as_deref(), Some("0.5.4"));
        assert_eq!(s.expected(t + MINUTE).as_deref(), Some("0.6.0"));
        // And taking it back leaves what stood.
        s.hint(&v("0.6.1"), t + MINUTE);
        s.hint(&v("0.6.0"), t + MINUTE);
        assert_eq!(s.expected(t + 3 * MINUTE).as_deref(), Some("0.6.0"));
    }

    #[test]
    fn a_spent_limit_outlasts_every_step() {
        let (mut s, t) = schedule();
        assert!(s.hint(&v("0.5.4"), t));
        s.looked(Look::Nothing, t);
        assert_eq!(s.wait(t, 0.0, Some(40 * MINUTE)), 40 * MINUTE);
        assert_eq!(s.wait(t, 0.0, Some(Duration::from_secs(5))), MINUTE);
    }

    #[test]
    fn a_broken_download_is_tried_again_soon_and_then_every_hour() {
        // Whatever else is awaited: a gateway naming a version nobody ever
        // publishes does not have it fetched more often.
        for named in [None, Some(v("9.0.0"))] {
            let (mut s, t) = schedule();
            if let Some(version) = &named {
                assert!(s.hint(version, t));
            }
            for minutes in [1, 2, 5, 60, 60] {
                s.looked(Look::Broken("0.5.4"), t);
                assert_eq!(s.wait(t, 1.0, None), minutes * MINUTE, "{named:?}");
            }
            s.looked(Look::Found("0.5.4"), t);
            let wait = s.wait(t, 1.0, None);
            assert_eq!(wait, if named.is_some() { 15 } else { 60 } * MINUTE);
        }
    }
}
