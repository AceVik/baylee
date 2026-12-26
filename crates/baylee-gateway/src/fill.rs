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

/// Runs until nothing is left.
pub(crate) fn spawn(state: Shared) {
    tokio::spawn(async move {
        loop {
            let began = tokio::time::Instant::now();
            let rest = match fill::step(&state.db).await {
                Ok(true) => REST.max(began.elapsed() * RESTS),
                Ok(false) => return,
                Err(e) => {
                    tracing::warn!("filling in what was before the administration: {e}");
                    AGAIN
                }
            };
            tokio::time::sleep(rest).await;
        }
    });
}
