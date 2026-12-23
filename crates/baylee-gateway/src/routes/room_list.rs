//! What a room holds a deck to: the host's choice, who may read it, and the
//! check every deck meets on its way to the table.
//!
//! The check is `baylee_cards::formats::validate`, and it is the one that
//! counts; a client's is a courtesy. It reads two things the lobby's lock may
//! not wait for, the list in the store and the pool's table, so [`guard`]
//! fetches them first and a route then holds the deck up to the [`Guard`]
//! under the lock, as `own_deck` reads a deck before it.
//!
//! The gateway runs no rules: a game that has started is never asked anything.
//! A deck that became illegal after the start plays on, and the list a game
//! started under is the version its decks passed.

use crate::lobby::lineup::{Decks, Lineup};
use crate::lobby::warnings::Ahead;
use crate::lobby::{LobbyGame, LobbySeat, LobbyState, RoomList, giant};
use crate::routes::{LobbyListing, loaded_deck};
use crate::{
    Deck, Deserialize, ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, authed,
    banlists, db_down, err, err_saying, listing,
};
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{self, FREEFORM, ListRules, PoolFacts, Problem, Report, Rules};
use baylee_cardtext::{DeckRefusal, ListBody};
use baylee_db::banlists as store;
use std::sync::Arc;
use uuid::Uuid;

/// A room's list and the table it is read with, fetched outside the lock.
pub(crate) struct Guard {
    /// The list as it stands now.
    pub(crate) list: RoomList,
    /// The format a deck is held to.
    format: String,
    /// The pool's table; `None` without a catalog, and the check then asks
    /// the list and the shape and leaves the format's pool alone.
    facts: Option<Arc<PoolFacts>>,
}

/// What a [`Guard`] found against each deck it was shown, in the format it
/// held them to.
#[derive(Default)]
struct Marks {
    format: String,
    found: Vec<(Arc<LoadedDeck>, Vec<Problem>)>,
}

impl Marks {
    fn of(&self, deck: &Arc<LoadedDeck>, format: &str) -> Option<Vec<Problem>> {
        let found = self.found.iter().filter(|_| self.format == format);
        let mut found = found.filter(|(one, _)| Arc::ptr_eq(one, deck));
        found.next().map(|(_, problems)| problems.clone())
    }
}

impl Guard {
    fn rules(&self) -> Rules<'_> {
        let list: &ListRules = &self.list.rules;
        Rules {
            format: &self.format,
            facts: self.facts.as_deref(),
            list: Some(list),
        }
    }

    fn report(&self, cards: &LoadedDeck) -> Report {
        #[cfg(test)]
        crate::lobby::warnings::VALIDATED.with(|count| count.set(count.get() + 1));
        formats::validate_loaded(cards, self.rules())
    }

    /// Lets `deck` sit down, or refuses it with every reason it has. Only
    /// what is wrong refuses it: what could not be asked (no catalog, a
    /// format whose shape this build does not know) lets it through.
    pub(crate) fn admit(&self, deck: &Deck) -> Result<(), (StatusCode, Json<ErrorBody>)> {
        self.admit_read(deck, &loaded_deck(deck)?)
    }

    /// [`Self::admit`] for a deck whose cards were read already.
    pub(crate) fn admit_read(
        &self,
        deck: &Deck,
        cards: &LoadedDeck,
    ) -> Result<(), (StatusCode, Json<ErrorBody>)> {
        let report = self.report(cards);
        if report.problems.is_empty() {
            return Ok(());
        }
        Err(refused(
            deck,
            &self.list.body,
            &self.format,
            report.problems,
        ))
    }

    /// What the list has against the decks of a table, worked out beside the
    /// lobby and not under its lock.
    fn marks(&self, table: &Ahead) -> Marks {
        Marks {
            format: self.format.clone(),
            found: table
                .decks()
                .map(|deck| (Arc::clone(deck), self.report(deck).problems))
                .collect(),
        }
    }

    /// Says which seated decks the list would turn away. A deck that cannot
    /// be read is left unmarked: the next door refuses it anyway. One that
    /// came since `marks` were made is asked now.
    fn mark_the_table(&self, game: &mut LobbyGame, marks: &Marks) {
        for seat in &mut game.seats {
            self.mark(seat, marks);
        }
    }

    fn mark(&self, seat: &mut LobbySeat, marks: &Marks) {
        seat.mark_list(|deck| {
            marks
                .of(deck, &self.format)
                .unwrap_or_else(|| self.report(deck).problems)
        });
    }

    /// Marks a chair that got its deck back without being held to the list.
    pub(crate) fn mark_alone(&self, seat: &mut LobbySeat) {
        self.mark(seat, &Marks::default());
    }

    /// The chairs with a deck the list turns away, or the team's rules at a
    /// Two-Headed Giant table. Of a set every deck is asked, beside every one
    /// of the partner's: what the draw makes of the two is not known yet.
    fn failing(&self, table: &Lineup, decks: &Decks) -> Vec<usize> {
        let listed = |deck: &LoadedDeck| self.report(deck).problems.is_empty();
        let Some(sixty) = table.giant() else {
            return (0..decks.len())
                .filter(|&at| table.chosen(at) && !decks[at].iter().all(|deck| listed(deck)))
                .collect();
        };
        let unified: Vec<Vec<_>> = decks
            .iter()
            .map(|set| set.iter().map(|deck| giant::Unified::of(deck)).collect())
            .collect();
        let alone = |deck: &LoadedDeck| {
            formats::two_headed_giant(deck, None, &self.format, sixty).is_empty()
        };
        // Two Commander decks may be alike.
        let apart = |at: usize| {
            let mates = table.partner(at).map_or(&[][..], |mate| &unified[mate][..]);
            sixty
                || unified[at]
                    .iter()
                    .all(|ours| mates.iter().all(|mate| !ours.overlaps(mate)))
        };
        (0..decks.len())
            .filter(|&at| !decks[at].iter().all(|deck| listed(deck) && alone(deck)) || !apart(at))
            .collect()
    }
}

/// A refusal of `deck` under `list`, with the reasons as data for a client to
/// word and a sentence for one that cannot.
fn refused(
    deck: &Deck,
    list: &ListBody,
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
            "the deck \u{201c}{}\u{201d} does not keep to the list \u{201c}{}\u{201d}{about}",
            deck.name, list.row.name
        ),
    );
    body.refused = Some(Box::new(DeckRefusal {
        list: list.row.name.clone(),
        format: format.to_string(),
        problems,
    }));
    (status, Json(body))
}

/// The format a room with this list holds a deck to: what the host said,
/// else the list's.
fn format_of(game: &LobbyGame, list: &RoomList) -> String {
    game.format
        .clone()
        .unwrap_or_else(|| list.body.row.format.clone())
}

/// A list read from the store, as a room holds it.
async fn read_list(state: &Shared, id: Uuid) -> anyhow::Result<Option<RoomList>> {
    let Some(list) = store::held(&state.db, id).await? else {
        return Ok(None);
    };
    let entries = store::entries(&state.db, id).await?;
    Ok(Some(RoomList::of(
        id,
        banlists::body_of(&list, &entries, None),
    )))
}

/// The list a waiting room holds, read again; `None` for a room with none, or
/// one that is not waiting, which is never asked anything.
///
/// A list that went from the store (its owner deleted it, or the account)
/// stays what the room last read, so a host is not left with rules nobody can
/// name. Written back so that everyone at the table reads the one that was
/// checked.
pub(crate) async fn guard(
    state: &Shared,
    id: &str,
) -> Result<Option<Guard>, (StatusCode, Json<ErrorBody>)> {
    let held = {
        let lobby = state.lobby.lock();
        lobby
            .games
            .get(id)
            .filter(|game| game.state == LobbyState::Waiting)
            .and_then(|game| game.list.clone())
    };
    let Some(held) = held else {
        return Ok(None);
    };
    if held.body.row.builtin {
        banlists::keep_official(state).await;
    }
    let fresh = read_list(state, held.id).await.map_err(|e| db_down(&e))?;
    let edited = |one: &RoomList, other: &RoomList| one.body.row.version != other.body.row.version;
    let (list, changed) = match fresh {
        Some(list) => {
            let changed = edited(&list, &held);
            (list, changed)
        }
        None => (held, false),
    };
    let facts = state.pool_table().await;
    // A list edited since holds every deck of the table to its new form.
    let table = changed.then(|| {
        let lobby = state.lobby.lock();
        lobby
            .games
            .get(id)
            .map(|game| (format_of(game, &list), game.ahead()))
    });
    let marks = table.flatten().map(|(format, table)| {
        table.judge(facts.as_ref());
        let (list, facts) = (list.clone(), facts.clone());
        Guard {
            list,
            format,
            facts,
        }
        .marks(&table)
    });
    let mut lobby = state.lobby.lock();
    let Some(game) = lobby.games.get_mut(id) else {
        return Ok(None);
    };
    if game.state != LobbyState::Waiting {
        return Ok(None);
    }
    if game.list.as_ref().is_none_or(|current| {
        current.id != list.id || current.body.row.version > list.body.row.version
    }) {
        return Err(err(StatusCode::CONFLICT, "the table's list changed"));
    }
    let updated = game
        .list
        .as_ref()
        .is_some_and(|current| edited(current, &list));
    let guard = Guard {
        format: format_of(game, &list),
        list,
        facts,
    };
    game.list = Some(guard.list.clone());
    if updated {
        game.review_decks(guard.facts.as_ref(), None);
        guard.mark_the_table(game, &marks.unwrap_or_default());
    }
    Ok(Some(guard))
}

/// A casual room also checks format without an explicit list. Use the same
/// catalog snapshot as a list that was just fetched for this action.
pub(crate) async fn review_facts(state: &Shared, guard: Option<&Guard>) -> Option<Arc<PoolFacts>> {
    match guard {
        Some(guard) => guard.facts.clone(),
        None => state.pool_table().await,
    }
}

/// Refuses a start whose list is not the one `guard` read. Asked under every
/// lock a start takes: its decks are checked in between.
pub(super) fn same_list(
    game: &LobbyGame,
    guard: Option<&Guard>,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    match (game.list.as_ref(), guard) {
        (None, None) => Ok(()),
        (Some(list), Some(guard))
            if list.id == guard.list.id
                && list.body.row.version == guard.list.body.row.version
                && format_of(game, list) == guard.format =>
        {
            Ok(())
        }
        _ => Err(err(StatusCode::CONFLICT, "the table's list changed")),
    }
}

/// Holds every deck at a table up to the list once more, as the game is about
/// to start; the decks are read and no lock is held. A chair that no longer
/// passes loses its ready where `table` finds the room as it was, and the
/// refusal names the chair and not its cards: the host may not read another
/// player's deck, and that player reads why at their next ready.
pub(super) fn hold_the_table(
    guard: &Guard,
    table: &Lineup,
    decks: &Decks,
    unready: impl FnOnce(&[usize]),
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let failing = guard.failing(table, decks);
    let Some(first) = failing.first() else {
        return Ok(());
    };
    unready(&failing);
    Err(match table.giant() {
        Some(_) => err(
            StatusCode::CONFLICT,
            "a deck does not meet the table's list or Two-Headed Giant rules",
        ),
        None => err_saying(
            StatusCode::CONFLICT,
            format!("the deck in seat {first} no longer keeps to this table's list"),
        ),
    })
}

/// What the host picks for a room.
///
/// @description The list a room holds decks to, and the format it plays.
/// Both absent take any list away and leave a table that takes every deck.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct RoomListBody {
    /// @description An official list or one of the host's own
    /// (`GET /banlists`); `null` for none, and then every deck may sit down.
    #[serde(default)]
    list_id: Option<String>,
    /// @description The format the table plays, by Scryfall's key. With a
    /// list it must be the list's, unless the list is `freeform`; absent, it
    /// is the list's. Without a list this selects advisory format checks.
    #[serde(default)]
    format: Option<String>,
}

/// The host picks what a room holds a deck to.
///
/// @route POST /lobby/games/{id}/list
/// @scope public
/// @summary Pick a room's list and format
/// @operation-id `choose_room_list`
/// @description The host's. With a list, a deck it rejects cannot sit down,
/// and the player is told exactly why; with none, everything may. A change
/// takes back every chair's ready, because it is not the table they said yes
/// to. A deck already seated that the new list rejects stays in its chair and
/// is refused at its next ready. Answers the whole listing as the caller sees
/// it.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @return 400: `$ErrorBody` "A format that does not read as a key, or that is not the list's"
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
    if let Some(format) = &body.format {
        banlists::check_format(format)?;
    }
    let chosen = match &body.list_id {
        Some(list_id) => Some(readable_by(&state, list_id, &account).await?),
        None => None,
    };
    let format = body
        .format
        .map(|format| formats::canonical_format(&format).to_owned());
    let format = match (&chosen, format) {
        (Some(list), Some(format)) => {
            let own = &list.body.row.format;
            if own != FREEFORM && *own != format {
                return Err(err(
                    StatusCode::BAD_REQUEST,
                    "that list is for another format",
                ));
            }
            Some(format)
        }
        (Some(list), None) => {
            let own = &list.body.row.format;
            (own != FREEFORM).then(|| own.clone())
        }
        (None, format) => format,
    };
    let facts = state.pool_table().await;
    let mut table = {
        let mut lobby = state.lobby.lock();
        arranged_by(&mut lobby, &id, &account)?.ahead()
    };
    table.terms.format.clone_from(&format);
    table.judge(facts.as_ref());
    let guard = chosen.clone().map(|list| Guard {
        format: format
            .clone()
            .unwrap_or_else(|| list.body.row.format.clone()),
        list,
        facts: facts.clone(),
    });
    let marks = guard.as_ref().map(|guard| guard.marks(&table));
    {
        let mut lobby = state.lobby.lock();
        let game = arranged_by(&mut lobby, &id, &account)?;
        let changed = game.list.as_ref().map(|list| list.id) != chosen.as_ref().map(|list| list.id)
            || game.format != format;
        game.list.clone_from(&chosen);
        game.format = format;
        if changed {
            for seat in &mut game.seats {
                seat.said_ready = false;
            }
        }
        // The host chose this format for their own seat. Other players
        // must still confirm it themselves before sharing card identities.
        let host = game.resumable_seat(&account);
        game.review_decks(facts.as_ref(), host);
        if let Some((guard, marks)) = guard.zip(marks) {
            guard.mark_the_table(game, &marks);
        } else {
            for seat in &mut game.seats {
                seat.mark_list(|_| Vec::new());
            }
        }
    }
    state.lobby_moved();
    Ok(Json(listing(&state, &account).await))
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
    let entries = store::entries(&state.db, id)
        .await
        .map_err(|e| db_down(&anyhow::anyhow!("{e}")))?;
    Ok(RoomList::of(id, banlists::body_of(&list, &entries, None)))
}

/// Whether `account` is at this table: in a chair, or its host.
pub(super) fn at_the_table(game: &LobbyGame, account: &str) -> bool {
    game.hosted_by(account)
        || game
            .seats
            .iter()
            .any(|seat: &LobbySeat| seat.account_id.as_deref() == Some(account))
}

/// @route GET /lobby/games/{id}/list
/// @scope public
/// @summary The list a table holds decks to
/// @operation-id `read_room_list`
/// @description For those at the table: its list and every card on it, as
/// the room holds it. A running game answers the version it froze. Nothing
/// says whose the list is.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The game's id"
/// @return 403: `$ErrorBody` "The caller has no chair there (`you are not at this table`); or the account is banned (`ban`) or must accept the terms first (`terms_required`)"
/// @return 404: `$ErrorBody` "No such game, or the table has no list"
pub(crate) async fn read(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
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
        .list
        .as_ref()
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "this table has no list"))?;
    Ok(Json((*list.body).clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby;

    /// What a start asks of the table, with the lobby's lock left out.
    fn hold_the_table(
        game: &mut LobbyGame,
        guard: Option<&Guard>,
    ) -> Result<(), (StatusCode, Json<ErrorBody>)> {
        same_list(game, guard)?;
        let table = Lineup::of(game);
        let decks = table.read()?;
        guard.map_or(Ok(()), |guard| {
            super::hold_the_table(guard, &table, &decks, |failing| {
                assert!(table.stands(game));
                game.unready(failing);
            })
        })
    }

    #[test]
    fn giant_overlap_blocks_a_listed_table_but_not_casual_play() {
        let mut game = LobbyGame::blank("table".into(), 1);
        game.setup.two_headed_giant = true;
        game.setup.starting_life = 30;
        game.seats = [1, 1, 2, 2]
            .into_iter()
            .enumerate()
            .map(|(at, team)| {
                let mut seat = lobby::LobbySeat::open(at);
                seat.team = Some(team);
                seat.said_ready = true;
                seat.deck = Some(Deck {
                    id: format!("deck-{at}"),
                    account_id: format!("player-{at}"),
                    kind: "account".into(),
                    name: "test".into(),
                    format: FREEFORM.into(),
                    description: None,
                    origin: None,
                    version: 1,
                    cards: if at < 2 {
                        vec!["59 Forest".into(), "1 Llanowar Elves".into()]
                    } else {
                        vec!["60 Forest".into()]
                    },
                    sideboard: vec![],
                    commanders: vec![],
                    sleeve: None,
                    playmat: None,
                    updated_at: 0,
                    offered: true,
                });
                seat
            })
            .collect();
        assert!(hold_the_table(&mut game, None).is_ok());
        let mut body = ListBody::default();
        body.row.format = FREEFORM.into();
        let guard = Guard {
            list: RoomList::of(Uuid::now_v7(), body),
            format: FREEFORM.into(),
            facts: None,
        };
        game.list = Some(guard.list.clone());
        assert!(hold_the_table(&mut game, None).is_err());
        assert!(matches!(
            hold_the_table(&mut game, Some(&guard)),
            Err((StatusCode::CONFLICT, _))
        ));
        assert!(!game.seats[0].said_ready && !game.seats[1].said_ready);
        assert!(game.seats[2].said_ready && game.seats[3].said_ready);
        game.seats[1].team = Some(2);
        game.seats[2].team = Some(1);
        assert!(hold_the_table(&mut game, Some(&guard)).is_ok());

        // Of a set every deck is held to it, whichever would be drawn.
        let fine = game.seats[3].deck.clone().unwrap();
        let clash = game.seats[0].deck.clone().unwrap();
        game.seats[2].deck = None;
        game.seats[2].give_set(vec![fine.clone(), fine.clone()]);
        assert!(hold_the_table(&mut game, Some(&guard)).is_ok());
        game.seats[2].give_set(vec![fine, clash]);
        assert!(hold_the_table(&mut game, Some(&guard)).is_err());
    }

    #[test]
    fn a_set_with_one_deck_the_list_refuses_keeps_the_table_from_starting() {
        let deck = |cards: &str| Deck {
            id: cards.into(),
            account_id: "host".into(),
            kind: "account".into(),
            name: cards.into(),
            format: FREEFORM.into(),
            description: None,
            origin: None,
            version: 1,
            cards: vec![cards.into()],
            sideboard: vec![],
            commanders: vec![],
            sleeve: None,
            playmat: None,
            updated_at: 0,
            offered: true,
        };
        let mut body = ListBody::default();
        body.row.format = "modern".into();
        let guard = Guard {
            list: RoomList::of(Uuid::now_v7(), body),
            format: "modern".into(),
            facts: None,
        };
        let mut game = LobbyGame::blank("table".into(), 1);
        game.list = Some(guard.list.clone());
        game.seats = vec![lobby::LobbySeat::open(0)];
        game.seats[0].kind = lobby::SeatKind::Ai;
        game.seats[0].give_set(vec![deck("60 Forest"), deck("60 Island")]);
        assert!(hold_the_table(&mut game, Some(&guard)).is_ok());
        game.seats[0].give_set(vec![deck("60 Forest"), deck("59 Island")]);
        assert!(hold_the_table(&mut game, Some(&guard)).is_err());
        let marks = guard.marks(&game.ahead());
        guard.mark_the_table(&mut game, &marks);
        assert!(!game.seats[0].off_list, "nothing has read the decks yet");
        game.review_decks(None, None);
        let marks = guard.marks(&game.ahead());
        guard.mark_the_table(&mut game, &marks);
        assert!(game.seats[0].off_list);
    }

    /// A new format or list is worked out for every deck of the table beside
    /// the lobby, once: the change itself validates nothing under the lock,
    /// and neither does the way back to a format asked before.
    #[test]
    fn a_change_of_the_rules_validates_no_deck_under_the_lock() {
        use crate::lobby::warnings::VALIDATED;
        let mut game = LobbyGame::blank("table".into(), 1);
        game.seats = vec![LobbySeat::open(0), LobbySeat::open(1)];
        for seat in &mut game.seats {
            seat.kind = lobby::SeatKind::Ai;
            seat.give_set(vec![plain("60 Forest"), plain("59 Island")]);
        }
        game.review_decks(None, None);
        let counted = |run: &mut dyn FnMut()| {
            VALIDATED.set(0);
            run();
            VALIDATED.get()
        };
        for (format, new) in [("modern", 4), ("legacy", 4), ("modern", 0), ("legacy", 0)] {
            let mut body = ListBody::default();
            body.row.format = format.into();
            let guard = Guard {
                list: RoomList::of(Uuid::now_v7(), body),
                format: format.into(),
                facts: None,
            };
            let mut table = game.ahead();
            table.terms.format = Some(format.into());
            let beside = counted(&mut || table.judge(None));
            assert_eq!(beside, new, "{format}");
            let marks = guard.marks(&table);
            let under = counted(&mut || {
                game.format = Some(format.into());
                game.list = Some(guard.list.clone());
                game.review_decks(None, None);
                guard.mark_the_table(&mut game, &marks);
            });
            assert_eq!(under, 0, "{format}");
            assert!(game.seats.iter().all(|seat| seat.off_list), "{format}");
        }
        // A setup that plays by other rules is asked for the same way.
        let mut setup = game.setup.clone();
        setup.two_headed_giant = true;
        setup.starting_life = 60;
        let mut table = game.ahead();
        table.terms.set_up(&setup);
        table.judge(None);
        let under = counted(&mut || {
            game.setup = setup.clone();
            game.review_decks(None, None);
        });
        assert_eq!(under, 0);
        // A deck that came in between is judged there and then.
        game.seats[0].give_set(vec![plain("60 Forest"), plain("60 Plains")]);
        assert_eq!(counted(&mut || game.review_decks(None, None)), 2);
    }

    /// The format of a table that goes by its host's deck changes with the
    /// host. Two players who hand it to and fro with a new format each time
    /// make nobody wait: the lock is held to look the answers up, and
    /// whoever changes the table meanwhile works nothing out either.
    #[test]
    fn a_table_handed_on_validates_no_deck_under_the_lock() {
        use crate::lobby::warnings::VALIDATED;
        let counted = |run: &mut dyn FnMut()| {
            VALIDATED.set(0);
            run();
            VALIDATED.get()
        };
        let mut game = LobbyGame::blank("table".into(), 1);
        game.host = Some("ada".into());
        for (at, account) in ["ada", "ben"].into_iter().enumerate() {
            let mut seat = LobbySeat::open(at);
            seat.account_id = Some(account.into());
            seat.joined_seq = Some(at as u64);
            seat.deck = Some(plain("60 Forest"));
            game.seats.push(seat);
        }
        for at in 2..8 {
            let mut seat = LobbySeat::open(at);
            seat.kind = lobby::SeatKind::Ai;
            seat.give_set(vec![plain("60 Forest"), plain("59 Island")]);
            game.seats.push(seat);
        }
        let mut lobby = lobby::Lobby::default();
        lobby.games.insert("table".into(), game);
        let formats = ["modern", "legacy", "vintage", "pauper", "pioneer", "modern"];
        for (turn, format) in formats.into_iter().enumerate() {
            let next = (turn + 1) % 2;
            let mut open = Vec::new();
            let under = counted(&mut || {
                let game = lobby.games.get_mut("table").expect("the table");
                if let Some(deck) = &mut game.seats[next].deck {
                    deck.format = format.into();
                }
                assert!(game.hand_over_host());
                game.review_decks(None, None);
                open = lobby.unjudged(None);
            });
            assert_eq!((under, open.len()), (0, 1), "{format}");
            let beside = counted(&mut || open[0].judge(None));
            assert!(beside >= 12, "{format}: {beside}");
            assert_eq!(counted(&mut || open = lobby.unjudged(None)), 0);
            assert!(open.is_empty(), "{format}");
            let game = lobby.games.get_mut("table").expect("the table");
            assert_eq!(game.judged, crate::lobby::warnings::Judged::Yes);
            let short = game.seats[2].clone();
            let warning = game.warning_for(&short, "ada");
            assert_eq!(warning.map(|one| one.format).as_deref(), Some(format));
        }
    }

    /// Where nothing ever comes to judge a table that was handed on, the
    /// deck a player then chooses still has its warning, and only that one
    /// is worked out.
    #[test]
    fn a_deck_chosen_at_an_unjudged_table_is_warned_of() {
        use crate::lobby::warnings::VALIDATED;
        let mut game = LobbyGame::blank("table".into(), 1);
        game.host = Some("ada".into());
        for (at, account) in ["ada", "ben", "eve"].into_iter().enumerate() {
            let mut seat = LobbySeat::open(at);
            seat.account_id = Some(account.into());
            seat.joined_seq = Some(at as u64);
            seat.seat_token_hash = Some("test".into());
            seat.deck = Some(plain("59 Island"));
            game.seats.push(seat);
        }
        if let Some(deck) = &mut game.seats[1].deck {
            deck.format = "modern".into();
        }
        assert!(game.hand_over_host());
        VALIDATED.set(0);
        game.review_decks(None, Some(2));
        assert_eq!(VALIDATED.get(), 1);
        let warned = |at: usize| {
            let seat = game.seats[at].clone();
            game.warning_for(&seat, "eve").map(|one| one.format)
        };
        assert_eq!(warned(2).as_deref(), Some("modern"));
        assert_eq!(warned(1), None);
        assert_eq!(game.judged, crate::lobby::warnings::Judged::No);
    }

    fn plain(cards: &str) -> Deck {
        Deck {
            id: cards.into(),
            account_id: "host".into(),
            kind: "account".into(),
            name: cards.into(),
            format: "freeform".into(),
            description: None,
            origin: None,
            version: 1,
            cards: vec![cards.into()],
            sideboard: vec![],
            commanders: vec![],
            sleeve: None,
            playmat: None,
            updated_at: 0,
            offered: true,
        }
    }
}
