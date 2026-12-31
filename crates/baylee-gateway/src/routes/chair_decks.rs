//! The decks an AI's chair draws one of at the start: what the host names,
//! and what the table may read of it (`docs/protocol/chairs.md` §"Several
//! decks for an AI's chair"). The draw itself is `try_start`'s
//! (`lobby/pool.rs`).
//!
//! Its own two routes rather than a field of `POST …/seats/{seat}` and one of
//! the listing: a gateway without them answers `404` with no body, which is
//! how a client learns that it has to send one deck.

use super::submitted_deck::{SubmittedDeck, chosen};
use super::{LobbyListing, hydrate_rules, loaded_deck, room_list, tables::owned};
use crate::lobby::pool::{self, MAX_ROOM_TEXT, Pooled};
use crate::lobby::{LobbyState, rules::Terms};
use crate::{
    Deck, Deserialize, ErrorBody, HeaderMap, Json, Path, Serialize, Shared, State, StatusCode,
    authed, db_down, err, listing, store,
};
use axum::body::Bytes;
use baylee_cards::formats::FREEFORM;
use baylee_catalog::PoolFacts;
use serde::Deserializer;
use serde::de::{IgnoredAny, SeqAccess, Visitor};
use std::collections::BTreeSet;
use std::sync::{Arc, Weak};

/// The largest body [`set`] reads: a full set of large decks lent by a
/// private library.
pub(crate) const MAX_BODY: usize = 1024 * 1024;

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
/// the chair is back to what it plays by itself, the deck its seat bridge
/// brought or the house's.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChairDecksBody {
    /// @description At most 12, each a different deck.
    /// @openapi maxItems: 12
    #[serde(deserialize_with = "one_too_many_at_most")]
    decks: Vec<NamedDeck>,
}

/// Reads no more decks than it takes to refuse a body for having too many: an
/// empty one is three bytes of text and seventy times that in memory.
fn one_too_many_at_most<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<NamedDeck>, D::Error> {
    struct Few;
    impl<'de> Visitor<'de> for Few {
        type Value = Vec<NamedDeck>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a list of decks")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut decks = Vec::new();
            while decks.len() <= baylee_protocol::decksets::MAX {
                match seq.next_element()? {
                    Some(deck) => decks.push(deck),
                    None => return Ok(decks),
                }
            }
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            Ok(decks)
        }
    }
    from.deserialize_seq(Few)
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
/// @body `$ChairDecksBody`
/// @return 400: `$ErrorBody` "More than 12 decks, one named twice, in two ways or in none (`choose one deck source`, as for a body that is not one), or one that does not read"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), the caller is not the host (`only the host arranges seats`), or a deck is someone else's (`not your deck`)"
/// @return 404: `$ErrorBody` "No such room (`no such game`), chair (`no such seat`) or deck (`no such deck`)"
/// @return 409: `$ErrorBody` "The game has started, a ranked, lab, Tower, Adventure or challenge table (`this table's decks are fixed`), someone sits in the chair, the room's list or the chair's bridge changed meanwhile (`the table's list changed`, `the chair changed`), or a deck holds a card blocked here or does not keep to the room's list"
/// @return 413: `$ErrorBody` "The decks of this table together are too long"
/// @return 429: `$ErrorBody` "More than 30 changes by this account in a minute"
/// @return 503: `$ErrorBody` "The account store, the gateway's database or the card catalog is unavailable"
pub(crate) async fn set(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path((id, seat)): Path<(String, usize)>,
    body: Bytes,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    if !state.chair_limiter.allow(&format!("decks:{account_id}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    // Read only now: a stranger's megabyte stays the bytes it came as.
    let body: ChairDecksBody = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "choose one deck source"))?;
    if body.decks.len() > baylee_protocol::decksets::MAX {
        return Err(err(StatusCode::BAD_REQUEST, "too many decks for one chair"));
    }
    // Asked before a deck is read, so that a caller with nothing to arrange
    // costs no more than this; and again below, where it counts.
    let (brought, terms) = may_arrange(&state, &id, seat, &account_id)?;
    let taken_back = body.decks.is_empty();
    let mut decks = named(&state, &account_id, body.decks).await?;
    // Nothing from the host is the deck the chair's bridge came with. It may
    // be another player's, so nothing is asked of it here that the host could
    // read an answer to: the listing marks the chair as it does after a new
    // list, and its own ready and the start hold the deck to everything.
    if let Some(deck) = brought.clone().filter(|_| taken_back) {
        decks.push(match loaded_deck(&deck) {
            Ok(cards) => Pooled::read(*deck, cards),
            Err(_) => Pooled::from(*deck),
        });
    }
    let guard = if decks.is_empty() {
        None
    } else {
        room_list::guard(&state, &id).await?
    };
    let facts = room_list::review_facts(&state, guard.as_ref()).await;
    for one in &decks {
        one.judge(&terms, facts.as_ref());
    }
    if let Some(guard) = guard.as_ref().filter(|_| !taken_back) {
        for one in &decks {
            match one.loaded() {
                Some(cards) => guard.admit_read(&one.deck, cards)?,
                None => guard.admit(&one.deck)?,
            }
        }
    }
    {
        let mut lobby = state.lobby.lock();
        arranged(&lobby, &id, seat, &account_id)?;
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        // The rules can have changed while the decks were read. Their new
        // form is met at the start in any case; here it is a plain answer.
        if !decks.is_empty() {
            room_list::same_rules(game, guard.as_ref())?;
        }
        super::game_types::admit(&headers, game)?;
        // A returned list belongs to the chair's bridge. Only the lists
        // just supplied by this caller can be named on this request.
        if !taken_back
            && game
                .setup
                .game_type
                .as_ref()
                .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
        {
            for deck in decks.iter().filter_map(Pooled::loaded) {
                super::game_types::check_emperor_deck(deck)?;
            }
        }
        holds(game, seat, &decks)?;
        if game.setup.modes.same_deck {
            return Err(err(StatusCode::CONFLICT, "the table plays the host's deck"));
        }
        let chair = &mut game.seats[seat];
        if taken_back && chair.brought != brought {
            return Err(err(StatusCode::CONFLICT, "the chair changed"));
        }
        let own = brought
            .as_ref()
            .is_none_or(|deck| deck.account_id == account_id);
        chair.give_set(decks);
        chair.mcp_offer = None;
        // An agent may replace the deck it uploaded, and none of the host's.
        chair.mcp_upload = brought.filter(|_| taken_back).map(|deck| deck.id);
        chair.said_ready = false;
        if let Some(delegate) = chair.delegate.as_mut().filter(|delegate| delegate.mcp) {
            delegate.ready = false;
        }
        // Only whoever chose a deck says that its cards may be named.
        let confirmed = (!taken_back || own).then_some(seat);
        game.review_decks(facts.as_ref(), confirmed);
    }
    state.lobby_moved();
    Ok(Json(listing(&state, &account_id).await))
}

/// Refuses decks for the chair at `seat` that make the room's too long
/// together ([`MAX_ROOM_TEXT`]).
fn holds(
    game: &crate::lobby::LobbyGame,
    seat: usize,
    decks: &[Pooled],
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let others = game
        .seats
        .iter()
        .filter(|chair| chair.seat != seat)
        .map(crate::lobby::LobbySeat::deck_text);
    let given = decks.iter().map(|one| pool::text_of(&one.deck));
    let brought = game
        .seats
        .get(seat)
        .and_then(|chair| chair.brought.as_deref());
    let stays = brought.map(pool::text_of);
    if others.chain(given).chain(stays).sum::<usize>() > MAX_ROOM_TEXT {
        return Err(err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "the decks of this table are too long together",
        ));
    }
    Ok(())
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

/// The deck a chair's bridge brought, and the table's terms for one that
/// comes.
type Arranged = (Option<Box<Deck>>, Terms);

/// [`arranged`] for a caller that holds no lobby lock.
fn may_arrange(
    state: &Shared,
    id: &str,
    seat: usize,
    account: &str,
) -> Result<Arranged, (StatusCode, Json<ErrorBody>)> {
    let lobby = state.lobby.lock();
    arranged(&lobby, id, seat, account)?;
    let game = lobby
        .games
        .get(id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    let brought = game.seats.get(seat).and_then(|chair| chair.brought.clone());
    Ok((brought, game.terms()))
}

/// The decks a body names, each read and checked like a single one.
async fn named(
    state: &Shared,
    account: &str,
    named: Vec<NamedDeck>,
) -> Result<Vec<Pooled>, (StatusCode, Json<ErrorBody>)> {
    // One query for the stored ones, whoever's they are; whose they are is
    // asked of each below.
    let known = store::decks_by_id(&state.db, named.iter().filter_map(|n| n.deck_id.clone()))
        .await
        .map_err(|e| db_down(&e))?;
    let now = time::OffsetDateTime::now_utc();
    let mut seen = BTreeSet::new();
    let mut decks = Vec::with_capacity(named.len());
    for one in named {
        decks.push(match (one.deck_id, one.submitted_deck) {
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
                if !deck.account_id.is_empty() {
                    owned(deck, account)?;
                }
                let cards = loaded_deck(deck)?;
                state.blocks.check_loaded(&cards, now)?;
                Pooled::read(deck.clone(), cards)
            }
            (None, Some(lent)) => {
                let (_, deck) = chosen(state, account, None, Some(lent))
                    .await?
                    .ok_or_else(|| err(StatusCode::BAD_REQUEST, "choose one deck source"))?;
                let cards = loaded_deck(&deck)?;
                Pooled::read(deck, cards)
            }
            _ => return Err(err(StatusCode::BAD_REQUEST, "choose one deck source")),
        });
    }
    // A single stored deck meets its printings' facts at the start. So does a
    // set, whole; here its host is told while still choosing.
    if decks.len() > 1 {
        let refs: Vec<_> = decks
            .iter()
            .filter_map(|one| one.loaded().map(AsRef::as_ref))
            .collect();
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
#[derive(Clone, Serialize)]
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

/// The shelf's verdicts, kept: some four hundred decks are read for them.
/// The shelf changes with a build and before the gateway answers anybody
/// (`precons::sync`), so they stand until the catalog's table moves on.
#[derive(Default)]
pub(crate) struct ShelfVerdicts(tokio::sync::Mutex<Option<Judged>>);

/// The verdicts by one table of the catalog.
struct Judged {
    facts: Option<Weak<PoolFacts>>,
    illegal: Vec<ShelfVerdict>,
}

impl Judged {
    fn is_by(&self, facts: Option<&Arc<PoolFacts>>) -> bool {
        self.facts.as_ref().map(Weak::as_ptr) == facts.map(Arc::as_ptr)
    }
}

/// The shelf's decks that break their own format's rules now. Whoever asks
/// while they are worked out waits for that one answer.
async fn illegal_on_the_shelf(
    state: &Shared,
) -> Result<Vec<ShelfVerdict>, (StatusCode, Json<ErrorBody>)> {
    let facts = state.pool_table().await;
    let mut kept = state.shelf_verdicts.0.lock().await;
    if let Some(judged) = kept.as_ref().filter(|judged| judged.is_by(facts.as_ref())) {
        return Ok(judged.illegal.clone());
    }
    let shelf = store::shared_decks(&state.db)
        .await
        .map_err(|e| db_down(&e))?;
    let by = facts.as_ref().map(Arc::downgrade);
    // Off the runtime, as `GET /decks` reads the same verdicts.
    let illegal = tokio::task::spawn_blocking(move || illegal_of(shelf, facts.as_deref()))
        .await
        .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "closing down"))?;
    *kept = Some(Judged {
        facts: by,
        illegal: illegal.clone(),
    });
    Ok(illegal)
}

/// Those of `shelf` that break their own format's rules.
fn illegal_of(shelf: Vec<Deck>, facts: Option<&PoolFacts>) -> Vec<ShelfVerdict> {
    shelf
        .into_iter()
        // Nothing to keep to, and by far the most of them: the retail decks.
        .filter(|deck| deck.format != FREEFORM)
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

    /// The host's word counts in an ordinary waiting room and for a chair no
    /// person sits in; a table made by somebody else has its decks.
    #[test]
    fn the_host_chooses_for_an_ai_and_at_no_table_whose_decks_are_fixed() {
        use crate::lobby::{HostedChair, Lobby, LobbyGame, LobbySeat};
        let asked = |change: &dyn Fn(&mut LobbyGame)| {
            let mut game = LobbyGame::blank("table".into(), 1);
            game.host = Some("host".into());
            game.seats = vec![LobbySeat::open(0), LobbySeat::open(1)];
            change(&mut game);
            let mut lobby = Lobby::default();
            lobby.games.insert("table".into(), game);
            arranged(&lobby, "table", 1, "host")
                .err()
                .map(|(status, _)| status)
        };
        let fixed = Some(StatusCode::CONFLICT);
        assert_eq!(asked(&|_| {}), None, "an open chair, before its AI comes");
        let hosted = |game: &mut LobbyGame| {
            game.seats[1].hosted = Some(HostedChair {
                order: "order".into(),
                host: "agent".into(),
                profile: "model".into(),
                label: "Model".into(),
                vendor: "vendor".into(),
                model: "model".into(),
                note: None,
            });
        };
        assert_eq!(asked(&hosted), None, "a hosted model's");
        assert_eq!(asked(&|game| game.challenge = Some([7; 16])), fixed);
        assert_eq!(
            asked(&|game| game.lab = Some(Box::new(crate::lab::LabTable::for_a_test()))),
            fixed
        );
        assert_eq!(
            asked(&|game| {
                game.ranked = Some(crate::ranked::Binding::single_host(uuid::Uuid::now_v7()));
            }),
            fixed
        );
        assert_eq!(
            asked(&|game| {
                game.execution = Some(baylee_protocol::execution::Identity::native(
                    baylee_protocol::execution::Variant::Tower,
                    baylee_build::short(),
                    baylee_build::COMMIT,
                    1,
                ));
            }),
            fixed
        );
        assert_eq!(
            asked(&|game| game.seats[1].account_id = Some("guest".into())),
            fixed,
            "a person's"
        );
        assert_eq!(asked(&|game| game.state = LobbyState::Playing), fixed);
    }

    /// A megabyte of empty decks is a third of a million of them.
    #[test]
    fn a_body_is_read_no_further_than_one_deck_too_many() {
        let body = |decks: &str| {
            serde_json::from_str::<ChairDecksBody>(&format!("{{\"decks\":[{decks}]}}"))
        };
        let many = vec!["{}"; 300_000].join(",");
        let read = body(&many).expect("read to its end");
        assert_eq!(read.decks.len(), baylee_protocol::decksets::MAX + 1);
        assert!(read.decks.capacity() < 64);
        assert_eq!(body("{},{}").ok().map(|body| body.decks.len()), Some(2));
        assert!(body("{},7").is_err());
        assert!(
            body(&format!("{many},]")).is_err(),
            "what is left is still read"
        );
    }

    /// The room's own bound: the chair asked about counts with what it is
    /// given and not with what it had.
    #[test]
    fn the_decks_of_one_room_are_bounded_together() {
        use crate::lobby::{LobbyGame, LobbySeat};
        let deck = |bytes: usize| Deck {
            id: "deck".into(),
            account_id: String::new(),
            kind: "house".into(),
            name: "deck".into(),
            format: FREEFORM.into(),
            description: None,
            origin: None,
            version: 1,
            cards: vec!["x".repeat(bytes)],
            sideboard: Vec::new(),
            commanders: Vec::new(),
            sleeve: None,
            playmat: None,
            updated_at: 0,
            offered: true,
        };
        let mut game = LobbyGame::blank("table".into(), 1);
        game.seats = vec![LobbySeat::open(0), LobbySeat::open(1)];
        game.seats[0].give_set(vec![deck(MAX_ROOM_TEXT / 4), deck(MAX_ROOM_TEXT / 4)]);
        game.seats[1].give_deck("had".into(), deck(MAX_ROOM_TEXT));
        // Beside the names and formats, which count as well.
        let half = || Pooled::from(deck(MAX_ROOM_TEXT / 2 - 100));
        let too_long = |game: &LobbyGame, decks: &[Pooled]| {
            holds(game, 1, decks).err().map(|(status, _)| status)
        };
        assert_eq!(too_long(&game, &[half()]), None);
        let refused = Some(StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(too_long(&game, &[half(), deck(100).into()]), refused);
        let mut told = deck(0);
        told.description = Some("x".repeat(100));
        assert_eq!(too_long(&game, &[half(), told.into()]), refused);
        // What the chair's bridge brought stays beside what it is given.
        game.seats[1].brought = Some(Box::new(deck(100)));
        assert_eq!(too_long(&game, &[half()]), refused);
    }
}
