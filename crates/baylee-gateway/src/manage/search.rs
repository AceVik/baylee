//! Public names and keys, grouped by the page which can open them.
use super::{cards, configuration, games, players::MAX_TEXT};
use crate::{
    Shared,
    admin::{Refusal, db_failed},
    err,
    lobby::LobbyState,
    settings::Switch,
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/search", get(search))
}

/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchAsked {
    q: String,
}

/// @openapi
#[derive(Serialize, Clone, Default)]
pub(super) struct SearchResults {
    hits: Vec<ManageHit>,
}
/// @openapi
#[derive(Serialize, Clone)]
struct ManageHit {
    /// @openapi enum: [player, running, finished, table, card, setting, switch, log, order]
    kind: String,
    /// @description The id, card index, variable name or log part which opens the hit.
    id: String,
    label: String,
}

impl SearchResults {
    fn add(&mut self, kind: &str, id: &str, label: &str) {
        if self.hits.iter().filter(|hit| hit.kind == kind).count() < 8 {
            self.hits.push(ManageHit {
                kind: kind.to_owned(),
                id: id.to_owned(),
                label: label.to_owned(),
            });
        }
    }

    fn live(&mut self, state: &Shared, q: &str) {
        let lobby = state.lobby.lock();
        for game in lobby.games.values() {
            let kind = match game.state {
                LobbyState::Playing => "running",
                LobbyState::Waiting => "table",
                LobbyState::Over => continue,
            };
            let name = if game.ranked.is_some() {
                "ranked"
            } else {
                &game.name
            };
            if game.id.contains(q)
                || name.to_lowercase().contains(q)
                || (game.ranked.is_none()
                    && game.seats.iter().any(|s| {
                        self.hits.iter().any(|hit| {
                            hit.kind == "player" && Some(&hit.id) == s.account_id.as_ref()
                        })
                    }))
            {
                self.add(
                    kind,
                    &game.id,
                    if name.is_empty() { &game.id } else { name },
                );
            }
        }
    }
}

async fn stored(state: &Shared, q: &str) -> Result<SearchResults, Refusal> {
    let _turn = state.manage.searches.turn().await?;
    let rows = baylee_db::manage::search::find(&state.db, q, games::unsettled(state))
        .await
        .map_err(|e| db_failed(&e))?;
    let mut found = SearchResults::default();
    for row in rows {
        let label = if let Some(tag) = row.tag {
            crate::handle::handle(&row.label, tag)
        } else {
            row.label
        };
        found.add(&row.kind, &row.id, &label);
    }
    let switches = Switch::ALL.map(Switch::variable);
    for name in configuration::names().filter(|name| name.to_lowercase().contains(q)) {
        let kind = if switches.contains(&name) {
            "switch"
        } else {
            "setting"
        };
        found.add(kind, name, name);
    }
    if q.chars().count() >= 2 {
        for card in cards::found(q).0.into_iter().take(8) {
            found.add("card", &card.index.get().to_string(), card.name);
        }
    }
    Ok(found)
}

/// @route GET /manage/search
/// @scope public
/// @operation-id `manage_search`
/// @summary Look up a public name or key across the gateway
/// @tag Administration
/// @security bearer
/// @query-params `$SearchAsked`
/// @return 400: `$ErrorBody` "A search needs 1 to 64 characters"
/// @insert `ManageRefusals`
async fn search(
    State(state): State<Shared>,
    Query(asked): Query<SearchAsked>,
) -> Result<Json<SearchResults>, Refusal> {
    let text = asked.q.trim();
    if text.is_empty() || asked.q.chars().count() > MAX_TEXT || text.chars().any(char::is_control) {
        return Err(err(StatusCode::BAD_REQUEST, "not a search"));
    }
    let q = text.to_lowercase();
    let mut found = state
        .manage
        .find
        .for_time(q.clone(), Duration::from_secs(60), stored(&state, &q))
        .await?;
    found.live(&state, &q);
    Ok(Json(found))
}
