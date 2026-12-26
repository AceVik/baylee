//! The periods the administration's sums are asked of, and keeping an answer
//! for whoever asks the same.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize, Serializer};
use tokio::time::Instant;

use crate::admin::Refusal;
use crate::{Shared, err};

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
pub(super) fn period(days: u16) -> Result<u16, Refusal> {
    if PERIODS.contains(&days) {
        return Ok(days);
    }
    Err(err(
        StatusCode::BAD_REQUEST,
        "a period is 7, 30, 90 or 365 days",
    ))
}

/// How long a count of `days` serves every administrator who asks for the same.
const fn counted_for(days: u16) -> Duration {
    Duration::from_secs(if days <= SHORT { 60 } else { 600 })
}

/// The last counts of one topic, one for each `K` it can be asked by.
pub(crate) struct Counts<K, T>(parking_lot::Mutex<BTreeMap<K, (Instant, Arc<T>)>>);

impl<K, T> Default for Counts<K, T> {
    fn default() -> Self {
        Self(parking_lot::Mutex::default())
    }
}

impl<K: Copy + Ord, T> Counts<K, T> {
    fn held(&self, asked: K, days: u16) -> Option<Arc<T>> {
        let held = self.0.lock();
        let (at, counted) = held.get(&asked)?;
        (at.elapsed() < counted_for(days)).then(|| Arc::clone(counted))
    }

    /// The count `asked` for over `days`, from `make` where none is held. One
    /// topic and period is counted at a time in the whole gateway, whoever
    /// asks: a year is a pass over every game here, and the games that are
    /// being played need the store too.
    pub(super) async fn or(
        &self,
        state: &Shared,
        asked: K,
        days: u16,
        make: impl Future<Output = Result<T, Refusal>>,
    ) -> Result<Arc<T>, Refusal> {
        if let Some(counted) = self.held(asked, days) {
            return Ok(counted);
        }
        let _turn = state.manage.counting.lock().await;
        if let Some(counted) = self.held(asked, days) {
            return Ok(counted);
        }
        let counted = Arc::new(make.await?);
        self.0
            .lock()
            .insert(asked, (Instant::now(), Arc::clone(&counted)));
        Ok(counted)
    }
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

    #[tokio::test(start_paused = true)]
    async fn a_short_period_is_counted_again_sooner_than_a_long_one() {
        let counts = Counts::default();
        for days in [30, 90] {
            let now = Instant::now();
            counts.0.lock().insert(days, (now, Arc::new(days)));
        }
        let held = |days| counts.held(days, days).is_some();
        assert!(held(30) && held(90) && !held(7));
        tokio::time::advance(Duration::from_secs(60)).await;
        assert!(!held(30) && held(90));
        tokio::time::advance(Duration::from_secs(540)).await;
        assert!(!held(90));
        assert!(period(365).is_ok() && period(14).is_err());
    }
}
