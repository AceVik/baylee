//! Only the recurrent tensor moves between tiers. The seat, deck, counters,
//! wire sequence, transcript and authorized view stay with this one flight.
use super::{Envelope, LiveSeat4, NetPlayer4};
use crate::netplay4::LiveMemory4;
use baylee_driver::{PooledSession4, SharedSessionPool4};

/// A private memory lease for one ranked flight. Dropping it closes the session.
pub struct LivePaging4 {
    pool: SharedSessionPool4<LiveMemory4>,
    lease: Option<PooledSession4<LiveMemory4>>,
}

impl LivePaging4 {
    /// Bind one seat to a pool. No memory exists before the roster arrives.
    #[must_use]
    pub const fn new(pool: SharedSessionPool4<LiveMemory4>) -> Self {
        Self { pool, lease: None }
    }

    /// Restore H before a frame and park it before the socket waits.
    ///
    /// # Errors
    /// Any inconsistent memory, storage failure or frame error ends this flight.
    pub fn hear(
        &mut self,
        core: &mut LiveSeat4<NetPlayer4>,
        bytes: &[u8],
    ) -> anyhow::Result<Vec<Envelope>> {
        if core.done {
            return Ok(Vec::new());
        }
        let result = self.frame(core, bytes);
        if result.is_err() && !core.done {
            core.done = true;
            core.report.failure = Some("live memory unavailable".into());
        }
        result
    }

    fn frame(
        &mut self,
        core: &mut LiveSeat4<NetPlayer4>,
        bytes: &[u8],
    ) -> anyhow::Result<Vec<Envelope>> {
        if let Some(lease) = &mut self.lease {
            let mut active = lease.take()?;
            let saved = std::mem::replace(&mut *active, core.brain.take_live_memory());
            core.brain.put_live_memory(saved)?;
            let answers = core.hear(bytes);
            *active = core.brain.take_live_memory();
            let answers = answers?;
            if !core.done {
                active.put()?;
            }
            return Ok(answers);
        }
        let answers = core.hear(bytes)?;
        if !core.done && core.game_id.is_some() {
            anyhow::ensure!(
                core.brain.is_on_shared_net(),
                "live paging requires a shared model"
            );
            self.lease = Some(self.pool.insert(core.brain.take_live_memory())?);
        }
        Ok(answers)
    }
}
