//! `GET /social/ws` (§8.1): one socket per device, JSON text frames.
//!
//! Opened with a ticket for `{"socket":"social"}`, stating the protocol and
//! the social version. The client's first frame is `hello`, naming one of
//! its account's devices; nothing else is accepted before it. A frame over
//! [`wire::MAX_SOCIAL_FRAME`] or past the socket's allowance (40 at once,
//! then 10 a second) closes it with 1008. No frame, ticket or tag reaches a
//! log line.

use super::route::{self, Sending, Window};
use super::{OUT_QUEUE, Out, millis, person, presence, uid};
use crate::{
    ErrorBody, Json, Message, Query, RecvError, Shared, State, StatusCode, TICKET_REFUSED,
    WebSocket, WebSocketUpgrade, err, spend_ticket, store, wsticket,
};
use axum::extract::ws::{CloseFrame, close_code};
use baylee_protocol::refusal::REFUSAL_CLOSE;
use baylee_protocol::social::{
    self as wire, Down, Friend, GroupInfo, GroupInvite, Member, Person, Snapshot, SocialSettings,
    Up, WhispersFrom, Why,
};
use serde::Deserialize;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// What `/social/ws` is opened with. Never logged; no `Debug`.
#[derive(Deserialize)]
pub(crate) struct SocialParams {
    #[serde(default)]
    ticket: Option<String>,
    #[serde(default)]
    protocol: u32,
    #[serde(default)]
    social: u32,
}

/// How often a quiet socket is pinged, and how long it may go without a
/// word: as the lobby feed.
const PING_EVERY: Duration = Duration::from_secs(20);
const QUIET: Duration = Duration::from_secs(50);

/// How long a socket may take to say `hello`.
const HELLO_WITHIN: Duration = Duration::from_secs(30);

/// How long a client may leave a frame unread before its socket goes.
const SEND_WITHIN: Duration = Duration::from_secs(10);

/// The socket's frame allowance: 40 at once, then 10 a second.
const FRAME_RATE: u32 = 10;
pub(crate) const FRAME_BURST: u32 = 40;

/// What the transport reads at most: a frame between this and
/// [`wire::MAX_SOCIAL_FRAME`] is read and refused with 1008, anything
/// larger ends the connection in the transport.
const TRANSPORT_LIMIT: usize = 64 * 1024;

/// `GET /social/ws`: one chat device's socket.
///
/// @channel social /social/ws
/// @scope public
/// @summary Friends, presence and chat
/// @description One chat device's socket: friends and their presence,
/// friend requests, blocks, groups, table invites, the lobby chat and
/// end-to-end sealed messages. Buy a ticket with the session
/// (`POST /ws-ticket` with `{"socket":"social"}`) and open the socket with
/// it, the gateway's protocol and the chat protocol, in that order
/// (`baylee_protocol::social::social_socket_path` builds the address). The
/// upgrade is refused as an HTTP answer, not a frame: with `403` and
/// `this gateway has no chat` on a gateway without chat
/// (`BAYLEE_SOCIAL=off`), and with `401` and `ticket expired or used` for a
/// ticket that is unknown, spent, expired or for another socket, or whose
/// session has since signed out, lapsed, been banned or must accept new
/// terms. A socket that states
/// another protocol or chat version is sent one `refused` (`why` is
/// `protocol`, `message` names both versions) and closed. Every frame is one
/// JSON object in a text frame. The client's first frame is `hello`, within
/// 30 seconds, naming one of the account's registered devices; nothing else
/// is accepted before it, and a device that is not the account's is
/// answered `refused` (`why` is `device`) before the socket closes. The
/// gateway then sends `welcome`, a whole `snapshot`, the last 50 lobby chat
/// messages (`global`) it holds and up to 256 pending deliveries (`msg`);
/// more deliveries follow as `ack`s come. A client frame over 48 KiB closes
/// the socket with 1008 (over 64 KiB the transport drops the connection),
/// and so do more than 40 frames at once or more than 10 a second after
/// that, or, pings and pongs included, more than 512 at once or 240 a second;
/// its bytes are read at 256 KiB a second at most, 2 MiB at once, and more has
/// to wait; a binary frame closes it with 1003. It also closes with 1008 when
/// the first frame is not a `hello` and when a frame is not one of the client's
/// frames; with a refusal (close code 4000, `docs/protocol/connecting.md`
/// §"Refusals") the moment the session is signed out, revoked or banned, or it
/// lapses, which Baylee Central being away never is; with 1013 when the
/// database cannot be read; with 4001
/// when another socket says `hello` for the same device; with 4002 when a
/// guest's device is replaced; with 4003 when the device is removed; with 4004
/// when chat is switched off; and
/// with 1000 when the account is deleted. The gateway pings every 20
/// seconds and drops a socket that has said nothing for 50. An open social
/// socket counts its account as online and keeps its waiting-room chairs,
/// as a lobby socket does. An account holding 32 sockets, or an address
/// holding 256 of players', is refused `429` until one closes.
/// @ws-query ticket: String required "A single-use ticket bought for the social socket with `POST /ws-ticket`"
/// @ws-query protocol: u32 required "The protocol the client speaks (`PROTOCOL_VERSION`, as `GET /info` answers it); another, or none, is refused"
/// @ws-query social: u32 required "The chat protocol the client speaks (`SOCIAL_VERSION`, as `GET /info` answers it in `social.version`); another, or none, is refused"
/// @receive Up: `$Up` application/json "What the client sends: `hello` first and once, then `send`, `global`, `ack` and `presence`"
/// @send Down: `$Down` application/json "What the gateway sends: `welcome` and `snapshot` after `hello`, deliveries (`msg`), lobby chat (`global`), the answer to every send (`sent` or `refused`), and what changed (`presence`, `friend`, `group`, `members`, `keys_changed`, `invite`, `invite_gone`, `notice`)"
pub(crate) async fn social_ws(
    State(state): State<Shared>,
    Query(params): Query<SocialParams>,
    ws: WebSocketUpgrade,
) -> Result<axum::response::Response, (StatusCode, Json<ErrorBody>)> {
    if !state.social.on() {
        return Err(err(StatusCode::FORBIDDEN, "this gateway has no chat"));
    }
    let ticket = params
        .ticket
        .as_deref()
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing ticket"))?;
    let wsticket::Grant::Social {
        account_id,
        session,
    } = spend_ticket(&state, ticket, &wsticket::Door::Social)?
    else {
        return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
    };
    let live = match crate::central::resolve_digest(&state, session)
        .await
        .map_err(|status| err(status, TICKET_REFUSED))?
    {
        Some(session)
            if session.account_id == account_id
                && crate::moderation::admit(&session).is_ok()
                && crate::terms_admit(&session).is_ok() =>
        {
            crate::central::watched(&state, &session)
                .map_err(|status| err(status, TICKET_REFUSED))?
        }
        _ => return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED)),
    };
    let why = baylee_protocol::version_refusal("This client", params.protocol)
        .or_else(|| wire::social_version_refusal("This client", params.social));
    if let Some(why) = why {
        return Ok(ws.on_upgrade(move |socket| refuse(socket, why)));
    }
    let place = crate::presence::socket_place(&state, &account_id)?;
    Ok(ws
        .max_message_size(TRANSPORT_LIMIT)
        .max_frame_size(TRANSPORT_LIMIT)
        .read_buffer_size(crate::routes::PLAYER_READ_BUFFER)
        .on_upgrade(move |socket| async move {
            let _place = place;
            run(state, account_id, live, socket).await;
        }))
}

/// The one frame a socket of another version is sent before it closes.
async fn refuse(mut socket: WebSocket, why: String) {
    let frame = Down::Refused {
        req: None,
        why: Why::Protocol,
        missing: Vec::new(),
        extra: Vec::new(),
        message: Some(why),
    };
    if send(&mut socket, &frame).await {
        let _ = socket.send(Message::Close(None)).await;
    }
}

/// Sends one frame; whether it went.
async fn send(socket: &mut WebSocket, frame: &Down) -> bool {
    let Ok(text) = serde_json::to_string(frame) else {
        return false;
    };
    took(socket, Message::Text(text.into())).await
}

/// Whether `socket` took `message` within [`SEND_WITHIN`]. The loop waits here
/// and nowhere else, so a client that stops reading must not hold it: nothing
/// would notice a session ending, and its queue would stay.
async fn took(socket: &mut WebSocket, message: Message) -> bool {
    matches!(
        tokio::time::timeout(SEND_WITHIN, socket.send(message)).await,
        Ok(Ok(()))
    )
}

/// Closes with `code` and `reason`.
async fn close(socket: &mut WebSocket, code: u16, reason: &'static str) {
    let _ = socket
        .send(Message::Close(Some(CloseFrame {
            code,
            reason: reason.into(),
        })))
        .await;
}

/// Waits for the client's `hello`.
async fn hello(socket: &mut WebSocket) -> Option<(String, wire::PresenceSet)> {
    let deadline = tokio::time::sleep(HELLO_WITHIN);
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            () = &mut deadline => return None,
            frame = socket.recv() => match frame {
                Some(Ok(Message::Text(text))) => {
                    if text.len() > wire::MAX_SOCIAL_FRAME {
                        return None;
                    }
                    return match serde_json::from_str::<Up>(&text) {
                        Ok(Up::Hello { device, presence }) => Some((device, presence)),
                        _ => None,
                    };
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                _ => return None,
            },
        }
    }
}

/// The whole social state of `account` (whose devices see `me`).
///
/// # Errors
///
/// When the database fails.
pub(crate) async fn snapshot(state: &Shared, account: &str) -> anyhow::Result<Snapshot> {
    let Some(id) = uid(account) else {
        return Ok(Snapshot::default());
    };
    let db = &state.db;
    let friends = baylee_db::social::friends(db, id).await?;
    let friends = friends
        .iter()
        .map(|(who, since)| Friend {
            person: person(who),
            since: millis(*since),
            presence: presence::presence_now(state, &who.id.to_string()),
        })
        .collect();
    let people = |list: Vec<baylee_db::social::Who>| list.iter().map(person).collect::<Vec<_>>();
    let incoming = people(baylee_db::social::incoming(db, id).await?);
    let outgoing = people(baylee_db::social::outgoing(db, id).await?);
    let blocked = people(baylee_db::social::blocked(db, id).await?);
    let group_ids = baylee_db::social::group_ids_of(db, id).await?;
    let groups = baylee_db::social::groups(db, &group_ids)
        .await?
        .iter()
        .map(group_info)
        .collect();
    let group_invites = baylee_db::social::group_invites_of(db, id)
        .await?
        .iter()
        .map(|invite| GroupInvite {
            group: invite.group.to_string(),
            name: invite.name.clone(),
            inviter: person(&invite.inviter),
            at: millis(invite.at),
        })
        .collect();
    let settings = baylee_db::social::settings_of(db, &[id])
        .await?
        .first()
        .map_or_default(|(_, s)| SocialSettings {
            whispers_from: WhispersFrom::from_code(s.whispers_from),
            requests_open: s.requests_open,
            share_table: s.share_table,
            friend_watch: s.friend_watch,
        });
    let tables = presence::tables_of(state, account).await;
    let open = state.social.invites.lock();
    let (invites, draft_invites) = open.open_for(account, Instant::now());
    drop(open);
    Ok(Snapshot {
        friends,
        incoming,
        outgoing,
        blocked,
        groups,
        group_invites,
        tables,
        invites,
        draft_invites,
        watch_offers: true,
        settings,
    })
}

/// A group as the wire carries it.
pub(crate) fn group_info(group: &baylee_db::social::Group) -> GroupInfo {
    GroupInfo {
        id: group.id.to_string(),
        name: group.name.clone(),
        members: group
            .members
            .iter()
            .map(|(who, owner)| Member {
                person: person(who),
                owner: *owner,
            })
            .collect(),
        invited: group.invited.iter().map(person).collect(),
    }
}

/// One device's socket, from `hello` until it goes.
async fn run(
    state: Shared,
    account: String,
    live: std::sync::Arc<crate::sessions::Live>,
    mut socket: WebSocket,
) {
    let mut departed = state.departed.subscribe();
    let Ok(Some(row)) = store::account(&state.db, &account).await else {
        let _ = socket.send(Message::Close(None)).await;
        return;
    };
    let Some((device, status)) = hello(&mut socket).await else {
        close(&mut socket, close_code::POLICY, "hello first").await;
        return;
    };
    if !live.stands(crate::sessions::now()) {
        close(&mut socket, REFUSAL_CLOSE, live.refusal_code()).await;
        return;
    }
    let mine = match baylee_db::social::device_by_id(&state.db, &device).await {
        Ok(found) => found.is_some_and(|d| Some(d.account_id) == uid(&account)),
        Err(e) => {
            tracing::error!("social: {e}");
            close(&mut socket, close_code::AGAIN, "database unavailable").await;
            return;
        }
    };
    if !mine {
        let frame = Down::Refused {
            req: None,
            why: Why::Device,
            missing: Vec::new(),
            extra: Vec::new(),
            message: None,
        };
        if send(&mut socket, &frame).await {
            let _ = socket.send(Message::Close(None)).await;
        }
        return;
    }
    let me = Person {
        tag: crate::handle::tag_text(row.tag),
        handle: crate::handle::handle(&row.display_name, row.tag),
        guest: row.guest,
    };
    let guest = row.guest;
    let Some(id) = uid(&account) else {
        return;
    };
    let (share_table, friend_watch) = baylee_db::social::settings_of(&state.db, &[id])
        .await
        .ok()
        .and_then(|s| s.first().map(|(_, s)| (s.share_table, s.friend_watch)))
        .unwrap_or_default();
    let friends = super::friends_of(&state, id).await.unwrap_or_default();
    // Counted present for as long as the socket is open (`GET
    // /lobby/stats`, the room grace), as a lobby socket is.
    let present = state.presence.enter(&account);
    let (tx, mut rx) = mpsc::channel::<Out>(OUT_QUEUE);
    let (conn, _) = state.social.attach(
        &account,
        &device,
        me.clone(),
        &status,
        (share_table, friend_watch),
        friends,
        tx,
    );
    if let Err(e) = baylee_db::social::touch_device(&state.db, &device).await {
        tracing::warn!("social: {e}");
    }
    serve(
        &state,
        &account,
        &live,
        &device,
        &me,
        guest,
        &mut socket,
        &mut rx,
        &mut departed,
    )
    .await;
    if let Some((me, friends)) = state.social.detach(&account, &device, conn) {
        presence::went_offline(&state.social, &me, &friends, &account);
    }
    drop(present);
    crate::departure::socket_closed(&state, &account);
}

/// The socket's life after `hello`.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
async fn serve(
    state: &Shared,
    account: &str,
    live: &crate::sessions::Live,
    device: &str,
    me: &Person,
    guest: bool,
    socket: &mut WebSocket,
    rx: &mut mpsc::Receiver<Out>,
    departed: &mut tokio::sync::broadcast::Receiver<String>,
) {
    let welcome = Down::Welcome {
        tag: me.tag.clone(),
        handle: me.handle.clone(),
        device: device.to_owned(),
        guest,
    };
    if !send(socket, &welcome).await {
        return;
    }
    match snapshot(state, account).await {
        Ok(snap) => {
            if !send(socket, &Down::Snapshot(snap)).await {
                return;
            }
        }
        Err(e) => {
            tracing::error!("social: no snapshot: {e:#}");
            close(socket, close_code::AGAIN, "database unavailable").await;
            return;
        }
    }
    for recent in state.social.recent_global() {
        if !send(socket, &recent).await {
            return;
        }
    }
    let mut window = Window::default();
    if !refill(state, device, &mut window, socket).await {
        return;
    }
    // This account's presence and tables, now that it is here.
    presence::publish_soon(state).await;
    let opened = Instant::now();
    let mut allowance = crate::seatrate::Allowance::new(opened, FRAME_RATE, FRAME_BURST);
    // Frames of every kind, as a seat's: `allowance` is for what a client says.
    let mut frames =
        crate::seatrate::Allowance::new(opened, crate::seatrate::RATE, crate::seatrate::BURST);
    let mut ping = tokio::time::interval(PING_EVERY);
    ping.tick().await;
    let mut heard = tokio::time::Instant::now();
    loop {
        tokio::select! {
            biased;
            // First, so that a frame already waiting does not act on a
            // session that ended.
            _ = live.ended() => {
                close(socket, REFUSAL_CLOSE, live.refusal_code()).await;
                return;
            }
            frame = socket.recv() => {
                let Some(Ok(frame)) = frame else { return };
                if !live.stands(crate::sessions::now()) {
                    close(socket, REFUSAL_CLOSE, live.refusal_code()).await;
                    return;
                }
                heard = tokio::time::Instant::now();
                if !frames.admit(Instant::now()) {
                    crate::routes::close_over_count(socket).await;
                    return;
                }
                let text = match frame {
                    Message::Text(text) => text,
                    Message::Close(_) => return,
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Binary(_) => {
                        close(socket, close_code::UNSUPPORTED, "text frames only").await;
                        return;
                    }
                };
                if !allowance.admit(Instant::now()) {
                    tracing::debug!("social: a socket over its frame allowance was closed");
                    crate::routes::close_over_count(socket).await;
                    return;
                }
                if text.len() > wire::MAX_SOCIAL_FRAME {
                    close(socket, close_code::POLICY, "frame too large").await;
                    return;
                }
                let Ok(up) = serde_json::from_str::<Up>(&text) else {
                    close(socket, close_code::POLICY, "not a frame").await;
                    return;
                };
                match up {
                    Up::Hello { .. } => {}
                    Up::Send { req, conv, sealed } => {
                        let sending = Sending {
                            account,
                            tag: &me.tag,
                            handle: &me.handle,
                            device,
                            guest,
                        };
                        let answer = route::send(state, &sending, req, &conv, sealed).await;
                        if !send(socket, &answer).await {
                            return;
                        }
                    }
                    Up::Global { req, id, body } => {
                        let sending = Sending {
                            account,
                            tag: &me.tag,
                            handle: &me.handle,
                            device,
                            guest,
                        };
                        let answer = route::send_global(state, &sending, req, &id, body);
                        if !send(socket, &answer).await {
                            return;
                        }
                    }
                    Up::Ack { upto } => {
                        let acked = window.acked(upto);
                        if let Err(e) = baylee_db::social::ack(&state.db, device, &acked).await {
                            tracing::warn!("social: an ack was not stored: {e}");
                        }
                        if window.behind && !refill(state, device, &mut window, socket).await {
                            return;
                        }
                    }
                    Up::Presence(set) => {
                        state.social.set_status(account, &set);
                        presence::publish_soon(state).await;
                    }
                    Up::WatchAnswer { request, allow } => {
                        state.social.visits.answer(account, &request, allow);
                    }
                    Up::WatchOffer { game, previous } => {
                        if previous.is_none() {
                            state.social.set_answers_visits(account);
                        }
                        if let Some(frame) = super::follow::offer(state, account, &game, previous)
                            && !send(socket, &frame).await
                        {
                            return;
                        }
                    }
                }
            }
            out = rx.recv() => match out {
                None => return,
                Some(Out::Frame(frame)) => {
                    if !send(socket, &frame).await {
                        return;
                    }
                }
                Some(Out::Deliver { seq, frame }) => {
                    if window.take(seq) && !send(socket, &frame).await {
                        return;
                    }
                }
                Some(Out::Close(code, reason)) => {
                    close(socket, code, reason).await;
                    return;
                }
            },
            gone = departed.recv() => match gone {
                Ok(id) if id != account => {}
                Ok(_) | Err(RecvError::Lagged(_) | RecvError::Closed) => {
                    close(socket, close_code::NORMAL, "account deleted").await;
                    return;
                }
            },
            _ = ping.tick() => {
                if heard.elapsed() > QUIET
                    || !took(socket, Message::Ping(Vec::new().into())).await
                {
                    return;
                }
            }
        }
    }
}

/// Sends what the database holds for `device` that the window has room
/// for; whether the socket is still there.
async fn refill(state: &Shared, device: &str, window: &mut Window, socket: &mut WebSocket) -> bool {
    match route::pull(&state.db, device, window).await {
        Ok(frames) => {
            for frame in frames {
                if !send(socket, &frame).await {
                    return false;
                }
            }
            true
        }
        Err(e) => {
            tracing::warn!("social: deliveries not read: {e:#}");
            true
        }
    }
}
