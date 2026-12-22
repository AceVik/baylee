//! The end of a run that hangs. A build can, and so can a Keychain dialog
//! nobody answers, which no signal to a child would end.
use super::state::{Progress, say};
use anyhow::anyhow;
use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

pub(super) type Shared = Arc<Mutex<Progress>>;

pub(super) fn lock(progress: &Shared) -> MutexGuard<'_, Progress> {
    progress.lock().unwrap_or_else(PoisonError::into_inner)
}

/// After `limit`, records the run as failed and calls `end`, which has to end
/// the process. The run itself cannot report a second result by then: the
/// state stays locked.
pub(super) fn watch(
    progress: &Shared,
    limit: Duration,
    end: impl FnOnce(&mut Progress) + Send + 'static,
) {
    let progress = Arc::clone(progress);
    thread::spawn(move || {
        thread::sleep(limit);
        let mut progress = lock(&progress);
        let error = anyhow!("not finished after {} minutes", limit.as_secs() / 60);
        if let Err(error) = progress.fail(&error) {
            say(&format!("{error:#}"));
        }
        end(&mut progress);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobile_release::android::agent::state::Stage;
    use std::sync::mpsc;

    #[test]
    fn a_run_past_its_limit_is_recorded_and_ended() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v1.json");
        let mut progress = Progress::load(path.clone()).unwrap();
        progress.begin().unwrap();
        progress.enter(Stage::Sign).unwrap();
        let progress = Arc::new(Mutex::new(progress));
        let (tell, ended) = mpsc::channel();
        watch(&progress, Duration::from_millis(1), move |progress| {
            tell.send(progress.state.stage).unwrap();
        });
        let ended = ended.recv_timeout(Duration::from_secs(60));
        assert_eq!(ended.unwrap(), Stage::Sign);
        let error = Progress::load(path).unwrap().state.last_error;
        assert_eq!(error.unwrap(), "not finished after 0 minutes");
    }
}
