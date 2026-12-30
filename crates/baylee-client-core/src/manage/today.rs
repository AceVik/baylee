//! What an administrator opens the page for: `GET /manage/today`, and when they
//! were here last. A gateway from before the question answers `404`.

use serde::{Deserialize, Serialize};

use super::database::Backup;
use super::log::FaultKind;

/// How long nobody looked before the next look is another visit, in seconds.
const APART: i64 = 3_600;

/// When an administrator was at a gateway's page, as this client keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    /// When the visit before this one ended, in Unix seconds.
    pub before: i64,
    /// When they looked last.
    pub seen: i64,
}

impl Visit {
    /// They look at `now`. A page closed and opened again is the same visit, or
    /// what happened would be gone with a press too many.
    #[must_use]
    pub const fn looking(self, now: i64) -> Self {
        let another = now.saturating_sub(self.seen) >= APART;
        Self {
            before: if another { self.seen } else { self.before },
            // A clock set back does not undo a visit.
            seen: if now > self.seen { now } else { self.seen },
        }
    }

    /// Since when to tell what happened; none on the first visit.
    #[must_use]
    pub const fn since(self) -> Option<i64> {
        if self.before > 0 {
            Some(self.before)
        } else {
            None
        }
    }
}

/// `GET /manage/today`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Today {
    /// The gateway's clock when it answered.
    pub at: String,
    /// What wants an administrator, the gravest first.
    pub notices: Vec<Notice>,
    /// People here.
    pub people: ThenAndNow,
    /// Running games.
    pub games: ThenAndNow,
    /// How long games took to answer, in milliseconds.
    pub answer_ms: ThenAndNow,
    /// Failed requests in the last hour.
    pub errors: ThenAndNow,
    /// The share of all cores that was busy.
    pub cpu: ThenAndNow,
    /// The share of memory in use.
    pub memory: ThenAndNow,
    /// The share of the fullest disk in use.
    pub disk: ThenAndNow,
    /// The last backup.
    pub backup: Option<Backup>,
    /// Whether the operator lets the gateway know of backups.
    pub backups: bool,
    /// Whether somebody is to say how they stand and has not yet.
    pub backup_awaited: bool,
    /// Since when what follows is told.
    pub since: String,
    /// The gateway's starts, the newest first.
    pub starts: Vec<Start>,
    /// What other administrators ordered; none for nothing.
    pub orders: Option<Orders>,
    /// Errors that came for the first time, the newest first.
    pub new_errors: Vec<NewError>,
    /// When most people were here.
    pub peak: Option<Peak>,
}

/// Something now, and in the same hour a day ago.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ThenAndNow {
    /// Now; none where nothing was measured.
    pub now: Option<f64>,
    /// A day ago.
    pub before: Option<f64>,
}

impl ThenAndNow {
    /// By how much it changed, as a share of what it was.
    #[must_use]
    pub fn change(self) -> Option<f64> {
        let before = self.before.filter(|before| *before > 0.0)?;
        Some((self.now? - before) / before)
    }
}

/// What a notice is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    /// A part of the gateway is missing.
    Part,
    /// A disk is nearly full: the share used.
    Disk,
    /// Memory is: the share used.
    Memory,
    /// There is no good backup of the last 26 hours: the age of the last one, in
    /// seconds.
    Backup,
    /// The certificate ends soon, or clients refuse it: how long it still holds,
    /// in seconds.
    Certificate,
    /// Baylee Central cannot be reached.
    Central,
    /// The last update did not come off.
    Update,
    /// A newer version needs a newer program from the operator.
    UpdateProgram,
    /// An update waits for a yes.
    UpdateAsks,
    /// An administrator holds a version back.
    UpdateHeld,
    /// More requests failed than usual: how many in the last hour.
    Errors,
    /// Games answer slowly: the mean, in milliseconds.
    Answers,
    /// An engine is too large: its bytes.
    Engine,
    /// The card table is old: its age, in seconds.
    Cards,
    /// A word of a gateway newer than this client.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Something that wants an administrator.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Notice {
    /// What it is.
    pub rule: Rule,
    /// What it is about: a part, a place on a disk, a game's id or a
    /// version.
    pub object: Option<String>,
    /// How much, in the rule's unit.
    pub value: Option<f64>,
    /// Whether something fails already.
    pub grave: bool,
    /// Since when.
    pub since: Option<String>,
}

/// A start of the gateway.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Start {
    /// When.
    pub at: String,
    /// In which version.
    pub version: String,
    /// Whether that was another one than before.
    pub update: bool,
}

/// What other administrators ordered.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Orders {
    /// How many orders.
    pub orders: u64,
    /// When the last was given.
    pub last_at: String,
}

/// An error that came for the first time.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct NewError {
    /// What it is one of.
    pub kind: FaultKind,
    /// The request's method and route, or the part of the program.
    pub place: String,
    /// The status a request was answered with.
    pub status: Option<u16>,
    /// The words that are the same each time.
    pub text: String,
    /// How often it came since.
    pub times: u64,
    /// When first.
    pub at: String,
}

/// When most people were here.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Peak {
    /// When that quarter of an hour began.
    pub at: String,
    /// How many, as its mean.
    pub people: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visit_goes_on_while_somebody_keeps_coming_back() {
        let first = Visit::default().looking(1_800_000_000);
        assert_eq!(first.since(), None, "nobody was here before");
        let again = first.looking(1_800_000_600).looking(1_800_002_000);
        assert_eq!(again.since(), None);
        let next = again.looking(1_800_050_000);
        assert_eq!(next.since(), Some(1_800_002_000));
        assert_eq!(next.looking(1_800_050_100).since(), next.since());
        assert_eq!(next.looking(1_700_000_000), next, "a clock set back");
    }

    #[test]
    fn a_change_is_told_against_something() {
        let of = |now, before| ThenAndNow { now, before }.change();
        assert_eq!(of(Some(3.0), Some(2.0)), Some(0.5));
        assert_eq!(of(Some(3.0), Some(0.0)), None);
        assert_eq!(of(None, Some(2.0)), None);
    }
}
