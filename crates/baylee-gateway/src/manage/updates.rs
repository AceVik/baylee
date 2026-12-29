//! What becomes of a newer release of this gateway: how that stands is part of
//! `GET /manage/server`, and `POST /manage/updates` chooses (owner, 27.12.2026:
//! on by itself, and switched off here).
//!
//! The choice is a file the supervisor reads (`baylee_companions::wire::
//! Choice`); the gateway itself downloads and installs nothing. Whoever comes
//! through this door chooses between what is safe either way: only a release
//! whose signature holds is ever installed, and never an older one. So no
//! token signed for this one order is asked for, which Baylee Central has no
//! word for; the session, vouched for within the quarter of an hour, the ten a
//! minute and the audit line are.

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Router, routing::post};
use baylee_companions::wire::{Choice, Mode, Row, Stage, State as Doing, Trouble, Update};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::orders::{by, read};
use crate::admin::Refusal;
use crate::blocks::iso;
use crate::central::Administrator;
use crate::{Shared, auth, err};

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/updates", post(choose))
}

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
    /// @description `BAYLEE_UPDATES` decides, and `POST /manage/updates` is
    /// refused.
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
}

const fn mode_word(mode: Mode) -> &'static str {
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
                Stage::Idle => "idle",
                Stage::Fetching => "fetching",
                Stage::Ready => "ready",
                Stage::Asks => "asks",
            },
            looked_at: moment(update.looked_at),
            result: update.result,
            trouble: update.trouble.map(|trouble| match trouble {
                Trouble::Program => "program",
                Trouble::Unsigned => "unsigned",
            }),
            installs_at: moment(update.ends_at),
            closed: update.closed,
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

/// What `POST /manage/updates` takes; at least one of the two.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdatesBody {
    /// @description What happens to a newer release from now on.
    /// @openapi enum: [install, tell, off]
    #[serde(default)]
    mode: Option<Mode>,
    /// @description The version that may be installed although no way leads
    /// back from it: the one `available` names while `stage` is `asks`.
    #[serde(default)]
    yes: Option<String>,
}

/// `POST /manage/updates {mode?, yes?}`.
///
/// @route POST /manage/updates
/// @scope public
/// @operation-id `manage_updates`
/// @summary Choose what becomes of a newer release of this gateway
/// @description Whether a newer release is installed by itself, only named,
/// or not looked for; and the yes to one version that changes the database so
/// that no way leads back. Heeded within a few seconds. It is logged with the
/// administrator's account.
/// @tag Administration
/// @security bearer
/// @body `$UpdatesBody`
/// @return 204: "Chosen"
/// @return 400: `$ErrorBody` "Neither of the two, or an unknown mode"
/// @return 404: `$ErrorBody` "This gateway's programs are looked after by its operator"
/// @return 409: `$ErrorBody` "`BAYLEE_UPDATES` decides, or no such version waits for a yes"
/// @return 503: `$ErrorBody` "The choice could not be written down"
/// @insert `ManageRefusals`
async fn choose(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    const SHAPE: &str = "send {\"mode\": \"install\" | \"tell\" | \"off\"} or {\"yes\": version}";
    let asked: UpdatesBody = read(&body, SHAPE)?;
    if asked.mode.is_none() && asked.yes.is_none() {
        return Err(err(StatusCode::BAD_REQUEST, SHAPE));
    }
    if !state.manage.acts.allow(&auth::hex_lower(admin.live.key())) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    let (Some(update), Some(dir)) = (
        crate::parts::update(&state),
        std::env::var_os(baylee_companions::wire::SUPERVISED_STATE_VAR),
    ) else {
        return Err(err(
            StatusCode::NOT_FOUND,
            "whoever runs this gateway installs its programs",
        ));
    };
    if asked.mode.is_some() && update.locked {
        return Err(err(
            StatusCode::CONFLICT,
            "BAYLEE_UPDATES decides on this gateway",
        ));
    }
    if asked.yes.is_some() && (update.stage != Stage::Asks || asked.yes != update.available) {
        return Err(err(StatusCode::CONFLICT, "no such version waits for a yes"));
    }
    let dir = std::path::PathBuf::from(dir);
    let mode = asked.mode.map(mode_word);
    let yes = asked.yes.clone();
    // One write after the other: two of them could lose one of two fields.
    let _turn = state.manage.choosing.lock().await;
    tokio::task::spawn_blocking(move || {
        let mut choice = Choice::read(&dir);
        choice.mode = asked.mode.or(choice.mode);
        choice.yes = asked.yes.or(choice.yes);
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
    })?;
    tracing::info!(
        target: "baylee_gateway::audit",
        admin = %by(&admin).admin,
        action = "updates.choose",
        mode,
        yes,
        "administration: chose what becomes of a newer release"
    );
    Ok(StatusCode::NO_CONTENT)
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
