//! Fills in, once and behind the running gateway, what the administration's
//! migrations left open (`baylee_db::manage::fill`): small parts with a rest
//! after each, so that nothing else notices. A gateway stopped meanwhile goes on
//! where it was.

use std::time::Duration;

use baylee_db::manage::fill;

use crate::Shared;

/// The least it rests after a part.
const REST: Duration = Duration::from_millis(200);
/// It rests this many times as long as the part took.
const RESTS: u32 = 4;
/// How long it waits after one that failed.
const AGAIN: Duration = Duration::from_secs(60);

/// Once the indexes and old rows are ready, keep adding finished
/// games to the daily sums, including those tallied after startup.
pub(crate) fn spawn(state: Shared) {
    tokio::spawn(async move {
        let mut filling = true;
        loop {
            let began = tokio::time::Instant::now();
            let step = if filling {
                fill::step(&state.db).await
            } else {
                baylee_db::manage::range::step(&state.db).await
            };
            let rest = match step {
                Ok(true) => REST.max(began.elapsed() * RESTS),
                Ok(false) if filling => {
                    filling = false;
                    continue;
                }
                Ok(false) => Duration::from_secs(30),
                Err(e) => {
                    tracing::warn!("filling in what was before the administration: {e}");
                    AGAIN
                }
            };
            tokio::time::sleep(rest).await;
        }
    });
}
