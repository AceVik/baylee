//! What becomes of a newer release of this gateway: how that stands is part of
//! `GET /manage/server`, and two orders choose (`super::own`; owner,
//! 27.12.2026: on by itself, and switched off here).
//!
//! The choice is a file the supervisor reads (`baylee_companions::wire::
//! Choice`); the gateway itself downloads and installs nothing. Only a release
//! whose signature holds is ever installed, and an older one only where an
//! administrator goes back to the one before (`super::machine::orders`).

use std::path::PathBuf;

use axum::http::StatusCode;
use baylee_companions::order::Restarts;
use baylee_companions::wire::{
    Choice, Mode, Row, SUPERVISED_STATE_VAR, Stage, State as Doing, Trouble, Turn, Update,
};
use serde::Serialize;
use time::OffsetDateTime;

use crate::admin::Refusal;
use crate::blocks::iso;
use crate::{Shared, err};

/// What the order `set_switch` calls the choice what becomes of a newer
/// release.
pub(super) const SWITCH: &str = "updates";

/// One part of the gateway, for whoever runs it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManagePart {
    /// @description Which: `agent`, `card-table`, `ranked`, `central`,
    /// `address`, `who-comes-in` or `updates`; more may follow.
    part: String,
    /// @description What it is doing: `starting`, `running`, `missing`,
    /// `off` or `yours` (the operator runs it).
    /// @openapi enum: [starting, running, missing, off, yours]
    state: &'static str,
    /// @description Where it comes from, in English; may be empty.
    source: String,
    /// @description One sentence for the operator, in English: the remedy
    /// where something is missing.
    say: Option<String>,
    /// @description The settings that would do it, a `NAME=value` a line, where
    /// one answer is right for everybody. Never a secret.
    set: Option<String>,
}

impl From<Row> for ManagePart {
    fn from(row: Row) -> Self {
        Self {
            part: row.part,
            state: match row.state {
                Doing::Starting => "starting",
                Doing::Running => "running",
                Doing::Missing => "missing",
                Doing::Off => "off",
                Doing::Yours => "yours",
            },
            source: row.source,
            say: row.say,
            set: row.set,
        }
    }
}

/// How updates of this gateway stand.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageUpdates {
    /// @description What happens to a newer release: `install` (it is
    /// installed by itself), `tell` (it is only named) or `off`.
    /// @openapi enum: [install, tell, off]
    mode: &'static str,
    /// @description `BAYLEE_UPDATES` decides, and the order to set the switch
    /// `updates` is refused.
    locked: bool,
    /// @description Whether this gateway is an unchanged one from a release's
    /// package. Only such a one is updated by itself; any other is told.
    package: bool,
    /// @description The version running.
    installed: String,
    /// @description A newer one that is out, `null` where none is known.
    available: Option<String>,
    /// @description How far that one is: `idle`, `fetching`, `ready` (it
    /// waits for games a restart would end) or `asks` (it changes the database
    /// for good and waits for a yes).
    /// @openapi enum: [idle, fetching, ready, asks]
    stage: &'static str,
    /// @description When somebody last looked, `null` before the first time.
    /// @openapi format: date-time
    looked_at: Option<String>,
    /// @description What came of the last look, download or installation, in
    /// English.
    result: Option<String>,
    /// @description Why the version `available` names is not taken, `null`
    /// where nothing stands in its way or only `result` can say it: `program`
    /// (it is Baylee's, and the program the operator started knows no key it is
    /// signed with: they fetch that anew) or `unsigned` (nobody known here
    /// signed what is published, or it is damaged: nothing is installed and
    /// nothing is asked of the operator).
    /// @openapi enum: [program, unsigned]
    trouble: Option<&'static str>,
    /// @description While `stage` is `ready`: when it is installed whatever is
    /// played then, `null` otherwise.
    /// @openapi format: date-time
    installs_at: Option<String>,
    /// @description It has waited two hours: no new table is opened that a
    /// restart would end, or that a language model sits at.
    closed: bool,
    /// @description The release that ran before and can be gone back to from
    /// here (`go_back`), `null` where there is none.
    back: Option<String>,
    /// @description The release an administrator holds back, until they install
    /// it or a newer one is out; `null` where none is.
    held: Option<ManageHeld>,
    /// @description What was ordered and waits for a moment no game would
    /// mind. `stage` is `idle` meanwhile: no newer release goes in.
    waiting: Option<ManageWaiting>,
}

/// A release that is not installed because an administrator said so.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageHeld {
    /// @description Its version.
    version: String,
    /// @description Since when.
    /// @openapi format: date-time
    since: Option<String>,
}

/// An order that starts programs anew and waits for running games.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageWaiting {
    /// @description The order's word: `go_back` or `restart_part`.
    order: &'static str,
    /// @description The version gone back to, or the part (`agent`,
    /// `gateway`).
    what: String,
    /// @description When it is done whatever is played then; `null` for a
    /// restart, which ends no game and is given up after an hour.
    /// @openapi format: date-time
    until: Option<String>,
}

impl ManageWaiting {
    fn of(turn: Turn, ends_at: Option<u64>) -> Self {
        match turn {
            Turn::Back { version } => Self {
                order: "go_back",
                what: version,
                until: moment(ends_at),
            },
            Turn::Restart { part } => Self {
                order: "restart_part",
                what: match part {
                    Restarts::Agent => "agent",
                    Restarts::Gateway => "gateway",
                }
                .to_owned(),
                until: None,
            },
        }
    }
}

pub(crate) const fn mode_word(mode: Mode) -> &'static str {
    match mode {
        Mode::Install => "install",
        Mode::Tell => "tell",
        Mode::Off => "off",
    }
}

impl From<Update> for ManageUpdates {
    fn from(update: Update) -> Self {
        Self {
            mode: mode_word(update.mode),
            locked: update.locked,
            package: update.package,
            installed: update.installed,
            available: update.available,
            stage: match update.stage {
                Stage::Fetching => "fetching",
                // To the gateway's games it is the same, to a reader it is not.
                Stage::Ready if update.turn.is_none() => "ready",
                Stage::Idle | Stage::Ready => "idle",
                Stage::Asks => "asks",
            },
            looked_at: moment(update.looked_at),
            result: update.result,
            trouble: update.trouble.map(|trouble| match trouble {
                Trouble::Program => "program",
                Trouble::Unsigned => "unsigned",
            }),
            installs_at: moment(update.ends_at.filter(|_| update.turn.is_none())),
            closed: update.closed,
            back: update.back,
            held: update.held.map(|held| ManageHeld {
                version: held.version,
                since: moment(Some(held.since)),
            }),
            waiting: update
                .turn
                .map(|turn| ManageWaiting::of(turn, update.ends_at)),
        }
    }
}

fn moment(at: Option<u64>) -> Option<String> {
    let at = i64::try_from(at?).ok()?;
    OffsetDateTime::from_unix_timestamp(at).ok().map(iso)
}

/// How updates stand, as one sentence for the log.
pub(crate) fn sentence(update: &Update) -> String {
    let mut text = match (update.mode, update.package) {
        (Mode::Off, _) => "off: nobody looks for a newer release".to_owned(),
        (Mode::Install, true) => {
            "a newer release is installed by itself; switch that off on the administration page \
             or with BAYLEE_UPDATES=tell"
                .to_owned()
        }
        _ => "a newer release is only named here; you install it".to_owned(),
    };
    if let Some(newer) = &update.available {
        text.push_str(". Out now: ");
        text.push_str(newer);
    }
    text
}

/// Where the choice is written, and how updates stand. A `404` where whoever
/// runs this gateway installs its programs.
fn supervised(state: &Shared) -> Result<(Update, PathBuf), Refusal> {
    crate::parts::update(state)
        .zip(std::env::var_os(SUPERVISED_STATE_VAR).map(PathBuf::from))
        .ok_or_else(|| {
            err(
                StatusCode::NOT_FOUND,
                "whoever runs this gateway installs its programs",
            )
        })
}

/// Sets the switch [`SWITCH`]: what becomes of a newer release from now on.
/// Heeded within a few seconds.
pub(super) async fn choose(state: &Shared, to: &str) -> Result<(), Refusal> {
    let mode = [Mode::Install, Mode::Tell, Mode::Off]
        .into_iter()
        .find(|mode| mode_word(*mode) == to)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "that is no choice for updates"))?;
    let (update, dir) = supervised(state)?;
    if update.locked {
        return Err(err(
            StatusCode::CONFLICT,
            "BAYLEE_UPDATES decides on this gateway",
        ));
    }
    write(state, dir, move |choice| choice.mode = Some(mode)).await
}

/// The yes to `version`, from which no way leads back: the one a newer release
/// waits for.
pub(super) async fn agree(state: &Shared, version: &str) -> Result<(), Refusal> {
    let (update, dir) = supervised(state)?;
    if update.stage != Stage::Asks || update.available.as_deref() != Some(version) {
        return Err(err(StatusCode::CONFLICT, "no such version waits for a yes"));
    }
    let version = version.to_owned();
    write(state, dir, move |choice| choice.yes = Some(version)).await
}

/// Changes the choice the supervisor reads.
async fn write(
    state: &Shared,
    dir: PathBuf,
    change: impl FnOnce(&mut Choice) + Send + 'static,
) -> Result<(), Refusal> {
    // One write after the other: two of them could lose one of two fields.
    let _turn = state.manage.choosing.lock().await;
    tokio::task::spawn_blocking(move || {
        let mut choice = Choice::read(&dir);
        change(&mut choice);
        choice.write(&dir)
    })
    .await
    .map_err(std::io::Error::other)
    .flatten()
    .map_err(|e| {
        tracing::error!("the choice about updates could not be written: {e}");
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "the choice could not be written down",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page shows its own sentence for each of them, by this word.
    #[test]
    fn what_stands_in_a_releases_way_has_its_word() {
        for (trouble, word) in [
            (Some(Trouble::Program), "program".into()),
            (Some(Trouble::Unsigned), "unsigned".into()),
            (None, serde_json::Value::Null),
        ] {
            let update = Update {
                trouble,
                ..Update::default()
            };
            let said = serde_json::to_value(ManageUpdates::from(update)).unwrap();
            assert_eq!(said["trouble"], word);
        }
    }
}
