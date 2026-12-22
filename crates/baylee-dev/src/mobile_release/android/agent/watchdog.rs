//! The end of a run that hangs. A build can, and so can a Keychain dialog
//! nobody answers, which no signal to a child would end.
use super::state::{Progress, say};
use anyhow::anyhow;
use std::{
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError},
    thread,
    time::Duration,
};

/// The release this run works on, once it has chosen one.
pub(super) type Chosen = Arc<OnceLock<Mutex<Progress>>>;

pub(super) fn lock(progress: &Mutex<Progress>) -> MutexGuard<'_, Progress> {
    progress.lock().unwrap_or_else(PoisonError::into_inner)
}

/// After `limit`, records the chosen release as failed and calls `end`, which
/// has to end the process. The run itself cannot report a second result by
/// then: the state stays locked.
pub(super) fn watch(
    chosen: &Chosen,
    limit: Duration,
    end: impl FnOnce(Option<&mut Progress>) + Send + 'static,
) {
    let chosen = Arc::clone(chosen);
    thread::spawn(move || {
        thread::sleep(limit);
        let error = anyhow!("not finished after {} minutes", limit.as_secs() / 60);
        say(&format!("{error}"));
        let mut progress = chosen.get().map(lock);
        if let Some(progress) = &mut progress
            && let Err(error) = progress.fail(&error)
        {
            say(&format!("{error:#}"));
        }
        end(progress.as_deref_mut());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobile_release::android::agent::state::Stage;
    use std::sync::mpsc;

    fn ended_at(chosen: &Chosen) -> Option<Stage> {
        let (tell, ended) = mpsc::channel();
        watch(chosen, Duration::from_millis(1), move |progress| {
            tell.send(progress.map(|progress| progress.state.stage))
                .unwrap();
        });
        ended.recv_timeout(Duration::from_secs(60)).unwrap()
    }

    /// GitHub can keep the run waiting before it names a release.
    #[test]
    fn a_run_without_a_release_is_ended_too() {
        assert_eq!(ended_at(&Chosen::default()), None);
    }

    #[test]
    fn a_run_past_its_limit_is_recorded_and_ended() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v1.json");
        let mut progress = Progress::load(path.clone()).unwrap();
        progress.begin().unwrap();
        progress.enter(Stage::Sign).unwrap();
        let chosen = Chosen::default();
        chosen.set(Mutex::new(progress)).ok().unwrap();
        assert_eq!(ended_at(&chosen), Some(Stage::Sign));
        let error = Progress::load(path).unwrap().state.last_error;
        assert_eq!(error.unwrap(), "not finished after 0 minutes");
    }
}
