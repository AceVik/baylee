//! What was measured, by the quarter of an hour, in the store for 90 days
//! (`baylee_db::manage::machine`): each chart has yesterday beside today, and a
//! restart of this gateway leaves no gap. Figures of the machine alone; the
//! count of people is a number.

use std::time::Duration;

use baylee_db::manage::machine;
use time::OffsetDateTime;

/// How often a quarter that is over is looked for.
const LOOK_EVERY: Duration = Duration::from_secs(60);
const QUARTER: u64 = machine::QUARTER.unsigned_abs();

/// Keeps every quarter once it is over, for as long as the process runs. One the
/// store did not take is tried again a minute later.
pub fn spawn(state: crate::Shared) {
    tokio::spawn(async move {
        if let Err(why) = machine::started(&state.db, baylee_build::short()).await {
            tracing::warn!("that the gateway started could not be written: {why}");
        }
        let mut interval = tokio::time::interval(LOOK_EVERY);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut kept = 0;
        loop {
            interval.tick().await;
            let last = crate::auth::now_secs() / QUARTER * QUARTER - QUARTER;
            if last <= kept {
                continue;
            }
            let measured = state.metrics.quarter(last);
            let began = i64::try_from(last)
                .ok()
                .and_then(|at| OffsetDateTime::from_unix_timestamp(at).ok());
            let Some(began) = began.filter(|_| !measured.is_empty()) else {
                kept = last;
                continue;
            };
            match machine::keep(&state.db, began, &measured).await {
                Ok(()) => kept = last,
                Err(why) => tracing::warn!("what the machine measured could not be kept: {why}"),
            }
        }
    });
}
