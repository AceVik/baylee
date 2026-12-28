//! One owner per database offers ranked matches (`offer.rs`) and replays
//! private terminal evidence. No request from a player can create a result.
use super::{HostRequest, HostResponse, Ordering, Shared};
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval, timeout};

pub(crate) struct Worker(tokio::task::JoinHandle<()>);
impl Drop for Worker {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// How long matches this gateway plays alone go on without the lock on the
/// database: it was restarted, and nobody else can have taken them. Central
/// gives a host up after five minutes of silence.
const WITHOUT_THE_LOCK: Duration = Duration::from_mins(4);

/// Why this gateway stopped being the ranked host.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lost {
    /// The database dropped the lock.
    Lock,
    /// Central let the gateway go, or it was unlinked.
    Central,
}

pub(crate) fn worker(state: Shared) -> Worker {
    Worker(tokio::spawn(async move {
        let mut retry = interval(Duration::from_secs(10));
        retry.set_missed_tick_behavior(MissedTickBehavior::Skip);
        let mut unlocked: Option<tokio::time::Instant> = None;
        loop {
            retry.tick().await;
            if unlocked.is_some_and(|since| since.elapsed() >= WITHOUT_THE_LOCK) {
                unlocked = None;
                end_ranked(&state, |_| true);
            }
            if state.central.get().is_none() {
                continue;
            }
            let mut owner = match timeout(
                Duration::from_secs(5),
                baylee_db::challenges::Owner::acquire_ranked(&state.db),
            )
            .await
            {
                Ok(Ok(Some(owner))) => owner,
                Ok(Ok(None)) => {
                    // Another gateway on this database is the ranked host now.
                    if unlocked.take().is_some() {
                        end_ranked(&state, |_| true);
                    }
                    continue;
                }
                _ => continue,
            };
            unlocked = None;
            state.ranked.owner.store(true, Ordering::Release);
            let lost = tokio::select! {
                lost=monitor(&state,&mut owner)=>lost,
                ()=crate::offer::advertise(&state)=>Lost::Central,
                ()=reconcile(&state)=>Lost::Central,
                ()=super::replicate::poll(&state)=>Lost::Central,
                ()=super::turn::watch(&state)=>Lost::Central,
            };
            state.ranked.owner.store(false, Ordering::Release);
            state.ranked.waiting.lock().clear();
            state.ranked.replicas.lock().clear();
            state.ranked.reserved.store(0, Ordering::Relaxed);
            state.lobby.lock().restart_waits = None;
            // A mirrored match is taken up again from Central's journal. One
            // played here alone lives in its engine: a database that was only
            // restarted does not end it.
            if lost == Lost::Lock {
                unlocked = Some(tokio::time::Instant::now());
                end_ranked(&state, |binding| binding.replica.is_some());
            } else {
                end_ranked(&state, |_| true);
            }
        }
    }))
}

/// Ends the ranked games here that `which` names.
fn end_ranked(state: &Shared, which: impl Fn(super::Binding) -> bool) {
    let running: Vec<_> = state
        .lobby
        .lock()
        .running()
        .filter(|game| game.ranked.is_some_and(&which))
        .map(|game| game.id.clone())
        .collect();
    for game in running {
        crate::engine::end_game(state, &game);
    }
}

async fn monitor(state: &Shared, owner: &mut baylee_db::challenges::Owner) -> Lost {
    let mut check = interval(Duration::from_secs(5));
    check.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        check.tick().await;
        state.ranked.reap();
        if state.central.get().is_none() {
            return Lost::Central;
        }
        if !matches!(
            timeout(Duration::from_secs(3), owner.check()).await,
            Ok(Ok(()))
        ) {
            return Lost::Lock;
        }
    }
}

/// Whether a match with neither a running game nor a result is given back to
/// Central without a score, so that its players are free again.
///
/// Once started here it has nothing left to wait for but a record just being
/// stored: it ended without a result, or a restart could not take it up again.
/// Until then its players are still sitting down.
const fn given_back(run: &baylee_db::ranked::Run) -> bool {
    run.absent_seconds >= if run.launched { 10 } else { 90 }
}

async fn reconcile(state: &Shared) {
    let mut timer = interval(Duration::from_secs(3));
    timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        timer.tick().await;
        let Some(bridge) = state.central.get() else {
            return;
        };
        let Ok(batch) = baylee_db::ranked::pending(&state.db).await else {
            continue;
        };
        for run in batch {
            let id = run.game.to_string();
            let living = state.lobby.lock().games.get(&id).is_some_and(|g| {
                g.ranked.is_some_and(|b| b.id == run.match_id)
                    && (g.state == crate::LobbyState::Playing || g.record_finalizing)
            });
            let request = if let Some(outcome) = run.outcome {
                Some(HostRequest::Finish {
                    match_id: *run.match_id.as_bytes(),
                    game: *run.game.as_bytes(),
                    outcome,
                })
            } else if !living && given_back(&run) {
                Some(HostRequest::Void {
                    match_id: *run.match_id.as_bytes(),
                })
            } else {
                None
            };
            if let Some(request) = request {
                let answer = bridge.ranked(request).await;
                if run.outcome.is_some() && matches!(answer, Ok(HostResponse::Done)) {
                    state.ranked.played.changed();
                }
                if matches!(answer, Ok(HostResponse::Done))
                    || (run.absent_seconds >= 24 * 60 * 60
                        && matches!(
                            answer,
                            Err(crate::StatusCode::CONFLICT | crate::StatusCode::FORBIDDEN)
                        ))
                {
                    if let Err(error) = baylee_db::ranked::delivered(&state.db, run.match_id).await
                    {
                        tracing::warn!(%error,"ranked delivery acknowledgement could not be stored");
                    }
                    continue;
                }
            }
            if let Err(error) = baylee_db::ranked::touch(&state.db, run.match_id, living).await {
                tracing::warn!(%error,"ranked delivery could not advance");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_started_match_that_is_gone_is_given_back_at_once() {
        let run = |launched, absent_seconds| baylee_db::ranked::Run {
            match_id: uuid::Uuid::nil(),
            game: uuid::Uuid::nil(),
            launched,
            absent_seconds,
            outcome: None,
        };
        assert!(given_back(&run(true, 10)));
        assert!(!given_back(&run(true, 9)), "its record may just be stored");
        assert!(!given_back(&run(false, 89)), "its players still sit down");
        assert!(given_back(&run(false, 90)));
    }
}
