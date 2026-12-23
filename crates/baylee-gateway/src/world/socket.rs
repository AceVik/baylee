//! A single bounded duplex pump for all three world links. Timers, receive
//! budgets, and disconnect propagation apply even on an otherwise idle link.
use super::{
    queue::Inbox,
    relay::{Peer, Principal, Relay},
};
use crate::{Message, Shared, WebSocket, seatrate::Allowance, sessions};
use axum::extract::ws::{CloseFrame, close_code};
use std::{future::pending, sync::Arc, time::Duration};
use tokio::time::{Instant, MissedTickBehavior, timeout};

const PING_EVERY: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_secs(30);
const WRITE_LIMIT: Duration = Duration::from_secs(5);

/// Own the reservation from HTTP admission (including failed upgrades) to
/// final socket teardown. Closing the upstream inbox wakes every bound peer.
/// What a player's link may send: messages a second, and at once.
pub(crate) const PLAYER_RATE: u32 = 30;
pub(crate) const PLAYER_BURST: u32 = 60;

pub(super) struct Realm {
    state: Shared,
    link: Arc<Relay>,
}

impl Realm {
    pub fn reserve(state: &Shared) -> Option<(Self, Inbox)> {
        let mut active = state.world.active.lock();
        if active.is_some() {
            return None;
        }
        let (link, inbox) = Relay::new();
        *active = Some(link.clone());
        Some((
            Self {
                state: state.clone(),
                link,
            },
            inbox,
        ))
    }

    pub async fn run(self, socket: WebSocket, inbox: Inbox) {
        tracing::info!("world realm connected");
        pump(socket, inbox, Endpoint::Realm(&self), pending()).await;
    }
}

impl Drop for Realm {
    fn drop(&mut self) {
        self.state.world.active.lock().take();
        tracing::info!("world realm disconnected");
    }
}

pub(super) async fn serve(
    socket: WebSocket,
    link: Arc<Relay>,
    principal: Principal,
    state: Shared,
) {
    let Some((peer, inbox, cancelled)) = link.attach(principal) else {
        close(socket, close_code::AGAIN, "world admission unavailable").await;
        return;
    };
    let until_departure = async {
        let session_ended = async {
            if let Some(live) = &peer.live {
                live.ended().await;
            } else {
                pending::<()>().await;
            }
        };
        tokio::select! {
            () = link.upstream.closed() => (),
            _ = cancelled => (),
            () = session_ended => (),
        }
    };
    pump(
        socket,
        inbox,
        Endpoint::Peer(&peer, &state),
        until_departure,
    )
    .await;
}

enum Endpoint<'a> {
    Realm(&'a Realm),
    Peer(&'a Peer, &'a Shared),
}

impl Endpoint<'_> {
    async fn receive(&self, bytes: &[u8]) -> bool {
        use baylee_world_protocol::{Command, GatewayIn, MAX_FRAME, wire};
        match self {
            Self::Peer(peer, state) => match peer.parse(bytes) {
                Some(GatewayIn::Input {
                    command: Command::Chat { channel, text },
                    ..
                }) => peer.chat(state, channel, text).await,
                Some(message) => peer.forward(&message),
                None => false,
            },
            Self::Realm(realm) => {
                bytes.len() <= MAX_FRAME
                    && wire::decode(bytes)
                        .is_ok_and(|msg| realm.state.world.dispatch(&realm.link, msg))
            }
        }
    }

    fn session(&self) -> Option<&sessions::Live> {
        match self {
            Self::Peer(peer, _) => peer.live.as_deref(),
            Self::Realm(_) => None,
        }
    }

    fn allowance(&self) -> (&'static str, Allowance) {
        let (role, rate, burst) = match self {
            Self::Realm(_) => ("realm", 4096, 8192),
            Self::Peer(peer, _) if peer.live.is_some() => ("player", PLAYER_RATE, PLAYER_BURST),
            Self::Peer(..) => ("worker", 128, 256),
        };
        (role, Allowance::new(std::time::Instant::now(), rate, burst))
    }
}

async fn send(socket: &mut WebSocket, message: Message) -> bool {
    matches!(timeout(WRITE_LIMIT, socket.send(message)).await, Ok(Ok(())))
}

async fn close(mut socket: WebSocket, code: u16, reason: &'static str) {
    let frame = CloseFrame {
        code,
        reason: reason.into(),
    };
    send(&mut socket, Message::Close(Some(frame))).await;
}

async fn pump(
    mut socket: WebSocket,
    mut inbox: Inbox,
    endpoint: Endpoint<'_>,
    cancelled: impl Future<Output = ()>,
) {
    let (role, mut allowance) = endpoint.allowance();
    tracing::debug!(role, "world link admitted");
    let mut ping = tokio::time::interval(PING_EVERY);
    ping.set_missed_tick_behavior(MissedTickBehavior::Skip);
    ping.tick().await;
    let quiet = tokio::time::sleep(QUIET);
    tokio::pin!(cancelled, quiet);
    loop {
        if let Some(frame) = endpoint.session().and_then(sessions::Live::close_frame) {
            send(&mut socket, Message::Close(Some(frame))).await;
            return;
        }
        tokio::select! {
            () = &mut cancelled => {
                if let Some(frame) = endpoint.session().and_then(sessions::Live::close_frame) {
                    send(&mut socket, Message::Close(Some(frame))).await;
                } else {
                    close(socket, close_code::RESTART, "world link ended").await;
                }
                return;
            }
            () = &mut quiet => {
                tracing::debug!(role, "world link timed out");
                return;
            }
            _ = ping.tick() => {
                if !send(&mut socket, Message::Ping(bytes::Bytes::new())).await {
                    tracing::debug!(role, "world heartbeat write failed");
                    return;
                }
            }
            packet = inbox.recv() => {
                let Some(packet) = packet else { return };
                if endpoint.session().is_some_and(|live| !live.stands(sessions::now())) {
                    continue;
                }
                if !send(&mut socket, Message::Binary(packet.bytes)).await {
                    tracing::debug!(role, "world write failed");
                    return;
                }
            }
            received = socket.recv() => {
                let Some(Ok(frame)) = received else {
                    tracing::debug!(role, "world read ended");
                    return;
                };
                quiet.as_mut().reset(Instant::now() + QUIET);
                if !allowance.admit(std::time::Instant::now()) {
                    tracing::debug!(role, "world rate exceeded");
                    close(socket, close_code::POLICY, "world rate exceeded").await;
                    return;
                }
                match frame {
                    Message::Binary(bytes) if endpoint.receive(&bytes).await => {}
                    Message::Ping(_) | Message::Pong(_) => {}
                    Message::Close(_) => return,
                    _ => {
                        tracing::debug!(role, "world frame refused");
                        close(socket, close_code::POLICY, "world frame refused").await;
                        return;
                    }
                }
            }
        }
    }
}
