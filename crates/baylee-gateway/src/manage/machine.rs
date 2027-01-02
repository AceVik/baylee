//! The machine and what runs on it, for the page's longer view: `GET
//! /manage/server`, up to 90 days of it. The last hour in five-second steps is
//! `GET /manage/metrics`, the machine right now `GET /manage/machine`
//! (`health`), and the database with its backup `GET /manage/database`
//! (`database`, `backup`).

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::minute::Minute;
use super::updates::{ManagePart, ManageUpdates};
use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;
use crate::metrics::{DayHistory, ErrorCounts, Quarters};
use crate::{Shared, err};
use backup::BackupNow;
use baylee_db::manage::machine as store;

pub(crate) mod backup;
pub(super) mod database;
mod health;
pub(crate) mod orders;

/// How long the history may be, and how long a step of it then is, in seconds.
const HOURS: [(u16, u32); 5] = [
    (1, 60),
    (6, 300),
    (24, 900),
    (7 * 24, 3600),
    (90 * 24, 6 * 3600),
];
/// Up to so many hours are in memory, by the minute.
const IN_MEMORY: u16 = 24;
const DAY: u64 = 86_400;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/server", get(server))
        .merge(health::routes())
        .merge(database::routes())
}

/// How much `GET /manage/server` shows.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServerAsked {
    /// @description How many hours back.
    /// @openapi enum: [1, 6, 24, 168, 2160]
    hours: u16,
}

/// `GET /manage/server`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageServer {
    /// @description This gateway's clock when it answered.
    /// @openapi format: date-time
    at: String,
    /// @description Since when this process runs. What was measured before it is
    /// kept by the quarter of an hour.
    /// @openapi format: date-time
    started_at: String,
    /// @description The hours asked for.
    hours: u16,
    /// @description Seconds between two points of `history`: 60, 300, 900, 3600
    /// or 21600.
    step_secs: u32,
    /// @description The measurements.
    history: DayHistory,
    /// @description The same hours of days before, for the same steps: the day
    /// before and the week before for a day and less, the week before for a week,
    /// nothing for 90 days.
    before: Vec<HistoryBefore>,
    /// @description The first measurement that is kept, at most 90 days ago;
    /// `null` before there is one.
    /// @openapi format: date-time
    kept_since: Option<String>,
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
    /// @description The calls passed on here between two accounts of Baylee
    /// Central who do not reach each other, as sums; `null` where none are.
    calls: Option<CallsNow>,
    /// @description The card table decks are checked against, `null` where it
    /// cannot be read.
    card_table: Option<crate::cardtable::ConsoleCardTable>,
    /// @description The parts of this gateway, each with where it comes from
    /// and, where something is missing, the remedy.
    parts: Vec<ManagePart>,
    /// @description How updates stand; `null` where the operator starts the
    /// parts and installs the programs.
    updates: Option<ManageUpdates>,
    /// @description What can be ordered here of whoever starts this gateway's
    /// programs, and what a restart would come upon.
    hands: orders::ManageHands,
}

/// The calls passed on, for all together.
/// @openapi
#[derive(Serialize)]
pub(crate) struct CallsNow {
    /// @description Those now.
    now: usize,
    /// @description The most there may be at once.
    most: usize,
    /// @description The bytes passed on since the gateway started.
    bytes: u64,
}

/// The sums of the calls, while this gateway passes any on.
fn calls(state: &Shared) -> Option<CallsNow> {
    let sums = state.calls.sums();
    (sums.allowed > 0).then_some(CallsNow {
        now: sums.rooms,
        most: sums.allowed,
        bytes: sums.bytes,
    })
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

/// The measurements of another time, drawn where the asked ones are.
/// @openapi
#[derive(Serialize)]
pub(crate) struct HistoryBefore {
    /// @description How many days earlier: 1 or 7.
    days: u8,
    /// @description The measurements, each under the `at` of the step it is
    /// compared with.
    history: DayHistory,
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

/// The last that was read of what the store keeps for 90 days.
#[derive(Default)]
pub(crate) struct Held {
    /// By how many seconds, in which step, and how much earlier.
    kept: Minute<(u64, u64, u64), Quarters>,
    since: Minute<(), Option<OffsetDateTime>>,
}

/// What the store kept of the `secs` up to `now`, `ago` seconds earlier, in the
/// steps it keeps or longer ones.
async fn kept(
    state: &Shared,
    (now, secs, step): (u64, u64, u64),
    ago: u64,
) -> Result<Arc<Quarters>, Refusal> {
    let quarter = store::QUARTER.unsigned_abs();
    let step = step.max(quarter);
    let until = now.saturating_sub(ago);
    let from = until.saturating_sub(secs + step) / step * step;
    let whole = |at: u64| i64::try_from(at).unwrap_or(i64::MAX);
    let read = async {
        let rows = store::kept(&state.db, (whole(from), whole(until + 1)), whole(step)).await;
        let rows = rows.map_err(|e| db_failed(&e))?;
        Ok(Quarters { rows, step })
    };
    state.manage.machine.kept.or((secs, step, ago), read).await
}

/// `GET /manage/server`: up to 90 days of the machine and what runs on it.
///
/// @route GET /manage/server
/// @scope public
/// @operation-id `manage_server`
/// @summary A gateway's machine over up to 90 days, for its administrator
/// @description What the machine, its database and its games used over the last
/// 1, 6 or 24 hours, in steps of 1, 5 or 15 minutes, or the last 7 or 90 days, in
/// steps of 1 or 6 hours, with the same hours of the day and the week before; how
/// many requests failed; which builds of the engine run; the disk, and the last
/// backup where the operator lets the gateway know of it. The last day is in
/// memory by the minute; every quarter of an hour is kept for 90 days, and what
/// is kept is read once a minute at most. A read is not logged.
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
            "the server is shown for 1, 6, 24, 168 or 2160 hours",
        ));
    };
    let now = crate::auth::now_secs();
    let day = state.metrics.day(now, hours.min(IN_MEMORY), step_secs);
    let span = (now, u64::from(hours) * 3600, u64::from(step_secs));
    let own = if hours <= IN_MEMORY {
        day.history
    } else {
        DayHistory::default()
    };
    let history = own.filled(span, &*kept(&state, span, 0).await?);
    let earlier: &[u8] = match hours {
        0..=IN_MEMORY => &[1, 7],
        168 => &[7],
        _ => &[],
    };
    let mut before = Vec::with_capacity(earlier.len());
    for &days in earlier {
        let ago = u64::from(days) * DAY;
        before.push(HistoryBefore {
            days,
            history: DayHistory::of_kept(&history.at, &*kept(&state, span, ago).await?, ago),
        });
    }
    let since = async {
        let since = store::kept_since(&state.db).await;
        since.map_err(|e| db_failed(&e))
    };
    let kept_since = *state.manage.machine.since.or((), since).await?;
    let mut backups = backup::known().await;
    Ok(Json(ManageServer {
        at: iso(OffsetDateTime::now_utc()),
        started_at: moment(state.started_at).unwrap_or_default(),
        hours,
        step_secs,
        history,
        before,
        kept_since: kept_since.map(iso),
        disk: day.disk.map(|(total, used)| DiskNow { total, used }),
        db_size: day.db_size,
        engines: engines(&state),
        errors: day.errors,
        backup: backups.last.take(),
        calls: calls(&state),
        card_table: crate::cardtable::console(&state).await,
        parts: crate::parts::rows(&state)
            .await
            .into_iter()
            .chain(crate::parts::update(&state).map(crate::parts::updates))
            .map(Into::into)
            .collect(),
        updates: crate::parts::update(&state).map(Into::into),
        hands: orders::hands(&state, backups),
    }))
}
