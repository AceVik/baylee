//! Whole deck lists: `GET /manage/games/{id}/decks`, what was played in a game
//! that is over, and `GET /manage/players/{id}/decks`, what an account keeps
//! here. A running game's decks are the cards nobody has seen yet; they are told
//! where the hidden cards are, at the followed table.
//!
//! Both answer only where the operator let their administrators see hidden cards
//! (`BAYLEE_ADMIN_WATCH_EVERYTHING`): the terms that come with a gateway tell its
//! players that nobody there sees them, and stay true until the operator, whose
//! own terms then say otherwise, switches it on.

use std::io::{BufRead as _, Read as _};

use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use baylee_core::preset::{DeckEntry, GamePreset};
use baylee_db::manage::{decks as store, tallies};
use serde::{Deserialize, Serialize};

use super::orders::id_of;
use crate::admin::{Refusal, db_failed};
use crate::lobby::LobbyState;
use crate::{Shared, err};

/// How long a record's first line may be, unpacked.
const MAX_HEADER: u64 = 16 * 1024 * 1024;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/games/{id}/decks", get(of_game))
        .route("/manage/players/{id}/decks", get(of_player))
}

/// The cards of a deck, a line for each name: `4 Forest`.
/// @openapi
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct DeckLines {
    /// @description Its commanders.
    commanders: Vec<String>,
    /// @description The deck.
    cards: Vec<String>,
    /// @description Its sideboard.
    sideboard: Vec<String>,
}

/// `GET /manage/games/{id}/decks`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageGameDecks {
    /// @description `true` when the gateway's operator lets no administrator see cards: then none are here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    switched_off: bool,
    /// @description The deck of each chair, in seat order.
    decks: Vec<DeckLines>,
}

/// A record's first line, as far as the decks are in it.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum First {
    Header {
        preset: Box<GamePreset>,
    },
    #[serde(other)]
    Other,
}

/// The decks a packed record begins with; none for one that cannot be read.
fn decks(packed: &[u8]) -> Option<Vec<DeckLines>> {
    let unpacked = flate2::read::MultiGzDecoder::new(packed).take(MAX_HEADER);
    let mut line = Vec::new();
    std::io::BufReader::new(unpacked)
        .read_until(b'\n', &mut line)
        .ok()?;
    let First::Header { preset } = serde_json::from_slice(&line).ok()? else {
        return None;
    };
    let of = |spec: &baylee_core::preset::SeatSpec| DeckLines {
        commanders: lines(&spec.commanders),
        cards: lines(&spec.deck),
        sideboard: lines(&spec.sideboard),
    };
    Some(preset.seats.iter().map(of).collect())
}

/// The cards by name, each once with how many there are.
fn lines(cards: &[DeckEntry]) -> Vec<String> {
    let mut counts = std::collections::BTreeMap::<&str, u32>::new();
    for card in cards {
        let name = crate::blocks::pool_name(card.card.0).unwrap_or("?");
        *counts.entry(name).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(name, count)| format!("{count} {name}"))
        .collect()
}

/// `GET /manage/games/{id}/decks`: what was played in a finished game.
///
/// @route GET /manage/games/{id}/decks
/// @scope public
/// @operation-id `manage_game_decks`
/// @summary The decks of a finished game, for its gateway's administrator
/// @description The deck, sideboard and commanders of every chair, as the game's
/// record has them. A game that is still being played is refused: its decks are
/// hidden cards. None unless `BAYLEE_ADMIN_WATCH_EVERYTHING=on`. A read is not
/// logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id"
/// @return 404: `$ErrorBody` "No such game, or its record is gone, holds no deck or is over 8 MiB"
/// @return 409: `$ErrorBody` "It is still being played"
/// @insert `ManageRefusals`
async fn of_game(
    State(state): State<Shared>,
    Path(id): Path<String>,
) -> Result<Json<ManageGameDecks>, Refusal> {
    let none = || err(StatusCode::NOT_FOUND, "no deck of that game is on record");
    if id.len() > 64 {
        return Err(none());
    }
    if !state.manage.shows_everything() {
        return Ok(Json(ManageGameDecks {
            switched_off: true,
            decks: Vec::new(),
        }));
    }
    let game = state.lobby.lock().games.get(&id).map(|game| game.state);
    if game == Some(LobbyState::Playing) {
        return Err(err(StatusCode::CONFLICT, "that game is still being played"));
    }
    let bytes = tallies::record_size(&state.db, &id)
        .await
        .map_err(|e| db_failed(&e))?;
    if bytes == 0 || bytes > crate::replays::MAX_RECORD_BYTES {
        return Err(none());
    }
    let packed = tallies::record(&state.db, &id)
        .await
        .map_err(|e| db_failed(&e))?
        .concat();
    let decks = tokio::task::spawn_blocking(move || decks(&packed))
        .await
        .ok()
        .flatten()
        .ok_or_else(none)?;
    Ok(Json(ManageGameDecks {
        switched_off: false,
        decks,
    }))
}

/// `GET /manage/players/{id}/decks`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManagePlayerDecks {
    /// @description `true` when the gateway's operator lets no administrator see cards: then none are here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    switched_off: bool,
    /// @description At most 200, those saved last first.
    decks: Vec<KeptDeck>,
}

/// A deck an account keeps.
/// @openapi
#[derive(Serialize)]
pub(crate) struct KeptDeck {
    /// @description Its id.
    /// @openapi format: uuid
    id: String,
    /// @description What its player calls it.
    name: String,
    /// @description Its format, by Scryfall's key.
    format: String,
    /// @description When it was last saved.
    /// @openapi format: date-time
    updated_at: String,
    #[serde(flatten)]
    lines: DeckLines,
}

/// `GET /manage/players/{id}/decks`: the decks an account keeps here.
///
/// @route GET /manage/players/{id}/decks
/// @scope public
/// @operation-id `manage_player_decks`
/// @summary The decks of one account, for its gateway's administrator
/// @description The decks an account keeps at this gateway, with their cards. A
/// deck that lies encrypted at Baylee Central is not here and nobody but its
/// player reads it. None unless `BAYLEE_ADMIN_WATCH_EVERYTHING=on`. A read is not
/// logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The account's id at this gateway"
/// @return 404: `$ErrorBody` "Not an account's id"
/// @insert `ManageRefusals`
async fn of_player(
    State(state): State<Shared>,
    Path(id): Path<String>,
) -> Result<Json<ManagePlayerDecks>, Refusal> {
    let id = id_of(&id, "no such account")?;
    if !state.manage.shows_everything() {
        return Ok(Json(ManagePlayerDecks {
            switched_off: true,
            decks: Vec::new(),
        }));
    }
    let decks = store::of(&state.db, id).await.map_err(|e| db_failed(&e))?;
    Ok(Json(ManagePlayerDecks {
        switched_off: false,
        decks: decks
            .into_iter()
            .map(|deck| KeptDeck {
                id: deck.id.to_string(),
                name: deck.name,
                format: deck.format,
                updated_at: deck.updated_at,
                lines: DeckLines {
                    commanders: deck.commanders,
                    cards: deck.cards,
                    sideboard: deck.sideboard,
                },
            })
            .collect(),
    }))
}
