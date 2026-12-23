//! The decks an AI's chair draws one of at the start: what the host names,
//! and what the table may read of it (`docs/protocol.md` §"Several decks for
//! an AI's chair"). The draw itself is `try_start`'s (`lobby/pool.rs`).
//!
//! Its own two routes rather than a field of `POST …/seats/{seat}` and one of
//! the listing: a gateway without them answers `404` with no body, which is
//! how a client learns that it has to send one deck.

use super::submitted_deck::{SubmittedDeck, chosen};
use super::{LobbyListing, hydrate_rules, loaded_deck, room_list};
use crate::lobby::{LobbyState, pool};
use crate::{
    Deck, Deserialize, ErrorBody, HeaderMap, Json, Path, Serialize, Shared, State, StatusCode,
    authed, db_down, err, listing, store,
};
use std::collections::BTreeSet;

/// The largest body [`set`] reads: a full set of large decks lent by a
/// private library.
pub(crate) const MAX_BODY: usize = 1024 * 1024;

/// The most deck text the chairs of one room may hold together, in bytes.
/// They are kept in memory while the room stands and in its row while the
/// game runs. A Commander deck with a printing on every row is about 10 KB.
const MAX_ROOM_TEXT: usize = 2 * 1024 * 1024;

/// One deck of a set: exactly one of the two.
///
/// @description One deck of the set, named in one of two ways.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NamedDeck {
    /// @description One of the caller's own decks (`GET /decks`) or one of
    /// the shared shelf (`GET /decks/shared`), which is played as it stands
    /// and not copied.
    #[serde(default)]
    deck_id: Option<String>,
    /// @description A deck of the caller's private library, lent to this
    /// table.
    #[serde(default)]
    submitted_deck: Option<SubmittedDeck>,
}

/// What `POST /lobby/games/{id}/chairs/{seat}/decks` sets.
///
/// @description The decks the chair may play. Two or more: one of them is
/// drawn at the start, each as likely as the others. One: that deck. None:
/// the chair is back to what it plays by itself.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChairDecksBody {
    /// @description At most 12, each a different deck.
    /// @openapi maxItems: 12
    decks: Vec<NamedDeck>,
}

/// Gives a chair without a person the decks it draws from.
///
/// @route POST /lobby/games/{id}/chairs/{seat}/decks
/// @scope public
/// @summary Choose the decks an AI's chair draws from
/// @description The host's, for a chair no person sits in: the house AI's, a
/// seat bridge's, a hosted model's, or an open one that is about to be given
/// to one. Every deck is held to what a single deck is: it reads, its cards
/// are not blocked here, and it keeps to the room's list. The gateway draws
/// one of them when the game starts, evenly and apart from the game's seed,
/// and a rematch draws again. Until the start the listing and the chair's
/// own bearer are told the names of the set and nothing else. Answers the
/// whole listing as the caller sees it.
/// @tag Chairs
/// @operation-id `set_chair_decks`
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @path-param seat: usize "The chair, counted from 0"
/// @return 400: `$ErrorBody` "More than 12 decks, one named twice or in two ways, or one that does not read"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), the caller is not the host (`only the host arranges seats`), or a deck is someone else's (`not your deck`)"
/// @return 404: `$ErrorBody` "No such room (`no such game`), chair (`no such seat`) or deck (`no such deck`)"
/// @return 409: `$ErrorBody` "The game has started, someone sits in the chair, or a deck holds a card blocked here or does not keep to the room's list"
/// @return 413: `$ErrorBody` "The decks of this table together are too long"
/// @return 429: `$ErrorBody` "Too many changes in a minute"
/// @return 503: `$ErrorBody` "The account store, the gateway's database or the card catalog is unavailable"
pub(crate) async fn set(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path((id, seat)): Path<(String, usize)>,
    Json(body): Json<ChairDecksBody>,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    if body.decks.len() > baylee_protocol::decksets::MAX {
        return Err(err(StatusCode::BAD_REQUEST, "too many decks for one chair"));
    }
    if !state.chair_limiter.allow(&format!("decks:{account_id}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    // Asked before a deck is read, so that a caller with nothing to arrange
    // costs no more than this; and again below, where it counts.
    may_arrange(&state, &id, seat, &account_id)?;
    let decks = named(&state, &account_id, body.decks).await?;
    let guard = if decks.is_empty() {
        None
    } else {
        room_list::guard(&state, &id).await?
    };
    let facts = room_list::review_facts(&state, guard.as_ref()).await;
    if let Some(guard) = &guard {
        for deck in &decks {
            guard.admit(deck)?;
        }
    }
    {
        let mut lobby = state.lobby.lock();
        arranged(&lobby, &id, seat, &account_id)?;
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        // The list can have changed while the decks were read. Its new form
        // is met at the start in any case; here it is a plain answer.
        if game.list.as_ref().map(|list| list.id) != guard.as_ref().map(|guard| guard.list.id)
            && !decks.is_empty()
        {
            return Err(err(StatusCode::CONFLICT, "the table's list changed"));
        }
        let others: usize = game
            .seats
            .iter()
            .filter(|chair| chair.seat != seat)
            .map(crate::lobby::LobbySeat::deck_text)
            .sum();
        if others + decks.iter().map(pool::text_of).sum::<usize>() > MAX_ROOM_TEXT {
            return Err(err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "the decks of this table are too long together",
            ));
        }
        let chair = &mut game.seats[seat];
        chair.give_set(decks);
        chair.mcp_offer = None;
        chair.mcp_upload = None;
        chair.said_ready = false;
        if let Some(delegate) = chair.delegate.as_mut().filter(|delegate| delegate.mcp) {
            delegate.ready = false;
        }
        game.review_decks(facts.as_ref(), Some(seat));
    }
    state.lobby_moved();
    Ok(Json(listing(&state, &account_id).await))
}

/// Whether `account` may choose what the chair plays: the host, of a waiting
/// room it arranges, for a chair no person sits in or has reserved.
fn arranged(
    lobby: &crate::lobby::Lobby,
    id: &str,
    seat: usize,
    account: &str,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let game = lobby
        .games
        .get(id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    if !game.hosted_by(account) {
        return Err(err(StatusCode::FORBIDDEN, "only the host arranges seats"));
    }
    if game.state != LobbyState::Waiting {
        return Err(err(StatusCode::CONFLICT, "game already started"));
    }
    // A ranked, lab, Tower, Adventure or challenge table has its decks from
    // whoever made it, and no draw.
    if !game.public_in_lobby() {
        return Err(err(StatusCode::CONFLICT, "this table's decks are fixed"));
    }
    let chair = game
        .seats
        .get(seat)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such seat"))?;
    if chair.account_id.is_some() {
        return Err(err(StatusCode::CONFLICT, "someone is sitting there"));
    }
    Ok(())
}

/// [`arranged`] for a caller that holds no lobby lock.
fn may_arrange(
    state: &Shared,
    id: &str,
    seat: usize,
    account: &str,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    arranged(&state.lobby.lock(), id, seat, account)
}

/// The decks a body names, each read and checked like a single one.
async fn named(
    state: &Shared,
    account: &str,
    named: Vec<NamedDeck>,
) -> Result<Vec<Deck>, (StatusCode, Json<ErrorBody>)> {
    // One query for the stored ones, whoever's they are; whose they are is
    // asked of each below.
    let known = store::decks_by_id(&state.db, named.iter().filter_map(|n| n.deck_id.clone()))
        .await
        .map_err(|e| db_down(&e))?;
    let now = time::OffsetDateTime::now_utc();
    let mut seen = BTreeSet::new();
    let mut decks = Vec::with_capacity(named.len());
    let mut stored = Vec::new();
    for one in named {
        let deck = match (one.deck_id, one.submitted_deck) {
            (Some(id), None) => {
                let id = id
                    .parse::<uuid::Uuid>()
                    .map_err(|_| err(StatusCode::NOT_FOUND, "no such deck"))?
                    .to_string();
                let deck = known
                    .get(&id)
                    .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such deck"))?;
                if !seen.insert(id) {
                    return Err(err(StatusCode::BAD_REQUEST, "a deck is named twice"));
                }
                // Nobody's deck is the shared shelf's, and only while it is
                // offered there (`GET /decks/shared`).
                if deck.account_id.is_empty() && !deck.offered {
                    return Err(err(StatusCode::NOT_FOUND, "no such deck"));
                }
                if !deck.account_id.is_empty() && deck.account_id != account {
                    return Err(err(StatusCode::FORBIDDEN, "not your deck"));
                }
                let loaded = loaded_deck(deck)?;
                state.blocks.check_loaded(&loaded, now)?;
                stored.push(loaded);
                deck.clone()
            }
            (None, Some(lent)) => {
                chosen(state, account, None, Some(lent))
                    .await?
                    .ok_or_else(|| err(StatusCode::BAD_REQUEST, "choose one deck source"))?
                    .1
            }
            _ => return Err(err(StatusCode::BAD_REQUEST, "choose one deck source")),
        };
        decks.push(deck);
    }
    // A single stored deck meets its printings' facts at the start. In a set
    // that would be a start that fails on some draws and not on others.
    if decks.len() > 1 && !stored.is_empty() {
        let refs: Vec<_> = stored.iter().collect();
        let mut preview = baylee_cards::decks::preset_for_all(0, &refs);
        hydrate_rules(state, &mut preview).await?;
    }
    Ok(decks)
}

/// `GET /lobby/games/{id}/decks`.
///
/// @description What each chair with decks from the host may play.
/// @openapi
#[derive(Serialize)]
pub(crate) struct TableDecks {
    /// @description The chairs the host gave decks, in seat order.
    chairs: Vec<ChairDecks>,
    /// @description For the host: the decks of the shared shelf
    /// (`GET /decks/shared`) that break their own format's rules as this
    /// gateway reads them now. Empty for everybody else.
    illegal: Vec<ShelfVerdict>,
    /// @description How many decks one chair may have here.
    max: usize,
}

/// A deck of the shared shelf that breaks its format's rules.
///
/// @description One deck of the shared shelf and what is against it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ShelfVerdict {
    /// @description The deck's id.
    deck_id: String,
    /// @description How it stands in its own format.
    legality: super::decks::DeckLegality,
}

/// One chair's decks.
///
/// @description One chair and the decks it draws from.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ChairDecks {
    /// @description In the host's order. One is a fixed deck.
    decks: Vec<ListedDeck>,
    /// @description The chair, counted from 0.
    seat: usize,
}

/// One deck of a chair, as the table may read it.
///
/// @description A deck as everybody at the table may read it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ListedDeck {
    /// @description The deck's id for whoever may read the deck: its owner,
    /// and everybody for one of the shared shelf. `null` otherwise, and for
    /// a deck lent by a private library.
    deck_id: Option<String>,
    /// @description What it plays.
    format: String,
    /// @description Its name.
    name: String,
}

/// Says which decks the chairs of a table draw from.
///
/// @route GET /lobby/games/{id}/decks
/// @scope public
/// @summary Read which decks a table's AIs draw from
/// @description For who sits at the table: the sets the host chose, by name
/// and format. Which deck was drawn is never here.
/// @tag Chairs
/// @operation-id `chair_decks`
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), or the caller is not at this table (`you are not at this table`)"
/// @return 404: `$ErrorBody` "No such game"
/// @return 503: `$ErrorBody` "The account store is unavailable"
pub(crate) async fn read(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<TableDecks>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    let seated = |lobby: &crate::lobby::Lobby| {
        let game = lobby
            .games
            .get(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        if !room_list::at_the_table(game, &account) {
            return Err(err(StatusCode::FORBIDDEN, "you are not at this table"));
        }
        Ok(game.hosted_by(&account) && game.state == LobbyState::Waiting)
    };
    // The shelf is only read for who chooses from it.
    let choosing = seated(&state.lobby.lock())?;
    let illegal = if choosing {
        illegal_on_the_shelf(&state).await?
    } else {
        Vec::new()
    };
    let lobby = state.lobby.lock();
    seated(&lobby)?;
    let game = lobby
        .games
        .get(&id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    let listed = |deck: &Deck| ListedDeck {
        deck_id: ((deck.account_id == account || deck.account_id.is_empty())
            && deck.kind != super::SUBMITTED)
            .then(|| deck.id.clone()),
        format: deck.format.clone(),
        name: deck.name.clone(),
    };
    Ok(Json(TableDecks {
        chairs: game
            .seats
            .iter()
            .filter(|chair| chair.account_id.is_none() && chair.assigned())
            .map(|chair| ChairDecks {
                decks: if chair.pool.is_empty() {
                    chair.deck.iter().map(listed).collect()
                } else {
                    chair.pool.iter().map(|one| listed(&one.deck)).collect()
                },
                seat: chair.seat,
            })
            .collect(),
        illegal,
        max: baylee_protocol::decksets::MAX,
    }))
}

/// The shelf's decks that break their own format's rules now.
async fn illegal_on_the_shelf(
    state: &Shared,
) -> Result<Vec<ShelfVerdict>, (StatusCode, Json<ErrorBody>)> {
    let shelf = store::shared_decks(&state.db)
        .await
        .map_err(|e| db_down(&e))?;
    let facts = state.pool_table().await;
    // Off the runtime, as `GET /decks` reads the same verdicts.
    tokio::task::spawn_blocking(move || illegal_of(shelf, facts.as_deref()))
        .await
        .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "closing down"))
}

/// Those of `shelf` that break their own format's rules.
fn illegal_of(shelf: Vec<Deck>, facts: Option<&baylee_catalog::PoolFacts>) -> Vec<ShelfVerdict> {
    shelf
        .into_iter()
        // Nothing to keep to, and by far the most of them: the retail decks.
        .filter(|deck| deck.format != "freeform")
        .filter_map(|deck| {
            Some(ShelfVerdict {
                legality: super::decks::illegal(&deck, facts)?,
                deck_id: deck.id,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_shelf_deck_that_breaks_its_format_is_called_illegal() {
        let deck = |id: &str, format: &str, commanders: &[&str], lands: u32| Deck {
            id: id.into(),
            account_id: String::new(),
            kind: "house".into(),
            name: id.into(),
            format: format.into(),
            description: None,
            origin: None,
            version: 1,
            cards: vec![format!("{lands} Forest")],
            sideboard: Vec::new(),
            commanders: commanders.iter().map(|&name| name.into()).collect(),
            sleeve: None,
            playmat: None,
            updated_at: 0,
            offered: true,
        };
        let shelf = vec![
            deck("whole", "commander", &["Marwyn, the Nurturer"], 99),
            deck("short", "commander", &["Marwyn, the Nurturer"], 40),
            deck("retail", "freeform", &[], 7),
        ];
        let illegal = illegal_of(shelf, None);
        let ids: Vec<_> = illegal.iter().map(|one| one.deck_id.as_str()).collect();
        assert_eq!(ids, ["short"]);
    }
}
