//! `GET /replays` and `POST /replays/{game}/tape`
//! (`docs/protocol/replays.md` §"Replays"): the hosted games a signed-in
//! account sat at, and one of them played again for it as a tape.
//!
//! The seat a tape is drawn from is the one the table says the account
//! played ([`place`]: the record's link, or for a ranked game Baylee
//! Central's word, `ranked/played.rs`), never one the request names: the
//! body has no seat field and refuses fields it does not know. The public view is any
//! seated account's. The record stays on the gateway; the job that projects
//! it is in `replays.rs`.

use std::time::Duration;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use baylee_db::records::{ListedSeat, Seated, SeatedGame};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ranked::played::{self, Own};
use crate::replays::{self, JobError, Refused};
use crate::{ErrorBody, Shared, err};

mod links;
mod players;
pub(crate) use links::{create_replay_link, linked_tape, list_replay_links, revoke_replay_link};
pub(crate) use players::{player_replay_tape, player_replays};

/// The most games one page of `GET /replays` lists.
pub const MAX_PAGE: u64 = 50;

/// The page `GET /replays` lists when it is not asked for one.
pub const DEFAULT_PAGE: u64 = 20;

/// How long a game that just ended is waited for, for its record's last
/// piece to be stored, before its tape is projected from what is there.
const END_WAIT: Duration = Duration::from_secs(3);

/// A game that ended this recently may still have its last piece on the
/// way.
const JUST_ENDED_SECS: u64 = 10;

/// What a seat of a game in the list is called when it names no account.
const HOUSE: &str = "House AI";
/// What a seat bridge's seat is called.
const MODEL: &str = "Language model";
/// What a seat is called whose account link was cut (the account left).
const FORMER: &str = "Former player";
/// What a ranked opponent without a public name is called.
const NAMELESS: &str = "Player";

type Refusal = (StatusCode, Json<ErrorBody>);

/// `GET /replays`'s query.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct ReplayPage {
    /// @description How many games to skip, from the newest; 0 when absent.
    #[serde(default)]
    offset: u64,
    /// @description How many games to list: 20 when absent, at most 50.
    limit: Option<u64>,
    /// @description `true` lists the games the account archived instead of
    /// the others.
    /// @internal
    /// The archived games instead of the others.
    #[serde(default)]
    archived: bool,
}

/// One seat of a listed game.
/// @openapi
#[derive(Serialize)]
struct ReplaySeat {
    /// @description The seat's number.
    seat: u8,
    /// @description Who sat there, to the asking account: `you`, `player`,
    /// `former` (a player whose account is gone), `house` (the house AI) or
    /// `model` (a seat bridge, or an AI's own account at a ranked table).
    /// @internal
    /// `you`, `player`, `former`, `house` or `model`.
    /// @openapi enum: [you, player, former, house, model]
    who: &'static str,
    /// @description What the seat is called: a player's or an AI account's
    /// handle (`Name#tag`), `House AI`, `Language model` or `Former player`.
    name: String,
    /// @description The deck's colour identity as `WUBRG` letters, for the
    /// asking account's own seat only.
    /// @internal
    /// The deck's colours, for the asking account's own seat only.
    #[serde(skip_serializing_if = "Option::is_none")]
    colours: Option<String>,
    /// @description The deck's commander as a `CardIndex`, `null` for none;
    /// public at the table.
    commander: Option<u32>,
    /// @description Whether the seat's hidden cards may be shown in this
    /// game's replays: its player shared them (or did not say, in a game
    /// recorded from the beta.7 deploy on), or it is an AI seat.
    /// @internal
    /// Whether the seat's hidden cards may be shown in this game's replays:
    /// its player shared them, or it is an AI seat.
    shared: bool,
    /// @description Whether the asking account played this seat.
    mine: bool,
}

/// One listed game.
/// @openapi
#[derive(Serialize)]
struct ReplayGame {
    /// @description The game's id.
    game: String,
    /// @description When it started (RFC 3339, UTC).
    /// @openapi format: date-time
    started_at: String,
    /// @description When its record ended (RFC 3339, UTC), `null` while it
    /// has not.
    /// @openapi format: date-time
    ended_at: Option<String>,
    /// @description Whether its record is complete.
    complete: bool,
    /// @description The seat the asking account played.
    seat: u8,
    /// @description How many turns it lasted, `null` when unknown.
    turn: Option<u32>,
    /// @description How it went for the asking account's seat: `won`,
    /// `lost`, `draw`, `unfinished` (the record has no end) or `unknown` (a
    /// game that ended before the gateway noted how).
    /// @internal
    /// `won`, `lost`, `draw`, `unfinished`, or `unknown` for a game that
    /// ended before the gateway noted how.
    /// @openapi enum: [won, lost, draw, unfinished, unknown]
    result: &'static str,
    /// @description Whether the account may ask for the public perspective;
    /// every seated account may.
    public: bool,
    /// @description Whether the asking account archived it.
    archived: bool,
    /// @description How far today's build is known to replay it as played:
    /// `exact` (the same build), `checked` (checked against what the table
    /// showed) or `unverified` (ask its tape with `verify: note`).
    /// @internal
    /// `exact`, `checked` or `unverified`.
    /// @openapi enum: [exact, checked, unverified]
    check: &'static str,
    /// @description The build its engine was, `null` when not recorded.
    build: Option<String>,
    /// @description Every seat at the table.
    seats: Vec<ReplaySeat>,
}

/// `GET /replays`'s answer.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ReplayListing {
    /// @description One page of the games, newest first.
    games: Vec<ReplayGame>,
    /// @description How many games the whole list holds.
    total: u64,
}

fn account_of(session: &crate::store::Session) -> Result<Uuid, Refusal> {
    Uuid::parse_str(&session.account_id)
        .map_err(|_| err(StatusCode::UNAUTHORIZED, "invalid or expired token"))
}

/// What a seat is, to the account asking.
fn who(seat: &ListedSeat, me: Uuid) -> &'static str {
    if seat.account == Some(me) {
        return "you";
    }
    // A record from before the column: what the links still say.
    match seat.seated {
        Seated::Person | Seated::Unknown if seat.account.is_some() => "player",
        Seated::Person => "former",
        Seated::Model => "model",
        Seated::Unknown if seat.delegated_by.is_some() => "model",
        Seated::House | Seated::Unknown => "house",
    }
}

/// Whether a seat's hidden cards may be shown in a replay at all: an AI seat
/// always, a person's as it said, else by default (yes for a game recorded
/// from the beta.7 deploy on, no before; `docs/protocol/replays.md`
/// §"Replays").
fn shared(seat: &ListedSeat, who: &str) -> bool {
    matches!(who, "house" | "model") || seat.shared
}

/// What a seat is called, in the list and in a tape's opening payload.
fn name_of(seat: &ListedSeat, who: &str) -> String {
    match (who, &seat.name) {
        ("you" | "player", Some((name, tag))) => crate::handle::handle(name, *tag),
        // An AI's own account goes by its name; only `who` says what it is.
        ("model", Some((name, tag))) if seat.account.is_some() => crate::handle::handle(name, *tag),
        ("model", _) => MODEL.to_owned(),
        ("house", _) => HOUSE.to_owned(),
        _ => FORMER.to_owned(),
    }
}

/// A seat as the asking account is shown it.
struct Told {
    seat: ListedSeat,
    who: &'static str,
    name: String,
}

impl Told {
    fn shared(&self) -> bool {
        shared(&self.seat, self.who)
    }
}

/// The seats of a game as `me` is shown them. `ranked` is my place at a
/// ranked game and my handle: its record links no account, so who sat where
/// is what Central said.
fn told(seats: Vec<ListedSeat>, me: Uuid, ranked: Option<(&Own, &str)>) -> Vec<Told> {
    seats
        .into_iter()
        .map(|seat| {
            let (who, name) = match ranked {
                Some((own, handle)) if seat.seat == own.seat => ("you", handle.to_owned()),
                Some((Own { opponent, .. }, _)) => {
                    let (who, unnamed) = if opponent.ai {
                        ("model", MODEL)
                    } else {
                        ("player", NAMELESS)
                    };
                    let name = opponent.handle.clone();
                    (who, name.unwrap_or_else(|| unnamed.to_owned()))
                }
                None => {
                    let who = who(&seat, me);
                    (who, name_of(&seat, who))
                }
            };
            Told { seat, who, name }
        })
        .collect()
}

/// What `me` is called now, for a seat whose record does not link it.
async fn handle_of(state: &Shared, me: Uuid) -> Result<String, Refusal> {
    let named = baylee_db::console::named(&state.db, &[me])
        .await
        .map_err(|e| crate::db_down(&anyhow::Error::from(e)))?;
    Ok(named.first().map_or_else(
        || NAMELESS.to_owned(),
        |(_, named)| crate::handle::handle(&named.display_name, named.tag),
    ))
}

/// How far today's build is known to play the game as it was played.
fn check_of(game: &SeatedGame) -> &'static str {
    if game.build.as_deref() == Some(baylee_build::short()) {
        "exact"
    } else if game.checked {
        "checked"
    } else {
        "unverified"
    }
}

fn result_of(game: &SeatedGame, seat: u8) -> &'static str {
    match &game.winners {
        _ if !game.complete => "unfinished",
        None => "unknown",
        Some(winners) if winners.is_empty() => "draw",
        Some(winners) if winners.contains(&seat) => "won",
        Some(_) => "lost",
    }
}

fn game_out(
    mut game: SeatedGame,
    me: Uuid,
    archived: bool,
    ranked: Option<(&Own, &str)>,
) -> ReplayGame {
    let seats = told(std::mem::take(&mut game.seats), me, ranked);
    let seat = seats
        .iter()
        .find(|s| s.who == "you")
        .map_or(0, |s| s.seat.seat);
    let seats = seats
        .into_iter()
        .map(|s| ReplaySeat {
            seat: s.seat.seat,
            who: s.who,
            shared: s.shared(),
            mine: s.who == "you",
            name: s.name,
            colours: s.seat.colours.filter(|_| s.who == "you"),
            commander: s.seat.commander,
        })
        .collect();
    ReplayGame {
        result: result_of(&game, seat),
        check: check_of(&game),
        game: game.game_id,
        started_at: game.started_at,
        ended_at: game.ended_at,
        complete: game.complete,
        seat,
        turn: game.turn,
        public: true,
        archived,
        build: game.build,
        seats,
    }
}

/// `GET /replays?offset=0&limit=20`: the games the account sat at, newest
/// first. Guests too.
///
/// @route GET /replays
/// @scope public
/// @summary The hosted games the account sat at
/// @description The games on this gateway the signed-in account played a
/// seat of (guests too), newest first, a page at a time: the ones it has
/// not archived, or with `archived=true` only the ones it has. Each says
/// how it went, who sat where, and how far this build can replay it. On
/// the official gateway the account's own finished ranked games are among
/// them, unless Baylee Central cannot be asked.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @query-params `$ReplayPage`
/// @return 400: String text/plain "A query value of the wrong type (axum's rejection)"
pub(crate) async fn list_replays(
    State(state): State<Shared>,
    headers: HeaderMap,
    Query(page): Query<ReplayPage>,
) -> Result<Json<ReplayListing>, Refusal> {
    let session = crate::authed_session(&state, &headers).await?;
    let me = account_of(&session)?;
    let limit = page.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let ranked = played::games(&state, &session).await;
    let ids: Vec<String> = ranked.keys().cloned().collect();
    let (games, total) =
        baylee_db::records::seated_games(&state.db, me, &ids, page.archived, page.offset, limit)
            .await
            .map_err(|e| crate::db_down(&anyhow::Error::from(e)))?;
    let handle = if games.iter().any(|g| ranked.contains_key(&g.game_id)) {
        handle_of(&state, me).await?
    } else {
        String::new()
    };
    Ok(Json(ReplayListing {
        games: games
            .into_iter()
            .map(|g| {
                let own = ranked.get(&g.game_id).filter(|_| unlinked(&g.seats));
                let own = own.map(|own| (own, handle.as_str()));
                game_out(g, me, page.archived, own)
            })
            .collect(),
        total,
    }))
}

/// Whose view a tape is asked for.
///
/// @description Whose view the tape shows: `seat` (what a seat was sent),
/// `public` (what spectators were sent) or `all_hands` (a seat's view and
/// every shown seat's hand).
/// @openapi
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum TapePerspective {
    Seat,
    Public,
    AllHands,
}

/// What a check that fails does.
///
/// @description What a replay that departs from the record does: `stop`
/// there, or `note` it and go on unverified.
/// @openapi
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
enum TapeVerify {
    #[default]
    Stop,
    Note,
}

/// `POST /replays/{game}/tape`'s body. `seat` is the seat the table is
/// drawn from (default: the asking account's own); whose hidden cards the
/// tape may hold the gateway decides from consent, never the request.
///
/// @description What tape to make. Whose hidden cards it may hold the
/// gateway decides from each seat's consent, never the request; any other
/// field is refused.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TapeAsk {
    /// @description Whose view the tape shows.
    perspective: TapePerspective,
    /// @description The seat the table is drawn from, the asking account's
    /// own when absent; ignored for `public`.
    #[serde(default)]
    seat: Option<u8>,
    /// @description What a departure from the record does; `stop` when
    /// absent.
    #[serde(default)]
    verify: TapeVerify,
}

/// What a tape shows, decided here from the table and each seat's consent,
/// never from the request (`docs/protocol/replays.md` §"Replays").
struct Lens {
    seat: u8,
    perspective: baylee_protocol::v1::project_record::Perspective,
    own: bool,
    hands: Vec<u8>,
    others: Vec<u8>,
    names: Vec<String>,
}

impl Lens {
    fn public(names: Vec<String>) -> Self {
        Self {
            seat: 0,
            perspective: baylee_protocol::v1::project_record::Perspective::Public,
            own: false,
            hands: Vec::new(),
            others: Vec::new(),
            names,
        }
    }

    /// The lens `ask` asks of a game with `seats`, for the account whose
    /// seat is `mine`.
    /// A seat's hidden cards are shown only where it is mine, an AI seat, or
    /// shared (the set S).
    fn of(seats: &[Told], ask: &TapeAsk, mine: u8) -> Result<Self, Refusal> {
        use baylee_protocol::v1::project_record::Perspective;
        let names = seats.iter().map(|s| s.name.clone()).collect();
        let shown: Vec<u8> = seats
            .iter()
            .filter(|s| s.who == "you" || s.shared())
            .map(|s| s.seat.seat)
            .collect();
        let perspective = match ask.perspective {
            TapePerspective::Seat => Perspective::Seat,
            TapePerspective::Public => Perspective::Public,
            TapePerspective::AllHands => Perspective::AllHands,
        };
        if perspective == Perspective::Public {
            return Ok(Self::public(names));
        }
        let seat = ask.seat.unwrap_or(mine);
        if usize::from(seat) >= seats.len() {
            return Err(err(StatusCode::BAD_REQUEST, "that game has no such seat"));
        }
        Ok(Self {
            seat,
            perspective,
            own: shown.contains(&seat),
            hands: if perspective == Perspective::AllHands {
                shown.iter().copied().filter(|&s| s != seat).collect()
            } else {
                Vec::new()
            },
            // My own seat is shown whole, what it was shown of others
            // included; another seat's view keeps only what it was shown of
            // seats in S.
            others: if seat == mine {
                seats
                    .iter()
                    .map(|s| s.seat.seat)
                    .filter(|&s| s != seat)
                    .collect()
            } else {
                shown.into_iter().filter(|&s| s != seat).collect()
            },
            names,
        })
    }
}

/// Whether the game is still being played here with `account` in a seat.
fn playing_at(state: &Shared, game_id: &str, account: &str) -> bool {
    state.lobby.lock().games.get(game_id).is_some_and(|g| {
        g.state == crate::lobby::LobbyState::Playing
            && g.seats
                .iter()
                .any(|seat| seat.account_id.as_deref() == Some(account))
    })
}

/// Whether the game is still being played here, whoever sits at it.
fn goes_on(state: &Shared, game_id: &str) -> bool {
    state
        .lobby
        .lock()
        .games
        .get(game_id)
        .is_some_and(|g| g.state == crate::lobby::LobbyState::Playing)
}

/// Whether the game ended here in the last [`JUST_ENDED_SECS`].
fn just_ended(state: &Shared, game_id: &str) -> bool {
    let now = crate::auth::now_secs();
    state
        .lobby
        .lock()
        .games
        .get(game_id)
        .and_then(|g| g.finished_at)
        .is_some_and(|at| now.saturating_sub(at) <= JUST_ENDED_SECS)
}

/// `POST /replays/{game}/tape`: the game played again for the asking
/// account, `200 application/gzip`, the tape. A tape that stops early
/// (diverged, refused) is still `200`: its `stop` line says why.
///
/// @route POST /replays/{game}/tape
/// @scope public
/// @summary Play a game again as a tape
/// @description An engine plays the game again on this build from its
/// record and answers what the asked perspective was sent, as gzip JSON
/// Lines (`baylee_protocol::tape`): a header, the frames, and a closing
/// `stop` line saying how far it is the recorded game. A tape that stops
/// early is still `200`. For an account that sat at the game; a client
/// retries a `502` once.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @no-infer
/// @path-param game: String "The game's id"
/// @body `$TapeAsk`
/// @return 200: { type: string, format: binary } application/gzip
/// @return 400: `$ErrorBody` "The body is not a tape request, or names a seat the table lacks"
/// @return 403: `$ErrorBody` "The account sat at no seat of that game; or it is banned (`ban`) or must accept the terms in force first (`terms_required`)"
/// @return 404: `$ErrorBody` "No record of that game, or a ranked game the account did not play"
/// @return 409: `$ErrorBody` "The game is still being played"
/// @return 413: `$ErrorBody` "The game's record is over 8 mebibytes compressed"
/// @return 429: `$ErrorBody` "More than 6 tapes a minute, or 2 at once, for the account"
/// @return 502: `$ErrorBody` "The tape passed 32 mebibytes compressed, or its engine failed or went away"
/// @return 503: `$ErrorBody` "Replays are off (`BAYLEE_REPLAY_JOBS=0`), as many are being made as the gateway allows, no agent has room, admission is held, an update is about to be installed (`refusal`), or the account store is unavailable"
/// @return 504: `$ErrorBody` "No tape within the job's time (`BAYLEE_REPLAY_JOB_SECS`, 60 s by default)"
pub(crate) async fn replay_tape(
    State(state): State<Shared>,
    Path(game_id): Path<String>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Response, Refusal> {
    let session = crate::authed_session(&state, &headers).await?;
    let me = account_of(&session)?;
    let ask: TapeAsk = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "the body is not a tape request"))?;
    check_service(&state)?;
    seated_tape(state, session, me, game_id, ask).await
}

fn check_service(state: &Shared) -> Result<(), Refusal> {
    if !state.replay_jobs.on() {
        return Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            "replays are off on this server",
        ));
    }
    // An update that has waited long would wait for the job too.
    if crate::keep::closed_to_new(state) {
        return Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            crate::admission::UPDATING,
        ));
    }
    Ok(())
}

async fn seated_tape(
    state: Shared,
    session: crate::store::Session,
    me: Uuid,
    game_id: String,
    ask: TapeAsk,
) -> Result<Response, Refusal> {
    let db_down = |e: sea_orm::DbErr| crate::db_down(&anyhow::Error::from(e));
    // A game that goes on is said so to a player who sits at it, before its
    // record is looked for: the record's row is written with its first
    // piece, which a short game has not sent yet. Anyone else is told what
    // the store says.
    if playing_at(&state, &game_id, &session.account_id) {
        return Err(err(StatusCode::CONFLICT, "the game is still being played"));
    }
    // A game that just ended may still have its last piece on the way (or,
    // a short one, its only piece), as a report's does.
    let mut size = baylee_db::records::stored_size(&state.db, &game_id)
        .await
        .map_err(db_down)?;
    if just_ended(&state, &game_id) {
        let deadline = tokio::time::Instant::now() + END_WAIT;
        while !size.is_some_and(|(_, complete)| complete) && tokio::time::Instant::now() < deadline
        {
            tokio::time::sleep(Duration::from_millis(100)).await;
            size = baylee_db::records::stored_size(&state.db, &game_id)
                .await
                .map_err(db_down)?;
        }
    }
    let Some((bytes, _)) = size else {
        return Err(err(StatusCode::NOT_FOUND, "no such game"));
    };
    let Place { seat, seats } = place(&state, &session, me, &game_id).await?;
    // Whoever sat at it: a player the table took a chair from still has a row
    // in the record, and the hands of a game going on are not for a tape.
    if goes_on(&state, &game_id) {
        return Err(err(StatusCode::CONFLICT, "the game is still being played"));
    }
    let lens = Lens::of(&seats, &ask, seat)?;
    project(
        &state,
        &session.account_id,
        game_id,
        bytes,
        lens,
        ask.verify,
    )
    .await
}

async fn project(
    state: &Shared,
    account: &str,
    game_id: String,
    bytes: u64,
    lens: Lens,
    verify: TapeVerify,
) -> Result<Response, Refusal> {
    let tape = project_bytes(state, account, game_id, bytes, lens, verify).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/gzip"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        tape,
    )
        .into_response())
}

/// One anonymous, spectator-only projection after the administration checks.
pub(crate) async fn public_projection(
    state: &Shared,
    account: &str,
    game_id: String,
    bytes: u64,
    seats: usize,
) -> Result<Vec<u8>, Refusal> {
    check_service(state)?;
    let names = (1..=seats).map(|seat| seat.to_string()).collect();
    project_bytes(
        state,
        account,
        game_id,
        bytes,
        Lens::public(names),
        TapeVerify::Stop,
    )
    .await
}

async fn project_bytes(
    state: &Shared,
    account: &str,
    game_id: String,
    bytes: u64,
    lens: Lens,
    verify: TapeVerify,
) -> Result<Vec<u8>, Refusal> {
    if bytes > replays::MAX_RECORD_BYTES {
        return Err(err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "that game's record is too large to replay",
        ));
    }
    if let Some(why) = crate::maintenance::refusal(state) {
        return Err(err(StatusCode::SERVICE_UNAVAILABLE, why));
    }
    let _slot = replays::admit(&state.replay_jobs, account).map_err(|r| match r {
        Refused::TooMany => err(StatusCode::TOO_MANY_REQUESTS, "too many replays asked for"),
        Refused::Busy => err(
            StatusCode::SERVICE_UNAVAILABLE,
            "too many replays are being made; try again in a moment",
        ),
    })?;
    let tape = replays::run(
        state,
        replays::Ask {
            game_id,
            seat: lens.seat,
            perspective: lens.perspective,
            own: lens.own,
            hands: lens.hands,
            others: lens.others,
            note: verify == TapeVerify::Note,
            names: lens.names,
        },
    )
    .await
    .inspect_err(|e| {
        // An ask no engine took costs the account nothing of its budget.
        if matches!(e, JobError::Held(_) | JobError::NoCapacity) {
            state.replay_jobs.give_back(account);
        }
    })
    .map_err(|e| match e {
        JobError::Held(why) => err(StatusCode::SERVICE_UNAVAILABLE, why),
        JobError::NoCapacity => err(StatusCode::SERVICE_UNAVAILABLE, "no engine available"),
        JobError::Timeout => err(
            StatusCode::GATEWAY_TIMEOUT,
            "the replay took too long to make",
        ),
        JobError::TooLarge => err(StatusCode::BAD_GATEWAY, "the replay is too large"),
        JobError::Failed => err(StatusCode::BAD_GATEWAY, "the replay could not be made"),
    })?;
    Ok(tape)
}

/// `PUT /replays/{game}/share`'s body.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReplayShareAsk {
    /// @description Whether the other players may see this seat's hidden
    /// cards in the game's replays.
    shared: bool,
}

/// `PUT /replays/{game}/share`'s answer.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ReplayShare {
    /// @description The asking account's seat at the game.
    seat: u8,
    /// @description Whether its hidden cards are shown in the game's
    /// replays now.
    shared: bool,
}

/// Whether a game's record links nobody to it, as a ranked one's: only then
/// is what Central names believed (`records::seated_games` asks the same).
fn unlinked(seats: &[ListedSeat]) -> bool {
    seats
        .iter()
        .all(|s| s.account.is_none() && s.delegated_by.is_none())
}

/// The asking account's place at a recorded game.
struct Place {
    /// The seat it played.
    seat: u8,
    /// Every seat, as the account is shown them.
    seats: Vec<Told>,
}

/// Where the asking account sat at `game_id`, the one answer every route of
/// a game goes by: the seat the record links to it, or for a ranked game,
/// whose record links nobody, the one Central names. `404` for a game with
/// no record, `403` for one the account sat at no seat of. A game nobody is
/// linked to answers a stranger like one that does not exist: it may be a
/// ranked one, and that it was played here is its players' to know.
async fn place(
    state: &Shared,
    session: &crate::store::Session,
    me: Uuid,
    game_id: &str,
) -> Result<Place, Refusal> {
    let db_down = |e: sea_orm::DbErr| crate::db_down(&anyhow::Error::from(e));
    let unknown = || err(StatusCode::NOT_FOUND, "no such game");
    let seats = baylee_db::records::seats_of(&state.db, game_id)
        .await
        .map_err(db_down)?;
    if seats.is_empty() {
        return Err(unknown());
    }
    let linked = baylee_db::records::seat_of(&state.db, game_id, me)
        .await
        .map_err(db_down)?;
    if let Some(seat) = linked {
        return Ok(Place {
            seat,
            seats: told(seats, me, None),
        });
    }
    if !unlinked(&seats) {
        return Err(err(StatusCode::FORBIDDEN, "you did not sit at that game"));
    }
    let ranked = played::games(state, session).await;
    let own = ranked.get(game_id).ok_or_else(unknown)?;
    let handle = handle_of(state, me).await?;
    Ok(Place {
        seat: own.seat,
        seats: told(seats, me, Some((own, &handle))),
    })
}

/// `PUT /replays/{game}/share` `{"shared": bool}`: whether the asking
/// account's own seat shows its hidden cards in this game's replays. The
/// seat is the table's, never the request's. Any time, also while the game
/// is played (once its record has begun).
///
/// @route PUT /replays/{game}/share
/// @scope public
/// @summary Share a seat's hidden cards in replays
/// @description Sets whether the other players may see the asking
/// account's own seat's hidden cards in that game's replays. The seat is
/// the one the table says the account played. Any time, also while the
/// game is played.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param game: String "The game's id"
/// @body `$ReplayShareAsk`
/// @return 400: `$ErrorBody` "The body is not a sharing choice"
/// @return 403: `$ErrorBody` "The account sat at no seat of that game; or it is banned (`ban`) or must accept the terms in force first (`terms_required`)"
/// @return 404: `$ErrorBody` "No record of that game, or a ranked game the account did not play"
pub(crate) async fn share_replay(
    State(state): State<Shared>,
    Path(game_id): Path<String>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<ReplayShare>, Refusal> {
    let session = crate::authed_session(&state, &headers).await?;
    let me = account_of(&session)?;
    let ask: ReplayShareAsk = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "the body is not a sharing choice"))?;
    let seat = place(&state, &session, me, &game_id).await?.seat;
    baylee_db::records::set_share(&state.db, &game_id, seat, ask.shared)
        .await
        .map_err(|e| crate::db_down(&anyhow::Error::from(e)))?;
    Ok(Json(ReplayShare {
        seat,
        shared: ask.shared,
    }))
}

/// `PUT /replays/{game}/archived`'s body and answer.
/// @openapi
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReplayArchived {
    /// @description Whether the game is on the account's archived list.
    archived: bool,
}

/// `PUT /replays/{game}/archived` `{"archived": bool}`: moves the game to
/// the asking account's archived list (`GET /replays?archived=true`), or
/// back. The record is never deleted (it trains the house AI); nothing else
/// changes, and an archived game's tapes are answered as before.
///
/// @route PUT /replays/{game}/archived
/// @scope public
/// @summary Archive a game, or bring it back
/// @description Moves the game to the asking account's archived list
/// (`GET /replays?archived=true`) or back, and nothing else: the record is
/// kept, other players' lists stay as they are, and its tapes are answered
/// as before. Answers the choice, also when it already was so.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param game: String "The game's id"
/// @body `$ReplayArchived`
/// @return 400: `$ErrorBody` "The body is not an archive choice"
/// @return 403: `$ErrorBody` "The account sat at no seat of that game; or it is banned (`ban`) or must accept the terms in force first (`terms_required`)"
/// @return 404: `$ErrorBody` "No record of that game, or a ranked game the account did not play"
pub(crate) async fn archive_replay(
    State(state): State<Shared>,
    Path(game_id): Path<String>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<ReplayArchived>, Refusal> {
    let session = crate::authed_session(&state, &headers).await?;
    let me = account_of(&session)?;
    let ask: ReplayArchived = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "the body is not an archive choice"))?;
    place(&state, &session, me, &game_id).await?;
    baylee_db::records::set_archived(&state.db, me, &game_id, ask.archived)
        .await
        .map_err(|e| crate::db_down(&anyhow::Error::from(e)))?;
    Ok(Json(ask))
}

#[cfg(test)]
mod tests;
