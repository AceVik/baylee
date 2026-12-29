//! What the supervisor and the gateway it started tell each other.
//!
//! - **Down**: one line of JSON, [`Told`], on the gateway's standard input,
//!   whole each time something changed: the newest line is what holds. The
//!   end of that input is the order to stop ([`crate::parts`]).
//! - **Up**: [`Says`], a file in the run directory only this user may enter,
//!   renamed into place every few seconds. A file and no route, so nothing
//!   new can be asked over the network.
//! - **The administrator's choice**, [`Choice`]: a file in the state
//!   directory, which the gateway writes and the supervisor reads.
//! - **`baylee-gateway schema`** prints [`Schema`].
//!
//! The gateway and its supervisor are one program. The two that may be of
//! different releases are a supervisor and the one that started it
//! ([`crate::launch`]). They share [`LAUNCHED_VAR`], the exit codes and the
//! record of what is installed, and nobody can change the first program of a
//! machine from afar: a word of these is only ever added, and an unknown one
//! read over.

use baylee_protocol::execution::Identity;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

/// Set for a supervised gateway: its run directory. (A part gets the same
/// variable with no meaning but "supervised", `baylee_worker::SUPERVISED_ENV`.)
pub const SUPERVISED_VAR: &str = baylee_worker::SUPERVISED_ENV;
/// Set for a supervised gateway that has a state directory: that directory,
/// where [`Choice`] is kept.
pub const SUPERVISED_STATE_VAR: &str = "BAYLEE_SUPERVISED_STATE";
/// The keys the program that started a supervisor knows, as base64, a comma
/// between two: a release none of them signed would never be started.
pub const LAUNCHER_KEYS_VAR: &str = "BAYLEE_LAUNCHER_KEYS";
/// The version of that program, which is the oldest it goes back to: an older
/// one it does not start. A program from before this said nothing.
pub const LAUNCHER_VERSION_VAR: &str = "BAYLEE_LAUNCHER_VERSION";
/// Set when the supervisor went back to an older release: the database may
/// hold later migrations, each of which said this release can read it.
pub const LATER_SCHEMA_VAR: &str = "BAYLEE_LATER_SCHEMA";

/// Set for a supervisor that another program started: its standard input is a
/// pipe whose end is the order to stop, and it ends with [`EXIT_NEXT`] where
/// another release is to take its place.
pub const LAUNCHED_VAR: &str = "BAYLEE_LAUNCHED";

/// A supervised gateway ends with this to be started again (it lost its hold
/// on the database, say). Any other end is the operator's to see: the
/// supervisor stops the parts and ends with the same code.
pub const EXIT_AGAIN: i32 = 75;

/// A supervisor that was started by another program ends with this once its
/// parts have stopped: what the record names now is to be started.
pub const EXIT_NEXT: i32 = 77;

/// A gateway ends with this where its database is not to be had. Everything
/// ends, for the operator to see, and it speaks against no release.
pub const EXIT_NO_DATABASE: i32 = 69;

/// The most a line or a file of these may weigh.
pub const MOST_BYTES: u64 = 256 * 1024;

/// What a part, or a service of the gateway, is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Not there yet: being fetched or started.
    #[default]
    Starting,
    /// Up.
    Running,
    /// Not there, and why is in [`Row::say`].
    Missing,
    /// Switched off.
    Off,
    /// The operator's own.
    Yours,
}

/// One row of the table an operator sees: in the log at the start, on the
/// administration page and in the console.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    /// Which part.
    pub part: String,
    /// What it is doing.
    pub state: State,
    /// Where it comes from: "beside the gateway", "release 0.5.4".
    pub source: String,
    /// One sentence with the remedy, where something is missing.
    pub say: Option<String>,
    /// The settings that would do it, a `NAME=value` a line, where one answer
    /// is right for everybody.
    pub set: Option<String>,
}

/// The release whose signed package was checked here, and the engines of it
/// the agent runs. A ranked match is played on one of these or, supervised,
/// on none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    /// Its version, without the `v`.
    pub version: String,
    /// The signed commit.
    pub commit: String,
    /// Its engines, as each names itself.
    pub engines: Vec<Identity>,
}

/// What happens to a newer release.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// It is installed by itself.
    #[default]
    Install,
    /// It is only named.
    Tell,
    /// Nobody looks for one.
    Off,
}

impl Mode {
    /// `BAYLEE_UPDATES`: `None` for unset or empty.
    ///
    /// # Errors
    /// Any word but the three, which stops the start.
    pub fn from_env(value: Option<&str>) -> Result<Option<Self>, String> {
        match value.map(str::trim) {
            None | Some("") => Ok(None),
            Some("install") => Ok(Some(Self::Install)),
            Some("tell") => Ok(Some(Self::Tell)),
            Some("off") => Ok(Some(Self::Off)),
            Some(other) => Err(format!(
                "BAYLEE_UPDATES: {other:?} is none of install, tell and off"
            )),
        }
    }
}

/// How far a newer release is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    /// Nothing is done about it.
    #[default]
    Idle,
    /// It is being fetched and checked.
    Fetching,
    /// It is here, checked, and waits for [`Says::holds`] to say nothing, or
    /// for [`Update::ends_at`]: from now on the gateway takes no new ranked
    /// match that would hold it up.
    Ready,
    /// It changes the database so that no way leads back: it is installed
    /// only once [`Choice::yes`] names it.
    Asks,
}

/// Why a newer release is not taken, for a page that says it in its reader's
/// language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Trouble {
    /// It is Baylee's, by a key this program knows and the operator's own does
    /// not: they fetch that one anew.
    Program,
    /// Nobody whose key is known here signed what is published, or it is
    /// damaged. Anybody can publish such a thing, so it asks nothing of the
    /// operator.
    Unsigned,
}

/// What an administrator ordered that starts programs anew, while it waits for
/// a moment no game would mind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Turn {
    /// The way back to the release before.
    Back {
        /// Its version.
        version: String,
    },
    /// A part started anew.
    Restart {
        /// Which.
        part: crate::order::Restarts,
    },
}

/// A release an administrator holds back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldBack {
    /// Its version, newer than the one running.
    pub version: String,
    /// Since when, in Unix seconds.
    pub since: u64,
}

/// How updates stand.
#[allow(clippy::struct_excessive_bools)] // told each by itself, by its name
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Update {
    /// What happens to a newer release.
    pub mode: Mode,
    /// `BAYLEE_UPDATES` decides, and the page's switch is locked.
    pub locked: bool,
    /// What is wrong that an administrator can mend, as one sentence: what was
    /// chosen cannot be read ([`Choice::unread`]).
    pub remedy: Option<String>,
    /// Whether this gateway is a package's, unchanged. Only such a one
    /// installs; any other hears of a newer release and no more.
    pub package: bool,
    /// The version running.
    pub installed: String,
    /// A newer one that is out.
    pub available: Option<String>,
    /// How far that one is.
    pub stage: Stage,
    /// When somebody last looked, in Unix seconds.
    pub looked_at: Option<u64>,
    /// What came of the last look, download or install, as one sentence.
    pub result: Option<String>,
    /// The same where a newer release is out and is not taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trouble: Option<Trouble>,
    /// Whether that was a release this gateway would run and could not fetch or
    /// start, or that did not come up here and gave its place back. Never for
    /// one that nobody known signed: anybody could have a notice made of it.
    pub failed: bool,
    /// It has waited so long that no new table of a kind that a restart would
    /// end is opened any more.
    pub closed: bool,
    /// When it is installed whatever is played then, in Unix seconds; only
    /// while it is [`Stage::Ready`]. The same of a way back that waits.
    pub ends_at: Option<u64>,
    /// The release one can go back to from here.
    pub back: Option<String>,
    /// What an administrator ordered that waits. `stage` is [`Stage::Ready`]
    /// then: to whoever counts games it is one more reason to stop.
    pub turn: Option<Turn>,
    /// The release that is not installed because an administrator said so,
    /// until they release it or a newer one is out.
    pub held: Option<HeldBack>,
}

impl Update {
    /// What came of a step, what stood in its way, and whether it failed.
    pub(crate) fn came(&mut self, result: String, trouble: Option<Trouble>, failed: bool) {
        self.result = Some(result);
        self.trouble = trouble;
        self.failed = failed;
    }
}

/// Everything the supervisor tells the gateway, whole each time.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Told {
    /// The parts it starts, or does not.
    pub parts: Vec<Row>,
    /// The checked release, once there is one.
    pub release: Option<Release>,
    /// How updates stand.
    pub update: Update,
}

impl Told {
    /// As one line, its end included.
    #[must_use]
    pub fn line(&self) -> String {
        // Only strings, numbers and lists: nothing here can fail.
        let mut line = serde_json::to_string(self).unwrap_or_default();
        line.push('\n');
        line
    }

    /// From one line; `None` for one that is none.
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        serde_json::from_str(line).ok()
    }
}

/// What the gateway says of itself ([`Says::FILE`] in the run directory).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Says {
    /// Its build (`baylee_build::short`): whether the one just started is
    /// the one that answers.
    pub build: String,
    /// The public port, for a part that cannot come over a unix socket.
    pub port: u16,
    /// Its database answers.
    pub ok: bool,
    /// How many agents are connected.
    pub agents: usize,
    /// Why a restart now would cost somebody a running game; `None` when it
    /// would cost nobody one. The supervisor switches to a newer release on
    /// this answer alone and counts nothing itself.
    pub holds: Option<String>,
    /// That a newer release is [`Stage::Ready`] was known when `holds` was
    /// answered. An answer from before that is none to this question.
    pub ready: bool,
    /// The source revisions of the engines its games are played on. A
    /// package whose commit is named here is kept, however old.
    pub engine_revisions: Vec<String>,
    /// How many of the games since it started lost their engine because that
    /// ended by itself.
    pub broken: u64,
    /// Grows with each writing, so a gateway that stands still is seen to.
    pub beat: u64,
}

impl Says {
    /// The file's name in the run directory.
    pub const FILE: &'static str = "gateway.json";

    /// Writes it into the run directory.
    ///
    /// # Errors
    /// The write's.
    pub fn write(&self, run: &Path) -> io::Result<()> {
        write_whole(&run.join(Self::FILE), self)
    }

    /// Reads it; `None` until the gateway has written one.
    #[must_use]
    pub fn read(run: &Path) -> Option<Self> {
        read_whole(&run.join(Self::FILE))
    }
}

/// What an administrator chose about updates ([`Choice::FILE`] in the state
/// directory).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    /// What happens to a newer release; `None` leaves the default.
    pub mode: Option<Mode>,
    /// The one version that may be installed although no way leads back from
    /// it ([`Stage::Asks`]).
    pub yes: Option<String>,
    /// The file is there and says nothing this program understands: whatever
    /// was chosen, it may have been against installing.
    #[serde(skip)]
    pub unread: bool,
}

impl Choice {
    /// The file's name in the state directory.
    pub const FILE: &'static str = "updates.json";

    /// Writes it into the state directory.
    ///
    /// # Errors
    /// The write's.
    pub fn write(&self, state: &Path) -> io::Result<()> {
        write_lasting(&state.join(Self::FILE), self)
    }

    /// Reads it. An absent one is no choice; one that cannot be read, or holds
    /// a word this program does not know, is [`Mode::Tell`].
    #[must_use]
    pub fn read(state: &Path) -> Self {
        let path = state.join(Self::FILE);
        let absent =
            std::fs::symlink_metadata(&path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
        read_whole(&path).unwrap_or_else(|| {
            if absent {
                return Self::default();
            }
            Self {
                mode: Some(Mode::Tell),
                yes: None,
                unread: true,
            }
        })
    }
}

/// One migration a build brings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Migration {
    /// Its name in the database.
    pub name: String,
    /// The oldest release that still works on a database holding it; absent
    /// when none before it does. Said by whoever writes the migration.
    #[serde(default)]
    pub readable_by: Option<String>,
}

/// What `baylee-gateway schema` prints: every migration of that build. It
/// opens no database.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schema {
    /// In their order.
    pub migrations: Vec<Migration>,
}

impl Schema {
    /// The first migration `self` brings beyond `old` that a gateway of
    /// `version` could not work on: `None` means a way leads back.
    #[must_use]
    pub fn bars_the_way_back(&self, old: &Self, version: &semver::Version) -> Option<&str> {
        self.migrations
            .iter()
            .filter(|new| old.migrations.iter().all(|had| had.name != new.name))
            .find(|new| {
                new.readable_by
                    .as_deref()
                    .and_then(|v| semver::Version::parse(v).ok())
                    .is_none_or(|oldest| oldest > *version)
            })
            .map(|new| new.name.as_str())
    }
}

/// Writes `value` beside `path`, for its owner alone, and renames it over.
///
/// # Errors
/// The write's or the rename's.
pub fn write_whole(path: &Path, value: &impl Serialize) -> io::Result<()> {
    place(path, value, false)
}

/// The same for what must still be there, and whole, after a power cut.
///
/// # Errors
/// As [`write_whole`].
pub fn write_lasting(path: &Path, value: &impl Serialize) -> io::Result<()> {
    place(path, value, true)
}

fn place(path: &Path, value: &impl Serialize, lasting: bool) -> io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    // A temporary name of its own, 0600.
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(&bytes)?;
    if lasting {
        file.as_file().sync_all()?;
    }
    file.persist(path).map_err(|e| e.error)?;
    #[cfg(unix)]
    if lasting {
        std::fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

/// Reads what [`write_whole`] wrote, up to [`MOST_BYTES`].
#[must_use]
pub fn read_whole<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(MOST_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The unix socket the parts dial, in the run directory.
#[must_use]
pub fn socket(run: &Path) -> PathBuf {
    run.join("gateway.sock")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> semver::Version {
        semver::Version::parse(text).unwrap()
    }

    #[test]
    fn a_newer_side_may_say_more_and_an_older_one_less() {
        let told = Told::read(r#"{"parts":[{"part":"agent","colour":"red"}],"moon":1}"#).unwrap();
        assert_eq!(told.parts[0].part, "agent");
        assert_eq!(told.update.mode, Mode::Install);
        assert_eq!(Told::read(&told.line()), Some(told));
        assert_eq!(Told::read("half a li"), None);
    }

    #[test]
    fn a_file_is_whole_or_not_there() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Says::read(dir.path()), None);
        let says = Says {
            build: "b".into(),
            beat: 4,
            ..Says::default()
        };
        says.write(dir.path()).unwrap();
        assert_eq!(Says::read(dir.path()), Some(says));
        assert_eq!(Choice::read(dir.path()), Choice::default());
        let chosen = Choice {
            mode: Some(Mode::Install),
            ..Choice::default()
        };
        chosen.write(dir.path()).unwrap();
        assert_eq!(Choice::read(dir.path()), chosen);
    }

    /// Whoever chose may have chosen against it.
    #[test]
    fn a_choice_nobody_can_read_installs_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(Choice::FILE);
        for text in ["{\"mode\":\"sometimes\"}", "{\"mode\":\"ins", "", "[]x"] {
            std::fs::write(&path, text).unwrap();
            let choice = Choice::read(dir.path());
            assert_eq!(choice.mode, Some(Mode::Tell), "{text}");
            assert!(choice.unread, "{text}");
        }
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(Choice::read(dir.path()).unread);
    }

    #[test]
    fn a_typo_in_the_switch_stops_the_start() {
        assert_eq!(Mode::from_env(None), Ok(None));
        assert_eq!(Mode::from_env(Some("tell")), Ok(Some(Mode::Tell)));
        assert!(Mode::from_env(Some("no")).unwrap_err().contains("no"));
    }

    #[test]
    fn only_a_migration_the_old_release_can_read_leaves_a_way_back() {
        let of = |list: &[(&str, Option<&str>)]| Schema {
            migrations: list
                .iter()
                .map(|(name, by)| Migration {
                    name: (*name).into(),
                    readable_by: by.map(Into::into),
                })
                .collect(),
        };
        let old = of(&[("a", None)]);
        let at = v("0.5.4");
        assert_eq!(old.bars_the_way_back(&old, &at), None);
        let kind = of(&[("a", None), ("b", Some("0.5.4"))]);
        assert_eq!(kind.bars_the_way_back(&old, &at), None);
        // Readable by the release between them, not by this one.
        let skipped = of(&[("a", None), ("b", Some("0.5.4")), ("c", Some("0.5.5"))]);
        assert_eq!(skipped.bars_the_way_back(&old, &at), Some("c"));
        for silent in [None, Some("soon")] {
            assert_eq!(
                of(&[("a", None), ("b", silent)]).bars_the_way_back(&old, &at),
                Some("b")
            );
        }
    }
}
