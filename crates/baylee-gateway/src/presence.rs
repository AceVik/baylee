//! Who is here right now, as a number (`GET /lobby/stats`, WG-0).
//!
//! A session row says nothing about presence: a guest's lasts thirty days
//! and an account's twelve hours after its last request, so counting them
//! would call a player who closed the lid last week "online". What does say
//! it is a live connection. Lobby, social and player seat sockets each hold
//! a [`Present`], and the stats route counts distinct accounts holding one
//! or playing through a seat bridge. In memory only, never logged, and never
//! answered to a player as anything but a count. Of all of it the store keeps
//! the day an account was here last ([`spawn_days`]), for whoever administers
//! the gateway.

use crate::{AppState, ErrorBody, Json, Shared, StatusCode, auth, err};
use parking_lot::Mutex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::time::{Duration, Instant};

/// How often an account's first socket opening or last closing may wake
/// `/lobby/ws`.
///
/// Each wake has every lobby socket render its page again, the online count
/// with it, and any account can open and close sockets as fast as it likes.
/// So the first coming or going after a quiet round is told at once, and
/// whatever comes or goes inside the round once, at its end.
const WAKE_AT_MOST: Duration = Duration::from_secs(1);

/// How many sockets one account (or one chair's seat token) may hold open.
///
/// A client holds a lobby feed and a social socket per device and a watch or
/// seat socket beside them, so this leaves room for several devices and for
/// a flapping connection whose dead sockets have not timed out yet. Every
/// socket is read and asked after its session every five seconds for as long
/// as it stays open, which is why it has a bound at all.
pub(crate) const SOCKETS_PER_HOLDER: usize = 32;

/// A place for one more of `holder`'s sockets, held for as long as the
/// socket is open, or `429` while it holds all of its own.
pub(crate) fn socket_place(
    state: &AppState,
    holder: &str,
) -> Result<auth::Held, (StatusCode, Json<ErrorBody>)> {
    state
        .sockets
        .take(holder)
        .ok_or_else(|| err(StatusCode::TOO_MANY_REQUESTS, "too many sockets"))
}

/// A ranked session has a per-match pseudonym (`central::routes::ranked_session`).
/// It remains visible to Central's activity calculation, but it does not
/// represent an additional player on top of the account's own sockets.
fn counts_as_player(id: &str) -> bool {
    !id.starts_with("ranked/")
}

/// Keep the public count under the same lock as the session owners so a
/// lobby fan-out need not scan every connected account once per reader.
#[derive(Default)]
struct Open {
    /// Each account's or ranked pseudonym's open sockets.
    sockets: BTreeMap<String, Here>,
    /// Distinct accounts, excluding per-match pseudonyms.
    players: usize,
}

/// One account's open sockets.
#[derive(Default)]
struct Here {
    /// Admission times of the sockets still open.
    connections: Vec<u64>,
    /// When the first of them opened, in Unix seconds. It goes with the last:
    /// how long somebody is here is known while they are, and kept nowhere.
    since: u64,
}

/// Accounts with an open socket and their visit history.
#[derive(Default)]
pub(crate) struct Presence {
    /// Open sockets per account. An account with two windows open is one
    /// player.
    open: Arc<Mutex<Open>>,
    /// How many sockets each account has ever opened here. A departure
    /// armed when the last one closed reads it again when it falls due: a
    /// different number is a player who came back in between, even if they
    /// have left again since and the later departure is the one to act.
    visits: Mutex<BTreeMap<String, u64>>,
    /// Who opened a socket since [`Presence::seen`] was asked last, for the day
    /// they were here last ([`spawn_days`]).
    came: Mutex<BTreeSet<String>>,
    /// Wakes `/lobby/ws` when an account's first socket opens or its last
    /// closes, so `players_online` is pushed rather than polled; `None` in a
    /// book nobody listens to.
    wake: Option<Arc<Wake>>,
}

/// One open socket. Dropping the guard marks it closed.
pub(crate) struct Present {
    admitted: u64,
    /// The map it counts in.
    open: Arc<Mutex<Open>>,
    /// Whose socket it is.
    account_id: String,
    /// Wakes `/lobby/ws` when the account's last socket closes.
    wake: Option<Arc<Wake>>,
}

/// The lobby's wake for comings and goings, at most once a round
/// ([`WAKE_AT_MOST`]).
struct Wake {
    /// `lobby_changed`.
    changed: tokio::sync::broadcast::Sender<()>,
    /// How long a round lasts.
    round: Duration,
    /// When the lobby was last woken for a coming or going, and whether
    /// somebody came or went since and waits for the round's end.
    last: Mutex<(Option<Instant>, bool)>,
    /// One sleeper for the gateway, armed by the first deferred change.
    pending: Notify,
}

impl Wake {
    /// Somebody came or went at `now`: the lobby hears it at once unless it
    /// already heard of one this round, and then at the round's end.
    fn came_or_went(&self, now: Instant) {
        {
            let mut last = self.last.lock();
            if self.in_round(last.0, now) {
                if !last.1 {
                    last.1 = true;
                    self.pending.notify_one();
                }
                return;
            }
            // A wake now says what was held as well, for each socket renders
            // the lobby as it is when it wakes.
            *last = (Some(now), false);
        }
        let _ = self.changed.send(());
    }

    /// Deliver the trailing update at its deadline. Extra arrivals do not
    /// postpone it. Notify retains one permit even before the task starts.
    async fn run(&self) {
        loop {
            self.pending.notified().await;
            let (last, waiting) = *self.last.lock();
            if let (Some(last), true) = (last, waiting) {
                tokio::time::sleep_until(last + self.round).await;
                self.flush(Instant::now());
            }
        }
    }

    /// Tells what a round held back, once the round is over at `now`.
    fn flush(&self, now: Instant) {
        let due = {
            let mut last = self.last.lock();
            let due = last.1 && !self.in_round(last.0, now);
            if due {
                *last = (Some(now), false);
            }
            due
        };
        if due {
            let _ = self.changed.send(());
        }
    }

    /// Whether `now` falls inside the round a wake at `woken` began.
    fn in_round(&self, woken: Option<Instant>, now: Instant) -> bool {
        woken.is_some_and(|woken| now.saturating_duration_since(woken) < self.round)
    }
}

/// Tells `/lobby/ws` what a round held back, without polling an idle gateway.
pub(crate) fn spawn(state: Shared) {
    tokio::spawn(async move {
        if let Some(wake) = &state.presence.wake {
            wake.run().await;
        }
    });
}

/// How often the day somebody was here last is written.
const DAYS_EVERY: Duration = Duration::from_secs(60);

/// Writes the UTC day each account is here on, once a day for each: whoever
/// administers the gateway sees when an account was last used, and no more than
/// the day (`docs/privacy.md`).
pub(crate) fn spawn_days(state: Shared) {
    tokio::spawn(async move {
        let mut written = (None, BTreeSet::new());
        let mut interval = tokio::time::interval(DAYS_EVERY);
        loop {
            interval.tick().await;
            let now = time::OffsetDateTime::now_utc();
            if written.0 != Some(now.date()) {
                written = (Some(now.date()), BTreeSet::new());
            }
            // A pseudonym of a ranked match is no account's id.
            let here: Vec<uuid::Uuid> = state
                .presence
                .seen()
                .iter()
                .filter_map(|id| uuid::Uuid::parse_str(id).ok())
                .filter(|id| !written.1.contains(id))
                .collect();
            if here.is_empty() {
                continue;
            }
            match baylee_db::manage::players::are_here(&state.db, here.clone(), now).await {
                Ok(()) => written.1.extend(here),
                Err(e) => {
                    // Those who have left meanwhile are written next time.
                    let mut came = state.presence.came.lock();
                    came.extend(here.iter().map(ToString::to_string));
                    drop(came);
                    tracing::warn!("the day accounts were here last: {e}");
                }
            }
        }
    });
}

impl Presence {
    /// Builds a presence book that wakes `changed` when `players_online`
    /// moves, at most once a round ([`WAKE_AT_MOST`], [`spawn`]).
    pub(crate) fn with_notifier(changed: tokio::sync::broadcast::Sender<()>) -> Self {
        Self::waking(changed, WAKE_AT_MOST)
    }

    /// A presence book that wakes `changed` at most once every `round`.
    fn waking(changed: tokio::sync::broadcast::Sender<()>, round: Duration) -> Self {
        Self {
            wake: Some(Arc::new(Wake {
                changed,
                round,
                last: Mutex::new((None, false)),
                pending: Notify::new(),
            })),
            ..Self::default()
        }
    }

    /// Track an open socket until its guard drops.
    pub(crate) fn enter(&self, account_id: &str) -> Present {
        let admitted = auth::now_secs();
        let first = {
            let mut open = self.open.lock();
            let here = open
                .sockets
                .entry(account_id.to_owned())
                .or_insert_with(|| Here {
                    connections: Vec::new(),
                    since: admitted,
                });
            here.connections.push(admitted);
            let first = here.connections.len() == 1 && counts_as_player(account_id);
            open.players += usize::from(first);
            first
        };
        *self.visits.lock().entry(account_id.to_owned()).or_default() += 1;
        self.came.lock().insert(account_id.to_owned());
        if first && let Some(wake) = &self.wake {
            wake.came_or_went(Instant::now());
        }
        Present {
            admitted,
            open: Arc::clone(&self.open),
            account_id: account_id.to_owned(),
            wake: self.wake.clone(),
        }
    }

    /// How many distinct accounts hold a socket open or are among `also`,
    /// without copying either.
    pub(crate) fn count_with(&self, also: &BTreeSet<String>) -> usize {
        let open = self.open.lock();
        open.players
            + also
                .iter()
                .filter(|id| counts_as_player(id) && !open.sockets.contains_key(*id))
                .count()
    }

    /// Opening times only, without an address or a session id.
    pub(crate) fn connections(&self, id: &str) -> Vec<u64> {
        self.open.lock().sockets.get(id).map_or_default(|here| {
            here.connections
                .iter()
                .take(SOCKETS_PER_HOLDER)
                .copied()
                .collect()
        })
    }

    /// Whether `account_id` holds a socket open now.
    pub(crate) fn here(&self, account_id: &str) -> bool {
        self.open.lock().sockets.contains_key(account_id)
    }

    /// How many sockets `account_id` has opened since this process started.
    pub(crate) fn visits(&self, account_id: &str) -> u64 {
        self.visits.lock().get(account_id).copied().unwrap_or(0)
    }

    /// The accounts with at least one socket open, and since when.
    pub(crate) fn since(&self) -> BTreeMap<String, u64> {
        let open = self.open.lock();
        open.sockets
            .iter()
            .map(|(id, here)| (id.clone(), here.since))
            .collect()
    }

    /// The accounts that are here or were since this was asked last.
    fn seen(&self) -> BTreeSet<String> {
        let mut seen = std::mem::take(&mut *self.came.lock());
        seen.extend(self.accounts());
        seen
    }

    /// The accounts with at least one socket open.
    pub(crate) fn accounts(&self) -> BTreeSet<String> {
        self.open.lock().sockets.keys().cloned().collect()
    }
}

impl Drop for Present {
    fn drop(&mut self) {
        let last = {
            let mut open = self.open.lock();
            if let Some(here) = open.sockets.get_mut(&self.account_id) {
                if let Some(at) = here.connections.iter().position(|&t| t == self.admitted) {
                    here.connections.remove(at);
                }
                if here.connections.is_empty() {
                    open.sockets.remove(&self.account_id);
                    let last = counts_as_player(&self.account_id);
                    open.players -= usize::from(last);
                    last
                } else {
                    false
                }
            } else {
                false
            }
        };
        if last && let Some(wake) = &self.wake {
            wake.came_or_went(Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_counts_once_however_many_sockets_it_holds_and_leaves_with_the_last() {
        let presence = Presence::default();
        let first = presence.enter("a");
        let second = presence.enter("a");
        let other = presence.enter("b");
        assert_eq!(presence.accounts().len(), 2);
        drop(first);
        assert!(presence.accounts().contains("a"), "left with a socket open");
        drop(second);
        assert_eq!(
            presence.accounts().into_iter().collect::<Vec<_>>(),
            ["b"],
            "stayed after its last socket closed"
        );
        drop(other);
        assert!(presence.accounts().is_empty());
        assert!(!presence.here("a"));
        assert_eq!(presence.visits("a"), 2, "a visit is counted once it began");
        let _back = presence.enter("a");
        assert!(presence.here("a"));
        assert_eq!(presence.visits("a"), 3);
    }

    #[test]
    fn a_visit_is_timed_from_its_first_socket_and_forgotten_with_its_last() {
        let presence = Presence::default();
        let first = presence.enter("a");
        presence.open.lock().sockets.get_mut("a").unwrap().since = 100;
        let second = presence.enter("a");
        assert_eq!(presence.since(), [("a".to_owned(), 100)].into());
        drop(first);
        assert_eq!(presence.since(), [("a".to_owned(), 100)].into());
        drop(second);
        assert!(presence.since().is_empty());
        let _back = presence.enter("a");
        assert!(presence.since()["a"] > 100, "a new visit has its own start");
    }

    #[test]
    fn first_and_last_sockets_wake_the_lobby_at_most_once_a_round() {
        let (tx, mut rx) = tokio::sync::broadcast::channel(16);
        // A round no test outlasts, so what is held stays held until told.
        let round = Duration::from_secs(3600);
        let presence = Presence::waking(tx, round);
        let first = presence.enter("a");
        assert!(rx.try_recv().is_ok(), "the first socket wakes the lobby");
        let second = presence.enter("a");
        drop(first);
        assert!(
            rx.try_recv().is_err(),
            "a second socket of the same account is no news"
        );
        // Opening and closing sockets as fast as one can wakes nobody more.
        for _ in 0..1000 {
            drop(presence.enter("b"));
        }
        drop(second);
        assert!(
            rx.try_recv().is_err(),
            "comings and goings inside the round wait for its end"
        );
        let wake = presence.wake.as_deref().expect("a waking book");
        wake.flush(Instant::now());
        assert!(rx.try_recv().is_err(), "nor before it");
        wake.flush(Instant::now() + round);
        assert!(rx.try_recv().is_ok(), "they are told at the round's end");
        assert!(rx.try_recv().is_err(), "once");
        wake.flush(Instant::now() + 3 * round);
        assert!(rx.try_recv().is_err(), "and then nothing is left to tell");
    }

    #[test]
    fn after_a_quiet_round_the_next_coming_is_told_at_once_and_says_what_was_held() {
        let (tx, mut rx) = tokio::sync::broadcast::channel(16);
        let round = Duration::from_secs(1);
        let presence = Presence::waking(tx, round);
        let wake = presence.wake.as_deref().expect("a waking book");
        let start = Instant::now();
        wake.came_or_went(start);
        assert!(rx.try_recv().is_ok(), "told at once");
        wake.came_or_went(start + round / 2);
        assert!(rx.try_recv().is_err(), "held inside the round");
        wake.came_or_went(start + round * 2);
        assert!(rx.try_recv().is_ok(), "a quiet round later, at once again");
        wake.flush(start + round * 4);
        assert!(
            rx.try_recv().is_err(),
            "what was held went with the wake after it, not twice"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_burst_wakes_once_at_the_deadline_even_when_the_worker_starts_late() {
        let (tx, mut rx) = tokio::sync::broadcast::channel(16);
        let presence = Presence::with_notifier(tx);
        let start = Instant::now();
        let _first = presence.enter("a");
        assert!(rx.try_recv().is_ok());
        let second = presence.enter("b");
        tokio::time::advance(Duration::from_millis(125)).await;
        let wake = presence.wake.clone().unwrap();
        let worker = tokio::spawn(async move { wake.run().await });
        tokio::time::advance(Duration::from_millis(800)).await;
        let _third = presence.enter("c");
        assert!(rx.try_recv().is_err());
        tokio::time::timeout(WAKE_AT_MOST, rx.recv())
            .await
            .unwrap()
            .unwrap();
        // Tokio's timer has millisecond resolution. Neither the late start
        // nor the third account can shift the original deadline.
        assert!(start.elapsed() >= WAKE_AT_MOST);
        assert!(start.elapsed() < WAKE_AT_MOST + Duration::from_millis(5));
        drop(second);
        assert!(rx.try_recv().is_err());
        tokio::time::timeout(2 * WAKE_AT_MOST, rx.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(presence.accounts().len(), 2);
        tokio::time::advance(3 * WAKE_AT_MOST).await;
        assert!(rx.try_recv().is_err());
        worker.abort();
    }

    #[test]
    fn ranked_sockets_stay_visible_to_central_without_inflating_the_lobby_count() {
        let (tx, mut rx) = tokio::sync::broadcast::channel(16);
        let presence = Presence::with_notifier(tx);
        let chair = presence.enter("ranked/first");
        let _other = presence.enter("ranked/second");
        assert!(presence.here("ranked/first"));
        assert_eq!(presence.accounts().len(), 2);
        assert_eq!(presence.count_with(&BTreeSet::new()), 0);
        drop(chair);
        assert!(rx.try_recv().is_err(), "pseudonyms never wake the lobby");
        let first = presence.enter("player");
        let other_device = presence.enter("player");
        assert!(rx.try_recv().is_ok());
        assert_eq!(presence.count_with(&BTreeSet::new()), 1);
        drop(first);
        assert_eq!(presence.count_with(&BTreeSet::new()), 1);
        drop(other_device);
        assert_eq!(presence.count_with(&BTreeSet::new()), 0);
    }

    #[test]
    fn a_count_with_others_counts_each_account_once() {
        let presence = Presence::default();
        let _a = presence.enter("a");
        let _b = presence.enter("b");
        let bridging: BTreeSet<String> = ["b", "c"].map(str::to_owned).into();
        assert_eq!(presence.count_with(&bridging), 3);
        assert_eq!(presence.count_with(&BTreeSet::new()), 2);
    }
}
