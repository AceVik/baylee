//! Small questions at the store that a page asks each time somebody opens it.
//! The answer serves everybody who asks the same for a minute, and one is made
//! at a time: however many pages are open, the games' own questions wait behind
//! no more than one of these.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use tokio::time::Instant;

use crate::admin::Refusal;
use crate::err;

/// How long an answer serves.
const SERVES: Duration = Duration::from_secs(60);
/// How long making one may take. A client gives a gateway up after ten seconds,
/// and one more may wait behind this one.
const PATIENCE: Duration = Duration::from_secs(4);
/// How long nobody asks again after one that failed.
const RESTS: Duration = Duration::from_secs(10);
/// How many are remembered: whoever asks chooses among some of what it can be
/// asked by.
const MOST: usize = 16;

struct Answer<K, T> {
    asked: K,
    told: Option<(Instant, Arc<T>)>,
    /// Until when the last failure stands for the next.
    rests: Option<Instant>,
}

/// The answers to one question, one for each `K` it can be asked by.
pub(super) struct Minute<K, T>(tokio::sync::Mutex<VecDeque<Answer<K, T>>>);

impl<K, T> Default for Minute<K, T> {
    fn default() -> Self {
        Self(tokio::sync::Mutex::default())
    }
}

impl<K: PartialEq, T> Minute<K, T> {
    /// The answer to `asked`, from `make` where none is a minute old or less.
    ///
    /// # Errors
    ///
    /// What `make` answers, and `503` when it takes too long or failed a moment
    /// ago.
    pub(super) async fn or(
        &self,
        asked: K,
        make: impl Future<Output = Result<T, Refusal>>,
    ) -> Result<Arc<T>, Refusal> {
        self.asked(asked, make).await.map_err(|(why, _)| why)
    }

    /// As [`Self::or`], but where none can be made the last there was, whatever
    /// its age. Only for one that says of when it is.
    ///
    /// # Errors
    ///
    /// As [`Self::or`], where there never was one.
    pub(super) async fn or_last(
        &self,
        asked: K,
        make: impl Future<Output = Result<T, Refusal>>,
    ) -> Result<Arc<T>, Refusal> {
        self.asked(asked, make)
            .await
            .or_else(|(why, last)| last.ok_or(why))
    }

    async fn asked(
        &self,
        asked: K,
        make: impl Future<Output = Result<T, Refusal>>,
    ) -> Result<Arc<T>, (Refusal, Option<Arc<T>>)> {
        let mut answers = self.0.lock().await;
        let mut answer = match answers.iter().position(|of| of.asked == asked) {
            Some(at) => answers.remove(at),
            None => None,
        }
        .unwrap_or(Answer {
            asked,
            told: None,
            rests: None,
        });
        let last = answer.told.as_ref().map(|(_, told)| Arc::clone(told));
        let fresh = answer
            .told
            .as_ref()
            .is_some_and(|(at, _)| at.elapsed() < SERVES);
        let said = if let (true, Some(told)) = (fresh, &last) {
            Ok(Arc::clone(told))
        } else if answer.rests.is_some_and(|until| Instant::now() < until) {
            Err(away())
        } else {
            match tokio::time::timeout(PATIENCE, make).await {
                Ok(Ok(told)) => {
                    let told = Arc::new(told);
                    answer.told = Some((Instant::now(), Arc::clone(&told)));
                    answer.rests = None;
                    Ok(told)
                }
                failed => {
                    answer.rests = Some(Instant::now() + RESTS);
                    Err(failed
                        .unwrap_or_else(|_| Err(late()))
                        .err()
                        .unwrap_or_else(away))
                }
            }
        };
        answers.truncate(MOST - 1);
        answers.push_front(answer);
        said.map_err(|why| (why, last))
    }
}

/// The answer while nobody asks the store.
fn away() -> Refusal {
    err(
        StatusCode::SERVICE_UNAVAILABLE,
        "the gateway's database is unavailable",
    )
}

/// That it took too long, which nobody else says.
fn late() -> Refusal {
    tracing::warn!("a figure for the administration took too long and was given up");
    away()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test(start_paused = true)]
    async fn one_answer_serves_everybody_for_a_minute() {
        let (minute, made) = (Minute::<u8, u32>::default(), AtomicU32::new(0));
        let (at_once, most) = (AtomicU32::new(0), AtomicU32::new(0));
        let ask = async |asked| {
            let make = async {
                let now = at_once.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_secs(1)).await;
                at_once.fetch_sub(1, Ordering::SeqCst);
                Ok(made.fetch_add(1, Ordering::SeqCst) + 1)
            };
            let told = minute.or(asked, make).await;
            *told.map_err(|why| why.0).unwrap()
        };
        assert_eq!(tokio::join!(ask(1), ask(1), ask(2)), (1, 1, 2));
        assert_eq!(most.load(Ordering::SeqCst), 1, "one at a time");
        tokio::time::advance(Duration::from_secs(50)).await;
        assert_eq!((ask(1).await, ask(2).await), (1, 2));
        tokio::time::advance(Duration::from_secs(10)).await;
        assert_eq!((ask(1).await, ask(1).await), (3, 3));
        // What was asked long ago makes room.
        for other in 10..10 + u8::try_from(MOST).unwrap() {
            ask(other).await;
        }
        assert_eq!(minute.0.lock().await.len(), MOST);
        assert_eq!(ask(1).await, 4 + u32::try_from(MOST).unwrap());
    }

    const AWAY: Result<u32, StatusCode> = Err(StatusCode::SERVICE_UNAVAILABLE);

    #[tokio::test(start_paused = true)]
    async fn a_store_that_does_not_answer_is_left_alone_for_a_moment() {
        let (minute, asked) = (Minute::<(), u32>::default(), AtomicU32::new(0));
        // Never answers.
        let hangs = || async {
            asked.fetch_add(1, Ordering::SeqCst);
            std::future::pending().await
        };
        let status = |of: Result<Arc<u32>, Refusal>| of.map(|told| *told).map_err(|why| why.0);
        assert_eq!(status(minute.or_last((), hangs()).await), AWAY);
        assert_eq!(status(minute.or_last((), async { Ok(1) }).await), AWAY);
        tokio::time::advance(RESTS).await;
        assert_eq!(status(minute.or_last((), async { Ok(2) }).await), Ok(2));

        // The last there was, and it is asked once.
        tokio::time::advance(SERVES).await;
        for _ in 0..3 {
            assert_eq!(status(minute.or_last((), hangs()).await), Ok(2));
        }
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        assert_eq!(status(minute.or((), hangs()).await), AWAY);
        tokio::time::advance(RESTS).await;
        let refused = async { Err(err(StatusCode::NOT_FOUND, "none")) };
        let refused = status(minute.or((), refused).await);
        assert_eq!(refused, Err(StatusCode::NOT_FOUND));
    }
}
