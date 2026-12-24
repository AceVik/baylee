//! Holding an owned child to its budget while it runs.

use crate::{Budget, Failure};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Samples the child's memory and its deadline four times a second and returns
/// when it breaks its budget. The caller owns the child, kills and reaps it.
///
/// `born` is when the budget began. Losing sight of the process for a second is
/// [`Failure::Monitor`]: what cannot be measured is not allowed to go on.
pub async fn watch(pid: u32, budget: &Mutex<Budget>, born: Instant) -> Failure {
    let Ok(mut system) = sysinfo::System::new() else {
        return Failure::Monitor;
    };
    let pid = sysinfo::Pid::from_u32(pid);
    let mut ticks = tokio::time::interval(Duration::from_millis(250));
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut missing_since = None;
    loop {
        ticks.tick().await;
        system.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[pid]),
            true,
            sysinfo::ProcessRefreshKind::nothing().with_memory(),
        );
        let Ok(budget) = budget.lock() else {
            return Failure::Monitor;
        };
        let now = born.elapsed();
        let memory = if let Some(process) = system.process(pid) {
            missing_since = None;
            process.memory()
        } else {
            let since = *missing_since.get_or_insert(now);
            if now.saturating_sub(since) >= Duration::from_secs(1) {
                return Failure::Monitor;
            }
            0
        };
        if let Err(reason) = budget.check(now, memory) {
            return reason;
        }
    }
}
