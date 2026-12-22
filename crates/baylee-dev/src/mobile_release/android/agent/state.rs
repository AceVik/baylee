//! What is recorded about a release between two runs: how far the last
//! attempt came, why it ended and when the next may start.
use super::Stop;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Seconds from a failed attempt to the next. After the last one it is over.
const BACKOFF: [u64; 3] = [15 * 60, 60 * 60, 4 * 60 * 60];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Stage {
    #[default]
    Verify,
    Build,
    Sign,
    Upload,
    Dispatch,
    Done,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct State {
    pub stage: Stage,
    pub attempts: u32,
    pub last_error: Option<String>,
    /// Seconds since 1970. None once there is nothing more to try.
    next_try: Option<u64>,
    /// Whether the owner was told that it stopped.
    pub told: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Due {
    Now,
    Later(u64),
    Stopped,
    Done,
}

impl State {
    pub(super) fn due(&self, now: u64) -> Due {
        match self.next_try {
            _ if self.stage == Stage::Done => Due::Done,
            _ if self.attempts == 0 => Due::Now,
            None => Due::Stopped,
            Some(next) if now < next => Due::Later(next),
            Some(_) => Due::Now,
        }
    }

    /// Counts the attempt before it does anything, so one that is killed or
    /// loses its power is an attempt too.
    fn begin(&mut self, now: u64) {
        self.attempts += 1;
        self.stage = Stage::Verify;
        self.last_error = Some("the run ended without a result".into());
        self.next_try = self.after(now);
    }

    fn fail(&mut self, error: &anyhow::Error, now: u64) {
        self.last_error = Some(format!("{error:#}"));
        self.next_try = if error.is::<Stop>() {
            None
        } else {
            self.after(now)
        };
    }

    fn after(&self, now: u64) -> Option<u64> {
        let wait = BACKOFF.get(self.attempts.checked_sub(1)? as usize)?;
        Some(now + wait)
    }
}

/// A release's state and the file that keeps it.
pub(super) struct Progress {
    path: PathBuf,
    pub state: State,
}

impl Progress {
    pub(super) fn file(dir: &Path, version: &baylee_update::Version) -> PathBuf {
        dir.join(format!("v{version}.json"))
    }

    pub(super) fn load(path: PathBuf) -> Result<Self> {
        let state = match fs::read(&path) {
            Ok(json) => serde_json::from_slice(&json)
                .with_context(|| format!("unreadable state in {}", path.display()))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => State::default(),
            Err(error) => return Err(error).context(path.display().to_string()),
        };
        Ok(Self { path, state })
    }

    /// The release's tag, after which the file is named.
    pub(super) fn tag(&self) -> Cow<'_, str> {
        self.path.file_stem().unwrap_or_default().to_string_lossy()
    }

    pub(super) fn save(&self) -> Result<()> {
        let dir = self.path.parent().context("missing state directory")?;
        let mut file = tempfile::Builder::new()
            .prefix(".state-")
            .tempfile_in(dir)?;
        file.write_all(&serde_json::to_vec_pretty(&self.state)?)?;
        file.as_file().sync_all()?;
        file.persist(&self.path)?;
        Ok(())
    }

    pub(super) fn begin(&mut self) -> Result<()> {
        self.state.begin(now());
        self.save()
    }

    pub(super) fn enter(&mut self, stage: Stage) -> Result<()> {
        self.state.stage = stage;
        self.save()
    }

    pub(super) fn fail(&mut self, error: &anyhow::Error) -> Result<()> {
        self.state.fail(error, now());
        self.save()
    }

    pub(super) fn done(&mut self) -> Result<()> {
        self.state.last_error = None;
        self.state.next_try = None;
        self.enter(Stage::Done)
    }
}

pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// `2026-12-22T14:01:02Z`.
pub(super) fn utc(seconds: u64) -> String {
    let (days, time) = (seconds / 86_400, seconds % 86_400);
    // Gregorian eras of 400 years, counted from 1 March of year 0.
    let days = days + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let date = day - (153 * month + 2) / 5 + 1;
    let (year, month) = if month < 10 {
        (year, month + 3)
    } else {
        (year + 1, month - 9)
    };
    format!(
        "{:04}-{month:02}-{date:02}T{:02}:{:02}:{:02}Z",
        year + era * 400,
        time / 3600,
        time / 60 % 60,
        time % 60
    )
}

/// One line of the log.
pub(super) fn say(line: &str) {
    eprintln!("{} {line}", utc(now()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobile_release::android::agent::stop;
    use anyhow::anyhow;

    #[test]
    fn failures_wait_longer_each_time_and_then_stop() {
        let mut state = State::default();
        assert_eq!(state.due(1000), Due::Now);
        for wait in [900, 3600, 14_400] {
            state.begin(1000);
            state.fail(&anyhow!("no network"), 2000);
            assert_eq!(state.due(2000 + wait - 1), Due::Later(2000 + wait));
            assert_eq!(state.due(2000 + wait), Due::Now);
        }
        state.begin(1000);
        state.fail(&anyhow!("no network"), 2000);
        assert_eq!(state.due(u64::MAX), Due::Stopped);
        assert_eq!(state.last_error.unwrap(), "no network");
    }

    #[test]
    fn a_failure_that_would_repeat_stops_at_once() {
        let mut state = State::default();
        state.begin(1000);
        let error = stop::<()>("wrong certificate").context("signing");
        state.fail(&error.unwrap_err(), 1000);
        assert_eq!(state.due(u64::MAX), Due::Stopped);
        assert_eq!(state.last_error.unwrap(), "signing: wrong certificate");
    }

    #[test]
    fn a_run_that_never_reported_counts_as_an_attempt() {
        let mut state = State::default();
        for _ in 0..4 {
            state.begin(1000);
        }
        assert_eq!(state.due(u64::MAX), Due::Stopped);
        assert!(state.last_error.is_some());
    }

    #[test]
    fn the_file_carries_the_state_to_the_next_run() {
        let dir = tempfile::tempdir().unwrap();
        let version = baylee_update::Version::parse("0.4.5-beta.o1").unwrap();
        let path = Progress::file(dir.path(), &version);
        let mut progress = Progress::load(path.clone()).unwrap();
        assert_eq!(progress.tag(), "v0.4.5-beta.o1");
        progress.begin().unwrap();
        progress.enter(Stage::Upload).unwrap();
        progress.fail(&anyhow!("no network")).unwrap();
        let read = Progress::load(path.clone()).unwrap();
        assert_eq!(read.state, progress.state);
        assert_eq!((read.state.stage, read.state.attempts), (Stage::Upload, 1));
        progress.done().unwrap();
        let read = Progress::load(path.clone()).unwrap();
        assert_eq!(read.state.due(0), Due::Done);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        fs::write(&path, "{").unwrap();
        assert!(Progress::load(path).is_err());
    }

    #[test]
    fn a_log_line_has_the_time_in_utc() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_798_761_599), "2026-12-31T23:59:59Z");
        assert_eq!(utc(1_798_761_600), "2027-01-01T00:00:00Z");
    }
}
