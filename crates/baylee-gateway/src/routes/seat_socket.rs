//! `/games/{id}/ws`: one seat's socket, forwarded to and from its engine
//! without being decoded.

use crate::{
    Envelope, ErrorBody, Json, LobbyGame, Message, Path, Query, RecvError, Shared, State,
    StatusCode, TICKET_REFUSED, WebSocket, WebSocketUpgrade, WsParams, auth, err, legacy_token,
    lobby, seatrate, sessions::Live, spend_ticket, v1, wsticket,
};
use std::sync::Arc;

mod ownership;
use ownership::{Connection, Ownership};

/// `GET /games/{id}/ws`: one chair's socket at a running game.
///
/// @channel seat /games/{id}/ws
/// @scope public
/// @summary A seat's socket
/// @description One chair's socket at a running game. Every frame is one
/// protobuf `Envelope` (`baylee.v1`) in a binary frame: the gateway wraps
/// each participating client's frame in a `SeatFrame` with this seat's number for
/// the game's engine, and hands back each frame the engine addresses to the
/// seat, decoding neither. Buy a ticket with the seat token
/// (`POST /ws-ticket` with `{"socket":"seat","game":"<id>"}` and the seat
/// token as `Authorization: Bearer`), then open the socket with it and the
/// protocol the client speaks (`baylee_protocol::seat_socket_path` builds
/// the address). The upgrade is refused as an HTTP answer, not a frame:
/// with `404` and `no such game`, and with `401` and
/// `ticket expired or used` for a ticket that is unknown, spent, expired or
/// for another socket or game, one bought by a seat token that is not the
/// chair's any more, and a chair whose player is out of the game or whose
/// authorization no longer holds. A client of another protocol than the
/// table's is let in, sent one `HelloAck` and closed, and the engine never
/// hears of it. The table's protocol is that of the engine build playing it:
/// the gateway's own, or an older one for a game an older build began and
/// goes on with after an update.
/// Otherwise the socket waits up to 30 seconds for the game's engine (and
/// closes if none attaches), and the engine is told the seat is here. Its
/// first frames are the opening payload (`GameStaticMsg`) and the seat's
/// view (`StateDelta`). Until the table opens nothing is asked, no clock
/// runs and actions are dropped (the curtain): the client sends
/// `SeatReady` once its table is drawn, the engine counts the human seats
/// that are in `TableLoading`, and when the last is ready it names a shared
/// departure 1.5 seconds ahead for a 1.65-second entrance, after which each
/// seat is sent its view and question and `Curtain` last. A table not ready
/// within 120 seconds is sent an `Error` and ends; a socket that drops
/// while the table loads cancels the departure for everyone. From then on
/// the engine asks with `ChoiceRequest`, shows with `StateDelta`, and the
/// client answers with `PlayerActionMsg`; a refused answer is sent an
/// `Error` and the question again. The end of the game is a `ChoiceRequest`
/// whose `Pending` is `GameOver` (or a `GameClosed` when an admin ended
/// it), and then the socket closes; `GameEnded` never reaches a seat. A
/// frame the client sends is at most 64 KiB (`MAX_SEAT_FRAME`), and a
/// larger one ends the connection. A socket may send 512 frames at once
/// and 240 a second after that (`seatrate`, frames of every kind counted),
/// and 2 MiB of frames of a KiB or more at once and 256 KiB a second after
/// that, and past either it is closed with 1008 and `too many frames`. Its
/// bytes are read at 512 KiB a second at most, 4 MiB at once, in whatever
/// pieces a message comes: more has to wait and closes nothing. Text frames
/// are passed over. A seat token holding 32 sockets, or an address holding
/// 256 of players', is refused `429` until one closes. If a participating seat falls behind the engine,
/// the engine is asked to send it a fresh snapshot. A newer socket for the
/// same chair replaces this one, which closes. The socket watches the session
/// behind its chair, and each frame is checked against that in memory before it
/// is forwarded: the moment the session is signed out, revoked or banned, or
/// it lapses, the socket closes with a refusal (close code 4000,
/// `docs/protocol/connecting.md` §"Refusals") and nothing more reaches the
/// engine. Baylee Central being away ends nothing. The chair's authorization is
/// checked again every 5 seconds, and the socket closes, with a close frame
/// without a code, once it no longer holds (the seat token was replaced or ended)
/// or the engine's link ends. After the engine reports a player out of a running
/// game with three or more seats, that player's existing connection can
/// keep receiving its own views. Further binary input still counts against
/// the limits and is discarded. Other terminal seats close on such input.
/// A terminal seat cannot resync or reconnect.
/// While a chair has no socket, its frames are dropped and the
/// engine holds its place for the reconnect window (`docs/protocol.md`,
/// Leaving, and losing the connection).
/// @ws-query ticket: String required "A single-use ticket bought for this seat with `POST /ws-ticket` and the seat token"
/// @ws-query `game_types`: String "Comma-separated game types this client understands. Required for Star, Traitor, Hidden Teams, Emperor and Archenemy."
/// @ws-query protocol: u32 required "The protocol the client speaks (`PROTOCOL_VERSION`); another than the table's, or none, is answered with a `HelloAck` that is not compatible. The table's is the gateway's (`GET /info`), or an older one for a game an older engine build began"
/// @ws-query token: String deprecated "Instead of a ticket, the seat token itself, as clients from before tickets send it; accepted until 2026-10-31 (UTC) and then refused with `401`. A ticket wins when both are sent."
/// parameters:
///   id:
///     description: The game's id, as the lobby lists it.
/// @send `HelloAck`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `hello_ack`, from the gateway itself: the client's protocol is not the table's. `compatible` is false, `protocol_version` is the table's, `refusal` is `update_required` when the client's is older, and `message` is a sentence naming both. The only frame; the socket closes after it."
/// @send `GameStaticMsg`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `game_static`: the opening payload, always first on the socket, and sent again before a view that shows a printing the seat had not been shown. `view_version` is the view schema's version, outside the payload so a client that cannot render it can say so; `statics` is a `GameStatic` (the roster and the seat's print table) as `baylee_core::wire` writes it, and empty when `more` holds only the printings to add to the one the seat holds, see `docs/protocol.md`."
/// @send `StateDelta`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `state_delta`: the seat's view after something changed. `seq` is what a `ResumeGame` names; `view_frame` is a `ViewFrame`, the whole view or what changed since the last one (`docs/protocol.md`, Views as patches), and empty on a frame that only carries more of a long log; `log` is a `LogTail` as `baylee_core::wire` writes it (the seat's game log lines since the last tail, appended by its `from`), empty when there is none. Several frames may share a `seq` to carry a long log, so read `log` from every frame."
/// @send `ChoiceRequest`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `choice_request`: a question to this seat. `seq` as in `StateDelta`; `pending` is the engine's `Pending` as `baylee_core::wire` writes it, which names every answer the engine takes. An optional `decision_id` advertises a guarded answer for this seat and question, including zero on the opening decision. A `Pending` of `GameOver` is the end of the game."
/// @send `ActionReceipt`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `action_receipt`: the engine's result for a guarded request ID. The seat receives accepted, illegal, stale, conflict or `outcome_unknown` before any frames produced by that request."
/// @send `TableLoading`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `table_loading`, before the curtain: how many human seats are ready (`ready` of `total`) and, once every one is, the shared departure `enter_at_ms` in server Unix milliseconds; 0 cancels a departure."
/// @send `Curtain`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `curtain`, empty: the entrance has finished and play may begin. Sent after each seat's view and question; a seat that attaches later is sent it with its snapshot."
/// @send `ClockProbeReply`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `clock_probe`: the engine's echo of a `ClockProbe`, with `client_time_ms` as it was sent and `server_time_ms` the server's Unix milliseconds."
/// @send `Spectators`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `spectators`: how many people watch the table (`count`), sent when it moves and when the socket attaches."
/// @send `Error`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `error` (`code` 1, `message` a sentence): an answer or a seat setting the engine refused, followed by the question again when the seat holds one, or a table that could not start because not every player finished loading in 120 seconds."
/// @send `GameClosed`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `game_closed`: an admin ended the game, and nobody won or lost; `reason` is the admin's words. The last frame of the game."
/// @send `AiLogForwarded`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `ai_log`, from a debug engine only: what another seat's language model said beside an answer (`note`, `thinking`, and the `seat` that said it). A release engine forwards none."
/// @receive `PlayerActionMsg`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `player_action`: the seat's answer. `action` is a `PlayerAction` as `baylee_core::wire` writes it, one the question's `Pending` names; `game_id` and `seat_token` are not read, since the socket is bound to its seat. Dropped before the curtain."
/// @receive `GuardedAction`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `guarded_action`: answer the advertised decision ID for this seat with a wire-encoded `PlayerAction` and a strictly increasing request ID. Retry a lost receipt with the same request ID, decision ID and move."
/// @receive `ResumeGame`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `resume`: send what this seat missed after `last_seq`. Read-only, it moves nothing in the game; a seat that is current is sent nothing, and before the curtain the seat is sent its table without a question."
/// @receive `SeatReady`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `seat_ready`, empty: this seat's opening table, art and render pipelines are prepared. Counts once per attach; a repeat, or one after the curtain, changes nothing."
/// @receive `SeatSettingMsg`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `seat_setting`: a setting about the seat itself rather than a move, such as showing its hand to a teammate or asking to be shown one. `setting` is a `SeatSetting` as `baylee_core::wire` writes it; a refusal is an `Error`. Taken before the curtain too."
/// @receive `ClockProbe`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `clock_probe` with the client's monotonic `client_time_ms` and `server_time_ms` 0: asks for the server's time, answered by a `ClockProbeReply`."
/// @receive `SeatMind`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `seat_mind`: what answers this seat, as its own client declares it (a person, the house, a script, a paired MCP companion, or a language model by API), for the game's record only. Sent once on every socket before the seat's first answer and again when it changes; shown to no seat, and one that is malformed is dropped without a word."
/// @receive `AiLog`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `ai_log`, from a seat bridge in a debug build: what its model said beside an answer. A debug engine forwards it to every other attached seat; a release engine drops it."
pub(crate) async fn game_ws(
    State(state): State<Shared>,
    Path(id): Path<String>,
    Query(params): Query<WsParams>,
    ws: WebSocketUpgrade,
) -> Result<axum::response::Response, (StatusCode, Json<ErrorBody>)> {
    // Spent before the game is looked up, so a ticket is gone after one
    // presentation whatever the answer (#294).
    let granted = match params.ticket.as_deref() {
        Some(ticket) => Some(spend_ticket(
            &state,
            ticket,
            &wsticket::Door::Seat {
                game_id: id.clone(),
            },
        )?),
        None => None,
    };
    let (seat, hash) = {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        match granted {
            // The seat the ticket names, and only while its token is the one
            // that asked: a seat handed out again since (`.../seat`) is not
            // opened by a ticket its old token bought.
            Some(wsticket::Grant::Seat {
                seat,
                seat_token_hash,
                ..
            }) => game
                .seats
                .iter()
                .find(|s| {
                    s.seat == seat
                        && s.seat_token_hash
                            .as_ref()
                            .is_some_and(|h| auth::ct_eq(h, &seat_token_hash))
                })
                .map(|s| (s.seat, seat_token_hash.clone()))
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?,
            Some(
                wsticket::Grant::Lobby { .. }
                | wsticket::Grant::Chair { .. }
                | wsticket::Grant::Watch { .. }
                | wsticket::Grant::Unseen { .. }
                | wsticket::Grant::Social { .. },
            ) => {
                return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
            }
            None => {
                let token = legacy_token(&state, params.token.as_deref(), "/games/{id}/ws")?;
                seat_of_token(game, token)
                    .map(|seat| (seat, auth::token_hash(token)))
                    .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid seat token"))?
            }
        }
    };
    let mut authorization = SeatAuthorization::read(&state, &id, seat, &hash)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    // Reserve before the first asynchronous check: an older upgrade may finish
    // its Central request after a newer socket has already attached.
    let ownership = state
        .lobby
        .lock()
        .games
        .get_mut(&id)
        .and_then(|game| Ownership::reserve(game, seat, &hash))
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    let Some(live) = authorization.session(&state, &id, seat).await else {
        return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
    };
    // After the seat token, as at the agent's door, and before the engine
    // hears of the socket: a table this client cannot read is not joined at
    // all. Said on the socket rather than as an HTTP status, because a
    // browser's `WebSocket` shows a script neither (#271).
    let table = table_protocol(&state, &id);
    if let Some(why) = baylee_protocol::table_refusal("This client", params.protocol, table)
        .or_else(|| super::game_types::socket_refusal(&state, &id, &params.game_types))
    {
        tracing::warn!(game_id = id, seat, why, "seat socket refused");
        return Ok(ws.on_upgrade(move |socket| refuse_seat(socket, why, params.protocol, table)));
    }
    // By the token and not the account: a seat bridge's chair has none, and
    // a socket waiting for its engine has not replaced anything yet.
    let place = crate::presence::socket_place(&state, &hash)?;
    authorization.game_types = params.game_types;
    Ok(ws
        .max_message_size(MAX_SEAT_FRAME)
        .max_frame_size(MAX_SEAT_FRAME)
        .read_buffer_size(PLAYER_READ_BUFFER)
        .on_upgrade(move |socket| async move {
            let _place = place;
            run_game_socket(state, id, seat, authorization, live, ownership, socket).await;
        }))
}

/// Frozen authorization of the socket, never replaced by a later device reclaiming a seat.
pub(crate) struct SeatAuthorization {
    game_types: String,
    hash: String,
    account: Option<String>,
    session: Option<Vec<u8>>,
}

impl SeatAuthorization {
    pub(crate) fn read(state: &Shared, game: &str, seat: usize, hash: &str) -> Option<Self> {
        let lobby = state.lobby.lock();
        let chair = lobby.games.get(game)?.ranked_seat(seat)?;
        if chair.seat_token_hash.as_deref() != Some(hash) {
            return None;
        }
        Some(Self {
            game_types: String::new(),
            hash: hash.into(),
            account: chair
                .account_id
                .clone()
                .or_else(|| chair.delegate.as_ref().map(|d| d.by.clone())),
            session: chair.central_session.clone(),
        })
    }

    /// Whether the chair still takes this capability: a read of the lobby,
    /// part of the check before every frame.
    fn same_chair(&self, state: &Shared, game: &str, seat: usize) -> bool {
        state
            .lobby
            .lock()
            .games
            .get(game)
            .and_then(|g| g.ranked_seat(seat))
            .is_some_and(|chair| chair.seat_token_hash.as_deref() == Some(self.hash.as_str()))
    }

    /// At the door, the one place that may wait on anything: the session this
    /// capability stands on, which the socket then watches. `None` refuses.
    pub(crate) async fn session(
        &self,
        state: &Shared,
        game: &str,
        seat: usize,
    ) -> Option<Arc<Live>> {
        if !self.same_chair(state, game, seat) {
            return None;
        }
        account_capability(state, self.account.as_deref()?, self.session.as_deref()).await
    }

    /// The check before a frame reaches the engine or a view reaches the
    /// client: memory and the clock, with no network and no SQL.
    fn stands(&self, state: &Shared, game: &str, seat: usize, live: &Live) -> bool {
        live.stands(crate::sessions::now()) && self.same_chair(state, game, seat)
    }
}

/// The session a seat capability stands on. Bound to a Central session, that
/// session must stand and be this account's. Otherwise it is the account's own
/// state, ended by a ban or a deletion; a capability minted before an account
/// moved to Central gains nothing from that move, and is refused.
pub(crate) async fn account_capability(
    state: &Shared,
    account: &str,
    session: Option<&[u8]>,
) -> Option<Arc<Live>> {
    let now = crate::sessions::now();
    if let Some(key) = session {
        return state
            .sessions
            .get(key, now)
            .filter(|live| live.account() == account);
    }
    if !matches!(
        baylee_db::central::linked(&state.db, account).await,
        Ok(false)
    ) {
        return None;
    }
    state
        .sessions
        .open_local(crate::sessions::account_key(account), account, now)
        .ok()
}

/// Apply the same frozen seat/session checks to HTTP routes using a seat bearer.
pub(crate) async fn authorize_seat_bearer(
    state: &Shared,
    game_id: &str,
    headers: &axum::http::HeaderMap,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let token = crate::bearer_token(headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing seat token"))?;
    authorize_seat_token(state, game_id, token).await.map(drop)
}

pub(crate) async fn authorize_seat_token(
    state: &Shared,
    game_id: &str,
    token: &str,
) -> Result<Arc<Live>, (StatusCode, Json<ErrorBody>)> {
    let seat = {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(game_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        seat_of_token(game, token).ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?
    };
    let grant = SeatAuthorization::read(state, game_id, seat, &auth::token_hash(token))
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    grant
        .session(state, game_id, seat)
        .await
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))
}

/// The protocol of the table `game_id` names ([`LobbyGame::protocol`]), or
/// this gateway's for a game that is not here, which the socket then finds.
pub(crate) fn table_protocol(state: &Shared, game_id: &str) -> u32 {
    state
        .lobby
        .lock()
        .games
        .get(game_id)
        .map_or(baylee_protocol::PROTOCOL_VERSION, LobbyGame::protocol)
}

/// The one frame a seat socket of another protocol is sent before it closes
/// (#271): a `HelloAck` that is not compatible, carrying the table's version
/// and the sentence naming both. A client older than the table also hears
/// that an update is what it needs; one newer than it does not, because
/// updating it would change nothing: the table is older, and stays so until
/// its game ends.
pub(crate) async fn refuse_seat(mut socket: WebSocket, why: String, theirs: u32, table: u32) {
    use prost::Message as _;
    let ack = Envelope {
        msg: Some(v1::envelope::Msg::HelloAck(v1::HelloAck {
            protocol_version: table,
            compatible: false,
            refusal: (theirs < table || why == super::game_types::UPGRADE).then(|| v1::Refusal {
                code: "update_required".into(),
                ..v1::Refusal::default()
            }),
            message: why,
        })),
    };
    if socket
        .send(Message::Binary(ack.encode_to_vec().into()))
        .await
        .is_ok()
    {
        let _ = socket.send(Message::Close(None)).await;
    }
}

/// The seat of `game` whose token is `token`, compared in constant time.
pub(crate) fn seat_of_token(game: &LobbyGame, token: &str) -> Option<usize> {
    if game.ranked.is_some_and(|b| !b.seats_live()) {
        return None;
    }
    let token_hash = auth::token_hash(token);
    game.seats
        .iter()
        .find(|s| {
            s.seat_token_hash
                .as_ref()
                .is_some_and(|h| auth::ct_eq(h, &token_hash))
        })
        .map(|s| s.seat)
}

/// How long a seat socket waits for its game's engine to attach.
///
/// A seat may open its socket the moment the lobby says "playing", which is
/// before the agent has finished starting the process. Generous, because the
/// alternative is a client that has to poll and guess.
pub(crate) const ENGINE_WAIT_SECS: u64 = 30;

/// The biggest frame a seat may send.
///
/// A player's frame is a `PlayerActionMsg` carrying a JSON action — hundreds
/// of bytes at most. The gateway forwards these without decoding them, so
/// this is the only bound on what one seat can make the engine read.
///
/// Set on the socket itself, so a bigger message is refused as it arrives
/// and the socket closes; before, the transport's own 64 MiB was read whole
/// and only then dropped, which made the bound one on the engine and not on
/// the gateway's memory.
pub(crate) const MAX_SEAT_FRAME: usize = 64 * 1024;

/// How much a player's socket reads from the network at once.
///
/// tungstenite zeroes its whole read buffer before every read, 128 KiB by
/// default, and a player's frames are hundreds of bytes: profiling a gateway
/// forwarding seat frames found that memset beside `recvfrom` itself, and
/// the buffer's pages resident for every socket. A frame bigger than this
/// is read in several calls.
pub(crate) const PLAYER_READ_BUFFER: usize = 8 << 10;

/// Waits until the game's engine is attached.
pub(crate) async fn engine_ready(ready: &mut tokio::sync::watch::Receiver<bool>) -> bool {
    let wait = async {
        loop {
            if *ready.borrow_and_update() {
                return true;
            }
            if ready.changed().await.is_err() {
                return false;
            }
        }
    };
    tokio::time::timeout(std::time::Duration::from_secs(ENGINE_WAIT_SECS), wait)
        .await
        .unwrap_or(false)
}

/// Sends one frame to a game's engine down the link the socket took when it
/// attached. False once that engine's link is gone, which is the end of this
/// socket: the game is over or its engine has left.
pub(crate) fn to_engine(link: &lobby::EngineLink, msg: v1::envelope::Msg) -> bool {
    link.send(Envelope { msg: Some(msg) }).is_ok()
}

/// Whether chair `seat` of `game` still holds a seat token. A seated
/// player's chair loses it only when their account is deleted (#292).
pub(crate) fn holds_token(game: &lobby::LobbyGame, seat: usize) -> bool {
    game.seats
        .get(seat)
        .is_some_and(|chair| chair.seat_token_hash.is_some())
}

/// Closes a socket over its frame allowance, with 1008 and the reason.
///
/// Finishes the closing handshake instead of resetting TCP with frames
/// unread, which can lose the reason on its way. No drained message goes
/// anywhere. Bounds time, work and bytes even for an uncooperative peer, and
/// yields so that frames already here cannot starve the deadline.
pub(crate) async fn close_over_count(socket: &mut WebSocket) {
    let over = axum::extract::ws::CloseFrame {
        code: axum::extract::ws::close_code::POLICY,
        reason: "too many frames".into(),
    };
    let _ = tokio::time::timeout(std::time::Duration::from_secs(1), async {
        if socket.send(Message::Close(Some(over))).await.is_err() {
            return;
        }
        let mut bytes_left: usize = 1024 * 1024;
        for _ in 0..16_384 {
            let length = match socket.recv().await {
                Some(Ok(Message::Binary(data) | Message::Ping(data) | Message::Pong(data))) => {
                    data.len()
                }
                Some(Ok(Message::Text(text))) => text.len(),
                Some(Ok(Message::Close(_)) | Err(_)) | None => break,
            };
            let Some(remaining) = bytes_left.checked_sub(length) else {
                break;
            };
            bytes_left = remaining;
            tokio::task::yield_now().await;
        }
    })
    .await;
}

/// Closes a seat socket that sent more than its allowance (#284), with 1008
/// and a line in the log.
///
/// Closed rather than dropped: a client whose answer vanished would wait on
/// a question it thinks it answered, and a closed one dials again on its own
/// schedule.
pub(crate) async fn close_over_allowance(
    socket: &mut WebSocket,
    game_id: &str,
    seat: usize,
    meter: &seatrate::Meter,
) {
    tracing::warn!(
        game_id,
        seat,
        frames = meter.frames,
        largest_burst = meter.largest_burst(),
        "seat socket over its frame allowance; closing"
    );
    close_over_count(socket).await;
}

/// What a seat socket holds for its life, taken once as it attaches.
pub(crate) struct Attached {
    /// Everything the engine addresses to this seat.
    rx: tokio::sync::broadcast::Receiver<bytes::Bytes>,
    /// The lobby's changes, for a chair that loses its seat token.
    changed: tokio::sync::broadcast::Receiver<()>,
    /// Exclusive engine ownership, including cancellation-safe departure.
    connection: Connection,
}

/// Subscribes seat `seat` of `game_id`, waits for its engine and tells it
/// the seat is here. `None` when there is no such seat or no engine.
async fn attach(
    state: &Shared,
    game_id: &str,
    seat: usize,
    authorization: &SeatAuthorization,
    live: &Live,
    ownership: Ownership,
) -> Option<Attached> {
    // Subscribe BEFORE announcing the seat, so this socket cannot miss its
    // own first view; every envelope addressed to this seat arrives here,
    // including the ones produced by the opponent's actions.
    //
    // The lobby's changes too, under the same lock the chair is read with:
    // a chair loses its seat token when its player's account is deleted
    // (#292), which the socket hears about as a change and then reads.
    let (rx, mut ready, changed) = {
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(game_id)
            .filter(|g| holds_token(g, seat))?;
        (
            game.outbox(seat).subscribe(),
            game.ready.subscribe(),
            state.lobby_changed.subscribe(),
        )
    };
    if !engine_ready(&mut ready).await {
        tracing::warn!(game_id, seat, "no engine attached; seat socket closing");
        return None;
    }
    if !authorization.stands(state, game_id, seat, live) {
        return None;
    }
    let link = ownership.attach(state.lobby.lock().games.get_mut(game_id)?, seat)?;
    let connection = Connection {
        state: state.clone(),
        game: game_id.into(),
        seat,
        ownership,
        link,
    };
    Some(Attached {
        rx,
        changed,
        connection,
    })
}

/// Sends `first` and up to 64 immediately queued frames from `rx` in a single
/// WebSocket flush. Returns `Ok(Some(n))` if `rx` reported lagging by `n`
/// messages after the batch, `Ok(None)` if flushed normally, or `Err(())` if
/// the socket failed.
pub(crate) async fn send_broadcast_batch<S: futures_util::Sink<Message> + Unpin>(
    socket: &mut S,
    first: bytes::Bytes,
    rx: &mut tokio::sync::broadcast::Receiver<bytes::Bytes>,
) -> Result<Option<u64>, ()> {
    use futures_util::SinkExt as _;
    use tokio::sync::broadcast::error::TryRecvError;
    socket.feed(Message::Binary(first)).await.map_err(|_| ())?;
    let mut lagged = None;
    for _ in 0..64 {
        match rx.try_recv() {
            Ok(more) => {
                socket.feed(Message::Binary(more)).await.map_err(|_| ())?;
            }
            Err(TryRecvError::Lagged(n)) => {
                lagged = Some(n);
                break;
            }
            Err(TryRecvError::Empty | TryRecvError::Closed) => break,
        }
    }
    socket.flush().await.map_err(|_| ())?;
    Ok(lagged)
}

/// One seat's socket: while participating, its frames go to the engine
/// tagged with its seat. An eliminated player can stay to watch on the
/// existing connection. Every input still spends the same allowance.
///
/// The gateway never decodes either direction. It cannot: it does not link the
/// rules kernel, and the whole point of the engine plane is that it does not
/// have to.
///
/// Ownership checks and synchronous engine enqueues share the lobby lock, so
/// an old socket cannot act or detach after a replacement attaches.
///
/// The socket watches `live`, its session's state: the moment that ends the
/// socket goes, in both directions, and the arm comes first so that a frame
/// already waiting does not get in ahead of it. No stale action reaches an
/// engine, because each is checked by [`SeatAuthorization::stands`] after
/// reception, and that check waits on nothing.
async fn run_game_socket(
    state: Shared,
    game_id: String,
    seat: usize,
    authorization: SeatAuthorization,
    live: Arc<Live>,
    ownership: Ownership,
    socket: WebSocket,
) {
    let Some(attached) = attach(&state, &game_id, seat, &authorization, &live, ownership).await
    else {
        return;
    };
    // The host could still change the setup while we waited for the
    // engine. Check the final table before draining even the first frame.
    if let Some(why) =
        super::game_types::socket_refusal(&state, &game_id, &authorization.game_types)
    {
        let protocol = table_protocol(&state, &game_id);
        refuse_seat(socket, why, protocol, protocol).await;
        return;
    }
    serve_chair(state, game_id, seat, authorization, live, attached, socket).await;
}

async fn serve_chair(
    state: Shared,
    game_id: String,
    seat: usize,
    authorization: SeatAuthorization,
    live: Arc<Live>,
    attached: Attached,
    mut socket: WebSocket,
) {
    let Attached {
        mut rx,
        mut changed,
        connection,
    } = attached;
    // What this seat sends, for the line logged when it goes, and how much
    // it may (#284).
    // The player's own chair counts them as here (`presence.rs`); a seat
    // bridge's does not, its host is counted by `Lobby::bridging_accounts`.
    let account = player_account(&state, &game_id, seat);
    let present = account.as_deref().map(|id| state.presence.enter(id));
    let opened = std::time::Instant::now();
    let mut meter = seatrate::Meter::new(opened);
    let mut allowance = seatrate::Allowance::new(opened, seatrate::RATE, seatrate::BURST);
    let mut volume = seatrate::Allowance::new(opened, seatrate::KIB_RATE, seatrate::KIB_BURST);
    let mut recheck = tokio::time::interval(std::time::Duration::from_secs(5));
    let mut draining = false;
    loop {
        if draining && rx.is_empty() {
            break;
        }
        tokio::select! {
            biased;
            _ = live.ended() => break,
            _ = recheck.tick() => {
                if !connection.active() || !authorization.stands(&state, &game_id, seat, &live) { break; }
            }
            frame = socket.recv(), if !draining => {
                if let Some(Ok(message)) = &frame
                    && !within_allowance(&mut meter, &mut allowance, &mut volume, message)
                {
                    close_over_allowance(&mut socket, &game_id, seat, &meter).await;
                    break;
                }
                match frame {
                    // At most `MAX_SEAT_FRAME`: the socket refuses a bigger
                    // message before it is read (`game_ws`).
                    Some(Ok(Message::Binary(data))) => {
                        // Every action is authorized after reception, so no
                        // stale action reaches an engine.
                        if !authorization.stands(&state, &game_id, seat, &live) { break; }
                        let tagged = v1::envelope::Msg::SeatFrame(v1::SeatFrame {
                            seat: seat as u32,
                            envelope: data,
                        });
                        if !connection.relay(tagged) {
                            // A probe can cross the engine's last batch.
                            // Stop reading input and let queued results pass
                            // the same per-batch checks as any other view.
                            if !connection.active() { break; }
                            draining = true;
                        }
                    }
                    // Pings are answered by axum; ignore other frame kinds.
                    Some(Ok(_)) => {}
                    Some(Err(_)) | None => break,
                }
            }
            update = rx.recv() => {
                let lagged = match update {
                    Ok(bytes) => {
                        // Nothing goes to a client whose session ended either.
                        if !connection.active() || !live.stands(crate::sessions::now()) { break; }
                        let Ok(lagged) = send_broadcast_batch(&mut socket, bytes, &mut rx).await
                        else {
                            break;
                        };
                        lagged
                    }
                    Err(RecvError::Lagged(n)) => Some(n),
                    Err(RecvError::Closed) => break,
                };
                if let Some(n) = lagged {
                    // Dropping the player was the old answer. Now that a
                    // seat's whole state can be rebuilt on demand, ask for
                    // it instead: the gap in the stream stops mattering.
                    tracing::warn!(game_id, seat, n, "seat socket lagged; resyncing");
                    let resync = v1::envelope::Msg::SeatAttached(v1::SeatAttached {
                        seat: seat as u32,
                        resync: true,
                    });
                    if !authorization.stands(&state, &game_id, seat, &live) || !connection.relay(resync) {
                        break;
                    }
                }
            }
            // Its player's account was deleted (#292): the chair is the
            // house's once the engine hears the seat has gone, and the
            // socket goes now.
            news = changed.recv() => {
                if matches!(news, Err(RecvError::Closed)) || !connection.active() {
                    break;
                }
            }
        }
    }
    tracing::info!(
        game_id,
        seat,
        frames = meter.frames,
        busiest_second = meter.busiest_second(),
        largest_burst = meter.largest_burst(),
        "seat socket closed"
    );
    // The engine runs a decision clock only for a seat that can answer, so it
    // hears departure before network closing can wait. A replaced socket's
    // guard cannot detach its successor; cancellation drops the guard too.
    drop(connection);
    drop(present);
    if let Some(account) = account {
        crate::departure::socket_closed(&state, &account);
    }
    let _ = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        socket.send(Message::Close(live.close_frame())),
    )
    .await;
}

/// Counts `message`, and says whether it is within what a seat may send (#284):
/// `allowance` in frames, `volume` in KiB.
fn within_allowance(
    meter: &mut seatrate::Meter,
    allowance: &mut seatrate::Allowance,
    volume: &mut seatrate::Allowance,
    message: &Message,
) -> bool {
    let now = std::time::Instant::now();
    meter.note(now);
    let kib = match message {
        Message::Binary(data) => data.len() / 1024,
        _ => 0,
    };
    allowance.admit(now) && (0..kib).all(|_| volume.admit(now))
}

/// Delegated bridge sockets do not count as a player's own online presence.
fn player_account(state: &Shared, game: &str, seat: usize) -> Option<String> {
    state
        .lobby
        .lock()
        .games
        .get(game)?
        .seats
        .get(seat)?
        .account_id
        .clone()
}

#[cfg(test)]
mod tests;
