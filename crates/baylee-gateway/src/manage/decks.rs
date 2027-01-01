//! Whole deck lists: `GET /manage/games/{id}/decks`, what was played in a game
//! that is over, and `GET /manage/players/{id}/decks`, what an account keeps
//! here. A running game's decks are the cards nobody has seen yet; they are told
//! where the hidden cards are, at the followed table.
//!
//! Both answer only where the operator let their administrators see hidden cards
//! (`BAYLEE_ADMIN_WATCH_EVERYTHING`): the terms that come with a gateway tell its
//! players that nobody there sees them, and stay true until the operator, whose
//! own terms then say otherwise, switches it on.
//!
//! An administrator who plays reads no deck of whoever they play with, as they
//! follow no game they sit in ([`meets`]).

use std::io::{BufRead as _, Read as _};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use axum::{Extension, Router};
use baylee_core::preset::{DeckEntry, GamePreset};
use baylee_db::manage::{decks as store, tallies};
use serde::{Deserialize, Serialize};

use super::orders::id_of;
use crate::admin::{Refusal, db_failed};
use crate::central::Administrator;
use crate::lobby::LobbyState;
use crate::routes::watch::unseen::seated;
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
    /// @description `true` when somebody who sat there sits at a table or in a draft with the caller now: then none are here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    seated: bool,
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

/// Whether the administrator `account` sits at a table that is not over, or in a
/// draft, with any of `others`: by the test that keeps them from following such a
/// game, a chair handed over and a pairing of the draft they are in included. A
/// table that still waits counts, for its decks are chosen. Nobody is an opponent
/// of their own.
///
/// A ranked chair is a pseudonym here and no account: Central gives nobody the
/// administration who plays a ranked match.
pub(super) fn meets(state: &Shared, account: &str, others: &[String]) -> bool {
    let mut others = others.iter().filter(|other| *other != account).peekable();
    if others.peek().is_none() {
        return false;
    }
    let others: Vec<&String> = others.collect();
    if others
        .iter()
        .any(|other| state.drafts.together(account, other))
    {
        return true;
    }
    let lobby = state.lobby.lock();
    lobby
        .games
        .values()
        .filter(|game| game.state != LobbyState::Over && seated(game, account))
        .any(|game| others.iter().any(|other| seated(game, other)))
}

/// `GET /manage/games/{id}/decks`: what was played in a finished game.
///
/// @route GET /manage/games/{id}/decks
/// @scope public
/// @operation-id `manage_game_decks`
/// @summary The decks of a finished game, for its gateway's administrator
/// @description The deck, sideboard and commanders of every chair, as the game's
/// record has them. A game that is still being played is refused: its decks are
/// hidden cards. None unless `BAYLEE_ADMIN_WATCH_EVERYTHING=on`, and none while the
/// caller sits at a table or in a draft with somebody who played it. A read is not
/// logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id"
/// @return 404: `$ErrorBody` "No such game, or its record is gone or not whole, holds no deck or is over 8 MiB"
/// @return 409: `$ErrorBody` "It is still being played"
/// @insert `ManageRefusals`
async fn of_game(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
) -> Result<Json<ManageGameDecks>, Refusal> {
    let none = || err(StatusCode::NOT_FOUND, "no deck of that game is on record");
    if id.len() > 64 {
        return Err(none());
    }
    if !state.manage.shows_everything() {
        return Ok(Json(ManageGameDecks {
            switched_off: true,
            seated: false,
            decks: Vec::new(),
        }));
    }
    let game = state.lobby.lock().games.get(&id).map(|game| game.state);
    if game == Some(LobbyState::Playing) {
        return Err(err(StatusCode::CONFLICT, "that game is still being played"));
    }
    let recorded = store::recorded(&state.db, &id)
        .await
        .map_err(|e| db_failed(&e))?
        .ok_or_else(none)?;
    let bytes = u64::try_from(recorded.bytes).unwrap_or(0);
    if bytes == 0 || bytes > crate::replays::MAX_RECORD_BYTES {
        return Err(none());
    }
    let sat: Vec<String> = recorded.sat.iter().map(uuid::Uuid::to_string).collect();
    if meets(&state, admin.live.account(), &sat) {
        return Ok(Json(ManageGameDecks {
            switched_off: false,
            seated: true,
            decks: Vec::new(),
        }));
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
        seated: false,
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
    /// @description `true` when this player sits at a table or in a draft with the caller now: then none are here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    seated: bool,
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
/// player reads it. None unless `BAYLEE_ADMIN_WATCH_EVERYTHING=on`, and none while
/// the caller sits at a table or in a draft with them. A read is not logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The account's id at this gateway"
/// @return 404: `$ErrorBody` "Not an account's id"
/// @insert `ManageRefusals`
async fn of_player(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
) -> Result<Json<ManagePlayerDecks>, Refusal> {
    let id = id_of(&id, "no such account")?;
    let withheld = |switched_off| {
        Ok(Json(ManagePlayerDecks {
            switched_off,
            seated: !switched_off,
            decks: Vec::new(),
        }))
    };
    if !state.manage.shows_everything() {
        return withheld(true);
    }
    if meets(&state, admin.live.account(), &[id.to_string()]) {
        return withheld(false);
    }
    let decks = store::of(&state.db, id).await.map_err(|e| db_failed(&e))?;
    Ok(Json(ManagePlayerDecks {
        switched_off: false,
        seated: false,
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
