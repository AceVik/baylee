//! `/games/{id}/watch`: a spectator's socket
//! (`docs/protocol/watching.md` §"Spectators (protocol 26)").
//!
//! One stream per game, the engine's public view, handed to every watching
//! socket without being decoded. Nothing a spectator sends reaches the
//! engine: a spectator has nothing to say to a game. The gateway's count of
//! open watch sockets is the number the listing and the seats are told.

pub(crate) mod hidden;
pub(crate) mod unseen;

use super::seat_socket::{
    MAX_SEAT_FRAME, PLAYER_READ_BUFFER, engine_ready, refuse_seat, table_protocol,
};
use super::tickets::WatchParams;
use crate::{
    ErrorBody, Json, LobbyState, Message, Path, Query, RecvError, Shared, State, StatusCode,
    TICKET_REFUSED, WebSocket, WebSocketUpgrade, err, lobby, seatrate, social::follow,
    spend_ticket, v1, wsticket,
};

/// Both ticket issue and upgrade check the kind of visit. Only a named
/// ticket can proceed to the friend's authorization at a ranked table.
pub(super) fn watch_door(
    game: &lobby::LobbyGame,
    pass: Option<crate::world::WatchPass>,
    named: bool,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if named && pass.is_none() && follow::ranked_duel(game).is_some() {
        if crate::moderation::two_hosts(game) {
            return Err(err(
                StatusCode::CONFLICT,
                baylee_protocol::social::TWO_HOSTS,
            ));
        }
        return Ok(());
    }
    may_watch(game, pass)
}

/// Ordinary tables follow the host's public flag. A private world table
/// always requires its own live authorization, even if the flag changes.
pub(crate) fn may_watch(
    game: &lobby::LobbyGame,
    pass: Option<crate::world::WatchPass>,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let allowed = match pass {
        Some(_) => game.world.is_some() && game.state == LobbyState::Playing,
        None => game.world.is_none() && follow::open(game),
    };
    if !allowed {
        return Err(err(StatusCode::NOT_FOUND, baylee_protocol::NO_SUCH_GAME));
    }
    Ok(())
}

/// `GET /games/{id}/watch`: one spectator's socket.
///
/// @channel watch /games/{id}/watch
/// @scope public
/// @summary A spectator's socket
/// @description A spectator's socket at a running table. A ranked duel
/// requires a named `friend_watch` ticket. Both admission checks apply
/// again at upgrade. A refused visit answers `403` and a duel on two
/// hosts answers `409`. An ordinary `watch` ticket for a ranked duel
/// answers `404`. The socket carries the public stream, the same for every
/// spectator, as one protobuf `Envelope` (`baylee.v1`) per binary frame,
/// which the gateway hands on without decoding; nothing a spectator sends
/// reaches the engine. Buy a ticket with the session (`POST /ws-ticket`
/// with `{"socket":"watch","game":"<id>"}`), then open the socket with it
/// and the protocol the client speaks (`baylee_protocol::watch_socket_path`
/// builds the address). The upgrade asks the ticket's questions again and
/// is refused as an HTTP answer, not a frame: with `401` for no ticket, or
/// with `ticket expired or used` for one that is unknown, spent, expired
/// or for another socket or game, or whose session has since signed out or
/// lapsed; with `404` and `no such game` whenever this viewer cannot
/// watch the table, including when play has ended; with
/// `403` and `ban` or `terms_required` when the account is banned or must
/// accept new terms, `401` when it must choose a new password, and `503`
/// when the account store cannot be asked. A client of another protocol
/// than the table's (as at a seat) is let in, sent one `HelloAck` and closed. Otherwise
/// the socket waits up to 30 seconds for the game's engine (and closes if
/// none attaches), the engine is told the spectator count, and every
/// spectator is sent a whole snapshot (`GameStaticMsg`, `StateDelta` with
/// the whole public log, and `Curtain`); a socket that falls behind asks for
/// the same. A spectator is never waited for by the curtain, never on a
/// clock, and may leave at any time. A frame the spectator sends is dropped,
/// and one over 64 KiB ends the connection. More than 512 frames at once, or
/// 240 a second after that, close the socket with 1008 and `too many frames`,
/// frames of every kind counted; its bytes are read at 16 KiB a second at
/// most, 256 KiB at once, for it has nothing to say. An account holding 32
/// sockets, or an address holding 256 of players', is refused `429` until one
/// closes. The socket watches its session: the moment it is signed out, revoked or banned, or it lapses, the
/// socket closes with a refusal (close code 4000, `docs/protocol/connecting.md`
/// §"Refusals"), and with a close frame without a code when the game ends.
/// A ranked visit requires confirmation from Central once a minute.
///
/// With a ticket of `POST /manage/games/{id}/watch` it is an administrator's
/// socket: they are told to nobody, and with `everything=true` the engine's
/// `AdministratorTable` comes beside the public stream, which no other socket
/// is ever sent (`docs/protocol/watching.md` §"What the administrator sees").
/// @ws-query ticket: String required "A single-use ticket bought for watching this game with `POST /ws-ticket` and the session"
/// @ws-query `game_types`: String "Comma-separated game types this client understands. Required for Star, Traitor, Hidden Teams, Emperor and Archenemy."
/// @ws-query protocol: u32 required "The protocol the client speaks (`PROTOCOL_VERSION`); another than the table's, or none, is answered with a `HelloAck` that is not compatible. The table's is the gateway's (`GET /info`), or an older one for a game an older engine build began"
/// @ws-query everything: bool "`true` asks for `AdministratorTable` as well. Only with an administrator's ticket; with a spectator's it changes nothing"
/// parameters:
///   id:
///     description: The game's id, as the lobby lists it.
/// @send `HelloAck`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `hello_ack`, from the gateway itself: the client's protocol is not the table's. `compatible` is false, `protocol_version` is the table's, `refusal` is `update_required` when the client's is older, and `message` is a sentence naming both. The only frame; the socket closes after it."
/// @send `GameStaticMsg`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `game_static`: the public opening payload, first in every snapshot and sent again before a view that shows a printing for the first time. `statics` is a `GameStatic` as `baylee_core::wire` writes it, whose print table holds only what was shown in public, never a decklist; `your_seat` is seat 0, the side the table is drawn from."
/// @send `StateDelta`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `state_delta`: the public table. `view_frame` is a `ViewFrame` of the public view drawn from seat 0 (no private hand, question, looked-at card, clock or policy, and a face-down card is a blank), whole on arrival and when a socket falls behind, then what changed; `log` is a `LogTail` as `baylee_core::wire` writes it, the game log as nobody in particular may know it, appended by its `from`."
/// @send `ChoiceRequest`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `choice_request`, only at the end: `pending` is a `Pending` of `GameOver` as `baylee_core::wire` writes it."
/// @send `Spectators`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `spectators`: how many people watch the table (`count`), sent when it moves and when the socket attaches."
/// @send `Curtain`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `curtain`, empty: sent after every snapshot, so a spectator's table is open at once."
/// @send `GameClosed`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `game_closed`: an admin ended the game, and nobody won or lost; `reason` is the admin's words. The last frame of the game."
/// @send `AdministratorTable`: proto(baylee.v1.Envelope) application/x-protobuf "Envelope case `administrator_table`, only to an administrator who asked for everything: the hands, libraries and sideboards, what lies face down, and who is being asked since when. `frame` is an `AdministratorFrame` as `baylee_core::wire` writes it, of the layout `layout`: whole on arrival and when a socket falls behind, then the piles that changed."
pub(crate) async fn watch_ws(
    State(state): State<Shared>,
    Path(id): Path<String>,
    Query(params): Query<WatchParams>,
    ws: WebSocketUpgrade,
) -> Result<axum::response::Response, (StatusCode, Json<ErrorBody>)> {
    let ticket = params
        .ticket
        .as_deref()
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing ticket"))?;
    let door = wsticket::Door::Watch {
        game_id: id.clone(),
    };
    let (session, world, friend) = match spend_ticket(&state, ticket, &door)? {
        wsticket::Grant::Watch {
            session,
            world,
            friend,
            ..
        } => (session, world, friend),
        wsticket::Grant::Unseen { session, .. } => {
            return unseen::open(state, id, &params, &session, ws).await;
        }
        _ => return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED)),
    };
    {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, baylee_protocol::NO_SUCH_GAME))?;
        // Asked again at the door: the host may have closed the table to
        // spectators since the ticket was bought.
        watch_door(game, world, friend.is_some())?;
    }
    let table = table_protocol(&state, &id);
    if let Some(why) = baylee_protocol::table_refusal("This client", params.protocol, table)
        .or_else(|| super::game_types::socket_refusal(&state, &id, &params.game_types))
    {
        return Ok(ws.on_upgrade(move |socket| refuse_seat(socket, why, params.protocol, table)));
    }
    // Whose socket it is, for the friends list's "watching" (`social/`):
    // the session that bought the ticket, if it still stands.
    let watcher = crate::central::resolve_digest(&state, session)
        .await
        .map_err(|status| err(status, TICKET_REFUSED))?
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    crate::moderation::admit(&watcher)?;
    crate::terms_admit(&watcher)?;
    let arrival = if let Some((tag, account)) = friend {
        let (current, viewer) = follow::authorize(&state, &watcher, &id, &tag).await?;
        if current != account {
            return Err(err(
                StatusCode::FORBIDDEN,
                "this table does not allow spectators",
            ));
        }
        Some((account, viewer))
    } else {
        None
    };
    let live =
        crate::central::watched(&state, &watcher).map_err(|status| err(status, TICKET_REFUSED))?;
    let place = crate::presence::socket_place(&state, &watcher.account_id)?;
    let revoked = match world {
        Some(pass) => Some(
            state
                .world
                .open_watch(&id, &watcher.account_id, &watcher.key, pass)
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?,
        ),
        None => None,
    };
    // A private encounter must not appear in a public "watching" status.
    let watcher = revoked.is_none().then_some(watcher.account_id);
    Ok(ws
        .max_message_size(MAX_SEAT_FRAME)
        .max_frame_size(MAX_SEAT_FRAME)
        .read_buffer_size(PLAYER_READ_BUFFER)
        .on_upgrade(move |socket| async move {
            let _place = place;
            run_watch_socket(state, id, watcher, revoked, live, socket, arrival).await;
        }))
}

/// Tells the engine who watches `game`: the spectators everybody is told of
/// and the unseen. `joined` asks for the whole public table for all of them,
/// `unseen_joined` for the unseen alone, with everything for those who want it.
fn tell_engine(game: &lobby::LobbyGame, joined: bool, unseen_joined: bool) {
    let Some(link) = &game.engine else {
        return;
    };
    let changed = v1::SpectatorsChanged {
        count: game.watching,
        joined,
        unseen: u32::try_from(game.unseen.len()).unwrap_or(u32::MAX),
        unseen_joined,
        unseen_everything: unseen::everything(game),
    };
    let _ = link.send(v1::Envelope {
        msg: Some(v1::envelope::Msg::SpectatorsChanged(changed)),
    });
}

/// Moves the game's spectator count by `by` and tells its engine; `joined`
/// asks the engine for a whole snapshot. Returns the engine's link.
fn recount(state: &Shared, game_id: &str, joined: bool) -> Option<lobby::EngineLink> {
    let link = {
        let mut lobby = state.lobby.lock();
        let game = lobby.games.get_mut(game_id)?;
        if joined {
            game.watching += 1;
        } else {
            game.watching = game.watching.saturating_sub(1);
        }
        tell_engine(game, joined, false);
        game.engine.clone()
    };
    state.lobby_moved();
    link
}

/// Whether a spectator who has just arrived is sent `envelope`: the opening
/// payload, with which the table they asked for begins (field 13 of
/// `Envelope`), or the word that the game was closed (field 39). Whatever else
/// comes before the payload belongs to a stream that was running without them.
fn begins_a_table(envelope: &[u8]) -> bool {
    envelope.starts_with(&[0x6a]) || envelope.starts_with(&[0xba, 0x02])
}

/// Only a world spectator has a separate revocation channel.
async fn world_revoked(revoked: Option<tokio::sync::oneshot::Receiver<()>>) {
    if let Some(rx) = revoked {
        let _ = rx.await;
    } else {
        std::future::pending::<()>().await;
    }
}

/// One spectator's socket: the game's public stream out, nothing in.
pub(crate) async fn run_watch_socket(
    state: Shared,
    game_id: String,
    watcher: Option<String>,
    revoked: Option<tokio::sync::oneshot::Receiver<()>>,
    live: std::sync::Arc<crate::sessions::Live>,
    mut socket: WebSocket,
    arrival: Option<(String, String)>,
) {
    let revoked = world_revoked(revoked);
    tokio::pin!(revoked);
    let (mut rx, mut ready, public) = {
        let mut lobby = state.lobby.lock();
        let Some(game) = lobby.games.get_mut(&game_id) else {
            return;
        };
        (
            game.spectator_outbox.subscribe(),
            game.ready.subscribe(),
            game.ranked.is_none(),
        )
    };
    tokio::select! {
        biased;
        () = &mut revoked => return,
        ready = engine_ready(&mut ready) => if !ready { return; }
    }
    // Subscribed before the engine hears of us, so the snapshot it answers
    // with is not missed.
    if recount(&state, &game_id, true).is_none() {
        return;
    }
    let withdrawn = follow::visit(&state, &game_id, arrival, watcher.as_deref(), &live);
    tokio::pin!(withdrawn);
    let presence = watcher.as_deref().filter(|_| public);
    if let Some(account) = presence {
        state.social.watch_start(account, &game_id);
    }
    tracing::info!(game_id, "spectator socket opened");
    let mut allowance =
        seatrate::Allowance::new(std::time::Instant::now(), seatrate::RATE, seatrate::BURST);
    let mut over = false;
    // Whether the table they asked for has begun to come.
    let mut begun = false;
    loop {
        tokio::select! {
            biased;
            _ = live.ended() => break,
            () = &mut revoked => break,
            () = &mut withdrawn => break,
            frame = socket.recv() => match frame {
                // A spectator answers nothing: whatever it sends is dropped.
                Some(Ok(_)) if allowance.admit(std::time::Instant::now()) => {}
                Some(Ok(_)) => {
                    over = true;
                    break;
                }
                Some(Err(_)) | None => break,
            },
            update = rx.recv() => {
                let lagged = match update {
                    Ok(bytes) => {
                        if !live.stands(crate::sessions::now()) { break; }
                        begun |= begins_a_table(&bytes);
                        if !begun { continue; }
                        let send = super::seat_socket::send_broadcast_batch(&mut socket, bytes, &mut rx);
                        let lagged = tokio::select! {
                            biased;
                            _ = live.ended() => break,
                            () = &mut revoked => break,
                            () = &mut withdrawn => break,
                            result = tokio::time::timeout(std::time::Duration::from_secs(5), send) => {
                                let Ok(Ok(lagged)) = result else { break };
                                lagged
                            },
                        };
                        lagged.is_some()
                    }
                    Err(RecvError::Lagged(_)) => true,
                    Err(RecvError::Closed) => break,
                };
                // Behind: a fresh snapshot rather than a gap. Every spectator
                // shares the stream, so they all get it; it is idempotent.
                if lagged {
                    let lobby = state.lobby.lock();
                    if let Some(game) = lobby.games.get(&game_id) {
                        tell_engine(game, true, false);
                    }
                }
            },
            ended = ready.changed() => {
                if ended.is_err() || !*ready.borrow() {
                    break;
                }
            }
        }
    }
    if over {
        super::seat_socket::close_over_count(&mut socket).await;
    } else {
        let last = socket.send(Message::Close(live.close_frame()));
        let _ = tokio::time::timeout(std::time::Duration::from_secs(1), last).await;
    }
    if let Some(account) = presence {
        state.social.watch_end(account, &game_id);
    }
    recount(&state, &game_id, false);
    tracing::info!(game_id, "spectator socket closed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message as _;

    #[test]
    fn a_spectator_is_sent_nothing_before_their_table() {
        use v1::envelope::Msg;
        let begins = |msg| begins_a_table(&v1::Envelope { msg: Some(msg) }.encode_to_vec());
        assert!(begins(Msg::GameStatic(v1::GameStaticMsg {
            statics: vec![1],
            ..v1::GameStaticMsg::default()
        })));
        assert!(begins(Msg::GameClosed(v1::GameClosed::default())));
        assert!(!begins(Msg::StateDelta(v1::StateDelta::default())));
        assert!(!begins(Msg::ChoiceRequest(v1::ChoiceRequest::default())));
        assert!(!begins(Msg::Spectators(v1::Spectators { count: 0 })));
        assert!(!begins(Msg::Curtain(v1::Curtain::default())));
    }
}
