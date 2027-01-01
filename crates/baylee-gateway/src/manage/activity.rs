//! An account's current sockets, play and ban history.
use super::players::{BanShown, Hands, ban_shown, ordering};
use crate::{
    Shared,
    admin::{Refusal, db_failed},
    err,
};
use axum::{
    Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::get,
};
use baylee_db::manage::{activity, players};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/players/{id}/activity", get(activity))
}

/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActivityAsked {
    /// @description Only bans before this one.
    before: Option<Uuid>,
}
/// @openapi
#[derive(Serialize)]
struct PlayerActivity {
    /// @description One opening time in Unix seconds per live connection.
    connections: Vec<u64>,
    groups: Vec<PlayGroup>,
    bans: Vec<BanShown>,
    next: Option<String>,
}
/// @openapi
#[derive(Serialize)]
struct PlayGroup {
    by: String,
    label: Option<String>,
    games: i64,
    wins: i64,
    lost: Option<i64>,
    timed: Option<i64>,
    answer_ns: Option<i64>,
}

/// @route GET /manage/players/{id}/activity
/// @scope public
/// @operation-id `manage_activity`
/// @summary A player's connections, finished play and bans
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The account's id at this gateway"
/// @query-params `$ActivityAsked`
/// @return 200: `$PlayerActivity` "The account's activity"
/// @return 404: `$ErrorBody` "No such account"
/// @insert `ManageRefusals`
async fn activity(
    State(state): State<Shared>,
    Path(id): Path<Uuid>,
    Query(asked): Query<ActivityAsked>,
) -> Result<Json<PlayerActivity>, Refusal> {
    let db = players::searching(&state.db)
        .await
        .map_err(|e| db_failed(&e))?;
    let page = players::bans(&db, id, asked.before)
        .await
        .map_err(|e| db_failed(&e))?;
    if !activity::exists(&db, id).await.map_err(|e| db_failed(&e))? {
        return Err(err(StatusCode::NOT_FOUND, "no such account"));
    }
    db.commit().await.map_err(|e| db_failed(&e))?;
    let hands = Hands::of(&state, ordering(page.iter().map(|(_, b)| b))).await?;
    let rows = state
        .manage
        .activity
        .or(id, async {
            activity::groups(&state.db, id, super::games::unsettled(&state))
                .await
                .map_err(|e| db_failed(&e))
        })
        .await?;
    Ok(Json(PlayerActivity {
        connections: state.presence.connections(&id.to_string()),
        groups: rows
            .iter()
            .map(|r| PlayGroup {
                by: r.by.clone(),
                label: if r.by == "commander" {
                    r.label
                        .as_ref()
                        .and_then(|n| crate::blocks::pool_name(n.parse().ok()?))
                        .map(str::to_owned)
                } else {
                    r.label.clone()
                },
                games: r.games,
                wins: r.wins,
                lost: r.lost,
                timed: r.timed,
                answer_ns: r.answer_ns,
            })
            .collect(),
        bans: page.iter().map(|(_, b)| ban_shown(b, &hands)).collect(),
        next: page
            .last()
            .filter(|_| page.len() == 20)
            .map(|(id, _)| id.to_string()),
    }))
}
