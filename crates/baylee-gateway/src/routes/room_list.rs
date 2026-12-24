//! What a room holds a deck to: the host's choice, who may read it, and the
//! check every deck meets on its way to the table.
//!
//! The check is `baylee_cards::formats::validate`, and it is the one that
//! counts; a client's is a courtesy. It reads two things the lobby's lock may
//! not wait for, the lists in the store and the pool's table, so [`guard`]
//! fetches them first and a route then holds the deck up to the [`Guard`]
//! under the lock, as `own_deck` reads a deck before it. Whether a deck that
//! fails is turned away or only warned is the room's
//! ([`RoomRules::strict`]), and a [`Guard`] knows it, so no door asks.
//!
//! The gateway runs no rules: a game that has started is never asked anything.
//! A deck that became illegal after the start plays on, and the lists a game
//! started under are the versions its decks passed.

use crate::lobby::lineup::{Decks, Lineup};
use crate::lobby::rules::{Admitted, Bans, RoomRules, Terms};
use crate::lobby::warnings::Found;
use crate::lobby::{LobbyGame, LobbySeat, LobbyState, RoomList, giant};
use crate::routes::{LobbyListing, loaded_deck};
use crate::{
    Deck, Deserialize, ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, authed,
    banlists, db_down, err, err_saying, listing,
};
use axum::extract::Query;
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{self, DeckSize, FREEFORM, PoolFacts, Problem, same_format};
use baylee_cardtext::{BansFrom, DeckRefusal, ListBody, MAX_ADMITTED_FORMATS, RulesPick};
use baylee_db::banlists as store;
use std::sync::Arc;
use uuid::Uuid;

/// What a room holds its decks to and the table that is read with it, fetched
/// outside the lock.
pub(crate) struct Guard {
    /// The room's rules as they stand now, and what else decides which format
    /// a deck is held to.
    terms: Terms,
    /// The pool's table; `None` without a catalog, and the check then asks
    /// the list and the shape and leaves the format's pool alone.
    facts: Option<Arc<PoolFacts>>,
}

impl Guard {
    /// The host chose a deck of `format`: a table that goes by its host's
    /// deck goes by this one, for the host first.
    pub(crate) fn host_plays(&mut self, format: &str) {
        self.terms.host_format = Some(format.to_owned());
    }

    /// Lets `deck` sit down, or refuses it with every reason it has where the
    /// room keeps its rules. Only what is wrong refuses it: what could not be
    /// asked (no catalog, a format whose shape this build does not know) lets
    /// it through.
    pub(crate) fn admit(&self, deck: &Deck) -> Result<(), (StatusCode, Json<ErrorBody>)> {
        if !self.terms.rules.strict {
            return Ok(());
        }
        self.admit_read(deck, &loaded_deck(deck)?)
    }

    /// [`Self::admit`] for a deck whose cards were read already.
    pub(crate) fn admit_read(
        &self,
        deck: &Deck,
        cards: &LoadedDeck,
    ) -> Result<(), (StatusCode, Json<ErrorBody>)> {
        if !self.terms.rules.strict {
            return Ok(());
        }
        let (format, hold) = self.terms.view().hold(&deck.format, DeckSize::of(cards));
        let found = Found::of(cards, format, hold, self.facts.as_ref());
        if found.refused.is_empty() {
            return Ok(());
        }
        Err(refused(deck, hold.name(format), format, found.refused))
    }

    /// The chairs with a deck the room turns away, or the team's rules at a
    /// Two-Headed Giant table. Of a set every deck is asked, beside every one
    /// of the partner's: what the draw makes of the two is not known yet.
    fn failing(&self, table: &Lineup, decks: &Decks) -> Vec<usize> {
        let terms = table.terms();
        let sixty = terms.sixty;
        let keeps = |at: usize, which: usize, deck: &LoadedDeck| {
            let (format, hold) = terms
                .view()
                .hold(table.declared(at, which), DeckSize::of(deck));
            let found = || Found::of(deck, format, hold, self.facts.as_ref());
            found().refused.is_empty()
                && (!terms.giant || formats::two_headed_giant(deck, None, format, sixty).is_empty())
        };
        let all_keep = |at: usize| {
            let mut set = decks[at].iter().enumerate();
            set.all(|(which, deck)| keeps(at, which, deck))
        };
        if !terms.giant {
            return (0..decks.len())
                .filter(|&at| table.chosen(at) && !all_keep(at))
                .collect();
        }
        let unified: Vec<Vec<_>> = decks
            .iter()
            .map(|set| set.iter().map(|deck| giant::Unified::of(deck)).collect())
            .collect();
        // Two Commander decks may be alike.
        let apart = |at: usize| {
            let mates = table.partner(at).map_or(&[][..], |mate| &unified[mate][..]);
            sixty
                || unified[at]
                    .iter()
                    .all(|ours| mates.iter().all(|mate| !ours.overlaps(mate)))
        };
        (0..decks.len())
            .filter(|&at| !all_keep(at) || !apart(at))
            .collect()
    }
}

/// A refusal of `deck` under the bans called `list`, with the reasons as data
/// for a client to word and a sentence for one that cannot.
fn refused(
    deck: &Deck,
    list: String,
    format: &str,
    problems: Vec<Problem>,
) -> (StatusCode, Json<ErrorBody>) {
    let cards: Vec<&str> = problems
        .iter()
        .filter_map(|problem| problem.card())
        .filter_map(crate::blocks::pool_name)
        .take(3)
        .collect();
    let about = if cards.is_empty() {
        String::new()
    } else {
        format!(": {}", cards.join(", "))
    };
    let (status, Json(mut body)) = err_saying(
        StatusCode::CONFLICT,
        format!(
            "the deck \u{201c}{}\u{201d} does not keep to the list \u{201c}{list}\u{201d} this \
             table plays by{about}. Choose another deck, or ask the host to let the table only \
             warn",
            deck.name
        ),
    );
    body.refused = Some(Box::new(DeckRefusal {
        list,
        format: format.to_string(),
        problems,
    }));
    (status, Json(body))
}

/// A list from the store, as a room holds it.
async fn copied(state: &Shared, list: &store::Banlist) -> anyhow::Result<RoomList> {
    let entries = store::entries(&state.db, list.id).await?;
    Ok(RoomList::of(
        list.id,
        banlists::body_of(list, &entries, None),
    ))
}

/// Reads the lists of `rules` again. One that went from the store (its owner
/// deleted it, or the account) stays what the room last read, so a host is not
/// left with rules nobody can name. A list that did not change costs its row
/// and none of its cards.
async fn read_again(state: &Shared, rules: &mut RoomRules) -> anyhow::Result<()> {
    if rules.lists().any(|list| list.body.row.builtin) {
        banlists::keep_official(state).await;
    }
    let mut read: Vec<RoomList> = Vec::new();
    for list in rules.lists_mut() {
        if let Some(fresh) = read.iter().find(|one| one.id == list.id) {
            *list = fresh.clone();
            continue;
        }
        let had = &list.body.row;
        if let Some(row) = store::held(&state.db, list.id).await?
            && (row.version != had.version || row.name != had.name)
        {
            *list = copied(state, &row).await?;
        }
        read.push(list.clone());
    }
    Ok(())
}

/// What a waiting room holds a deck to, its lists read again; `None` for a
/// room that turns nothing away and has no list, or one that is not waiting,
/// which is never asked anything. Written back so that everyone at the table
/// reads the lists that were checked.
pub(crate) async fn guard(
    state: &Shared,
    id: &str,
) -> Result<Option<Guard>, (StatusCode, Json<ErrorBody>)> {
    let held = {
        let lobby = state.lobby.lock();
        lobby
            .games
            .get(id)
            .filter(|game| game.state == LobbyState::Waiting && game.rules.guarded())
            .map(|game| game.rules.clone())
    };
    let Some(held) = held else {
        return Ok(None);
    };
    let mut fresh = held.clone();
    read_again(state, &mut fresh)
        .await
        .map_err(|e| db_down(&e))?;
    let facts = state.pool_table().await;
    // A list edited since holds every deck of the table to its new form.
    let edited = fresh != held;
    if edited {
        let table = state.lobby.lock().games.get(id).map(LobbyGame::ahead);
        if let Some(mut table) = table {
            table.terms.rules.clone_from(&fresh);
            table.judge(facts.as_ref());
        }
    }
    let mut lobby = state.lobby.lock();
    let Some(game) = lobby.games.get_mut(id) else {
        return Ok(None);
    };
    if game.state != LobbyState::Waiting {
        return Ok(None);
    }
    if !fresh.follows(&game.rules) {
        return Err(changed());
    }
    let edited = game.rules != fresh;
    game.rules = fresh;
    if edited {
        game.review_decks(facts.as_ref(), None);
    }
    Ok(Some(Guard {
        terms: game.terms(),
        facts,
    }))
}

/// What a player reads whose deck was checked against rules the host changed
/// meanwhile.
fn changed() -> (StatusCode, Json<ErrorBody>) {
    err(StatusCode::CONFLICT, "the table's list changed")
}

/// A casual room also checks format without an explicit list. Use the same
/// catalog snapshot as a list that was just fetched for this action.
pub(crate) async fn review_facts(state: &Shared, guard: Option<&Guard>) -> Option<Arc<PoolFacts>> {
    match guard {
        Some(guard) => guard.facts.clone(),
        None => state.pool_table().await,
    }
}

/// Refuses a start, or a choice of the host's, whose rules are not the ones
/// `guard` read. Asked under every lock a start takes: its decks are checked
/// in between.
pub(super) fn same_rules(
    game: &LobbyGame,
    guard: Option<&Guard>,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let same = match guard {
        Some(guard) => game.rules == guard.terms.rules,
        None => !game.rules.guarded(),
    };
    if same { Ok(()) } else { Err(changed()) }
}

impl Guard {
    /// The rules with their lists as they were read, for a game that starts
    /// to keep: nothing reads them again.
    pub(super) fn frozen(self) -> RoomRules {
        self.terms.rules
    }
}

/// Holds every deck at a table up to its rules once more, as the game is about
/// to start; the decks are read and no lock is held. A chair that no longer
/// passes loses its ready where `table` finds the room as it was, and the
/// refusal names the chair and not its cards: the host may not read another
/// player's deck, and that player reads why at their next ready. A table that
/// only warns starts.
pub(super) fn hold_the_table(
    guard: &Guard,
    table: &Lineup,
    decks: &Decks,
    unready: impl FnOnce(&[usize]),
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if !table.terms().rules.strict {
        return Ok(());
    }
    let failing = guard.failing(table, decks);
    let Some(first) = failing.first() else {
        return Ok(());
    };
    unready(&failing);
    Err(if table.terms().giant {
        err(
            StatusCode::CONFLICT,
            "a deck does not meet the table's list or Two-Headed Giant rules: its player has to \
             choose another one, or the host lets the table only warn",
        )
    } else {
        err_saying(
            StatusCode::CONFLICT,
            format!(
                "the deck in seat {first} does not keep to this table's rules: its player has to \
                 choose another one, or the host lets the table only warn"
            ),
        )
    })
}

/// What the host picks for a room.
///
/// @description What a room holds decks to. `rules` says all of it. `list_id`
/// and `format` are what a client before 0.5.0 sends: a list that must be
/// kept, or a format that is only warned about, and all of it absent leaves a
/// table that takes every deck.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct RoomListBody {
    /// @description An official list or one of the host's own
    /// (`GET /banlists`), which every deck must keep to.
    #[serde(default)]
    list_id: Option<String>,
    /// @description The format the table plays, by Scryfall's key. With a
    /// list it must be the list's, unless the list is `freeform`; absent, it
    /// is the list's. Without a list this selects advisory format checks.
    #[serde(default)]
    format: Option<String>,
    /// @description The formats admitted, their bans, and whether they must
    /// be kept; not beside `list_id` or `format`.
    #[serde(default)]
    rules: Option<RulesPick>,
}

/// The host picks what a room holds a deck to.
///
/// @route POST /lobby/games/{id}/list
/// @scope public
/// @summary Pick a room's formats and lists
/// @operation-id `choose_room_list`
/// @description The host's: which formats the table admits, whose bans hold
/// for each (the format's own, a list's or none), and whether they must be
/// kept. Where they must, a deck that breaks them cannot sit down, and the
/// player is told exactly why; else its chair warns and the game starts all
/// the same. A change takes back every chair's ready, because it is not the
/// table they said yes to. A deck already seated that the new rules reject
/// stays in its chair and is refused at its next ready. Answers the whole
/// listing as the caller sees it.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @return 400: `$ErrorBody` "A format that does not read as a key or comes twice, more than 8 of them, a list of another format than the one it is for, `bans: list` without a list, or `rules` beside `list_id` or `format`"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), or the caller is not the host (`only the host arranges seats`)"
/// @return 404: `$ErrorBody` "No such room (`no such game`), or no list the host may read (`no such list`)"
/// @return 409: `$ErrorBody` "The game has started"
/// @return 429: `$ErrorBody` "More than 30 changes by this account in a minute"
pub(crate) async fn choose(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<RoomListBody>,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    if !state.chair_limiter.allow(&format!("list:{account}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    let rules = match body.rules {
        Some(_) if body.list_id.is_some() || body.format.is_some() => {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "send either rules, or list_id and format",
            ));
        }
        Some(pick) => {
            let held = {
                let mut lobby = state.lobby.lock();
                arranged_by(&mut lobby, &id, &account)?.rules.clone()
            };
            picked(&state, &account, &held, pick).await?
        }
        None => picked_pair(&state, &account, body.list_id, body.format).await?,
    };
    let facts = state.pool_table().await;
    let mut table = {
        let mut lobby = state.lobby.lock();
        arranged_by(&mut lobby, &id, &account)?.ahead()
    };
    table.terms.rules.clone_from(&rules);
    table.judge(facts.as_ref());
    {
        let mut lobby = state.lobby.lock();
        let game = arranged_by(&mut lobby, &id, &account)?;
        if game.rules != rules {
            for seat in &mut game.seats {
                seat.said_ready = false;
            }
        }
        game.rules = rules;
        // The host chose this format for their own seat. Other players
        // must still confirm it themselves before sharing card identities.
        let host = game.resumable_seat(&account);
        game.review_decks(facts.as_ref(), host);
    }
    state.lobby_moved();
    Ok(Json(listing(&state, &account).await))
}

/// The rules of a list and a format, as every client before 0.5.0 sends them.
async fn picked_pair(
    state: &Shared,
    account: &str,
    list_id: Option<String>,
    format: Option<String>,
) -> Result<RoomRules, (StatusCode, Json<ErrorBody>)> {
    if let Some(format) = &format {
        banlists::check_format(format)?;
    }
    let format = format.map(|format| formats::canonical_format(&format).to_owned());
    let list = match &list_id {
        Some(list_id) => Some(readable_by(state, list_id, account).await?),
        None => None,
    };
    if let (Some(list), Some(format)) = (&list, &format) {
        is_for(list, format)?;
    }
    Ok(RoomRules::of_pair(format, list))
}

/// Refuses a list of another format than `format`.
fn is_for(list: &RoomList, format: &str) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let own = &list.body.row.format;
    if own == FREEFORM || same_format(own, format) {
        return Ok(());
    }
    Err(err(
        StatusCode::BAD_REQUEST,
        "that list is for another format",
    ))
}

/// The rules a host picked, their lists read. One the room holds already may
/// stay although it is not the host's own: the room was handed on with it.
async fn picked(
    state: &Shared,
    account: &str,
    held: &RoomRules,
    pick: RulesPick,
) -> Result<RoomRules, (StatusCode, Json<ErrorBody>)> {
    if pick.formats.len() > MAX_ADMITTED_FORMATS {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a table admits at most 8 formats by name; name none for any",
        ));
    }
    let mut read: Vec<RoomList> = held.lists().cloned().collect();
    let mut rules = RoomRules {
        formats: Vec::with_capacity(pick.formats.len()),
        bans: bans_of(state, account, &mut read, pick.bans, pick.list_id).await?,
        strict: pick.strict,
    };
    for mut one in pick.formats {
        banlists::check_format(&one.format)?;
        one.format = formats::canonical_format(&one.format).to_owned();
        if rules
            .formats
            .iter()
            .any(|other| same_format(&other.format, &one.format))
        {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "a format is named twice; name each once",
            ));
        }
        let bans = match one.bans {
            Some(bans) => Some(bans_of(state, account, &mut read, bans, one.list_id).await?),
            None => None,
        };
        if let Some(Bans::List(list)) = &bans {
            is_for(list, &one.format)?;
        }
        // Read by the table and frozen at the start, as an official list
        // that was picked by its id is. A warning needs no copy: it is asked
        // of the format itself.
        let own = matches!(bans.as_ref().unwrap_or(&rules.bans), Bans::Format);
        let official = if own && pick.strict {
            official(state, &one.format).await?
        } else {
            None
        };
        rules.formats.push(Admitted {
            format: one.format,
            bans,
            official,
        });
    }
    Ok(rules)
}

/// One choice of bans, its list out of `read` where the table or an earlier
/// choice has it.
async fn bans_of(
    state: &Shared,
    account: &str,
    read: &mut Vec<RoomList>,
    bans: BansFrom,
    list_id: Option<String>,
) -> Result<Bans, (StatusCode, Json<ErrorBody>)> {
    match (bans, list_id) {
        (BansFrom::Format, None) => Ok(Bans::Format),
        (BansFrom::None, None) => Ok(Bans::None),
        (BansFrom::List, Some(id)) => {
            let known = Uuid::parse_str(&id)
                .ok()
                .and_then(|id| read.iter().find(|list| list.id == id));
            if let Some(list) = known {
                return Ok(Bans::List(list.clone()));
            }
            let list = readable_by(state, &id, account).await?;
            read.push(list.clone());
            Ok(Bans::List(list))
        }
        (BansFrom::List, None) => Err(err(
            StatusCode::BAD_REQUEST,
            "pick the list that is to hold (list_id)",
        )),
        (BansFrom::Format | BansFrom::None, Some(_)) => Err(err(
            StatusCode::BAD_REQUEST,
            "a list_id goes with bans: list alone",
        )),
    }
}

/// The official list of `format`, where this gateway has one.
async fn official(
    state: &Shared,
    format: &str,
) -> Result<Option<RoomList>, (StatusCode, Json<ErrorBody>)> {
    banlists::keep_official(state).await;
    let read = async {
        match store::official(&state.db, format).await? {
            Some(list) => copied(state, &list).await.map(Some),
            None => Ok(None),
        }
    };
    read.await.map_err(|e: anyhow::Error| db_down(&e))
}

/// The waiting room `id`, for the host at `account` to change.
fn arranged_by<'a>(
    lobby: &'a mut crate::lobby::Lobby,
    id: &str,
    account: &str,
) -> Result<&'a mut LobbyGame, (StatusCode, Json<ErrorBody>)> {
    let game = lobby
        .games
        .get_mut(id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    if !game.hosted_by(account) {
        return Err(err(StatusCode::FORBIDDEN, "only the host arranges seats"));
    }
    if game.state != LobbyState::Waiting {
        return Err(err(StatusCode::CONFLICT, "game already started"));
    }
    Ok(game)
}

/// The list `id` as a room would hold it, if `account` may read it.
async fn readable_by(
    state: &Shared,
    id: &str,
    account: &str,
) -> Result<RoomList, (StatusCode, Json<ErrorBody>)> {
    banlists::keep_official(state).await;
    let id = Uuid::parse_str(id).map_err(|_| banlists::no_such_list())?;
    let account = Uuid::parse_str(account).map_err(|_| banlists::no_such_list())?;
    let list = store::readable(&state.db, id, account)
        .await
        .map_err(|e| db_down(&anyhow::anyhow!("{e}")))?
        .ok_or_else(banlists::no_such_list)?;
    copied(state, &list).await.map_err(|e| db_down(&e))
}

/// Whether `account` is at this table: in a chair, or its host.
pub(super) fn at_the_table(game: &LobbyGame, account: &str) -> bool {
    game.hosted_by(account)
        || game
            .seats
            .iter()
            .any(|seat: &LobbySeat| seat.account_id.as_deref() == Some(account))
}

/// Which of a table's lists is asked for.
///
/// @description Which of a table's lists to read, where it has several.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct ReadRoomList {
    /// @description The list for decks of this format, by Scryfall's key;
    /// absent, the one that holds for every deck, else the first.
    #[serde(default)]
    format: Option<String>,
}

/// @route GET /lobby/games/{id}/list
/// @scope public
/// @summary A list a table holds decks to
/// @operation-id `read_room_list`
/// @description For those at the table: its list and every card on it, as
/// the room holds it. A running game answers the version it froze. Nothing
/// says whose the list is.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The game's id"
/// @query-params `$ReadRoomList`
/// @return 403: `$ErrorBody` "The caller has no chair there (`you are not at this table`); or the account is banned (`ban`) or must accept the terms first (`terms_required`)"
/// @return 404: `$ErrorBody` "No such game, or the table has no such list"
pub(crate) async fn read(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(which): Query<ReadRoomList>,
) -> Result<Json<ListBody>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    // A waiting room reads what a check would read now.
    guard(&state, &id).await?;
    let lobby = state.lobby.lock();
    let game = lobby
        .games
        .get(&id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    if !at_the_table(game, &account) {
        return Err(err(StatusCode::FORBIDDEN, "you are not at this table"));
    }
    let list = game
        .rules
        .list_for(which.format.as_deref())
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "this table has no list"))?;
    Ok(Json((*list.body).clone()))
}

#[cfg(test)]
mod tests;
