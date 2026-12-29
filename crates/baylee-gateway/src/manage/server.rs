//! The machine and what runs on it, for the page's longer view: `GET
//! /manage/server`. The last hour in five-second steps is `GET /manage/metrics`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::updates::{ManagePart, ManageUpdates};
use crate::admin::Refusal;
use crate::blocks::iso;
use crate::metrics::{DayHistory, ErrorCounts};
use crate::{Shared, err};

/// How long the history may be, and how long a step of it then is, in seconds.
const HOURS: [(u8, u32); 3] = [(1, 60), (6, 300), (24, 900)];

/// `BAYLEE_BACKUP_STAMP`: a file whoever makes the backups writes when one is
/// finished. The gateway makes none and reads only when the file was written.
static STAMP: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    std::env::var_os("BAYLEE_BACKUP_STAMP")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
});

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/server", get(server))
}

/// How much `GET /manage/server` shows.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServerAsked {
    /// @description How many hours back.
    /// @openapi enum: [1, 6, 24]
    hours: u8,
}

/// `GET /manage/server`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageServer {
    /// @description This gateway's clock when it answered.
    /// @openapi format: date-time
    at: String,
    /// @description Since when this process runs. Nothing older is measured.
    /// @openapi format: date-time
    started_at: String,
    /// @description The hours asked for.
    hours: u8,
    /// @description Seconds between two points of `history`: 60, 300 or 900.
    step_secs: u32,
    /// @description The measurements.
    history: DayHistory,
    /// @description The disk of the gateway's machine.
    disk: Option<DiskNow>,
    /// @description The database's size, in bytes.
    db_size: Option<u64>,
    /// @description The engines that run a game, by their build, the most first.
    engines: Vec<EngineBuild>,
    /// @description Requests answered with an error of the gateway's own
    /// (`5xx`).
    errors: ErrorCounts,
    /// @description The last backup, where the operator lets the gateway know
    /// (`BAYLEE_BACKUP_STAMP`).
    backup: Option<BackupNow>,
    /// @description The card table decks are checked against, `null` where it
    /// cannot be read.
    card_table: Option<crate::cardtable::ConsoleCardTable>,
    /// @description The parts of this gateway, each with where it comes from
    /// and, where something is missing, the remedy.
    parts: Vec<ManagePart>,
    /// @description How updates stand; `null` where the operator starts the
    /// parts and installs the programs.
    updates: Option<ManageUpdates>,
}

/// A disk.
/// @openapi
#[derive(Serialize)]
pub(crate) struct DiskNow {
    /// @description Its size, in bytes.
    total: u64,
    /// @description Of it in use.
    used: u64,
}

/// The engines of one build.
/// @openapi
#[derive(Serialize)]
pub(crate) struct EngineBuild {
    /// @description The build, as it names itself.
    build: Option<String>,
    /// @description How many run, each with one game.
    engines: u32,
    /// @description Whether it is this gateway's own build.
    current: bool,
}

/// A backup.
/// @openapi
#[derive(Serialize)]
pub(crate) struct BackupNow {
    /// @description When it was finished.
    /// @openapi format: date-time
    at: String,
}

fn moment(secs: u64) -> Option<String> {
    let secs = i64::try_from(secs).ok()?;
    OffsetDateTime::from_unix_timestamp(secs).ok().map(iso)
}

/// The engines that are attached to a game, by build.
fn engines(state: &Shared) -> Vec<EngineBuild> {
    let mut builds: BTreeMap<Option<String>, u32> = BTreeMap::new();
    {
        let lobby = state.lobby.lock();
        for game in lobby.running().filter(|game| game.engine.is_some()) {
            let build = game.execution.as_ref().map(|of| of.build.clone());
            *builds.entry(build).or_default() += 1;
        }
    }
    let own = baylee_build::short();
    let mut engines: Vec<EngineBuild> = builds
        .into_iter()
        .map(|(build, engines)| EngineBuild {
            current: build.as_deref() == Some(&*own),
            build,
            engines,
        })
        .collect();
    engines.sort_by_key(|of| std::cmp::Reverse(of.engines));
    engines
}

/// When the last backup was finished, from the time of the operator's file.
async fn backup() -> Option<BackupNow> {
    let written = tokio::fs::metadata(STAMP.as_ref()?).await.ok()?.modified();
    let since = written.ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(BackupNow {
        at: moment(since.as_secs())?,
    })
}

/// `GET /manage/server`: up to 24 hours of the machine and what runs on it.
///
/// @route GET /manage/server
/// @scope public
/// @operation-id `manage_server`
/// @summary A gateway's machine over a day, for its administrator
/// @description What the machine, its database and its games used over the last
/// 1, 6 or 24 hours, in steps of 1, 5 or 15 minutes; how many requests failed;
/// which builds of the engine run; the disk, and the last backup where the
/// operator lets the gateway know of it. The measurements are in memory: they
/// begin with the process. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$ServerAsked`
/// @return 400: `$ErrorBody` "Another number of hours"
/// @insert `ManageRefusals`
async fn server(
    State(state): State<Shared>,
    Query(ServerAsked { hours }): Query<ServerAsked>,
) -> Result<Json<ManageServer>, Refusal> {
    let Some((_, step_secs)) = HOURS.into_iter().find(|(of, _)| *of == hours) else {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "the server is shown for 1, 6 or 24 hours",
        ));
    };
    let now = crate::auth::now_secs();
    let day = state.metrics.day(now, hours, step_secs);
    Ok(Json(ManageServer {
        at: iso(OffsetDateTime::now_utc()),
        started_at: moment(state.started_at).unwrap_or_default(),
        hours,
        step_secs,
        history: day.history,
        disk: day.disk.map(|(total, used)| DiskNow { total, used }),
        db_size: day.db_size,
        engines: engines(&state),
        errors: day.errors,
        backup: backup().await,
        card_table: crate::cardtable::console(&state).await,
        parts: crate::parts::rows(&state)
            .await
            .into_iter()
            .chain(crate::parts::update(&state).map(crate::parts::updates))
            .map(Into::into)
            .collect(),
        updates: crate::parts::update(&state).map(Into::into),
    }))
}
