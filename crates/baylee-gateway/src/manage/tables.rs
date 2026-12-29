//! How the tables stand: `GET /manage/tables`, and `POST
//! /manage/games/{id}/remove`, which takes a person out of a waiting room. What
//! a table is and who sits there is in `GET /manage/live`.

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{get, post};
use central_crypto::jwt::OrderClaim;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use zeroize::Zeroizing;

use super::notices::silent;
use super::orders::{by, carried, id_of, read};
use super::{MOST, newest, secret};
use crate::admin::Refusal;
use crate::blocks::iso;
use crate::central::Administrator;
use crate::lobby::{LobbyGame, LobbyState, SeatKind};
use crate::moderation::waiting_room;
use crate::{Shared, auth, err};

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/tables", get(tables))
        .route("/manage/games/{id}/remove", post(remove))
}

/// `GET /manage/tables`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageTables {
    /// @description This gateway's clock when it answered.
    /// @openapi format: date-time
    at: String,
    /// @description The waiting rooms and running games, at most 500, the newest
    /// first. A draft that waits is not among them.
    tables: Vec<TableNow>,
}

/// How a table stands.
/// @openapi
#[derive(Serialize)]
pub(crate) struct TableNow {
    /// @description The game's id, as `GET /manage/live` lists it.
    id: String,
    /// @description The turn it is in; `null` while its engine does not tell
    /// this gateway.
    turn: Option<u32>,
    /// @description Each seat's life, in seat order; `null` while its engine
    /// does not tell this gateway.
    life: Option<Vec<i32>>,
    /// @description The seats with a socket the game waits for an answer of, and
    /// since when. None while the house AI thinks.
    asked: Vec<AskedNow>,
    /// @description The people of a running game without a socket, who may still
    /// come back.
    away: Vec<AwayNow>,
    /// @description Whether a line can be said to it (`POST
    /// /manage/games/{id}/say`): not to a ranked table, nor to one of the
    /// caller's own.
    say: bool,
    /// @description Whether a person can be taken out of it (`POST
    /// /manage/games/{id}/remove`): a waiting room of the lobby.
    remove: bool,
}

/// A seat the game waits for.
/// @openapi
#[derive(Serialize)]
pub(crate) struct AskedNow {
    /// @description Which, from 0.
    seat: usize,
    /// @description Since when.
    /// @openapi format: date-time
    since: String,
}

/// A seat whose player is away.
/// @openapi
#[derive(Serialize)]
pub(crate) struct AwayNow {
    /// @description Which, from 0.
    seat: usize,
    /// @description Since when.
    /// @openapi format: date-time
    since: String,
    /// @description When the house plays on for them, which may have passed;
    /// `null` where the table waits for them as long as it takes.
    /// @openapi format: date-time
    until: Option<String>,
}

fn moment(secs: u64) -> Option<String> {
    let secs = i64::try_from(secs).ok()?;
    OffsetDateTime::from_unix_timestamp(secs).ok().map(iso)
}

/// Who of `game` is away: a person's chair that still plays and has no socket.
fn away(game: &LobbyGame) -> Vec<AwayNow> {
    if game.state != LobbyState::Playing {
        return Vec::new();
    }
    let began = game.started_at.unwrap_or(game.created_at);
    // A Tower run stays paused for its player.
    let waits = (!game.is_tower()).then_some(u64::from(game.house_rules.reconnect_window_secs));
    game.seats
        .iter()
        .filter(|seat| {
            seat.kind == SeatKind::Human && seat.account_id.is_some() && !seat.participation_ended
        })
        .filter_map(|seat| {
            let since = seat.away_since(began)?;
            Some(AwayNow {
                seat: seat.seat,
                since: moment(since)?,
                until: waits.and_then(|window| moment(since.saturating_add(window))),
            })
        })
        .collect()
}

/// How `game` stands, for the administrator `account`.
fn now_at(game: &LobbyGame, account: &str, now: u64) -> TableNow {
    let playing = game.state == LobbyState::Playing;
    let asked = if playing {
        game.traffic.asked()
    } else {
        Vec::new()
    };
    TableNow {
        id: game.id.clone(),
        turn: None,
        life: None,
        asked: asked
            .into_iter()
            .filter_map(|(seat, waited)| {
                Some(AskedNow {
                    seat,
                    since: moment(now.saturating_sub(waited.as_secs()))?,
                })
            })
            .collect(),
        away: away(game),
        say: silent(game, account).is_none(),
        remove: waiting_room(game),
    }
}

/// `GET /manage/tables`: how every table stands now.
///
/// @route GET /manage/tables
/// @scope public
/// @operation-id `manage_tables`
/// @summary How the tables of a gateway stand, for its administrator
/// @description For each table of `GET /manage/live`: whose answer the game
/// waits for and since when, who is away and when the house plays on for them,
/// and whether a line can be said to it or a person taken out. No card, no hand
/// and no action. A read is not logged.
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn tables(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
) -> Json<ManageTables> {
    let now = auth::now_secs();
    let mut tables: Vec<TableNow> = {
        let lobby = state.lobby.lock();
        lobby
            .games
            .values()
            .filter(|game| game.state != LobbyState::Over)
            .map(|game| now_at(game, admin.live.account(), now))
            .collect()
    };
    newest(&mut tables, MOST.tables, |table| &table.id);
    Json(ManageTables {
        at: iso(OffsetDateTime::now_utc()),
        tables,
    })
}

/// What `POST /manage/games/{id}/remove` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Remove {
    /// @description A token Baylee Central signed for taking exactly this person
    /// out of exactly this room from this session within the last 30 seconds,
    /// not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
    /// @description The person's account at this gateway.
    /// @openapi format: uuid
    account: String,
}

/// `POST /manage/games/{id}/remove {"token","account"}`: takes a person out of a
/// waiting room.
///
/// @route POST /manage/games/{id}/remove
/// @scope public
/// @operation-id `manage_remove`
/// @summary Take a person out of a waiting room, as its gateway's administrator
/// @description The person's chair goes as if they had stood up, and their own
/// listing says so (`removed`). Its host can be taken out as well: the room
/// passes to who has been there longest, and is closed when nobody is left. They
/// may sit down again; who should not is banned. Only at a waiting room of the
/// lobby. Asked for with a token Central signed at that moment for this person
/// and this room. Logged with the administrator's account at Central.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The room's game id"
/// @body `$Remove`
/// @return 204: "They sit there no more"
/// @return 400: `$ErrorBody` "Not an order (an unknown field included)"
/// @return 404: `$ErrorBody` "No such table, or they do not sit there"
/// @return 409: `$ErrorBody` "It is no waiting room of the lobby, or `BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn remove(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(game_id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    const AWAY: &str = "they do not sit at this table";
    let order: Remove = read(&body, "send {\"token\": \"…\", \"account\": \"…\"}")?;
    let game = id_of(&game_id, "no such table")?.into_bytes();
    let person = id_of(&order.account, AWAY)?;
    let account = person.into_bytes();
    let claim = OrderClaim::Remove { game, account };
    let work = async {
        let person = person.to_string();
        {
            let mut lobby = state.lobby.lock();
            let game = lobby
                .games
                .get_mut(&game_id)
                .filter(|game| game.state != LobbyState::Over)
                .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such table"))?;
            if !waiting_room(game) {
                return Err(err(
                    StatusCode::CONFLICT,
                    "people are taken out of a waiting room only",
                ));
            }
            if !game.dismiss(&person, auth::now_secs()) {
                return Err(err(StatusCode::NOT_FOUND, AWAY));
            }
        }
        by(&admin).did("table.remove", &game_id);
        // As after their own `leave`.
        state.social.close_invites_of(&game_id, &person);
        crate::chair::revoke(&state, &game_id, &person);
        crate::seathost::stop_unseated(&state);
        state.lobby_moved();
        tokio::spawn(crate::lobby::warnings::catch_up(state.clone()));
        Ok(StatusCode::NO_CONTENT)
    };
    carried(&state, &admin, &order.token, &claim, work).await
}
