//! What a followed table wears: `GET /manage/games/{id}/looks` and
//! `POST /manage/games/{id}/look-art`. An administrator who follows a game sees
//! it as its players do, sleeves and playmats too (owner, 28.12.2026), and has
//! no seat token to ask for them with.
//!
//! It is what `GET /games/{id}/cosmetics` and `POST /games/{id}/event-art` tell a
//! seat, for the games that may be followed and nobody else's. The pictures of
//! a ranked match are Central's to show: its administrator asks there.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Json};
use axum::routing::{get, post};
use axum::{Extension, Router};

use super::vouched;
use crate::admin::Refusal;
use crate::central::Administrator;
use crate::cosmetics::SeatCosmetics;
use crate::lobby::LobbyGame;
use crate::routes::event_looks::{EventArt, accepts_framing, read_art};
use crate::routes::watch::unseen::barred;
use crate::{Shared, err};

/// The exchanges with Central that are left to the players' own pictures.
const LEFT_TO_PLAYERS: u32 = 1;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/games/{id}/looks", get(looks))
        .route("/manage/games/{id}/look-art", post(art))
}

/// Whether `admin` may see what the seats of `game` wear: as long as they may
/// follow it.
fn may_see(state: &Shared, admin: &Administrator, game: &LobbyGame) -> bool {
    state.manage.watching && vouched(admin) && barred(game, admin.live.account()).is_none()
}

/// `GET /manage/games/{id}/looks`: what the seats of a followed game wear.
///
/// @route GET /manage/games/{id}/looks
/// @scope public
/// @operation-id `manage_game_looks`
/// @summary What every seat of a followed table wears, for its gateway's administrator
/// @description The same as `GET /games/{id}/cosmetics` for a game the caller may
/// follow unseen. A read is not logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id"
/// @header-param baylee-mat-framing: String optional `pattern=^1$` "Send 1 once to receive available playmat composition with the equipped image metadata"
/// @return 200: `{ type: object, additionalProperties: { $ref: "#/components/schemas/SeatCosmetics" } }` "Visible table appearances by seat index"
/// @return 404: `$ErrorBody` "No such game, or none the caller may follow"
/// @insert `ManageRefusals`
async fn looks(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<BTreeMap<usize, SeatCosmetics>>, Refusal> {
    let lobby = state.lobby.lock();
    let game = lobby
        .games
        .get(&id)
        .filter(|game| may_see(&state, &admin, game))
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game to follow"))?;
    Ok(Json(crate::routes::dressed(
        game,
        true,
        accepts_framing(&headers),
    )))
}

/// `POST /manage/games/{id}/look-art`: a picture one of them wears.
///
/// @route POST /manage/games/{id}/look-art
/// @scope public
/// @operation-id `manage_game_look_art`
/// @summary Read an equipped event image of a followed table, for its gateway's administrator
/// @description The same as `POST /games/{id}/event-art` for a game the caller may
/// follow unseen. A read is not logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id"
/// @header-param baylee-mat-framing: String optional `pattern=^1$` "Send 1 once to receive available playmat composition with image pages and cache hits"
/// @body `$EventArt`
/// @return 200: `$EventArtReply` "The descriptors, chunk or validated cache entry"
/// @return 400: `$ErrorBody` "The selected format, metadata or cache parameters conflict"
/// @insert `ManageRefusals`
async fn art(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<EventArt>,
) -> Result<impl IntoResponse, Refusal> {
    read_art(&state, &id, &headers, &body, LEFT_TO_PLAYERS, |game| {
        may_see(&state, &admin, game)
    })
    .await
}
