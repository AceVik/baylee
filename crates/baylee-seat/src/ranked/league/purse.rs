//! What the league AIs of one machine share, in one directory: how each way
//! to a provider stands, the matches a subscription bore today, how much of
//! its plan is used, and who plays under its sign-in now. Every AI is a
//! process of its own, so all of it is files, each written whole and each
//! change under a lock. No key and no sign-in is ever among them.

use crate::deckbuild::facts::write_whole;
use baylee_account::ranked::ai::league::{Path as WayPath, PathState, Provider};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

/// From this share of its plan's quota on, no new match begins under a
/// subscription: one that began is to be finished under it.
pub const NEARLY_USED: f64 = 90.0;
/// How long a way that failed is left alone, by what failed, where nobody
/// said when it works again.
const HOLD_QUOTA: i64 = 30 * 60;
const HOLD_SIGN_IN: i64 = 60 * 60;
const HOLD_REACH: i64 = 10 * 60;

/// How a way stood when it was last tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    /// How it stood.
    pub state: PathState,
    /// The UNIX second from which it is tried again.
    pub until: Option<i64>,
    /// When that was found.
    pub at: i64,
}

/// The matches a subscription bore on a UTC day.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Games {
    day: i64,
    count: u32,
}

/// What a client said of its plan ([`crate::mcp_codex`] writes it).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quota {
    /// The used share in percent, of the plan's fullest window.
    pub used_percent: f64,
    /// When that window is empty again.
    pub until: Option<i64>,
    /// When it was read.
    pub at: i64,
}

/// A place under a sign-in, held by this process until it is dropped.
#[derive(Debug)]
pub struct Lease {
    _file: File,
}

/// The shared directory.
#[derive(Clone, Debug)]
pub struct Purse {
    dir: PathBuf,
}

fn day(now: i64) -> i64 {
    now.div_euclid(86_400)
}

impl Purse {
    /// The purse in `dir`, made where it is not there yet.
    ///
    /// # Errors
    /// The directory cannot be made.
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        Ok(Self {
            dir: dir.to_owned(),
        })
    }

    fn file(&self, provider: Provider, what: &str) -> PathBuf {
        self.dir.join(format!("{}-{what}", provider.as_str()))
    }

    /// Where the provider's quota is written down.
    #[must_use]
    pub fn quota_file(&self, provider: Provider) -> PathBuf {
        self.file(provider, "quota.json")
    }

    /// The book of what the provider's key cost, over every AI here.
    #[must_use]
    pub fn book(&self, provider: Provider) -> PathBuf {
        self.file(provider, "spend.json")
    }

    fn stand_file(&self, provider: Provider, path: WayPath) -> PathBuf {
        self.file(provider, &format!("{}.json", path.as_str()))
    }

    /// Changes one file of the provider's while no other process does.
    fn alone<R>(&self, provider: Provider, change: impl FnOnce() -> R) -> std::io::Result<R> {
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.file(provider, "change.lock"))?;
        lock.lock()?;
        Ok(change())
    }

    /// How the way stood when last tried, whatever became of it since.
    #[must_use]
    pub fn last(&self, provider: Provider, path: WayPath) -> Option<Stand> {
        read(&self.stand_file(provider, path))
    }

    /// Why the way is left alone at `now`, if it is.
    #[must_use]
    pub fn held(&self, provider: Provider, path: WayPath, now: i64) -> Option<Stand> {
        self.last(provider, path).filter(|stand| {
            stand.state != PathState::Working && stand.until.is_some_and(|until| until > now)
        })
    }

    /// The way was found to stand as `state`, until `until` where its
    /// provider said so, else for a while that depends on the state.
    pub fn found(
        &self,
        provider: Provider,
        path: WayPath,
        state: PathState,
        until: Option<i64>,
        now: i64,
    ) {
        let hold = match state {
            PathState::Working => None,
            PathState::QuotaUsed => Some(HOLD_QUOTA),
            PathState::SpendLimit => Some((day(now) + 1) * 86_400 - now),
            PathState::SignInRefused | PathState::Missing => Some(HOLD_SIGN_IN),
            PathState::NotReachable | PathState::Other => Some(HOLD_REACH),
        };
        let stand = Stand {
            state,
            until: hold.map(|hold| until.filter(|at| *at > now).unwrap_or(now + hold)),
            at: now,
        };
        self.write(provider, &self.stand_file(provider, path), &stand);
    }

    fn write(&self, provider: Provider, file: &Path, what: &impl Serialize) {
        let written = serde_json::to_vec(what)
            .map_err(std::io::Error::other)
            .and_then(|bytes| self.alone(provider, || write_whole(file, &bytes))?);
        if let Err(e) = written {
            tracing::warn!(error = %e, path = %file.display(), "the league AIs' shared state was not written");
        }
    }

    /// How much of the provider's plan is used, as last read.
    #[must_use]
    pub fn quota(&self, provider: Provider) -> Option<Quota> {
        read(&self.quota_file(provider))
    }

    /// When a plan that is nearly used up at `now` is empty again.
    #[must_use]
    pub fn nearly_used(&self, provider: Provider, now: i64) -> Option<i64> {
        let quota = self
            .quota(provider)
            .filter(|quota| quota.used_percent >= NEARLY_USED)?;
        Some(quota.until.unwrap_or(quota.at + HOLD_QUOTA)).filter(|until| *until > now)
    }

    /// The matches the provider's subscription bore today.
    #[must_use]
    pub fn games_today(&self, provider: Provider, now: i64) -> u32 {
        read::<Games>(&self.file(provider, "games.json"))
            .filter(|games| games.day == day(now))
            .map_or(0, |games| games.count)
    }

    /// One more match under the provider's subscription.
    pub fn count_game(&self, provider: Provider, now: i64) {
        let file = self.file(provider, "games.json");
        let counted = self.alone(provider, || {
            let games = Games {
                day: day(now),
                count: self.games_today(provider, now).saturating_add(1),
            };
            serde_json::to_vec(&games)
                .map_err(std::io::Error::other)
                .and_then(|bytes| write_whole(&file, &bytes))
        });
        if let Err(e) = counted.flatten() {
            tracing::warn!(error = %e, "a match under a subscription was not counted");
        }
    }

    /// A free place under the provider's sign-in, of `places`; `None` where
    /// others hold them all.
    #[must_use]
    pub fn lease(&self, provider: Provider, places: u8) -> Option<Lease> {
        (0..places.max(1)).find_map(|place| self.hold(provider, &format!("place-{place}")))
    }

    /// Writes down how many may play under the provider's sign-in, for the
    /// AIs of the machine that Central tells no limits ([`Self::allowed`]).
    pub fn allow(&self, provider: Provider, places: u8) {
        if self.allowed(provider) != Some(places.max(1)) {
            self.write(provider, &self.file(provider, "places.json"), &places);
        }
    }

    /// How many may play under the provider's sign-in, as a league AI last
    /// heard it from Central; `None`, and no limit, where none has.
    #[must_use]
    pub fn allowed(&self, provider: Provider) -> Option<u8> {
        read::<u8>(&self.file(provider, "places.json")).map(|places| places.max(1))
    }

    /// The right to ask whether the way works; `None` while another asks.
    #[must_use]
    pub fn probing(&self, provider: Provider, path: WayPath) -> Option<Lease> {
        self.hold(provider, &format!("ask-{}", path.as_str()))
    }

    fn hold(&self, provider: Provider, what: &str) -> Option<Lease> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.file(provider, &format!("{what}.lock")))
            .ok()?;
        file.try_lock().ok()?;
        Some(Lease { _file: file })
    }
}

fn read<T: for<'de> Deserialize<'de>>(file: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) struct Dir(pub(crate) PathBuf);

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    pub(crate) fn dir() -> Dir {
        Dir(std::env::temp_dir().join(format!("baylee-purse-{}", uuid::Uuid::now_v7())))
    }

    const NOW: i64 = 1_800_000_000;

    #[test]
    fn a_way_that_failed_is_left_alone_until_it_may_work_again() {
        let dir = dir();
        let purse = Purse::open(&dir.0).unwrap();
        let (who, by) = (Provider::Openai, WayPath::Subscription);
        assert_eq!(purse.held(who, by, NOW), None);
        purse.found(who, by, PathState::QuotaUsed, Some(NOW + 5000), NOW);
        assert_eq!(
            purse.held(who, by, NOW + 4999).map(|s| s.state),
            Some(PathState::QuotaUsed)
        );
        assert_eq!(purse.held(who, by, NOW + 5000), None);
        // Another path and another process's purse on the same directory.
        assert_eq!(purse.held(who, WayPath::Key, NOW), None);
        let other = Purse::open(&dir.0).unwrap();
        assert!(other.held(who, by, NOW).is_some());
        other.found(who, by, PathState::Working, None, NOW);
        assert_eq!(purse.held(who, by, NOW), None);
        // A moment that is over already is no moment.
        purse.found(who, by, PathState::NotReachable, Some(NOW - 1), NOW);
        assert_eq!(purse.last(who, by).unwrap().until, Some(NOW + 600));
    }

    #[test]
    fn the_places_are_the_ones_central_last_named() {
        let dir = dir();
        let (one, two) = (Purse::open(&dir.0).unwrap(), Purse::open(&dir.0).unwrap());
        assert_eq!(two.allowed(Provider::Openai), None);
        one.allow(Provider::Openai, 3);
        assert_eq!(two.allowed(Provider::Openai), Some(3));
        assert_eq!(two.allowed(Provider::Anthropic), None);
        one.allow(Provider::Openai, 1);
        assert_eq!(two.allowed(Provider::Openai), Some(1));
    }

    #[test]
    fn a_plan_nearly_used_up_begins_no_match() {
        let dir = dir();
        let purse = Purse::open(&dir.0).unwrap();
        let write = |used: f64, until: Option<i64>| {
            let quota = Quota {
                used_percent: used,
                until,
                at: NOW,
            };
            std::fs::write(
                purse.quota_file(Provider::Anthropic),
                serde_json::to_vec(&quota).unwrap(),
            )
            .unwrap();
        };
        write(89.0, Some(NOW + 100));
        assert_eq!(purse.nearly_used(Provider::Anthropic, NOW), None);
        write(90.0, Some(NOW + 100));
        assert_eq!(purse.nearly_used(Provider::Anthropic, NOW), Some(NOW + 100));
        assert_eq!(purse.nearly_used(Provider::Anthropic, NOW + 100), None);
    }

    #[test]
    fn matches_are_counted_by_the_day_and_over_every_process() {
        let dir = dir();
        let (one, two) = (Purse::open(&dir.0).unwrap(), Purse::open(&dir.0).unwrap());
        one.count_game(Provider::Openai, NOW);
        two.count_game(Provider::Openai, NOW);
        assert_eq!(one.games_today(Provider::Openai, NOW), 2);
        assert_eq!(one.games_today(Provider::Anthropic, NOW), 0);
        assert_eq!(one.games_today(Provider::Openai, NOW + 86_400), 0);
    }

    #[test]
    fn a_sign_in_bears_as_many_as_it_has_places() {
        let dir = dir();
        let (one, two) = (Purse::open(&dir.0).unwrap(), Purse::open(&dir.0).unwrap());
        let first = one.lease(Provider::Openai, 1).unwrap();
        assert!(two.lease(Provider::Openai, 1).is_none());
        assert!(two.lease(Provider::Anthropic, 1).is_some());
        let second = two.lease(Provider::Openai, 2);
        assert!(second.is_some() && one.lease(Provider::Openai, 2).is_none());
        drop(first);
        assert!(two.lease(Provider::Openai, 1).is_some());
        // One asks whether a way works, not all at once.
        let asks = one.probing(Provider::Openai, WayPath::Key);
        assert!(asks.is_some() && two.probing(Provider::Openai, WayPath::Key).is_none());
    }
}
