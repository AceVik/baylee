//! `/lobby/ws`: the listing, pushed whole whenever the lobby moves.

use crate::{
    ErrorBody, Json, LobbyWsParams, Message, Query, RecvError, Shared, State, StatusCode,
    TICKET_REFUSED, WebSocket, WebSocketUpgrade, auth, err, legacy_token, listing_page, lobby,
    seatrate, spend_ticket, store, wsticket,
};
use tokio::time::{Instant, sleep_until, timeout_at};

/// The lobby's push channel.
///
/// The listing used to be re-read every two seconds by every client sitting
/// in the lobby, because nothing could tell them a chair had moved. This can:
/// it sends the listing on connect and again whenever anything in the lobby
/// changes, rendered for *this* reader with *their* search.
///
/// @channel lobby /lobby/ws
/// @scope public
/// @summary The lobby feed
/// @description The lobby listing, pushed: the page this socket asked for,
/// sent as the socket opens and again, whole, whenever anything in the lobby
/// changes (a table opened or closed, a chair taken, freed, arranged or
/// readied, a game started or ended, the first engine agent arriving or the
/// last one leaving, an account coming online or going, told at most once a
/// second). A page identical to the one this socket was sent last is not
/// sent again. It is the object `GET /lobby/games` answers for the
/// same query, rendered for the caller. A reader that falls behind is sent
/// the newest page, never the ones it missed. A change of search or page is
/// a new subscription, so close the socket and open another with the new
/// query. Buy a ticket with the session (`POST /ws-ticket` with
/// `{"socket":"lobby"}`) and open the socket with it and the search of
/// `GET /lobby/games` (`q`, `offset`, `limit`, `waiting_only`). The
/// upgrade is refused as an HTTP answer, not a frame: with `401` and
/// `ticket expired or used` for a ticket that is unknown, spent, expired or
/// for another socket, or whose session has since signed out, lapsed, been
/// banned or must accept new terms, and with `503` when the account store
/// cannot be asked. The client sends nothing: the gateway reads the socket
/// only to notice it closing. It pings every 20 seconds and drops a socket
/// that has said nothing for 50 (a pong counts). The socket watches its
/// session: the moment it is signed out, revoked or banned, it lapses, or the
/// account is deleted, the socket closes with a refusal (close code 4000,
/// `docs/protocol.md` §"Refusals"). Baylee Central being away ends nothing.
/// An open lobby socket counts its account as online
/// (`GET /lobby/stats`) and keeps its waiting-room chairs. A frame over 1 KiB
/// ends the connection. More than 512 frames at once, or 240 a second after
/// that, close it with 1008 and `too many frames`, and its bytes are read as a
/// seat's are (`/games/{id}/ws`). An account holding 32 sockets (lobby, social and
/// spectator together) is refused `429` until one closes.
/// @ws-query ticket: String required "A single-use ticket bought for the lobby feed with `POST /ws-ticket`"
/// @ws-query token: String deprecated "Instead of a ticket, the session token itself, as clients from before tickets send it; accepted until 2026-10-31 (UTC) and then refused with `401`. A ticket wins when both are sent."
/// @ws-query q: String "Text to find, case-insensitively and anywhere, in a table's name or its host's display name; a table's exact id also matches. Blank matches every table."
/// @ws-query offset: u32 "How many matching tables to skip; 0 when absent."
/// @ws-query limit: u32 default=25 "How many tables the page holds: 25 when absent, and anything outside 1 to 100 is taken as the nearer of the two."
/// @ws-query `waiting_only`: bool "Whether to leave out the games already being played; `true`, `1` and `yes` say so."
/// @send Page: `$LobbyPage` application/json "The page this socket asked for, whole: on connect and after every change to the lobby"
pub(crate) async fn lobby_ws(
    State(state): State<Shared>,
    Query(params): Query<LobbyWsParams>,
    ws: WebSocketUpgrade,
) -> Result<axum::response::Response, (StatusCode, Json<ErrorBody>)> {
    let (account_id, live) = if let Some(ticket) = params.ticket.as_deref() {
        let wsticket::Grant::Lobby {
            account_id,
            session,
        } = spend_ticket(&state, ticket, &wsticket::Door::Lobby)?
        else {
            return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
        };
        // The session that asked must still stand: signed out, lapsed, or
        // its account deleted since, the ticket opens nothing.
        match crate::central::resolve_digest(&state, session)
            .await
            .map_err(|status| err(status, TICKET_REFUSED))?
        {
            Some(resolved)
                if resolved.account_id == account_id
                    && crate::moderation::admit(&resolved).is_ok()
                    && crate::terms_admit(&resolved).is_ok() =>
            {
                let live = crate::central::watched(&state, &resolved)
                    .map_err(|status| err(status, TICKET_REFUSED))?;
                (account_id, live)
            }
            _ => {
                tracing::debug!("a lobby ticket outlived its session");
                return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
            }
        }
    } else {
        let token = legacy_token(&state, params.token.as_deref(), "/lobby/ws")?;
        let digest = auth::token_digest(token);
        let session = crate::central::resolve_digest(&state, digest)
            .await
            .map_err(|status| err(status, TICKET_REFUSED))?
            .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid or expired token"))?;
        crate::moderation::admit(&session)?;
        crate::terms_admit(&session)?;
        let live = crate::central::watched(&state, &session)
            .map_err(|status| err(status, TICKET_REFUSED))?;
        (session.account_id, live)
    };
    let place = crate::presence::socket_place(&state, &account_id)?;
    Ok(ws
        .max_message_size(MAX_LOBBY_FRAME)
        .max_frame_size(MAX_LOBBY_FRAME)
        .on_upgrade(move |socket| async move {
            let _place = place;
            run_lobby_socket(state, account_id, live, params.query, socket).await;
        }))
}

/// The biggest frame a lobby socket takes: the client says nothing here, and
/// a pong is at most the 125 bytes a control frame may carry.
const MAX_LOBBY_FRAME: usize = 1024;

/// How often a quiet lobby socket is pinged.
const PING_EVERY: std::time::Duration = std::time::Duration::from_secs(20);

/// How long a lobby socket may go without a word (a pong counts) before it
/// is taken for dead: two pings unanswered and some slack.
const QUIET: std::time::Duration = std::time::Duration::from_secs(50);

/// How long a socket over its allowance has to take the reason.
const LAST_WORD: std::time::Duration = std::time::Duration::from_secs(1);

/// Pushes the listing to one reader until they go away.
pub(crate) async fn run_lobby_socket(
    state: Shared,
    account_id: String,
    live: std::sync::Arc<crate::sessions::Live>,
    query: lobby::LobbyQuery,
    mut socket: WebSocket,
) {
    // Subscribed before asking whether the account is still there (#292):
    // one deleted after the door read its session is refused here, and one
    // deleted later is named on `departed`.
    let mut departed = state.departed.subscribe();
    if !matches!(store::account(&state.db, &account_id).await, Ok(Some(_))) {
        let _ = socket.send(Message::Close(None)).await;
        return;
    }
    // Counted as present for as long as this socket is open, and no longer:
    // every return below drops it (`GET /lobby/stats`). Before subscribing to
    // the lobby's changes, so the wake its own arrival may send everybody is
    // not news to this socket, whose opening page already counts it.
    let present = state.presence.enter(&account_id);
    // Subscribed before the first send, so a change that lands while the
    // opening listing is being rendered is not lost between the two.
    let mut changed = state.lobby_changed.subscribe();
    serve_listing(
        &state,
        &account_id,
        &live,
        &query,
        &mut socket,
        &mut changed,
        &mut departed,
    )
    .await;
    drop(present);
    crate::departure::socket_closed(&state, &account_id);
}

/// A client that stops reading must not keep its presence alive by
/// blocking the socket task in a write, including a final close frame.
async fn send_before(socket: &mut WebSocket, message: Message, deadline: Instant) -> bool {
    matches!(timeout_at(deadline, socket.send(message)).await, Ok(Ok(())))
}

/// The listing, sent and re-sent until the socket or the account goes.
async fn serve_listing(
    state: &Shared,
    account_id: &str,
    live: &crate::sessions::Live,
    query: &lobby::LobbyQuery,
    socket: &mut WebSocket,
    changed: &mut tokio::sync::broadcast::Receiver<()>,
    departed: &mut tokio::sync::broadcast::Receiver<String>,
) {
    // A socket whose far end vanished without a word (a lid closed, a
    // network gone) is never read as closed by `recv`; a ping it cannot
    // answer is how it is found (#B7). Every client answers pings on its
    // own (tungstenite, browsers), so silence past `QUIET` is a dead line.
    let mut ping = tokio::time::interval(PING_EVERY);
    ping.tick().await;
    let mut deadline = Instant::now() + QUIET;
    let mut sent = axum::extract::ws::Utf8Bytes::default();
    let mut allowance =
        seatrate::Allowance::new(std::time::Instant::now(), seatrate::RATE, seatrate::BURST);
    loop {
        let Ok(page) = timeout_at(deadline, listing_page(state, account_id, query)).await else {
            return;
        };
        let page: axum::extract::ws::Utf8Bytes = page.to_string().into();
        // A wake for what this reader cannot see (a table on another page, an
        // arrival its opening page already counted) renders the page it has,
        // and that is not sent again.
        if page.as_str() != sent.as_str() {
            if !send_before(socket, Message::Text(page.clone()), deadline).await {
                return;
            }
            sent = page;
        }
        loop {
            tokio::select! {
                // Its session ended: signed out, banned or revoked.
                _ = live.ended() => {
                    send_before(socket, Message::Close(live.close_frame()), deadline).await;
                    return;
                }
                // A reader that fell behind is sent the state of the world,
                // not the history it missed: the payload is the whole
                // listing every time, so one late send says everything the
                // skipped ones would have.
                news = changed.recv() => match news {
                    Ok(()) | Err(RecvError::Lagged(_)) => {
                        // Skip already queued invalidations before reading
                        // the current state. Later changes remain subscribed.
                        if !changed.is_empty() {
                            *changed = changed.resubscribe();
                        }
                        break;
                    }
                    Err(RecvError::Closed) => return,
                },
                gone = departed.recv() => match gone {
                    Ok(id) if id != account_id => {}
                    // Its own account is gone, or so many went at once that
                    // this reader lost count and cannot tell. A reader that
                    // is still signed in dials again and is let back in.
                    _ => {
                        send_before(socket, Message::Close(None), deadline).await;
                        return;
                    }
                },
                // The client says nothing on this socket, so the one thing
                // reading it learns is that it has gone. Without this arm a
                // closed socket was noticed only at the next lobby change,
                // and its reader counted as present until then
                // (`GET /lobby/stats`).
                said = socket.recv() => match said {
                    None | Some(Err(_) | Ok(Message::Close(_))) => return,
                    Some(Ok(_)) if allowance.admit(std::time::Instant::now()) => {
                        deadline = Instant::now() + QUIET;
                    }
                    Some(Ok(_)) => {
                        let over = Message::Close(Some(super::seat_socket::too_many_frames()));
                        send_before(socket, over, deadline.min(Instant::now() + LAST_WORD)).await;
                        return;
                    }
                },
                () = sleep_until(deadline) => return,
                _ = ping.tick() => {
                    if !send_before(socket, Message::Ping(Vec::new().into()), deadline).await {
                        return;
                    }
                }
            }
        }
    }
}
