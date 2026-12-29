//! The periods the administration's sums are asked of, making a count that
//! outlives whoever asked for it, and keeping it for whoever asks the same.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse as _, Response};
use serde::{Deserialize, Serialize, Serializer};
use tokio::sync::{Semaphore, SemaphorePermit, watch};
use tokio::time::Instant;

use crate::admin::Refusal;
use crate::err;

/// The periods there are, in days.
const PERIODS: [u16; 4] = [7, 30, 90, 365];
/// The longest period that is counted again after a minute.
const SHORT: u16 = 30;

/// Which period is counted.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PeriodAsked {
    /// @description How many UTC days, today the last.
    /// @openapi enum: [7, 30, 90, 365]
    pub(super) days: u16,
}

/// `days`, when there is such a period.
pub(super) fn period(days: u16) -> Result<u16, Response> {
    if PERIODS.contains(&days) {
        return Ok(days);
    }
    let unfit = "a period is 7, 30, 90 or 365 days";
    Err(err(StatusCode::BAD_REQUEST, unfit).into_response())
}

/// How long a count of `days` serves every administrator who asks for the same.
const fn counted_for(days: u16) -> Duration {
    Duration::from_secs(if days <= SHORT { 60 } else { 600 })
}

/// How long an answer waits for its count. A client gives a gateway up after ten
/// seconds, and what it gives up it never sees.
const WAITS: Duration = Duration::from_secs(7);
/// How long one sum may take in all, once it has its turn. The store ends it before
/// that (`baylee_db::manage::period`); this is for a store that says nothing.
const IN_ALL: Duration = Duration::from_secs(100);
/// A sum that failed is made again only after this many times as long as it took:
/// one the store gave up after a minute would be given up again, and cost it that
/// minute each time a page asks. One that failed at once may be asked at once.
const RESTS: u32 = 10;
/// No failure is remembered for longer.
const RESTS_AT_MOST: Duration = Duration::from_secs(600);
/// In how many seconds whoever is told to come back is to ask again.
const COME_BACK_SECS: u64 = 5;

/// Who may count: so many short periods and so many long ones at once, so that a
/// year in the making keeps no week waiting, and the two together hold at most
/// half of the connections to the store, which the games need too.
pub(super) struct Turns {
    short: Arc<Semaphore>,
    long: Arc<Semaphore>,
}

impl Turns {
    /// For a store that `connections` lead to.
    pub(super) fn new(connections: u32) -> Self {
        let each = usize::try_from(connections / 4).unwrap_or(1).max(1);
        Self {
            short: Arc::new(Semaphore::new(each)),
            long: Arc::new(Semaphore::new(each)),
        }
    }

    const fn of(&self, days: u16) -> &Arc<Semaphore> {
        if days <= SHORT {
            &self.short
        } else {
            &self.long
        }
    }
}

/// Who may look for an account by a part of its name: a few at a time, because
/// such a search reads every name there is.
pub(super) struct Searches(Semaphore);

impl Default for Searches {
    fn default() -> Self {
        Self(Semaphore::new(Self::AT_ONCE))
    }
}

impl Searches {
    const AT_ONCE: usize = 2;
    /// How long one waits for its turn.
    const WAITS: Duration = Duration::from_secs(3);

    /// A turn, for as long as it is held.
    pub(super) async fn turn(&self) -> Result<SemaphorePermit<'_>, Refusal> {
        match tokio::time::timeout(Self::WAITS, self.0.acquire()).await {
            Ok(Ok(turn)) => Ok(turn),
            _ => Err(err(
                StatusCode::TOO_MANY_REQUESTS,
                "too many searches at once",
            )),
        }
    }
}

/// How far a count is that somebody asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    Counting,
    Counted,
    Failed,
}

/// One count: the last answer, and the one in the making.
struct Count<T> {
    told: Option<(Instant, Arc<T>)>,
    making: Option<watch::Receiver<Progress>>,
    /// Until when the last failure stands for the next.
    rests: Option<Instant>,
}

/// The counts of one topic, one for each `K` it can be asked by.
pub(crate) struct Counts<K, T>(Arc<parking_lot::Mutex<BTreeMap<K, Count<T>>>>);

impl<K, T> Default for Counts<K, T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

impl<K, T> Counts<K, T>
where
    K: Copy + Ord + Send + 'static,
    T: Send + Sync + 'static,
{
    /// The last count `asked` for, if it is one of the last `within`.
    fn told(&self, asked: K, within: Duration) -> Option<Arc<T>> {
        let counts = self.0.lock();
        let (at, told) = counts.get(&asked)?.told.as_ref()?;
        (at.elapsed() < within).then(|| Arc::clone(told))
    }

    /// Whether the count `asked` for failed after so long that it is not made again
    /// yet.
    fn rests(&self, asked: K) -> bool {
        let counts = self.0.lock();
        let until = counts.get(&asked).and_then(|count| count.rests);
        until.is_some_and(|until| Instant::now() < until)
    }

    /// The count `asked` for over `days`, from `make` where none is held.
    ///
    /// It is made by a task of its own: who asked may be gone before it is done,
    /// and the next to ask finds it. Whoever asks for one in the making waits for
    /// that one. After [`WAITS`] the count before it is told, which says of when it
    /// is, and where there is none, that it is still being counted.
    pub(super) async fn or(
        &self,
        turns: &Turns,
        asked: K,
        days: u16,
        make: impl Future<Output = Result<T, Refusal>> + Send + 'static,
    ) -> Result<Arc<T>, Response> {
        if let Some(told) = self.told(asked, counted_for(days)) {
            return Ok(told);
        }
        if self.rests(asked) {
            return Err(could_not());
        }
        let mut made = self.made(turns, asked, days, make);
        let progress = tokio::time::timeout(WAITS, made.wait_for(|of| *of != Progress::Counting));
        let progress = match progress.await {
            // Its task ended without a word.
            Ok(Err(_)) => Progress::Failed,
            Ok(Ok(progress)) => *progress,
            Err(_) => Progress::Counting,
        };
        match (progress, self.told(asked, Duration::MAX)) {
            (Progress::Counted | Progress::Counting, Some(told)) => Ok(told),
            (Progress::Counting, None) => Err(come_back()),
            (Progress::Counted | Progress::Failed, _) => Err(could_not()),
        }
    }

    /// The count in the making, which begins here where there is none.
    fn made(
        &self,
        turns: &Turns,
        asked: K,
        days: u16,
        make: impl Future<Output = Result<T, Refusal>> + Send + 'static,
    ) -> watch::Receiver<Progress> {
        let mut counts = self.0.lock();
        let count = counts.entry(asked).or_insert(Count {
            told: None,
            making: None,
            rests: None,
        });
        if let Some(making) = &count.making
            && *making.borrow() == Progress::Counting
            && making.has_changed().is_ok()
        {
            return making.clone();
        }
        let (says, making) = watch::channel(Progress::Counting);
        count.making = Some(making.clone());
        drop(counts);
        let (counts, turn) = (Arc::clone(&self.0), Arc::clone(turns.of(days)));
        tokio::spawn(async move {
            let _turn = turn.acquire_owned().await;
            let began = Instant::now();
            let made = tokio::time::timeout(IN_ALL, make).await;
            if made.is_err() {
                tracing::warn!(days, "a sum took too long and was given up");
            }
            let mut counts = counts.lock();
            let count = counts.get_mut(&asked);
            // Why it failed otherwise is in the log already.
            let progress = if let Ok(Ok(told)) = made {
                if let Some(count) = count {
                    count.told = Some((Instant::now(), Arc::new(told)));
                    count.rests = None;
                }
                Progress::Counted
            } else {
                if let Some(count) = count {
                    let rests = (began.elapsed() * RESTS).min(RESTS_AT_MOST);
                    count.rests = Some(Instant::now() + rests);
                }
                Progress::Failed
            };
            drop(counts);
            says.send_replace(progress);
        });
        making
    }
}

/// The answer to whoever asked for a count that failed.
fn could_not() -> Response {
    let failed = "the gateway could not count this";
    err(StatusCode::INTERNAL_SERVER_ERROR, failed).into_response()
}

/// The answer to whoever asked for a count that takes longer than they wait. A
/// client from before it reads a gateway without an answer, and asks again.
fn come_back() -> Response {
    let mut answer = err(
        StatusCode::SERVICE_UNAVAILABLE,
        "this is still being counted",
    )
    .into_response();
    answer
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(COME_BACK_SECS));
    answer
}

/// A count several readers hold, written as itself.
pub(super) struct Kept<T>(pub(super) Arc<T>);

impl<T: Serialize> Serialize for Kept<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(to)
    }
}

/// A count of the period beside that of the one before it.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(super) struct ComparedCount {
    /// @description In the period.
    pub(super) now: i64,
    /// @description In the one before it.
    pub(super) before: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Waits `secs` and counts how often it was made.
    fn making(
        made: &Arc<AtomicU32>,
        secs: u64,
    ) -> impl Future<Output = Result<u32, Refusal>> + Send + 'static {
        let made = Arc::clone(made);
        async move {
            tokio::time::sleep(Duration::from_secs(secs)).await;
            Ok(made.fetch_add(1, Ordering::SeqCst) + 1)
        }
    }

    fn status(answer: Result<Arc<u32>, Response>) -> Result<u32, (StatusCode, bool)> {
        answer.map(|told| *told).map_err(|refusal| {
            let come_back = refusal.headers().contains_key(header::RETRY_AFTER);
            (refusal.status(), come_back)
        })
    }

    const LATER: Result<u32, (StatusCode, bool)> = Err((StatusCode::SERVICE_UNAVAILABLE, true));

    #[tokio::test(start_paused = true)]
    async fn a_short_period_is_counted_again_sooner_than_a_long_one() {
        let (counts, turns) = (Counts::default(), Turns::new(8));
        let made = Arc::new(AtomicU32::new(0));
        let ask = async |days| status(counts.or(&turns, days, days, making(&made, 0)).await);
        assert_eq!((ask(30).await, ask(90).await), (Ok(1), Ok(2)));
        assert_eq!((ask(30).await, ask(90).await), (Ok(1), Ok(2)));
        tokio::time::advance(Duration::from_secs(61)).await;
        assert_eq!((ask(30).await, ask(90).await), (Ok(3), Ok(2)));
        tokio::time::advance(Duration::from_secs(540)).await;
        assert_eq!(ask(90).await, Ok(4));
        assert!(period(365).is_ok() && period(14).is_err());
    }

    /// The client gives up after ten seconds. What it asked for goes on being
    /// counted, once, and is there when it asks again.
    #[tokio::test(start_paused = true)]
    async fn a_count_outlives_whoever_asked_for_it() {
        let (counts, turns) = (Counts::default(), Turns::new(8));
        let made = Arc::new(AtomicU32::new(0));
        let ask = async || status(counts.or(&turns, 365, 365, making(&made, 20)).await);
        let began = Instant::now();
        let gone = tokio::time::timeout(Duration::from_secs(2), ask()).await;
        assert!(gone.is_err(), "the page was closed");
        assert_eq!((ask().await, began.elapsed().as_secs()), (LATER, 9));
        assert_eq!((ask().await, began.elapsed().as_secs()), (LATER, 16));
        assert_eq!((ask().await, began.elapsed().as_secs()), (Ok(1), 20));
        // Ten minutes on, the old one is told while the new one is made.
        tokio::time::advance(Duration::from_secs(600)).await;
        assert_eq!(ask().await, Ok(1));
        tokio::time::advance(Duration::from_secs(20)).await;
        assert_eq!(ask().await, Ok(2));
    }

    #[tokio::test(start_paused = true)]
    async fn a_year_in_the_making_keeps_no_week_waiting() {
        let (counts, turns) = (Counts::default(), Turns::new(2));
        let made = Arc::new(AtomicU32::new(0));
        let year = counts.or(&turns, 365, 365, making(&made, 60));
        let week = counts.or(&turns, 7, 7, making(&made, 1));
        let (year, week) = tokio::join!(year, week);
        assert_eq!((status(year), status(week)), (LATER, Ok(1)));
    }

    /// A sum the store gives up after a minute is not begun again by every page that
    /// asks, nor one the store never answers.
    #[tokio::test(start_paused = true)]
    async fn a_count_that_took_long_to_fail_rests() {
        let (counts, turns) = (Counts::default(), Turns::new(8));
        let failed = Err((StatusCode::INTERNAL_SERVER_ERROR, false));
        let begun = Arc::new(AtomicU32::new(0));
        let ask = async |secs: u64| {
            let begun = Arc::clone(&begun);
            let make = async move {
                begun.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_secs(secs)).await;
                Err(err(StatusCode::SERVICE_UNAVAILABLE, "gave it up"))
            };
            status(counts.or(&turns, 365, 365, make).await)
        };
        let times = || begun.load(Ordering::SeqCst);
        assert_eq!(ask(30).await, LATER);
        tokio::time::advance(Duration::from_secs(25)).await;
        for _ in 0..5 {
            assert_eq!(ask(30).await, failed);
            tokio::time::advance(Duration::from_secs(50)).await;
        }
        assert_eq!(
            times(),
            1,
            "it took thirty seconds and rests for three hundred"
        );
        tokio::time::advance(Duration::from_secs(100)).await;
        // One without any end is given up, and rests as long as any may.
        assert_eq!((ask(10_000).await, times()), (LATER, 2));
        tokio::time::advance(IN_ALL).await;
        assert_eq!(ask(0).await, failed);
        tokio::time::advance(RESTS_AT_MOST.saturating_sub(Duration::from_secs(5))).await;
        assert_eq!((ask(0).await, times()), (failed, 2));
        tokio::time::advance(Duration::from_secs(10)).await;
        assert_eq!((ask(0).await, times()), (failed, 3));
    }

    #[tokio::test(start_paused = true)]
    async fn two_search_at_once_and_the_third_waits_a_moment() {
        let searches = Searches::default();
        let (one, two) = (searches.turn().await, searches.turn().await);
        assert!(one.is_ok() && two.is_ok());
        let refused = searches.turn().await.err().map(|(status, _)| status);
        assert_eq!(refused, Some(StatusCode::TOO_MANY_REQUESTS));
        drop(one);
        assert!(searches.turn().await.is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn a_count_that_failed_says_so_and_is_made_again() {
        let (counts, turns) = (Counts::default(), Turns::new(8));
        let failed = Err((StatusCode::INTERNAL_SERVER_ERROR, false));
        let refused = async { Err(err(StatusCode::SERVICE_UNAVAILABLE, "no store")) };
        assert_eq!(status(counts.or(&turns, 7, 7, refused).await), failed);
        let panics = async { panic!("a count that ends without a word") };
        assert_eq!(status(counts.or(&turns, 7, 7, panics).await), failed);
        let made = Arc::new(AtomicU32::new(0));
        let again = counts.or(&turns, 7, 7, making(&made, 0)).await;
        assert_eq!(status(again), Ok(1));
        // One that fails later leaves no old count standing for a new one.
        tokio::time::advance(Duration::from_secs(61)).await;
        let refused = async { Err(err(StatusCode::SERVICE_UNAVAILABLE, "no store")) };
        assert_eq!(status(counts.or(&turns, 7, 7, refused).await), failed);
    }
}
