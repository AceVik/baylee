//! What is installed here, and how a new release does (`install.json` in the
//! state directory).
//!
//! One process writes it at a time: a supervisor while it runs, and the
//! program that started it (`launch`) between two of them. Those two may be of
//! different releases. So a field is only ever added, with a default, and one
//! this build does not know is kept as it was ([`Record::more`]).

use crate::order::Refused;
use crate::wire::{read_whole, write_lasting};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// So often may a release on trial end by itself within [`TOGETHER`]; then the
/// one before it runs again.
const MOST_DEATHS: usize = 3;
/// Ends further apart than this say nothing about each other, in seconds.
const TOGETHER: u64 = 24 * 60 * 60;
/// So many starts in a row may fail to come up.
const MOST_RISES: u32 = 2;
/// So many starts that went down with the machine count as one end of the
/// release's own: it may be what takes the machine down. An orderly shutdown is
/// an order to stop and is none of them.
const MOST_CUT: u32 = 3;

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
    /// The releases an administrator holds back, and since when, in Unix
    /// seconds. Each stands in `bad` too, which is what a program from before
    /// this field goes by.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) held: BTreeMap<String, u64>,
    /// The one release an administrator wants although none is installed by
    /// itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) wish: Option<String>,
    /// When an administrator's order last started programs anew, in Unix
    /// seconds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) turns: Vec<u64>,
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
    /// When it ended by itself after it had come up, in Unix seconds.
    pub(crate) died: Vec<u64>,
    /// The machine's own number for the time since it was switched on, while a
    /// start of this release is under way or runs: an end that came with the
    /// machine's is no fault of the release.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) boot: Option<String>,
    /// The starts that went down with the machine since the last that counted
    /// ([`MOST_CUT`]).
    pub(crate) cut: u32,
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

/// When, and in which of the machine's lives.
#[derive(Clone, Debug, Default)]
pub(crate) struct Moment {
    pub(crate) at: u64,
    pub(crate) boot: Option<String>,
}

impl Moment {
    pub(crate) fn now() -> Self {
        Self {
            at: crate::update::unix_now(),
            boot: std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
                .ok()
                .map(|id| id.trim().to_owned())
                .filter(|id| !id.is_empty()),
        }
    }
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
        self.wish = None;
        // Overtaken: nobody has to release them any more.
        self.held
            .retain(|held, _| Version::parse(held).is_ok_and(|held| held > *version));
        if back && let Some(trial) = self.trial_of(version) {
            // Its judge did not get it started: no new trial, but the same.
            trial.up = false;
            trial.boot = None;
        } else if back {
            let under = self.trial.take().map(|mut trial| {
                // It is told to stop, and that is no fault of its.
                trial.up = false;
                trial.boot = None;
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

    fn trial_of(&mut self, version: &Version) -> Option<&mut Trial> {
        self.trial
            .as_mut()
            .filter(|trial| trial.version == version.to_string())
    }

    /// Nobody told the last start of the release on trial to stop, and nobody
    /// is left of it: its memory, a `kill -9`. Where the machine has been
    /// started since, it went with that, which shows nothing until it has
    /// happened [`MOST_CUT`] times.
    pub(crate) fn found(&mut self, now: &Moment) {
        let Some(trial) = &mut self.trial else {
            return;
        };
        let up = std::mem::take(&mut trial.up);
        let began = trial.boot.take();
        if began.is_some() && now.boot.is_some() && began != now.boot {
            trial.cut += 1;
            if trial.cut < MOST_CUT {
                if !up {
                    trial.rising = trial.rising.saturating_sub(1);
                }
                return;
            }
            trial.cut = 0;
            trial.fault = Some("the machine went down with it".into());
        }
        if up {
            trial
                .died
                .retain(|at| now.at.saturating_sub(*at) < TOGETHER);
            trial.died.push(now.at);
        }
    }

    /// It is started now.
    pub(crate) fn starts(&mut self, now: Moment) {
        if let Some(trial) = &mut self.trial {
            trial.rising += 1;
            trial.fault = None;
            trial.boot = now.boot;
        }
    }

    /// The trial is over without a word against the release, and the one before
    /// it runs again; its version.
    pub(crate) fn leave(&mut self) -> Option<String> {
        let trial = self.trial.take()?;
        self.current = Some(trial.before);
        self.trial = trial.under.map(|trial| *trial);
        self.previous = self.trial.as_ref().map(|trial| trial.before.clone());
        Some(trial.version)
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

    /// It had come up, whether or not it could write that down.
    pub(crate) fn seen_up(&mut self) {
        if self
            .trial
            .as_ref()
            .is_some_and(|trial| !trial.up && trial.rising > 0)
        {
            self.came_up();
        }
    }

    /// It was told to stop, or ended for a reason that is not its own: that
    /// start says nothing about it.
    pub(crate) fn excused(&mut self) {
        if let Some(trial) = &mut self.trial {
            trial.boot = None;
            if !std::mem::take(&mut trial.up) {
                trial.rising = trial.rising.saturating_sub(1);
            }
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
        if trial.died.len() >= MOST_DEATHS {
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
        if let Some(version) = self.leave() {
            self.why.insert(version.clone(), why);
            self.bad.push(version);
        }
    }

    /// An administrator does not want `version`, from `now` on.
    pub(crate) fn hold(&mut self, version: &str, now: u64) {
        self.held.entry(version.to_owned()).or_insert(now);
        if !self.is_bad(version) {
            self.bad.push(version.to_owned());
        }
        self.why.insert(
            version.to_owned(),
            "is held back by an administrator".into(),
        );
        self.wish.take_if(|wish| wish == version);
    }

    /// An administrator wants `version`, which was held back or not.
    pub(crate) fn wants(&mut self, version: &str) {
        if self.held.remove(version).is_some() {
            self.bad.retain(|bad| bad != version);
            self.why.remove(version);
        }
        self.wish = Some(version.to_owned());
    }

    /// The newest release that is held back and newer than `running`, and since
    /// when.
    pub(crate) fn held_back(&self, running: &Version) -> Option<(Version, u64)> {
        self.held
            .iter()
            .filter_map(|(held, since)| Some((Version::parse(held).ok()?, *since)))
            .filter(|(held, _)| held > running)
            .max_by(|(a, _), (b, _)| a.cmp_precedence(b))
    }

    /// The release to go back to from `running`: the one that ran before it.
    ///
    /// # Errors
    /// Why there is none.
    pub(crate) fn back(&self, running: &Version) -> Result<Version, Refused> {
        let before = match &self.trial {
            Some(trial) if trial.version == running.to_string() => Some(&trial.before),
            _ => self
                .previous
                .as_ref()
                .filter(|_| self.current == Some(running.to_string())),
        };
        let before = before
            .and_then(|before| Version::parse(before).ok())
            .filter(|before| before < running)
            .ok_or(Refused::Unknown)?;
        let oldest = self.oldest.as_deref().map(Version::parse);
        if oldest.is_some_and(|oldest| oldest.is_ok_and(|oldest| oldest > before)) {
            return Err(Refused::Barred);
        }
        if self.is_bad(&before.to_string()) {
            return Err(Refused::Failed);
        }
        Ok(before)
    }

    /// From `running` to [`Self::back`], and `running` is held from `now` on.
    /// Said before either is touched. A trial of `running` is over without a
    /// word against it; the one it interrupted goes on.
    pub(crate) fn goes_back(&mut self, running: &Version, to: &Version, now: u64) {
        if self.trial_of(running).is_some() {
            self.leave();
        } else {
            self.current = Some(to.to_string());
            self.previous = None;
        }
        self.waits = None;
        self.hold(&running.to_string(), now);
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

    /// The record as a program from before [`Record::held`] knows it.
    #[derive(Debug, Default, Serialize, Deserialize)]
    #[serde(default)]
    struct Before {
        current: Option<String>,
        previous: Option<String>,
        bad: Vec<String>,
        why: BTreeMap<String, String>,
        newest: Option<String>,
        oldest: Option<String>,
        trial: Option<Trial>,
        #[serde(flatten)]
        more: Map<String, Value>,
    }

    /// The program the operator started judges what a newer one wrote: it has
    /// to go by a release that is held back, and to keep what it does not know.
    #[test]
    fn a_program_from_before_it_goes_by_what_is_held_back() {
        let mut record = on_trial();
        record.trial = None;
        record.current = Some("2.0.0".into());
        record.previous = Some("1.5.0".into());
        record.turns = vec![5, 6];
        record.goes_back(&v("2.0.0"), &v("1.5.0"), 7);
        record.wish = Some("3.0.0".into());
        let text = serde_json::to_string(&record).unwrap();

        let before: Before = serde_json::from_str(&text).unwrap();
        assert_eq!(before.current.as_deref(), Some("1.5.0"));
        assert_eq!(before.bad, ["2.0.0"], "it starts and fetches none of these");
        assert_eq!(before.why["2.0.0"], "is held back by an administrator");
        assert_eq!((&before.previous, &before.trial), (&None, &None));
        let kept = serde_json::to_string(&before).unwrap();
        assert_eq!(serde_json::from_str::<Record>(&kept).unwrap(), record);
    }

    /// And the other way round: a file from before is one with nothing held.
    #[test]
    fn a_file_from_before_it_is_read_and_written_as_it_was() {
        let text = r#"{"current":"2.0.0","previous":"1.0.0","bad":["1.9.0"],
            "why":{"1.9.0":"did not come up here"},"newest":"2.0.0","oldest":null,"trial":null}"#;
        let record: Record = serde_json::from_str(text).unwrap();
        assert_eq!((record.held.len(), record.turns.len()), (0, 0));
        assert_eq!((&record.wish, &record.waits), (&None, &None));
        assert_eq!(record.back(&v("2.0.0")), Ok(v("1.0.0")));
        assert_eq!(
            serde_json::to_value(&record).unwrap(),
            serde_json::from_str::<Value>(text).unwrap()
        );
    }

    #[test]
    fn there_is_one_way_back_or_a_reason() {
        let mut record = Record::default();
        assert_eq!(record.back(&v("2.0.0")), Err(Refused::Unknown));
        record.current = Some("2.0.0".into());
        record.previous = Some("1.0.0".into());
        assert_eq!(record.back(&v("2.0.0")), Ok(v("1.0.0")));
        // An operator's own program that the record does not speak of.
        assert_eq!(record.back(&v("2.1.0")), Err(Refused::Unknown));
        record.oldest = Some("1.0.0".into());
        assert_eq!(record.back(&v("2.0.0")), Ok(v("1.0.0")));
        record.oldest = Some("2.0.0".into());
        assert_eq!(record.back(&v("2.0.0")), Err(Refused::Barred));
        record.oldest = None;
        record.bad.push("1.0.0".into());
        assert_eq!(record.back(&v("2.0.0")), Err(Refused::Failed));
    }

    /// Whoever holds a release back that had failed does not make it good by
    /// letting it go only where it was held.
    #[test]
    fn a_release_that_failed_is_not_let_go() {
        let mut record = on_trial();
        record.give_up("did not come up here".into());
        record.wants("2.0.0");
        assert!(record.is_bad("2.0.0"));
        record.hold("2.1.0", 5);
        record.hold("2.1.0", 9);
        assert_eq!(record.held_back(&v("1.0.0")), Some((v("2.1.0"), 5)));
        record.hold("1.0.0-beta", 9);
        assert_eq!(record.held_back(&v("2.1.0")), None);
        record.wants("2.1.0");
        assert!(!record.is_bad("2.1.0"));
        assert_eq!(record.wish.as_deref(), Some("2.1.0"));
    }

    fn on_trial() -> Record {
        let mut record = Record::default();
        record.goes_over(&v("2.0.0"), &v("1.0.0"), true);
        record
    }

    /// The `hour`th hour, in the machine's `life`th life.
    fn at(hour: u64, life: u64) -> Moment {
        Moment {
            at: 1_000_000_000 + hour * 3600,
            boot: Some(life.to_string()),
        }
    }

    /// One start as `launch` sees it, up to what is done about it.
    fn start(record: &mut Record, up: bool, then: impl FnOnce(&mut Record)) -> Option<String> {
        start_at(record, up, &at(0, 0), then)
    }

    fn start_at(
        record: &mut Record,
        up: bool,
        now: &Moment,
        then: impl FnOnce(&mut Record),
    ) -> Option<String> {
        record.found(now);
        if let Some(why) = record.failed(false) {
            return Some(why);
        }
        record.starts(now.clone());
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
            record.found(&at(0, 0));
            assert_eq!(record.failed(true), None);
        }
        assert_eq!(start(&mut record, true, |_| ()), None);
        record.found(&at(0, 0));
        let why = record.failed(true).unwrap();
        record.give_up(why);
        assert_eq!(record.current.as_deref(), Some("1.0.0"));
        assert_eq!(record.trial, None);
        assert!(record.is_bad("2.0.0"));
        assert!(record.why_bad("2.0.0").contains("3 times"));
        assert!(record.reads_later(&v("1.0.0")));
    }

    /// Neither what came with the machine's own end nor what is days apart.
    #[test]
    fn only_ends_of_its_own_and_close_together_count() {
        let mut record = on_trial();
        for life in 0..3 {
            let up = life % 2 == 0;
            assert_eq!(start_at(&mut record, up, &at(0, life), |_| ()), None);
        }
        let trial = record.trial.as_ref().unwrap();
        assert_eq!((trial.died.len(), trial.rising), (0, 0));

        let mut record = on_trial();
        for day in 0..10 {
            for hour in [0, 11] {
                let now = at(day * 36 + hour, 0);
                assert_eq!(start_at(&mut record, true, &now, |_| ()), None);
                record.found(&now);
                assert_eq!(record.failed(true), None, "day {day}, hour {hour}");
            }
        }
        // The third within one day, and a clock set back hides none.
        assert_eq!(start_at(&mut record, true, &at(100, 0), |_| ()), None);
        record.found(&at(100, 0));
        assert!(record.failed(true).unwrap().contains("3 times"));
    }

    /// A release that takes the machine with it goes back, whether or not it
    /// comes up before. One on a machine whose plug is pulled every evening, or
    /// now and then while it starts, stays.
    #[test]
    fn a_release_that_takes_the_machine_with_it_goes_back() {
        for up in [true, false] {
            let mut record = on_trial();
            let mut why = None;
            let mut lives = 0;
            while why.is_none() && lives < 20 {
                why = start_at(&mut record, up, &at(lives, lives), |_| ());
                lives += 1;
            }
            let why = why.expect("it is given up");
            assert!(why.contains("the machine went down with it"), "{why}");
            // The start that is not made any more is among them.
            assert_eq!(lives, if up { 10 } else { 7 });
        }

        let mut record = on_trial();
        for day in 0..60 {
            let now = at(day * 24, day);
            assert_eq!(start_at(&mut record, day % 3 != 0, &now, |_| ()), None);
        }
        // Shut down in order, it was told to stop.
        let mut record = on_trial();
        for life in 0..60 {
            let now = at(0, life);
            assert_eq!(start_at(&mut record, true, &now, Record::excused), None);
        }
        assert_eq!(record.trial.unwrap().cut, 0);
    }

    /// Whoever judges it has seen it up, though the disk took no word of it.
    #[test]
    fn a_release_that_was_seen_up_has_come_up() {
        let mut record = on_trial();
        record.starts(at(0, 0));
        record.seen_up();
        record.found(&at(0, 0));
        assert_eq!(record.failed(true), None, "one end, and not a bad start");
        assert_eq!(record.current.as_deref(), Some("2.0.0"));
        // Told to stop, it is as if it had not been started.
        record.starts(at(0, 0));
        record.excused();
        record.seen_up();
        assert!(!record.trial.unwrap().up);
    }

    #[test]
    fn a_release_nobody_here_can_check_is_left_for_the_one_before() {
        let mut record = on_trial();
        assert_eq!(start(&mut record, true, Record::excused), None);
        assert_eq!(record.leave().as_deref(), Some("2.0.0"));
        assert!(!record.is_bad("2.0.0"));
        assert_eq!((record.trial, record.current), (None, Some("1.0.0".into())));
    }

    /// The launcher finds its package broken, and the one before brings it
    /// once more.
    #[test]
    fn the_same_release_again_is_the_same_trial() {
        let mut record = on_trial();
        record.starts(Moment::default());
        record.goes_over(&v("2.0.0"), &v("1.0.0"), true);
        assert_eq!(record.trials().count(), 1);
        record.starts(Moment::default());
        assert!(record.failed(false).unwrap().contains("2 times in a row"));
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
        record.found(&at(0, 0));
        assert_eq!(start(&mut record, true, |_| ()), None);
        record.goes_over(&v("3.0.0"), &v("2.0.0"), true);
        assert_eq!(record.trials().count(), 2);
        assert_eq!(start(&mut record, false, |_| ()), None);
        let why = record.failed(true).unwrap();
        record.give_up(why);
        let trial = record.trial.as_ref().unwrap();
        assert_eq!((trial.version.as_str(), trial.died.len()), ("2.0.0", 1));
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
        record.starts(at(0, 0));
        record.write(dir.path()).unwrap();
        let text = std::fs::read_to_string(dir.path().join(Record::FILE)).unwrap();
        let all: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(all["moon"], serde_json::json!([1]));
        assert_eq!(all["trial"]["tide"], "high");
        assert_eq!(all["trial"]["rising"], 1);
        assert_eq!(Record::read(dir.path()), record);
    }
}
