//! A fixed worker owns one session per compiled shape. FIFO matters here:
//! there is no packing advantage to sorting B=1 rows by their sizes.
use super::{BatchedNet4, Job, LaneCounters, Provider, Queue, coreml, migraphx};
use crate::netplay4::inference::{Extents, StepRow, run_rows_with_shape};
use ort::session::Session;
use std::sync::{Condvar, Mutex, PoisonError, atomic::Ordering};
use std::time::Instant;

impl BatchedNet4 {
    pub(in crate::netplay4) fn fixed_rows(&self) -> bool {
        matches!(&self.provider, Provider::MiGraphX { .. })
    }

    pub(in crate::netplay4) fn large_stacks(&self) -> bool {
        matches!(&self.provider, Provider::MiGraphX { large: true, .. })
    }

    pub(super) fn admit(&self, row: &StepRow) -> anyhow::Result<()> {
        if let Provider::CoreMl { overflow, .. } = self.provider {
            row.validate_g3()?;
            if overflow == coreml::Fallback::Pinned {
                Extents::for_call(&[row], Some(coreml::SHAPE))?;
            }
        }
        if let Provider::MiGraphX { large, .. } = &self.provider {
            anyhow::ensure!(matches!(row.k_val, 0 | 11), "MIGraphX requires K0 or K11");
            let maximum = if *large {
                migraphx::LARGE
            } else {
                migraphx::SHAPE
            };
            if !row.fits(maximum) {
                // Preserve the detailed extent error, without holding the
                // queue mutex or sending an oversized row to a device.
                Extents::for_call(&[row], Some(maximum))?;
            }
        }
        Ok(())
    }
}

type Waiting = (Mutex<Queue>, Condvar);

/// If a provider panics, no future caller may block waiting for a worker
/// which no longer exists. Pending replies disconnect on drop.
struct Close<'a>(&'a Waiting);
impl Drop for Close<'_> {
    fn drop(&mut self) {
        let (lock, ready) = self.0;
        let mut queue = lock.lock().unwrap_or_else(PoisonError::into_inner);
        queue.closed = true;
        queue.jobs.clear();
        ready.notify_all();
    }
}

fn receive(waiting: &Waiting, jobs: &mut Vec<Job>, shared: bool) -> bool {
    let (lock, ready) = waiting;
    let mut queue = lock.lock().unwrap_or_else(PoisonError::into_inner);
    while queue.jobs.is_empty() && !queue.closed {
        queue = ready.wait(queue).unwrap_or_else(PoisonError::into_inner);
    }
    if shared && !queue.jobs.is_empty() {
        jobs.push(queue.jobs.remove(0));
    } else {
        std::mem::swap(jobs, &mut queue.jobs);
    }
    !jobs.is_empty()
}

pub(super) enum Profile {
    MiGraphX(Option<Session>),
    CoreMl(Box<coreml::Overflow>),
}

pub(super) fn serve(
    mut session: Session,
    mut profile: Profile,
    waiting: &Waiting,
    d_model: usize,
    counters: &LaneCounters,
    shared: bool,
) {
    let _close = Close(waiting);
    let mut jobs = Vec::new();
    while receive(waiting, &mut jobs, shared) {
        for job in jobs.drain(..) {
            let started = Instant::now();
            let row = &job.row;
            let result = match &mut profile {
                Profile::CoreMl(overflow) if !row.fits(coreml::SHAPE) => overflow.run(row),
                Profile::CoreMl(_) => {
                    run_rows_with_shape(&mut session, &[row], d_model, Some(coreml::SHAPE))
                }
                Profile::MiGraphX(Some(wide)) if !row.fits(migraphx::SHAPE) => {
                    run_rows_with_shape(wide, &[row], d_model, Some(migraphx::LARGE))
                }
                Profile::MiGraphX(_) => {
                    run_rows_with_shape(&mut session, &[row], d_model, Some(migraphx::SHAPE))
                }
            }
            .and_then(|mut outputs| {
                outputs
                    .pop()
                    .ok_or_else(|| anyhow::anyhow!("empty G3 response"))
            });
            let spent = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
            counters.nanos.fetch_add(spent, Ordering::Relaxed);
            counters.calls.fetch_add(1, Ordering::Relaxed);
            counters.rows.fetch_add(1, Ordering::Relaxed);
            *counters
                .rows_per_call
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(1)
                .or_default() += 1;
            let _ = job.reply.send(result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn stopped_worker_disconnects_waiting_games_and_refuses_new_work() {
        let queue = Waiting::default();
        let (reply, rx) = mpsc::sync_channel(1);
        {
            let _guard = Close(&queue);
            queue.0.lock().unwrap().jobs.push(Job {
                row: StepRow::default(),
                reply,
            });
        }
        assert!(matches!(
            rx.try_recv(),
            Err(mpsc::TryRecvError::Disconnected)
        ));
        assert!(queue.0.lock().unwrap().closed);
        assert!(!receive(&queue, &mut Vec::new(), false));
    }

    #[test]
    fn fixed_worker_preserves_order_over_multiple_drains() {
        let queue = Waiting::default();
        let mut jobs = Vec::new();
        for _ in 0..3 {
            for i in 0..80 {
                let mut row = StepRow::default();
                row.rules_left_out = i;
                queue.0.lock().unwrap().jobs.push(Job {
                    row,
                    reply: mpsc::sync_channel(1).0,
                });
            }
            assert!(receive(&queue, &mut jobs, true));
            assert_eq!(jobs.len(), 1);
            assert_eq!(jobs.pop().unwrap().row.rules_left_out, 0);
            assert!(receive(&queue, &mut jobs, false));
            assert!(jobs.drain(..).map(|job| job.row.rules_left_out).eq(1..80));
        }
    }
}
