//! Machine resources: the fast samples are in memory. Daily means carry no ids.
use crate::{
    Shared,
    admin::{Refusal, db_failed},
    err,
    metrics::resources::ProcessSample,
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/machine/resources", get(resources))
}

/// @openapi
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ResourcesAsked {
    /// @description An engine's game for the last hour, otherwise the gateway.
    game: Option<String>,
    /// @description Daily means over the last 1 to 90 UTC days.
    days: Option<u8>,
}
/// @openapi
#[derive(Serialize)]
struct Resources {
    current: Vec<ProcessSample>,
    history: Vec<ProcessSample>,
    disk: Vec<DiskUse>,
    daily: Vec<DailyUse>,
}
/// @openapi
#[derive(Serialize)]
struct DiskUse {
    kind: String,
    bytes: u64,
    whole: bool,
}
/// @openapi
#[derive(Serialize, Clone)]
pub(super) struct DailyUse {
    at: i64,
    what: String,
    mean: f64,
}

/// @route GET /manage/machine/resources
/// @scope public
/// @operation-id `manage_resources`
/// @summary Process memory, file descriptors, storage and network traffic
/// @tag Administration
/// @security bearer
/// @query-params `$ResourcesAsked`
/// @return 400: `$ErrorBody` "Invalid game id or period"
/// @insert `ManageRefusals`
async fn resources(
    State(state): State<Shared>,
    Query(q): Query<ResourcesAsked>,
) -> Result<Json<Resources>, Refusal> {
    if q.game
        .as_ref()
        .is_some_and(|id| id.is_empty() || id.len() > 64 || id.chars().any(char::is_control))
        || q.days.is_some_and(|d| !(1..=90).contains(&d))
    {
        return Err(err(StatusCode::BAD_REQUEST, "invalid game id or period"));
    }
    let daily = if let Some(days) = q.days {
        let rows = state
            .manage
            .daily
            .or(days, async {
                let read = baylee_db::manage::players::searching(&state.db)
                    .await
                    .map_err(|e| db_failed(&e))?;
                let until = time::OffsetDateTime::now_utc().unix_timestamp() + 1;
                let from = (until / 86400 + 1 - i64::from(days)) * 86400;
                let rows = baylee_db::manage::machine::kept(&read, (from, until), 86400)
                    .await
                    .map_err(|e| db_failed(&e))?;
                read.commit().await.map_err(|e| db_failed(&e))?;
                Ok(rows
                    .into_iter()
                    .filter(|r| {
                        r.what.starts_with("gateway.")
                            || r.what.starts_with("engines.")
                            || matches!(
                                r.what.as_str(),
                                "net_in" | "net_out" | "disk_used" | "db_size"
                            )
                    })
                    .take(1800)
                    .map(|r| DailyUse {
                        at: r.at,
                        what: r.what,
                        mean: r.value,
                    })
                    .collect())
            })
            .await?;
        rows.as_ref().clone()
    } else {
        Vec::new()
    };
    let (current, history, db) = state.metrics.processes(q.game.as_deref());
    let mut disk: Vec<_> = state
        .metrics
        .machine()
        .sizes
        .into_iter()
        .map(|(p, s)| DiskUse {
            kind: p.word().to_owned(),
            bytes: s.bytes,
            whole: s.whole,
        })
        .collect();
    if let Some(bytes) = db {
        disk.push(DiskUse {
            kind: "database".into(),
            bytes,
            whole: true,
        });
    }
    Ok(Json(Resources {
        current,
        history,
        disk,
        daily,
    }))
}
