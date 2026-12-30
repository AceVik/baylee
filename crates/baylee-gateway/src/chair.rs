//! A host's chair for a seat bridge: a language model at its table
//! (`docs/protocol.md` §"A host's chair for a seat bridge").
//!
//! A seat bridge (`baylee-seat join`) used to sit down as a guest, so a
//! gateway that takes no guests (auth mode `central`) or one whose guest cap
//! is reached seated none.
//! Now the host's client asks for a **chair ticket** for one open chair of
//! the room it hosts, and hands it to the bridge it starts on the bridge's
//! stdin. The bridge redeems it and sits in that chair as the host's
//! delegate: no account is made, the room lists the chair as the host's
//! (`delegated_by`), the game's record names the host as the one who
//! answers for it (`game_record_seat.delegated_by`), and the chair goes when
//! the host leaves the room or its account is deleted.
//!
//! A chair ticket is a [`wsticket`] grant in a store of its own:
//!
//! - **asked for** by a host signed in to an account (a guest may not hand
//!   a chair on: a guest is what the guest switches exist to bound), for an
//!   open person's chair of a waiting room it hosts;
//! - **Off where the operator says** (`BAYLEE_CHAIR_TICKETS=off`): neither
//!   asked for nor redeemed, `403` [`SWITCHED_OFF`];
//! - **only a language model's chair**: the delegate's name must carry
//!   [`DELEGATE_PREFIX`], so a host cannot seat a person on its word;
//! - **random** (256 bits), kept only as its SHA-256 and looked up by that
//!   hash, so no comparison ever runs over the secret itself;
//! - **single use**, spent the moment it is presented whether or not the
//!   chair is still there to take;
//! - **bound** to its room, its chair and its host: a ticket for chair 2
//!   opens no chair 3, and one whose host has left the room, handed it on or
//!   been deleted opens nothing (checked at the redemption, and the host's
//!   unspent tickets are dropped as it goes);
//! - **short-lived**: [`DEFAULT_SECS`] unless `BAYLEE_CHAIR_TICKET_SECS`
//!   says otherwise (1..=600);
//! - **never logged and never in an address**: the host gets it in a JSON
//!   answer, the bridge shows it as `Authorization: Bearer`;
//! - **rate-limited**: [`LIMIT_TRIES`] tickets per host and [`LIMIT_TRIES`]
//!   redemptions per address in [`LIMIT_WINDOW`], and at most
//!   [`wsticket::PER_HOLDER`] unspent per host.
//!
//! The bridge then has a seat token and nothing else, so its other calls
//! take that: [`ready`] (its mind answered its check, so the chair may
//! play; the room does not start before), [`status`] (is the game on, at
//! what pace), [`leave`] (give the chair back before the game) and its
//! game's bug report (`report::post_chair_report`, under the host's
//! pseudonym, with that game's record). The host takes the chair back
//! the way it arranges any chair (`POST …/seats/{seat}`, `kind`), which
//! empties it and ends its seat token.

use crate::{
    DeckBody, ErrorBody, Shared, TICKET_REFUSED, auth, authed_session, bearer_token, err, lobby,
    rate_limit_ip,
    routes::{SeatGrant, TicketGrant},
    seat_of_token, store, validate_deck, wsticket,
};
use axum::{
    Json,
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

mod mcp;
mod offer;
pub(crate) use offer::{McpOffer, Proposal, change as offer_mcp};
mod mcp_setup;
pub(crate) use mcp::restore as restore_mcp;
pub(crate) use mcp::retired as retired_mcp;
pub(crate) use mcp::{Reservation as McpReservation, reserve as reserve_mcp};
pub(crate) use mcp_setup::{set_deck as mcp_deck, set_profile as mcp_profile};

/// How long an unspent chair ticket lives when `BAYLEE_CHAIR_TICKET_SECS`
/// says nothing: long enough for a client to start a bridge and the bridge
/// to choose its mind, short enough that a copy left behind is dead.
pub const DEFAULT_SECS: u64 = 120;

/// The window [`LIMIT_TRIES`] counts in.
pub const LIMIT_WINDOW: Duration = Duration::from_secs(60);

/// Chair tickets one host may ask for, and redemptions one address may
/// try, in [`LIMIT_WINDOW`]. A host seating eight chairs and changing its
/// mind about each a few times stays far below it.
pub const LIMIT_TRIES: usize = 30;

/// Why nobody is handed a chair ticket where the operator switched them
/// off (`BAYLEE_CHAIR_TICKETS=off`).
pub const SWITCHED_OFF: &str = "this gateway hands no chair to a seat bridge";

/// What a delegate's name must begin with: a host's word seats a language
/// model and nothing else, and the table must see that no person sits there
/// (the seat bridge's `Disclosure::Llm`). A host who could seat any name
/// could seat a friend under a person's name with no account, key or guest
/// seat.
pub const DELEGATE_PREFIX: &str = "LLM-";

/// Whether `name` may be a delegate's: the display-name rule, and the
/// language model's prefix with something after it.
#[must_use]
pub fn delegate_name(name: &str) -> bool {
    auth::valid_display_name(name)
        && !mcp::is_name(name)
        && name
            .strip_prefix(DELEGATE_PREFIX)
            .is_some_and(|rest| !rest.is_empty())
}

/// The other machines' prefixes a lab table's chair also takes (`lab.rs`):
/// a lab table seats no person, so a trained net (`NET-`), the house over a
/// socket (`HOUSE-`) or a test script (`TEST-`) may sit there too, each
/// under the name that says what it is.
pub const LAB_PREFIXES: [&str; 3] = ["NET-", "HOUSE-", "TEST-"];

/// Whether `name` may be a lab table's delegate and nobody else's.
#[must_use]
pub fn lab_delegate_name(name: &str) -> bool {
    auth::valid_display_name(name)
        && !mcp::is_name(name)
        && LAB_PREFIXES.iter().any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|rest| !rest.is_empty())
        })
}

/// Whether `name` may sit at room `id` as a delegate: a language model's
/// anywhere, another machine's at a lab table only. Answers whether it is a
/// lab table's name alone. Read before the ticket is spent, so a refused
/// name spends none; a room never becomes a lab table.
fn admitted_name(
    state: &Shared,
    id: &str,
    name: &str,
) -> Result<bool, (StatusCode, Json<ErrorBody>)> {
    if delegate_name(name) {
        return Ok(false);
    }
    let lab_room = state
        .lobby
        .lock()
        .games
        .get(id)
        .is_some_and(|game| game.lab.is_some());
    if lab_room && lab_delegate_name(name) {
        Ok(true)
    } else {
        Err(err(StatusCode::BAD_REQUEST, NAME_REFUSED))
    }
}

/// Why a delegate's name is refused.
const NAME_REFUSED: &str = "a seat bridge sits under a language model's name (LLM-…)";

/// Why a guest is not handed a chair ticket.
pub const GUEST_REFUSED: &str =
    "a guest cannot hand a chair to a seat bridge; sign in with an account";

/// Asking for a seat bridge's chair (`POST /lobby/games/{id}/chairs/{seat}/ticket`),
/// as the room's host: `{ticket, expires_in}`.
///
/// @route POST /lobby/games/{id}/chairs/{seat}/ticket
/// @scope public
/// @summary Hand a chair to a seat bridge
/// @description The room's host, signed in to a registered account, asks
/// for a chair ticket for one open person's chair, and hands it to the seat
/// bridge it starts (never in an address). The bridge sits down with it
/// (`POST …/chairs/{seat}/redeem`) as the host's delegate. Single use,
/// bound to this room, chair and host, and dropped when the host leaves or
/// hands the room on. Refused on a gateway that hands no chair to a bridge
/// (`BAYLEE_CHAIR_TICKETS=off`) before the session is read.
/// @tag Chairs
/// @operation-id `mint_chair_ticket`
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @path-param seat: usize "The chair, counted from 0"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`); this gateway hands no chair to a seat bridge, the caller is a guest, or it is not the room's host"
/// @return 404: `$ErrorBody` "No such room (`no such game`) or chair (`no such seat`)"
/// @return 409: `$ErrorBody` "The game has started, the chair is not an open person's chair, or the caller was shown this table's hidden cards as an administrator"
/// @return 429: `$ErrorBody` "More than 30 chair tickets asked for by this host in a minute"
/// @return 503: `$ErrorBody` "The account store is unavailable, or too many chairs are being handed over"
pub(crate) async fn mint(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path((id, seat)): Path<(String, usize)>,
) -> Result<Json<TicketGrant>, (StatusCode, Json<ErrorBody>)> {
    if !state.chair_tickets_enabled {
        return Err(err(StatusCode::FORBIDDEN, SWITCHED_OFF));
    }
    let session = authed_session(&state, &headers).await?;
    if session.guest {
        return Err(err(StatusCode::FORBIDDEN, GUEST_REFUSED));
    }
    let host = session.account_id;
    if !state.chair_limiter.allow(&format!("mint:{host}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    // A seat bridge is replaced with a release: such a table is not opened
    // while one waits for the last of them.
    updating(&state)?;
    let ticket = hand_over(
        &state.lobby.lock(),
        &state.chair_tickets,
        &id,
        seat,
        host,
        None,
        Instant::now(),
    )?;
    Ok(Json(TicketGrant {
        ticket,
        expires_in: state.chair_tickets.ttl().as_secs(),
    }))
}

/// Issues a ticket for chair `seat` of room `id`, from `host`, while the
/// lobby is held: checked and issued under one lock, so a host leaving the
/// room (which revokes its tickets after the lobby moved) can never come
/// between the check and the ticket and leave a ticket its revocation
/// missed. The lock order is the lobby's first, then the store's, and
/// nothing takes them the other way round.
///
/// `order` is a hosted model's order (`seathost.rs`), whose chair is marked
/// for it already: the ticket is then for that chair while it holds the
/// order, not for an open one.
pub(crate) fn hand_over(
    lobby: &lobby::Lobby,
    tickets: &wsticket::Tickets,
    id: &str,
    seat: usize,
    host: String,
    order: Option<String>,
    now: Instant,
) -> Result<String, (StatusCode, Json<ErrorBody>)> {
    let game = lobby
        .games
        .get(id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    if !game.hosted_by(&host) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "only the host hands a chair to a seat bridge",
        ));
    }
    match &order {
        Some(order) => ordered_chair(game, seat, order, &host).map(drop)?,
        None => open_chair(game, seat, &host).map(drop)?,
    }
    let grant = wsticket::Grant::Chair {
        game_id: id.to_string(),
        seat,
        central_session: game
            .seats
            .iter()
            .find(|chair| chair.account_id.as_ref() == Some(&host))
            .and_then(|chair| chair.central_session.clone()),
        host,
        order,
    };
    tickets.issue(grant, now).map_err(|wsticket::Full| {
        tracing::warn!("the chair ticket store is full");
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "too many chairs are being handed over",
        )
    })
}

/// Refuses a language model's chair while a newer release waits for the last
/// tables with one, so that whoever arranges the table hears it now and not
/// when they start it.
pub(crate) fn updating(state: &Shared) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if crate::keep::closed_to_new(state) {
        return Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            crate::admission::UPDATING,
        ));
    }
    Ok(())
}

/// The chair `seat` of `game` when the hosted model ordered as `order` may
/// sit there now for `by`: the chair still holds that order, nobody sits in
/// it yet, the room is still being arranged, and `by` has not seen its hidden
/// cards.
pub(crate) fn ordered_chair<'a>(
    game: &'a lobby::LobbyGame,
    seat: usize,
    order: &str,
    by: &str,
) -> Result<&'a lobby::LobbySeat, (StatusCode, Json<ErrorBody>)> {
    if game.state != lobby::LobbyState::Waiting {
        return Err(err(StatusCode::CONFLICT, "game already started"));
    }
    game.refuse_who_saw(by)?;
    let chair = game
        .seats
        .get(seat)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such seat"))?;
    let holds = chair
        .hosted
        .as_ref()
        .is_some_and(|hosted| hosted.standing() && hosted.order == order);
    if !holds || chair.account_id.is_some() || chair.delegate.is_some() {
        return Err(err(
            StatusCode::CONFLICT,
            "that chair no longer waits for this model",
        ));
    }
    Ok(chair)
}

/// The chair `seat` of `game` when a seat bridge could sit there now for `by`:
/// a person's chair nobody sits in, at a room still being arranged whose hidden
/// cards `by` has not seen.
pub(crate) fn open_chair<'a>(
    game: &'a lobby::LobbyGame,
    seat: usize,
    by: &str,
) -> Result<&'a lobby::LobbySeat, (StatusCode, Json<ErrorBody>)> {
    if game.state != lobby::LobbyState::Waiting {
        return Err(err(StatusCode::CONFLICT, "game already started"));
    }
    game.refuse_who_saw(by)?;
    let chair = game
        .seats
        .get(seat)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such seat"))?;
    if chair.kind != lobby::SeatKind::Human || chair.occupied() {
        return Err(err(StatusCode::CONFLICT, "that seat is not open"));
    }
    Ok(chair)
}

/// What a seat bridge sits down with.
///
/// @description The name the chair sits under, and the deck it plays.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct RedeemBody {
    /// @description The name the chair sits under: `LLM-` and something
    /// after it, under the display-name rule.
    /// @internal
    /// The name the chair sits under (`LLM-…`), under the display-name rule.
    display_name: String,
    /// @description The deck it plays, as `POST /decks` takes one; a deck
    /// the host already gave the chair wins over it.
    /// @internal
    /// The deck it plays, as `POST /decks` takes one. Kept with the chair
    /// and nowhere else: the bridge has no account to keep it under.
    deck: DeckBody,
}

/// What a seat bridge is answered when it sits down.
///
/// @description The chair the seat bridge now holds, and the pace the
/// table plays at.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ChairGrant {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description Seconds a player has for each decision at this table;
    /// 0 for no decision clock.
    decide_secs: u32,
    #[serde(flatten)]
    pub(crate) grant: SeatGrant,
}

/// A seat bridge sitting down on its host's ticket
/// (`POST /lobby/games/{id}/chairs/{seat}/redeem`, the ticket as
/// `Authorization: Bearer`): `{game_id, seat, seat_token, decide_secs}`.
///
/// Needs no session, so no guest account and no guest seat: the host
/// vouched for the chair.
///
/// @route POST /lobby/games/{id}/chairs/{seat}/redeem
/// @scope public
/// @summary Sit down on a host's chair ticket
/// @description A seat bridge sits in the chair its host's ticket names, as
/// that host's delegate: no account is made, and the listing shows the
/// chair under the bridge's name with the host's handle beside it. The
/// ticket, as `Authorization: Bearer`, is spent whether or not the chair is
/// still there; the body is checked first, so a malformed one does not
/// spend it. The chair is ready once the bridge says so
/// (`POST …/chair/ready`).
/// @tag Chairs
/// @operation-id `redeem_chair_ticket`
/// @security `chairTicket`
/// @path-param id: String "The room's game id"
/// @path-param seat: usize "The chair the ticket was asked for"
/// @return 400: `$ErrorBody` "The name is not a language model's (`LLM-…`), or the deck is not one `POST /decks` would take"
/// @return 401: `$ErrorBody` "No ticket, or one that opens nothing: unknown, spent, expired, for another chair, or its host's session ended (`ticket expired or used`)"
/// @return 403: `$ErrorBody` "This gateway hands no chair to a seat bridge, or the host who handed the chair over no longer hosts the room"
/// @return 404: `$ErrorBody` "No such room (`no such game`) or chair (`no such seat`)"
/// @return 409: `$ErrorBody` "The game has started, the chair was taken meanwhile (or no longer waits for this hosted model), or its host was shown this table's hidden cards as an administrator"
/// @return 429: `$ErrorBody` "More than 30 redemptions from this address in a minute"
pub(crate) async fn redeem(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path((id, seat)): Path<(String, usize)>,
    Json(body): Json<RedeemBody>,
) -> Result<Json<ChairGrant>, (StatusCode, Json<ErrorBody>)> {
    // `BAYLEE_CHAIR_TICKETS=off` stops a host's own bridges; a hosted
    // model's ticket, which the gateway minted, is checked below.
    let ip = rate_limit_ip(&state.trusted_proxies, addr.ip(), &headers);
    if !state.chair_limiter.allow(&format!("redeem:{ip}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    // The body is checked before the ticket is spent: a malformed one says
    // nothing about the ticket, and the bridge that sent it may send a
    // better one with the same ticket.
    let lab_only = admitted_name(&state, &id, &body.display_name)?;
    validate_deck(&body.deck)?;
    let ticket =
        bearer_token(&headers).ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    let door = wsticket::Door::Chair {
        game_id: id.clone(),
        seat,
    };
    let grant = state
        .chair_tickets
        .consume(ticket, &door, Instant::now())
        .map_err(|why| {
            tracing::debug!(?why, "a chair ticket opened nothing");
            // Switched off, a ticket that opened nothing was no hosted
            // model's either: the switch is the answer.
            if state.chair_tickets_enabled {
                err(StatusCode::UNAUTHORIZED, TICKET_REFUSED)
            } else {
                err(StatusCode::FORBIDDEN, SWITCHED_OFF)
            }
        })?;
    let wsticket::Grant::Chair {
        host,
        order,
        central_session,
        ..
    } = grant
    else {
        return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
    };
    if order.is_none() && !state.chair_tickets_enabled {
        return Err(err(StatusCode::FORBIDDEN, SWITCHED_OFF));
    }
    if crate::routes::seat_socket::account_capability(&state, &host, central_session.as_deref())
        .await
        .is_none()
    {
        return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
    }
    let deck = delegated_deck(&host, body.deck);
    let guard = crate::routes::room_list::guard(&state, &id).await?;
    let facts = crate::routes::room_list::review_facts(&state, guard.as_ref()).await;
    let seat_token = auth::new_token();
    let decide_secs = {
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        crate::routes::game_types::admit(&headers, game)?;
        // The host's word holds while it hosts: one that left, handed the
        // room on or was deleted since vouches for nothing.
        if !game.hosted_by(&host) {
            return Err(err(
                StatusCode::FORBIDDEN,
                "the host who handed this chair over no longer hosts the room",
            ));
        }
        if lab_only && game.lab.is_none() {
            return Err(err(StatusCode::BAD_REQUEST, NAME_REFUSED));
        }
        match &order {
            Some(order) => ordered_chair(game, seat, order, &host).map(drop)?,
            None => open_chair(game, seat, &host).map(drop)?,
        }
        let decide_secs = game.house_rules.decision_timeout_secs;
        check_brought_deck(game, seat, &deck)?;
        let chair = &mut game.seats[seat];
        // A bridge's own deck comes through this door, and a table's list
        // stands at it as at every other.
        if !game.setup.modes.same_deck
            && !chair.assigned()
            && let Some(guard) = &guard
        {
            guard.admit(&deck)?;
        }
        game.places.vacate(seat);
        chair.mcp_offer = None;
        chair.delegate = Some(lobby::Delegate {
            mcp: false,
            by: host,
            name: body.display_name,
            // Not before the bridge says its mind answered (`ready`).
            ready: false,
            reported: false,
        });
        // The host may have chosen a saved deck while this bridge was
        // starting. Its ticket hands over that chair, including that deck;
        // the bridge's acceptance deck is only the fallback.
        chair.brought = Some(Box::new(deck.clone()));
        if !game.setup.modes.same_deck && !chair.assigned() {
            chair.give_deck(deck.name.clone(), deck);
        }
        chair.seat_token_hash = Some(auth::token_hash(&seat_token));
        chair.central_session = central_session;
        game.review_decks(facts.as_ref(), Some(seat));
        decide_secs
    };
    state.lobby_moved();
    Ok(Json(ChairGrant {
        grant: SeatGrant::ordinary(id, seat, seat_token),
        decide_secs,
    }))
}

/// The submitted list is only used when the host left the choice open.
fn check_brought_deck(
    game: &crate::LobbyGame,
    seat: usize,
    deck: &store::Deck,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if !game.seats[seat].assigned() {
        crate::routes::game_types::check_deck(&game.setup, deck)?;
    }
    Ok(())
}

/// The deck a seat bridge brought, as the chair keeps it: in memory, in
/// the host's name (it answers for the chair), never in the database.
fn delegated_deck(host: &str, body: DeckBody) -> store::Deck {
    let commanders = body.commander_names();
    let format = body
        .format
        .unwrap_or_else(|| baylee_cards::decks::format_of(&commanders).to_string());
    store::Deck {
        id: auth::new_id(),
        account_id: host.to_string(),
        kind: baylee_db::entity::deck::KIND_ACCOUNT.to_string(),
        name: body.name,
        format,
        description: None,
        origin: None,
        version: 1,
        cards: body.cards,
        sideboard: body.sideboard,
        commanders,
        // No pictures: a bridge has no account that could have uploaded
        // one (`check_pictures`).
        sleeve: None,
        playmat: None,
        updated_at: auth::now_secs(),
        offered: true,
    }
}

/// The chair a request's seat token holds at `id`: the game's lobby entry
/// and the chair's number.
pub(crate) fn by_seat_token<'a>(
    lobby: &'a mut lobby::Lobby,
    id: &str,
    headers: &HeaderMap,
) -> Result<(&'a mut lobby::LobbyGame, usize), (StatusCode, Json<ErrorBody>)> {
    let token = bearer_token(headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing bearer token"))?;
    let game = lobby
        .games
        .get_mut(id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    let seat = seat_of_token(game, token)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid seat token"))?;
    Ok((game, seat))
}

/// A chair's own view of its room (`GET /lobby/games/{id}/chair`, the seat
/// token as `Authorization: Bearer`): `{game_id, seat, state, decide_secs}`.
/// What a seat bridge with no session waits for the start with, and asks
/// whether its room has closed.
///
/// @route GET /lobby/games/{id}/chair
/// @scope public
/// @summary A chair's own view of its room
/// @description What a seat bridge, which has a seat token and no session,
/// waits for the start with: whether the game is on, at what pace, whether
/// its chair is ready, and the deck it will play. `401` once the token
/// opens nothing (the host took the chair back, or left).
/// @tag Chairs
/// @operation-id `chair_status`
/// @security `seatToken`
/// @path-param id: String "The game's id"
/// @return 401: `$ErrorBody` "No seat token, or one that is not this game's any more (`ticket expired or used`, `invalid seat token`)"
/// @return 404: `$ErrorBody` "No such game"
pub(crate) async fn status(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ChairStatus>, (StatusCode, Json<ErrorBody>)> {
    crate::routes::seat_socket::authorize_seat_bearer(&state, &id, &headers).await?;
    let mut lobby = state.lobby.lock();
    let (game, seat) = by_seat_token(&mut lobby, &id, &headers)?;
    Ok(Json(ChairStatus {
        mcp_table: game.seats[seat]
            .delegate
            .as_ref()
            .filter(|delegate| delegate.mcp)
            .map(|_| mcp_setup::table(game)),
        mcp_deck_blocked: game.seats[seat].off_list
            && game.seats[seat]
                .delegate
                .as_ref()
                .is_some_and(|delegate| delegate.mcp),
        mcp_deck_locked: game.setup.modes.same_deck
            || game.seats[seat].mcp_deck_locked()
                && game.seats[seat]
                    .delegate
                    .as_ref()
                    .is_some_and(|delegate| delegate.mcp),
        game_id: id,
        seat,
        state: match game.state {
            lobby::LobbyState::Waiting => "waiting",
            lobby::LobbyState::Playing => "playing",
            lobby::LobbyState::Over => "over",
        },
        decide_secs: game.house_rules.decision_timeout_secs,
        ready: game.seat_ready(&game.seats[seat]),
        rules_format: game.preset.as_ref().map(|preset| match preset.format {
            baylee_core::preset::FormatId::Commander => "Commander",
            baylee_core::preset::FormatId::Highlander => "Highlander",
            baylee_core::preset::FormatId::Freeform => "Freeform",
            baylee_core::preset::FormatId::Custom => "Custom",
        }),
        // Only this chair's bearer can read its final deck. The public
        // listing still contains names, never another seat's card list.
        // A set is told by its names until one of it is drawn: a companion
        // waits for a named deck before it says ready.
        deck: if game.setup.modes.same_deck {
            game.shared_list().map(|list| ChairDeck {
                name: "Same deck".to_owned(),
                cards: list.cards,
                sideboard: list.sideboard,
                commanders: list.commanders,
            })
        } else {
            match &game.seats[seat].deck {
                Some(deck) => Some(ChairDeck {
                    name: deck.name.clone(),
                    cards: deck.cards.clone(),
                    sideboard: deck.sideboard.clone(),
                    commanders: deck.commanders.clone(),
                }),
                None if game.seats[seat].assigned() => Some(ChairDeck {
                    name: game.seats[seat].deck_name.clone(),
                    cards: Vec::new(),
                    sideboard: Vec::new(),
                    commanders: Vec::new(),
                }),
                None => None,
            }
        },
    }))
}

/// `GET /lobby/games/{id}/chair`.
///
/// @description A chair's own view of its room.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ChairStatus {
    /// @description The public table parameters for an authenticated MCP delegate.
    #[serde(skip_serializing_if = "Option::is_none")]
    mcp_table: Option<baylee_core::mcp::Table>,
    /// @description Whether the room's ban list currently refuses this MCP chair's deck.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    mcp_deck_blocked: bool,
    /// @description True when a host-assigned deck is protected from MCP replacement.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    mcp_deck_locked: bool,
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description Seconds a player has for each decision; 0 for no
    /// decision clock.
    decide_secs: u32,
    /// @description The deck the chair will play; `null` while it has
    /// none. While the room waits, a chair that draws one of several decks
    /// at the start has their names here and no cards.
    deck: Option<ChairDeck>,
    /// @description The game.
    game_id: String,
    /// @description Whether the chair is ready to start.
    ready: bool,
    /// @description The engine rules format after the table starts.
    rules_format: Option<&'static str>,
    /// @description The chair's seat number, counted from 0.
    seat: usize,
    /// @description `waiting` until the room starts, then `playing`, then
    /// `over`.
    /// @openapi enum: [waiting, playing, over]
    state: &'static str,
}

/// The deck a chair plays, as its own bearer may read it.
///
/// @description The deck a chair will play, as only that chair's bearer
/// may read it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ChairDeck {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description Main-deck lines (`N Card Name`, `docs/deck-format.md`).
    cards: Vec<String>,
    /// @description The deck's commanders, by name.
    commanders: Vec<String>,
    /// @description The deck's name.
    name: String,
    /// @description Sideboard lines, in the same form.
    sideboard: Vec<String>,
}

/// What a seat bridge says of its chair (`POST …/chair/ready`).
///
/// @description Whether the seat bridge's model is ready to play.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct ChairReadyBody {
    /// @description `true` (also when absent) says its mind answered its
    /// check; `false` takes it back.
    /// @internal
    /// Absent means ready.
    /// @openapi default: true
    #[serde(default = "yes")]
    ready: bool,
}

/// `serde` default for [`ChairReadyBody::ready`].
const fn yes() -> bool {
    true
}

/// A host's seat bridge saying its mind answered its check and the chair
/// may play (`POST /lobby/games/{id}/chair/ready`, the seat token as
/// `Authorization: Bearer`). Until it does, the room does not start: a
/// chair whose model cannot answer would lose its game to the clock.
///
/// @route POST /lobby/games/{id}/chair/ready
/// @scope public
/// @summary A seat bridge says its model is ready
/// @description A host's seat bridge says its mind answered its check, so
/// its chair may play; until it does the room does not start. The host
/// rearranging the table does not take it back. A person says ready with
/// their session (`POST /lobby/games/{id}/ready`).
/// @tag Chairs
/// @operation-id `chair_ready`
/// @security `seatToken`
/// @path-param id: String "The room's game id"
/// @return 204: "Said"
/// @return 401: `$ErrorBody` "No seat token, or one that is not this game's any more (`ticket expired or used`, `invalid seat token`)"
/// @return 403: `$ErrorBody` "The chair is a person's, not a seat bridge's"
/// @return 404: `$ErrorBody` "No such game"
/// @return 409: `$ErrorBody` "The game has already started"
pub(crate) async fn ready(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ChairReadyBody>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    crate::routes::seat_socket::authorize_seat_bearer(&state, &id, &headers).await?;
    {
        let mut lobby = state.lobby.lock();
        let (game, seat) = by_seat_token(&mut lobby, &id, &headers)?;
        if game.state != lobby::LobbyState::Waiting {
            return Err(err(StatusCode::CONFLICT, "game already started"));
        }
        let shared = game.setup.modes.same_deck;
        let playable = if shared {
            game.shared_seat().is_some_and(|s| !s.off_list)
        } else {
            game.seats[seat].assigned() && !game.seats[seat].off_list
        };
        let chair = &mut game.seats[seat];
        let Some(delegate) = chair.delegate.as_mut() else {
            return Err(err(
                StatusCode::FORBIDDEN,
                "a player says ready with their session, not their seat token",
            ));
        };
        if (delegate.mcp || shared) && body.ready && !playable {
            return Err(err(
                StatusCode::CONFLICT,
                "choose a legal deck for this chair",
            ));
        }
        delegate.ready = body.ready;
    }
    state.lobby_moved();
    Ok(StatusCode::NO_CONTENT)
}

/// A host's seat bridge giving its chair back before the game
/// (`POST /lobby/games/{id}/chair/leave`, the seat token as
/// `Authorization: Bearer`). A person leaves with their session
/// (`POST …/leave`); this is the delegate's only way out.
///
/// @route POST /lobby/games/{id}/chair/leave
/// @scope public
/// @summary A seat bridge gives its chair back
/// @description A host's seat bridge gives its chair back before the game,
/// which empties it and ends its seat token. A playing MCP chair can also
/// retire its capability and disconnect, keeping its disclosed roster name.
/// A person leaves with their
/// session (`POST /lobby/games/{id}/leave`).
/// @tag Chairs
/// @operation-id `chair_leave`
/// @security `seatToken`
/// @path-param id: String "The room's game id"
/// @return 204: "The waiting chair is open again or the playing MCP chair's capability has been retired"
/// @return 401: `$ErrorBody` "No seat token, or one that is not this game's any more (`ticket expired or used`, `invalid seat token`)"
/// @return 403: `$ErrorBody` "The chair is a person's, not a seat bridge's"
/// @return 404: `$ErrorBody` "No such game"
/// @return 409: `$ErrorBody` "The game has already started"
/// @return 503: `$ErrorBody` "The running game could not persist the MCP retirement. Retry this leave request with the same bearer."
pub(crate) async fn leave(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    let token = bearer_token(&headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing seat token"))?;
    let hash = auth::token_hash(token);
    if let Some(seat) = mcp::pending_retirement(&state, &id, &hash) {
        return mcp::persist_retirement(&state, &id, seat).await;
    }
    crate::routes::seat_socket::authorize_seat_bearer(&state, &id, &headers).await?;
    let retirement = {
        let mut lobby = state.lobby.lock();
        let (game, seat) = by_seat_token(&mut lobby, &id, &headers)?;
        let chair = &mut game.seats[seat];
        let Some(delegate) = chair.delegate.as_mut() else {
            return Err(err(
                StatusCode::FORBIDDEN,
                "a player leaves with their session, not their seat token",
            ));
        };
        if game.state == lobby::LobbyState::Waiting {
            let keep_deck = delegate.mcp && game.host.as_ref() == Some(&delegate.by);
            let upload = chair.mcp_upload.take();
            let deck = keep_deck.then(|| std::mem::take(&mut chair.deck)).flatten();
            let set = keep_deck.then(|| std::mem::take(&mut chair.pool));
            let deck_name = keep_deck.then(|| std::mem::take(&mut chair.deck_name));
            let review = chair.review.take();
            let off_list = chair.off_list;
            game.places.vacate(seat);
            chair.vacate();
            if let Some(name) = deck_name {
                chair.mcp_upload = upload;
                chair.deck = deck;
                chair.pool = set.unwrap_or_default();
                chair.review = review;
                chair.deck_name = name;
                chair.off_list = off_list;
            }
            None
        } else if game.ranked.is_none() && delegate.mcp {
            chair.mcp_retirement = chair.seat_token_hash.take();
            chair.socket_pending = None;
            chair.socket_owner = None;
            chair.socket_lost = Some(crate::auth::now_secs());
            delegate.ready = false;
            if let Some(link) = &game.engine {
                crate::routes::to_engine(link, mcp::left(seat));
            }
            Some(seat)
        } else {
            return Err(err(StatusCode::CONFLICT, "game already started"));
        }
    };
    crate::seathost::stop_unseated(&state);
    state.lobby_moved();
    if let Some(seat) = retirement {
        mcp::persist_retirement(&state, &id, seat).await
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

/// Drops the unspent chair tickets `host` handed out for room `id`: it left
/// the room or handed it on, and vouches for no chair there any more.
pub(crate) fn revoke(state: &Shared, id: &str, host: &str) {
    state.chair_tickets.revoke(|grant| {
        matches!(
            grant,
            wsticket::Grant::Chair { game_id, host: by, .. } if game_id == id && by == host
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(host: &str) -> lobby::Lobby {
        let mut game = lobby::LobbyGame::blank("g1".into(), 0);
        game.host = Some(host.into());
        game.seats = (0..3).map(lobby::LobbySeat::open).collect();
        game.seats[0].account_id = Some(host.into());
        let mut lobby = lobby::Lobby::default();
        lobby.games.insert("g1".into(), game);
        lobby
    }

    /// Checked and issued under one hold of the lobby: a ticket exists only
    /// for a host who hosts the room at that moment, and a revocation run
    /// after the host left finds every ticket it handed out.
    #[test]
    fn a_ticket_is_issued_only_under_the_check_and_a_revocation_finds_it() {
        let tickets = wsticket::Tickets::new(Duration::from_secs(DEFAULT_SECS));
        let now = Instant::now();
        let mut lobby = room("host");
        assert!(hand_over(&lobby, &tickets, "g1", 1, "stranger".into(), None, now).is_err());
        assert!(
            hand_over(&lobby, &tickets, "g1", 0, "host".into(), None, now).is_err(),
            "taken"
        );
        assert!(hand_over(&lobby, &tickets, "g9", 1, "host".into(), None, now).is_err());
        assert_eq!(
            tickets.sweep(now + Duration::from_secs(DEFAULT_SECS)),
            0,
            "none issued"
        );
        let Ok(ticket) = hand_over(&lobby, &tickets, "g1", 1, "host".into(), None, now) else {
            panic!("issued");
        };
        // The host leaves: the lobby moves first, then its tickets go.
        lobby.games.get_mut("g1").unwrap().host = None;
        assert!(hand_over(&lobby, &tickets, "g1", 2, "host".into(), None, now).is_err());
        let revoked = tickets
            .revoke(|grant| matches!(grant, wsticket::Grant::Chair { host, .. } if host == "host"));
        assert_eq!(revoked, 1);
        let door = wsticket::Door::Chair {
            game_id: "g1".into(),
            seat: 1,
        };
        assert_eq!(
            tickets.consume(&ticket, &door, now),
            Err(wsticket::Refusal::Unknown)
        );
    }

    #[test]
    fn a_delegate_is_called_a_language_model() {
        for good in ["LLM-sonnet-5-5", "LLM-test", "LLM-x"] {
            assert!(delegate_name(good), "{good}");
        }
        for bad in [
            "House-AI",
            "HOUSE-house",
            "TEST-scripted",
            "Alice",
            "LLM-",
            "LLM-MCP-P2",
            "LLM-mcp-P2",
            "llm-test",
            "LLM- x",
        ] {
            assert!(!delegate_name(bad), "{bad}");
        }
    }

    fn status_of<T>(answer: Result<T, (StatusCode, Json<ErrorBody>)>) -> Result<(), StatusCode> {
        answer.map(drop).map_err(|(status, _)| status)
    }

    fn hosted(order: &str) -> lobby::HostedChair {
        lobby::HostedChair {
            order: order.into(),
            host: "agent".into(),
            profile: "p".into(),
            label: "L".into(),
            vendor: "V".into(),
            model: "m".into(),
            note: None,
        }
    }

    #[test]
    fn only_a_waiting_person_s_empty_chair_is_open() {
        let mut lobby = room("host");
        let game = lobby.games.get_mut("g1").unwrap();
        assert_eq!(status_of(open_chair(game, 1, "host")), Ok(()));
        assert_eq!(
            status_of(open_chair(game, 0, "host")),
            Err(StatusCode::CONFLICT)
        );
        assert_eq!(
            status_of(open_chair(game, 3, "host")),
            Err(StatusCode::NOT_FOUND)
        );
        game.seats[1].kind = lobby::SeatKind::Ai;
        assert_eq!(
            status_of(open_chair(game, 1, "host")),
            Err(StatusCode::CONFLICT)
        );
        for state in [lobby::LobbyState::Playing, lobby::LobbyState::Over] {
            game.state = state;
            assert_eq!(
                status_of(open_chair(game, 2, "host")),
                Err(StatusCode::CONFLICT)
            );
        }
    }

    #[test]
    fn a_hosted_chair_is_taken_by_its_own_standing_order_only() {
        let mut lobby = room("host");
        let game = lobby.games.get_mut("g1").unwrap();
        assert_eq!(
            status_of(ordered_chair(game, 1, "o", "host")),
            Err(StatusCode::CONFLICT),
            "a chair nobody ordered"
        );
        game.seats[1].hosted = Some(hosted("o"));
        assert_eq!(status_of(ordered_chair(game, 1, "o", "host")), Ok(()));
        for (seat, order, want) in [
            (1, "", StatusCode::CONFLICT),
            (1, "o2", StatusCode::CONFLICT),
            (2, "o", StatusCode::CONFLICT),
            (9, "o", StatusCode::NOT_FOUND),
        ] {
            assert_eq!(
                status_of(ordered_chair(game, seat, order, "host")),
                Err(want)
            );
        }
        // An order that failed, a chair a person or a bridge has meanwhile.
        game.seats[1].hosted.as_mut().unwrap().note = Some("failed".into());
        assert!(ordered_chair(game, 1, "o", "host").is_err());
        game.seats[1].hosted = Some(hosted("o"));
        game.seats[1].account_id = Some("person".into());
        assert!(ordered_chair(game, 1, "o", "host").is_err());
        game.seats[1].account_id = None;
        game.seats[1].delegate = Some(lobby::Delegate {
            mcp: false,
            by: "host".into(),
            name: "LLM-x".into(),
            ready: false,
            reported: false,
        });
        assert!(ordered_chair(game, 1, "o", "host").is_err());
        game.seats[1].delegate = None;
        game.state = lobby::LobbyState::Playing;
        assert!(ordered_chair(game, 1, "o", "host").is_err());
    }

    /// The ticket of one chair is no word for another, nor for the room's
    /// other doors, and it is spent by the first that takes it.
    #[test]
    fn a_chair_ticket_opens_its_own_chair_once() {
        let tickets = wsticket::Tickets::new(Duration::from_secs(DEFAULT_SECS));
        let now = Instant::now();
        let lobby = room("host");
        let door = |seat| wsticket::Door::Chair {
            game_id: "g1".into(),
            seat,
        };
        let issue = || {
            hand_over(&lobby, &tickets, "g1", 1, "host".into(), None, now)
                .ok()
                .unwrap()
        };
        assert!(tickets.consume(&issue(), &door(2), now).is_err());
        assert!(
            tickets
                .consume(&issue(), &wsticket::Door::Lobby, now)
                .is_err()
        );
        let ticket = issue();
        assert!(tickets.consume(&ticket, &door(1), now).is_ok());
        assert!(tickets.consume(&ticket, &door(1), now).is_err(), "twice");
        let late = now + Duration::from_secs(DEFAULT_SECS);
        assert!(tickets.consume(&issue(), &door(1), late).is_err());
    }

    /// The seat's session is the host's own, for its revocation to reach the
    /// bridge, and never another player's at the table.
    #[test]
    fn a_handed_over_chair_stands_on_the_host_s_session_only() {
        let tickets = wsticket::Tickets::new(Duration::from_secs(DEFAULT_SECS));
        let now = Instant::now();
        let mut lobby = room("host");
        let game = lobby.games.get_mut("g1").unwrap();
        game.seats[0].account_id = Some("guest".into());
        game.seats[0].central_session = Some(vec![2]);
        game.seats[2].account_id = Some("host".into());
        let session = |lobby: &lobby::Lobby| {
            let ticket = hand_over(lobby, &tickets, "g1", 1, "host".into(), None, now)
                .ok()
                .unwrap();
            let door = wsticket::Door::Chair {
                game_id: "g1".into(),
                seat: 1,
            };
            match tickets.consume(&ticket, &door, now) {
                Ok(wsticket::Grant::Chair {
                    central_session,
                    host,
                    ..
                }) => {
                    assert_eq!(host, "host");
                    central_session
                }
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(session(&lobby), None);
        lobby.games.get_mut("g1").unwrap().seats[2].central_session = Some(vec![1]);
        assert_eq!(session(&lobby), Some(vec![1]));
    }

    #[test]
    fn a_seat_s_routes_ask_its_token_before_they_name_a_chair() {
        let mut lobby = room("host");
        let game = lobby.games.get_mut("g1").unwrap();
        game.seats[2].seat_token_hash = Some(auth::token_hash("secret"));
        let mut asked = |id: &str, header: Option<&'static str>| {
            let mut headers = HeaderMap::new();
            if let Some(value) = header {
                headers.insert("authorization", axum::http::HeaderValue::from_static(value));
            }
            by_seat_token(&mut lobby, id, &headers)
                .map(|(_, seat)| seat)
                .map_err(|(status, _)| status)
        };
        assert_eq!(asked("g1", Some("Bearer secret")), Ok(2));
        for wrong in [
            None,
            Some("secret"),
            Some("Bearer "),
            Some("Bearer Secret"),
            Some("Bearer secret2"),
        ] {
            assert_eq!(
                asked("g1", wrong),
                Err(StatusCode::UNAUTHORIZED),
                "{wrong:?}"
            );
        }
        assert_eq!(
            asked("g2", Some("Bearer secret")),
            Err(StatusCode::NOT_FOUND)
        );
    }

    #[test]
    fn a_lab_table_also_seats_a_net_the_house_or_a_test_script_by_name() {
        for good in ["NET-terra11", "HOUSE-expert", "TEST-lab"] {
            assert!(lab_delegate_name(good), "{good}");
            assert!(!delegate_name(good), "{good} is no language model");
        }
        for bad in ["NET-", "Vesper", "NET-x\u{202e}", "LLM-MCP-P2", "net-x"] {
            assert!(!lab_delegate_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_delegate_s_name_is_bounded_like_a_player_s() {
        assert!(delegate_name("LLM-abcdefghijkl"));
        for bad in [
            "LLM-abcdefghijklm",
            "LLM--",
            "LLM-x ",
            "LLM-\u{202e}x",
            " LLM-x",
        ] {
            assert!(!delegate_name(bad), "{bad:?}");
        }
    }
}
