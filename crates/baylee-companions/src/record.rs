//! What is installed here, and how a new release does (`install.json` in the
//! state directory).
//!
//! One process writes it at a time: a supervisor while it runs, and the
//! program that started it (`launch`) between two of them. Those two may be of
//! different releases. So a field is only ever added, with a default, and one
//! this build does not know is kept as it was ([`Record::more`]).

use crate::wire::{read_whole, write_lasting};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// So often may a release on trial end by itself; then the one before it runs
/// again.
const MOST_DEATHS: u32 = 3;
/// So many starts in a row may fail to come up.
const MOST_RISES: u32 = 2;

/// The record.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Record {
    /// The installed version, once it came up. Started in place of an older
    /// program of the operator's, whose file is never written over.
    pub(crate) current: Option<String>,
    /// The one before it.
    pub(crate) previous: Option<String>,
    /// Versions that failed here, and are not tried again.
    pub(crate) bad: Vec<String>,
    /// What each of `bad` did, so that "release 1.2.3" goes in front of it.
    pub(crate) why: BTreeMap<String, String>,
    /// The newest version that was ever started: the database may hold its
    /// changes, whatever runs now. Written before it is started.
    pub(crate) newest: Option<String>,
    /// The oldest version that can still read the database: a release after
    /// which there was no way back, installed with the administrator's yes.
    pub(crate) oldest: Option<String>,
    /// Since when a newer release, whichever it is by now, has been here and
    /// waited for games, in Unix seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) waits: Option<u64>,
    /// The new release that still has to show that it runs here. None after
    /// which there is no way back is on trial: nothing could take its place.
    pub(crate) trial: Option<Trial>,
    /// What a later release wrote.
    #[serde(flatten)]
    pub(crate) more: Map<String, Value>,
}

/// A new release on trial. Whatever ends it is counted, whoever is still there
/// to see it: a start that is never heard of again is found at the next one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Trial {
    /// Which.
    pub(crate) version: String,
    /// What ran before it, and runs again if it fails.
    pub(crate) before: String,
    /// The starts in a row that did not come up, one under way among them.
    pub(crate) rising: u32,
    /// It came up, and nobody has told it to stop.
    pub(crate) up: bool,
    /// How often it ended by itself after it had come up.
    pub(crate) deaths: u32,
    /// How long it has been up in all, in seconds. A machine that was off
    /// proves nothing.
    pub(crate) ran: u64,
    /// A game was played on it.
    pub(crate) played: bool,
    /// Why it ended last, where its own supervisor could still say so.
    pub(crate) fault: Option<String>,
    /// The trial of [`Self::before`], where that one had not stood its own yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) under: Option<Box<Trial>>,
    /// What a later release wrote.
    #[serde(flatten)]
    pub(crate) more: Map<String, Value>,
}

impl Record {
    pub(crate) const FILE: &'static str = "install.json";

    pub(crate) fn read(state: &Path) -> Self {
        read_whole(&state.join(Self::FILE)).unwrap_or_default()
    }

    pub(crate) fn write(&self, state: &Path) -> std::io::Result<()> {
        write_lasting(&state.join(Self::FILE), self)
    }

    /// Whether the database may know changes `version` does not, and can
    /// read it all the same. One that cannot is told nothing and refuses the
    /// database itself.
    pub(crate) fn reads_later(&self, version: &Version) -> bool {
        let newer = |than: &Option<String>| {
            than.as_deref()
                .and_then(|than| Version::parse(than).ok())
                .is_some_and(|than| than > *version)
        };
        newer(&self.newest) && !newer(&self.oldest)
    }

    pub(crate) fn is_bad(&self, version: &str) -> bool {
        self.bad.iter().any(|bad| bad == version)
    }

    /// What a bad release did, after its name.
    pub(crate) fn why_bad(&self, version: &str) -> &str {
        self.why
            .get(version)
            .map_or("did not come up here", String::as_str)
    }

    /// `version` takes the place of `before`. Said before either is touched.
    pub(crate) fn goes_over(&mut self, version: &Version, before: &Version, back: bool) {
        self.newest = Some(version.to_string());
        self.waits = None;
        if back {
            let under = self.trial.take().map(|mut trial| {
                // It is told to stop, and that is no fault of its.
                trial.up = false;
                Box::new(trial)
            });
            self.trial = Some(Trial {
                version: version.to_string(),
                before: before.to_string(),
                under,
                ..Trial::default()
            });
        } else {
            // From here on it is what runs, whatever comes.
            self.oldest = Some(version.to_string());
            self.previous = Some(before.to_string());
            self.current = Some(version.to_string());
            self.trial = None;
        }
    }

    /// Nobody told the last start of the release on trial to stop, and nobody
    /// is left of it: the machine's power, its memory, a `kill -9`.
    pub(crate) fn found(&mut self) {
        if let Some(trial) = &mut self.trial
            && std::mem::take(&mut trial.up)
        {
            trial.deaths += 1;
        }
    }

    /// It is started now.
    pub(crate) fn starts(&mut self) {
        if let Some(trial) = &mut self.trial {
            trial.rising += 1;
            trial.fault = None;
        }
    }

    /// Its gateway answers and has its agent.
    pub(crate) fn came_up(&mut self) {
        let Some(trial) = &mut self.trial else {
            return;
        };
        trial.rising = 0;
        trial.up = true;
        if self.current.as_ref() != Some(&trial.version) {
            self.previous = Some(trial.before.clone());
            self.current = Some(trial.version.clone());
        }
    }

    /// It was told to stop, or ended for a reason that is not its own: that
    /// start says nothing about it.
    pub(crate) fn excused(&mut self) {
        if let Some(trial) = &mut self.trial
            && !std::mem::take(&mut trial.up)
        {
            trial.rising = trial.rising.saturating_sub(1);
        }
    }

    /// It has been up for `more`, and `played` where a game runs on it.
    /// Whether it has shown enough: `with_a_game` once it carried one, or
    /// `alone`.
    pub(crate) fn ran(
        &mut self,
        more: Duration,
        played: bool,
        with_a_game: Duration,
        alone: Duration,
    ) -> bool {
        let Some(trial) = &mut self.trial else {
            return false;
        };
        trial.ran += more.as_secs();
        trial.played |= played;
        let ran = Duration::from_secs(trial.ran);
        let stood = ran >= alone || (trial.played && ran >= with_a_game);
        if stood {
            self.trial = None;
        }
        stood
    }

    /// What the release on trial did, once that is enough to give it up.
    /// `ended`: its last start was seen to end by itself. The very first one
    /// has no second try then; one that was cut off has.
    pub(crate) fn failed(&self, ended: bool) -> Option<String> {
        let trial = self.trial.as_ref()?;
        let fault = trial
            .fault
            .as_deref()
            .map_or_else(String::new, |fault| format!(" ({fault})"));
        let first = self.current.as_ref() != Some(&trial.version);
        if trial.deaths >= MOST_DEATHS {
            Some(format!("ended by itself {MOST_DEATHS} times here{fault}"))
        } else if ended && first && trial.rising > 0 {
            Some(format!("did not come up here{fault}"))
        } else if trial.rising >= MOST_RISES {
            Some(format!(
                "did not come up here {MOST_RISES} times in a row{fault}"
            ))
        } else {
            None
        }
    }

    /// It is bad for good, and the one before it runs again.
    pub(crate) fn give_up(&mut self, why: String) {
        let Some(trial) = self.trial.take() else {
            return;
        };
        self.why.insert(trial.version.clone(), why);
        self.bad.push(trial.version);
        self.current = Some(trial.before);
        self.trial = trial.under.map(|trial| *trial);
        self.previous = self.trial.as_ref().map(|trial| trial.before.clone());
    }

    /// The trial, and those it interrupted.
    pub(crate) fn trials(&self) -> impl Iterator<Item = &Trial> {
        std::iter::successors(self.trial.as_ref(), |trial| trial.under.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn on_trial() -> Record {
        let mut record = Record::default();
        record.goes_over(&v("2.0.0"), &v("1.0.0"), true);
        record
    }

    /// One start as `launch` sees it, up to what is done about it.
    fn start(record: &mut Record, up: bool, then: impl FnOnce(&mut Record)) -> Option<String> {
        record.found();
        if let Some(why) = record.failed(false) {
            return Some(why);
        }
        record.starts();
        if up {
            record.came_up();
        }
        then(record);
        None
    }

    #[test]
    fn a_release_that_dies_three_times_goes_and_one_that_is_told_to_stop_stays() {
        let mut record = on_trial();
        for _ in 0..20 {
            assert_eq!(start(&mut record, true, Record::excused), None);
        }
        assert_eq!(record.current.as_deref(), Some("2.0.0"));
        assert_eq!(record.previous.as_deref(), Some("1.0.0"));
        for _ in 0..2 {
            assert_eq!(start(&mut record, true, |_| ()), None);
            record.found();
            assert_eq!(record.failed(true), None);
        }
        assert_eq!(start(&mut record, true, |_| ()), None);
        record.found();
        let why = record.failed(true).unwrap();
        record.give_up(why);
        assert_eq!(record.current.as_deref(), Some("1.0.0"));
        assert_eq!(record.trial, None);
        assert!(record.is_bad("2.0.0"));
        assert!(record.why_bad("2.0.0").contains("3 times"));
        assert!(record.reads_later(&v("1.0.0")));
    }

    #[test]
    fn the_first_start_that_ends_is_the_last_and_one_cut_off_has_another() {
        let mut record = on_trial();
        assert_eq!(start(&mut record, false, |_| ()), None);
        record.trial.as_mut().unwrap().fault = Some("its gateway ended".into());
        let why = record.failed(true).unwrap();
        assert_eq!(why, "did not come up here (its gateway ended)");
        assert_eq!(record.current, None, "the one before is what is installed");

        // Killed with everything around it, twice.
        let mut record = on_trial();
        assert_eq!(start(&mut record, false, |_| ()), None);
        assert_eq!(start(&mut record, false, |_| ()), None);
        assert!(start(&mut record, false, |_| ()).is_some());

        // Told to stop meanwhile, it was never tried.
        let mut record = on_trial();
        for _ in 0..5 {
            assert_eq!(start(&mut record, false, Record::excused), None);
        }
    }

    #[test]
    fn a_release_that_came_up_once_has_a_second_try_after_a_bad_start() {
        let mut record = on_trial();
        assert_eq!(start(&mut record, true, Record::excused), None);
        assert_eq!(start(&mut record, false, |_| ()), None);
        assert_eq!(record.failed(true), None);
        assert_eq!(start(&mut record, true, Record::excused), None);
        // Not in a row any more.
        assert_eq!(start(&mut record, false, |_| ()), None);
        assert_eq!(record.failed(true), None);
        assert_eq!(start(&mut record, false, |_| ()), None);
        assert!(record.failed(true).unwrap().contains("2 times in a row"));
    }

    #[test]
    fn only_time_it_was_up_counts_and_a_game_makes_it_shorter() {
        let (hours, hour) = (Duration::from_hours, Duration::from_hours(1));
        let mut record = on_trial();
        for _ in 0..23 {
            assert!(!record.ran(hour, false, hours(4), hours(24)));
        }
        assert!(record.ran(hour, false, hours(4), hours(24)));
        assert_eq!(record.trial, None);

        let mut record = on_trial();
        assert!(!record.ran(hour, true, hours(4), hours(24)));
        // Over by now, and counted all the same.
        assert!(!record.ran(hour * 2, false, hours(4), hours(24)));
        assert!(record.ran(hour, false, hours(4), hours(24)));
    }

    #[test]
    fn a_release_without_a_way_back_is_installed_at_once() {
        let mut record = Record::default();
        record.goes_over(&v("2.0.0"), &v("1.0.0"), false);
        assert_eq!(record.trial, None);
        assert_eq!(record.current.as_deref(), Some("2.0.0"));
        assert!(!record.reads_later(&v("1.0.0")));
    }

    #[test]
    fn a_trial_goes_on_when_the_one_that_interrupted_it_failed() {
        let mut record = on_trial();
        assert_eq!(start(&mut record, true, |_| ()), None);
        record.found();
        assert_eq!(start(&mut record, true, |_| ()), None);
        record.goes_over(&v("3.0.0"), &v("2.0.0"), true);
        assert_eq!(record.trials().count(), 2);
        assert_eq!(start(&mut record, false, |_| ()), None);
        let why = record.failed(true).unwrap();
        record.give_up(why);
        let trial = record.trial.as_ref().unwrap();
        assert_eq!((trial.version.as_str(), trial.deaths), ("2.0.0", 1));
        assert_eq!(record.current.as_deref(), Some("2.0.0"));
        assert_eq!(record.previous.as_deref(), Some("1.0.0"));
    }

    /// An older program writes the record between two newer ones.
    #[test]
    fn what_a_later_release_wrote_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let said = r#"{"current":"2.0.0","moon":[1],"trial":{"version":"2.0.0","tide":"high"}}"#;
        std::fs::write(dir.path().join(Record::FILE), said).unwrap();
        let mut record = Record::read(dir.path());
        record.starts();
        record.write(dir.path()).unwrap();
        let text = std::fs::read_to_string(dir.path().join(Record::FILE)).unwrap();
        let all: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(all["moon"], serde_json::json!([1]));
        assert_eq!(all["trial"]["tide"], "high");
        assert_eq!(all["trial"]["rising"], 1);
        assert_eq!(Record::read(dir.path()), record);
    }
}
