//! Monotonic time on the private host only. No clock enters the engine or
//! either policy. A separate supervisor must handle calls that never return.
use super::{Duel, RawDuel, RawPolicy, RawRecord};
use anyhow::{Context as _, Result, ensure};
use std::fmt;
use std::time::{Duration, Instant};

/// Exhaustion invalidates a game even if its last step gave a rules result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuelCap {
    /// Another decision was needed after this many accepted actions.
    Decisions(u64),
    /// The elapsed wall time reached or exceeded the exclusive time limit.
    Time {
        /// Budget fixed before play.
        limit: Duration,
        /// Time measured on return to the host.
        elapsed: Duration,
    },
}

impl fmt::Display for DuelCap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decisions(n) => write!(f, "duel decision limit {n}"),
            Self::Time { limit, elapsed } => {
                write!(f, "duel time limit {limit:?} reached at {elapsed:?}")
            }
        }
    }
}

impl std::error::Error for DuelCap {}

/// Private evidence for one unscored diagnostic. Only a successful
/// timed run with a verified host record can produce this value.
pub struct RawDiagnostic {
    record: RawRecord,
    limit: Duration,
    elapsed: Duration,
}

impl RawDiagnostic {
    /// Original model and game evidence, including hidden information.
    #[must_use]
    pub const fn record(&self) -> &RawRecord {
        &self.record
    }

    /// Wall time allowed for policy initialization and play.
    #[must_use]
    pub const fn limit(&self) -> Duration {
        self.limit
    }

    /// Time from before reseeding to the return of the final decision.
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }
}

impl Duel {
    /// Run a fresh, already dealt diagnostic with a previously loaded policy.
    /// Verify the original record after timing. This does not authorize scoring.
    ///
    /// # Errors
    /// Returns a typed [`DuelCap`] for an exhausted budget. A zero limit,
    /// clock regression or failed game or replay also yields no diagnostic.
    pub fn diagnose_raw(self, policy: &mut RawPolicy, limit: Duration) -> Result<RawDiagnostic> {
        let (game, elapsed) = play(limit, Instant::now, || self.bind_raw(policy), RawDuel::step)?;
        Ok(RawDiagnostic {
            record: game.finish()?,
            limit,
            elapsed,
        })
    }
}

fn play<T>(
    limit: Duration,
    mut now: impl FnMut() -> Instant,
    begin: impl FnOnce() -> Result<T>,
    mut step: impl FnMut(&mut T) -> Result<bool>,
) -> Result<(T, Duration)> {
    ensure!(!limit.is_zero(), "empty duel time budget");
    let start = now();
    let mut previous = start;
    let mut check = || -> Result<Duration> {
        let tick = now();
        ensure!(tick >= previous, "duel clock regressed");
        previous = tick;
        let elapsed = tick
            .checked_duration_since(start)
            .context("invalid duel time")?;
        ensure!(elapsed < limit, DuelCap::Time { limit, elapsed });
        Ok(elapsed)
    };
    let mut game = begin()?;
    loop {
        check()?;
        let ended = step(&mut game)?;
        let elapsed = check()?;
        if ended {
            return Ok((game, elapsed));
        }
    }
}

#[cfg(test)]
mod tests;
