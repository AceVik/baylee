//! The gateway's own log and what went wrong, for its administrators
//! ([`crate::logring`], [`crate::faults`]). Both are read here and nowhere is a
//! file: a line is what those two let through.

use std::collections::BTreeMap;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use baylee_db::manage::{faults, log};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;
use crate::faults::Fault;
use crate::logring::{self, ERROR, INFO, Sought, WARN};
use crate::{Shared, err};

/// How many lines a page of the log has.
const A_PAGE: usize = 100;
/// How long a search may be, in characters.
const MAX_FIND: usize = 100;
/// How many kinds of error are listed.
const MAX_KINDS: u32 = 100;
/// The periods of the errors, in days, and their steps, in seconds.
const DAYS: [(u16, u32); 3] = [(1, 3_600), (7, 21_600), (30, 86_400)];

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/log", get(lines))
        .route("/manage/errors", get(errors))
}

/// Which lines `GET /manage/log` shows.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LogAsked {
    /// @description The least grave there is to be; every line where it is left
    /// out.
    /// @openapi enum: [error, warn, info]
    level: Option<String>,
    /// @description Words that stand in the line or in the name of its part, as
    /// they are and in either case; at most 100 characters.
    find: Option<String>,
    /// @description Only lines older than this: `next` of the page before.
    before: Option<i64>,
}

/// `GET /manage/log`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageLog {
    /// @description The lines, the newest first, 100 at most.
    lines: Vec<LogLine>,
    /// @description What to ask for as `before` to go on, `null` at the end.
    next: Option<i64>,
    /// @description Since when every line of this level is there, one that came
    /// too often counted. What is older are warnings and errors, kept for 7 days.
    /// @openapi format: date-time
    whole_since: Option<String>,
}

/// A line of the gateway's log.
/// @openapi
#[derive(Serialize)]
pub(crate) struct LogLine {
    /// @description When it was written.
    /// @openapi format: date-time
    at: String,
    /// @description How grave it is.
    /// @openapi enum: [error, warn, info]
    level: &'static str,
    /// @description Which part of the program said it, `baylee_gateway::keep`.
    part: String,
    /// @description What it says, with what looks like an address or a key
    /// blotted out.
    said: String,
}

const fn word(level: u8) -> &'static str {
    match level {
        0 | ERROR => "error",
        WARN => "warn",
        _ => "info",
    }
}

/// `GET /manage/log`: a page of the gateway's own log.
///
/// @route GET /manage/log
/// @scope public
/// @operation-id `manage_log`
/// @summary A page of a gateway's own log, for its administrator
/// @description The newest lines of the gateway's log first: the last 20,000 of
/// `info` and above from memory, and behind them the warnings and errors of 7
/// days. A line names no account, no address and nothing that opens a door, and
/// the lines about administrators' orders are not among them. A read is not
/// logged.
/// @tag Administration
/// @security bearer
/// @query-params `$LogAsked`
/// @return 400: `$ErrorBody` "Another level, or a search over 100 characters"
/// @insert `ManageRefusals`
async fn lines(
    State(state): State<Shared>,
    Query(asked): Query<LogAsked>,
) -> Result<Json<ManageLog>, Refusal> {
    let refused = |why| Err(err(StatusCode::BAD_REQUEST, why));
    let level = match asked.level.as_deref() {
        None | Some("info") => INFO,
        Some("warn") => WARN,
        Some("error") => ERROR,
        Some(_) => return refused("a level is error, warn or info"),
    };
    let find = asked.find.map(|find| find.trim().to_lowercase());
    let find = find.filter(|find| !find.is_empty());
    if find.as_ref().is_some_and(|f| f.chars().count() > MAX_FIND) {
        return refused("a search has at most 100 characters");
    }
    let sought = Sought {
        level,
        find,
        before: asked.before,
    };
    // One more than is shown says whether there is another page.
    let (mut lines, whole) = logring::page(&sought, A_PAGE + 1);
    let in_memory = lines.len() > A_PAGE
        && lines
            .last()
            .zip(whole)
            .is_some_and(|(line, whole)| line.at >= whole);
    if !in_memory {
        let before = sought.before.and_then(logring::moment);
        let before = before.unwrap_or_else(|| OffsetDateTime::now_utc() + time::Duration::DAY);
        let most = u32::try_from(A_PAGE + 1).unwrap_or(u32::MAX);
        let asked = (level.into(), sought.find.as_deref());
        let kept = log::page(&state.db, before, asked, most)
            .await
            .map_err(|e| db_failed(&e))?;
        lines = both(lines, kept, A_PAGE + 1);
    }
    let more = lines.len() > A_PAGE;
    lines.truncate(A_PAGE);
    Ok(Json(ManageLog {
        next: lines.last().filter(|_| more).map(|line| line.at),
        lines: lines
            .iter()
            .filter_map(|line| {
                Some(LogLine {
                    at: iso(logring::moment(line.at)?),
                    level: word(line.level),
                    part: line.part.to_string(),
                    said: line.said.to_string(),
                })
            })
            .collect(),
        whole_since: whole.and_then(logring::moment).map(iso),
    }))
}

/// The newest `most` of the lines in memory and of those in the store, each
/// once: the store has the ring's own lines too.
fn both(lines: Vec<logring::Line>, kept: Vec<log::Line>, most: usize) -> Vec<logring::Line> {
    let kept = kept.into_iter().map(|line| logring::Line {
        at: i64::try_from(line.at.unix_timestamp_nanos() / 1_000).unwrap_or(0),
        level: u8::try_from(line.level).unwrap_or(ERROR),
        part: line.part.into(),
        said: line.said.into(),
    });
    let all: BTreeMap<i64, logring::Line> = kept.chain(lines).map(|line| (line.at, line)).collect();
    all.into_values().rev().take(most).collect()
}

/// Over how long `GET /manage/errors` counts.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErrorsAsked {
    /// @description How many days back.
    /// @openapi enum: [1, 7, 30]
    days: u16,
}

/// `GET /manage/errors`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageErrors {
    /// @description How many days back this goes.
    days: u16,
    /// @description When the first step began, a whole hour.
    /// @openapi format: date-time
    from: String,
    /// @description How long a step is, in seconds.
    step_secs: u32,
    /// @description How many steps there are.
    steps: usize,
    /// @description What went wrong, by its kind, the most frequent first, 100
    /// at most.
    kinds: Vec<FaultNow>,
}

/// A kind of error, and how often it came.
/// @openapi
#[derive(Serialize)]
pub(crate) struct FaultNow {
    #[serde(flatten)]
    fault: Fault,
    /// @description How often.
    times: i64,
    /// @description When it came for the first time in 90 days.
    /// @openapi format: date-time
    first_at: String,
    /// @description When it came last.
    /// @openapi format: date-time
    last_at: String,
    /// @description The builds it came in.
    builds: Vec<String>,
    /// @description How often in each step.
    line: Vec<i64>,
}

/// `GET /manage/errors`: what went wrong here, by its kind.
///
/// @route GET /manage/errors
/// @scope public
/// @operation-id `manage_errors`
/// @summary What went wrong at a gateway, by its kind, for its administrator
/// @description The requests this gateway answered with an error of its own and
/// the warnings and errors of its log, added up by their kind: a route, a status
/// and the fixed text of the refusal, or the part of the program and the fixed
/// words of the line. Nothing a request held is in one. The sums are kept for 90
/// days, so a restart forgets none. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$ErrorsAsked`
/// @return 400: `$ErrorBody` "Another number of days"
/// @insert `ManageRefusals`
async fn errors(
    State(state): State<Shared>,
    Query(ErrorsAsked { days }): Query<ErrorsAsked>,
) -> Result<Json<ManageErrors>, Refusal> {
    let Some((_, step_secs)) = DAYS.into_iter().find(|(of, _)| *of == days) else {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "errors are shown for 1, 7 or 30 days",
        ));
    };
    let step = i64::from(step_secs);
    let steps = i64::from(days) * 86_400 / step;
    let first = OffsetDateTime::now_utc().unix_timestamp() / step - steps + 1;
    let from =
        OffsetDateTime::from_unix_timestamp(first * step).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let failed = |e: sea_orm::DbErr| db_failed(&e);
    let kinds = faults::since(&state.db, from, MAX_KINDS)
        .await
        .map_err(failed)?;
    let names = kinds.iter().map(|kind| kind.what.clone()).collect();
    let came = faults::steps(&state.db, names, from, step)
        .await
        .map_err(failed)?;
    let kinds = kinds
        .into_iter()
        .map(|kind| {
            let mut line = vec![0; usize::try_from(steps).unwrap_or(0)];
            for one in came.iter().filter(|one| one.what == kind.what) {
                let place = usize::try_from(one.at / step - first).ok();
                if let Some(of) = place.and_then(|place| line.get_mut(place)) {
                    *of = one.times;
                }
            }
            FaultNow {
                fault: Fault::read(&kind.what),
                times: kind.times,
                first_at: iso(kind.first_at),
                last_at: iso(kind.last_at),
                builds: kind.builds,
                line,
            }
        })
        .collect::<Vec<_>>();
    Ok(Json(ManageErrors {
        days,
        from: iso(from),
        step_secs,
        steps: usize::try_from(steps).unwrap_or(0),
        kinds,
    }))
}
