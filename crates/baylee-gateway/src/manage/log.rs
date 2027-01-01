//! The gateway's own log and what went wrong, for its administrators
//! ([`crate::logring`], [`crate::faults`]). Both are read here and nowhere is a
//! file: a line is what those two let through.

use std::collections::BTreeMap;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use axum::{
    body::Bytes,
    http::header,
    response::{IntoResponse, Response},
};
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
        .route("/manage/log/download", get(download))
        .route("/manage/errors", get(errors))
}

/// Which lines `GET /manage/log` shows.
/// @openapi
#[derive(Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LogAsked {
    /// @description Exact program part, up to 128 bytes.
    part: Option<String>,
    /// @description Forward from this cursor, exclusive.
    after: Option<i64>,
    /// @description Inclusive lower bound in Unix seconds.
    from: Option<i64>,
    /// @description Exclusive upper bound in Unix seconds.
    until: Option<i64>,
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
    cursor: Option<i64>,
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
    cursor: i64,
    message: String,
    values: BTreeMap<String, String>,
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
    read(&state, asked, A_PAGE).await.map(Json)
}

/// @route GET /manage/log/download
/// @scope public
/// @operation-id `manage_log_download`
/// @summary At most 5000 filtered log lines as a JSON Lines file
/// @tag Administration
/// @security bearer
/// @query-params `$LogAsked`
/// @return 200: `{type: string, format: binary}` "Redacted JSON lines"
/// @return 400: `$ErrorBody` "Invalid filters"
/// @insert `ManageRefusals`
async fn download(
    State(state): State<Shared>,
    Query(asked): Query<LogAsked>,
) -> Result<Response, Refusal> {
    let make = async {
        let rows = read(&state, asked.clone(), 5000).await?;
        let mut bytes = Vec::new();
        for line in rows.lines {
            serde_json::to_writer(&mut bytes, &line)
                .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "cannot write log"))?;
            bytes.push(b'\n');
        }
        Ok::<_, Refusal>(Bytes::from(bytes))
    };
    let bytes = state
        .manage
        .download
        .for_time(asked.clone(), std::time::Duration::from_secs(60), make)
        .await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/x-ndjson"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=log.jsonl",
            ),
        ],
        bytes,
    )
        .into_response())
}

async fn read(state: &Shared, asked: LogAsked, limit: usize) -> Result<ManageLog, Refusal> {
    let refused = |why| Err(err(StatusCode::BAD_REQUEST, why));
    if [asked.before, asked.after]
        .into_iter()
        .flatten()
        .any(|n| !(0..=253_402_300_799_999_999).contains(&n))
        || [asked.from, asked.until]
            .into_iter()
            .flatten()
            .any(|n| !(0..=253_402_300_799).contains(&n))
        || asked
            .part
            .as_ref()
            .is_some_and(|s| s.is_empty() || s.len() > 128)
        || asked.before.is_some() && asked.after.is_some()
        || asked.from.zip(asked.until).is_some_and(|(a, b)| a >= b)
    {
        return refused("invalid log window");
    }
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
        before: asked
            .before
            .into_iter()
            .chain(asked.until.map(|t| t * 1_000_000))
            .min(),
        after: asked
            .after
            .into_iter()
            .chain(asked.from.map(|t| t * 1_000_000 - 1))
            .max(),
        part: asked.part,
        forward: asked.after.is_some(),
    };
    // One more than is shown says whether there is another page.
    let (mut lines, whole) = logring::page(&sought, limit + 1);
    let in_memory = !sought.forward
        && lines.len() > limit
        && lines
            .last()
            .zip(whole)
            .is_some_and(|(line, whole)| line.at >= whole);
    if !in_memory {
        let before = sought.before.and_then(logring::moment);
        let before = before.unwrap_or_else(|| OffsetDateTime::now_utc() + time::Duration::DAY);
        let most = u32::try_from(limit + 1).unwrap_or(5001);
        let asked = (level.into(), sought.find.as_deref());
        let tx = baylee_db::manage::players::searching(&state.db)
            .await
            .map_err(|e| db_failed(&e))?;
        let kept = log::filtered(
            &tx,
            before,
            asked,
            most,
            sought.after.and_then(logring::moment),
            sought.part.as_deref(),
            sought.forward,
        )
        .await
        .map_err(|e| db_failed(&e))?;
        tx.commit().await.map_err(|e| db_failed(&e))?;
        lines = both(lines, kept, limit + 1, sought.forward);
    }
    let more = lines.len() > limit;
    lines.truncate(limit);
    Ok(ManageLog {
        cursor: lines.iter().map(|line| line.at).max().or(asked.after),
        next: lines.last().filter(|_| more).map(|line| line.at),
        lines: lines
            .iter()
            .filter_map(|line| {
                let (message, values) = logring::fields(&line.said);
                Some(LogLine {
                    cursor: line.at,
                    message,
                    values,
                    at: iso(logring::moment(line.at)?),
                    level: word(line.level),
                    part: line.part.to_string(),
                    said: line.said.to_string(),
                })
            })
            .collect(),
        whole_since: whole.and_then(logring::moment).map(iso),
    })
}

/// The newest `most` of the lines in memory and of those in the store, each
/// once: the store has the ring's own lines too.
fn both(
    lines: Vec<logring::Line>,
    kept: Vec<log::Line>,
    most: usize,
    forward: bool,
) -> Vec<logring::Line> {
    let kept = kept.into_iter().map(|line| logring::Line {
        at: i64::try_from(line.at.unix_timestamp_nanos() / 1_000).unwrap_or(0),
        level: u8::try_from(line.level).unwrap_or(ERROR),
        part: line.part.into(),
        said: line.said.into(),
    });
    let all: BTreeMap<i64, logring::Line> = kept.chain(lines).map(|line| (line.at, line)).collect();
    if forward {
        all.into_values().take(most).collect()
    } else {
        all.into_values().rev().take(most).collect()
    }
}

/// Over how long `GET /manage/errors` counts.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErrorsAsked {
    #[serde(default)]
    hourly: bool,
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
    Query(ErrorsAsked { days, hourly }): Query<ErrorsAsked>,
) -> Result<Response, Refusal> {
    let Some((_, step_secs)) = DAYS.into_iter().find(|(of, _)| *of == days) else {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "errors are shown for 1, 7 or 30 days",
        ));
    };
    if hourly {
        let result = state
            .manage
            .hourly
            .or(days, counted(&state, days, 3600))
            .await?;
        return Ok(Json(result.as_ref()).into_response());
    }
    Ok(Json(counted(&state, days, step_secs).await?).into_response())
}

async fn counted(state: &Shared, days: u16, step_secs: u32) -> Result<ManageErrors, Refusal> {
    let step = i64::from(step_secs);
    let steps = i64::from(days) * 86_400 / step;
    let first = OffsetDateTime::now_utc().unix_timestamp() / step - steps + 1;
    let from =
        OffsetDateTime::from_unix_timestamp(first * step).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let failed = |e: sea_orm::DbErr| db_failed(&e);
    let tx = baylee_db::manage::players::searching(&state.db)
        .await
        .map_err(failed)?;
    let kinds = faults::since(&tx, from, MAX_KINDS).await.map_err(failed)?;
    let names = kinds.iter().map(|kind| kind.what.clone()).collect();
    let came = faults::steps(&tx, names, from, step)
        .await
        .map_err(failed)?;
    tx.commit().await.map_err(failed)?;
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
    Ok(ManageErrors {
        days,
        from: iso(from),
        step_secs,
        steps: usize::try_from(steps).unwrap_or(0),
        kinds,
    })
}
