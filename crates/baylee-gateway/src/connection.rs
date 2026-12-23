//! The connections the gateway accepts. One that turns into a player's socket
//! is read at a pace from then on: a socket's own limits count whole messages,
//! the pace every byte beneath them, in whatever pieces they come. Whoever
//! sends more is read later and not hung up on.

use axum::Router;
use axum::extract::Request;
use axum::extract::connect_info::{ConnectInfo, Connected, IntoMakeServiceWithConnectInfo};
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::serve::{IncomingStream, Listener};
use baylee_metered::{Metered, Pace, Switch};
use std::net::SocketAddr;

use crate::seatrate;

/// Twice what a seat may send in kibibytes. That limit counts only the whole
/// kibibytes of each message: with those it does not count, a seat within its
/// limits stays below this and never waits. So does every other player's
/// socket, whose limits are lower.
const KIB_RATE: u32 = 2 * seatrate::KIB_RATE;

/// The same for what comes at once.
const KIB_BURST: u32 = 2 * seatrate::KIB_BURST;

const PACE: Pace = Pace::new(KIB_RATE, KIB_BURST);

/// The most a message costs beyond its whole kibibytes, its header included.
const REST: u32 = 1023 + 14;
const _: () = assert!(KIB_RATE * 1024 > seatrate::KIB_RATE * 1024 + seatrate::RATE * REST);
const _: () = assert!(KIB_BURST * 1024 > seatrate::KIB_BURST * 1024 + seatrate::BURST * REST);

/// A listener whose connections can be switched to the pace.
pub(crate) struct Accepting<L>(pub(crate) L);

impl<L: Listener> Listener for Accepting<L> {
    type Io = Metered<L::Io>;
    type Addr = L::Addr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let (stream, address) = self.0.accept().await;
        (Metered::later(stream, PACE), address)
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.0.local_addr()
    }
}

/// Who is at the other end, and what puts them on the pace.
#[derive(Clone)]
pub(crate) struct Peer {
    address: SocketAddr,
    pace: Switch,
}

impl Connected<IncomingStream<'_, Accepting<crate::Listening>>> for Peer {
    fn connect_info(stream: IncomingStream<'_, Accepting<crate::Listening>>) -> Self {
        Self {
            address: *stream.remote_addr(),
            pace: stream.io().switch(),
        }
    }
}

/// Whoever reaches the unix socket is on this machine.
#[cfg(unix)]
impl Connected<IncomingStream<'_, Accepting<tokio::net::UnixListener>>> for Peer {
    fn connect_info(stream: IncomingStream<'_, Accepting<tokio::net::UnixListener>>) -> Self {
        Self {
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
            pace: stream.io().switch(),
        }
    }
}

/// `app` for an [`Accepting`] listener: a handler can ask for the
/// `ConnectInfo<SocketAddr>` of its request, and [`keep_pace`] finds its
/// connection.
pub(crate) fn serving(app: Router) -> IntoMakeServiceWithConnectInfo<Router, Peer> {
    app.layer(from_fn(introduce))
        .into_make_service_with_connect_info()
}

async fn introduce(mut request: Request, next: Next) -> Response {
    let known = request.extensions_mut();
    if let Some(ConnectInfo(peer)) = known.remove::<ConnectInfo<Peer>>() {
        known.insert(ConnectInfo(peer.address));
        known.insert(peer.pace);
    }
    next.run(request).await
}

/// On every route a player opens a socket at. The connection is the socket's
/// alone once it is upgraded, so nothing else is slowed with it.
pub(crate) async fn keep_pace(request: Request, next: Next) -> Response {
    let pace = request.extensions().get::<Switch>().cloned();
    let answer = next.run(request).await;
    if answer.status() == axum::http::StatusCode::SWITCHING_PROTOCOLS
        && let Some(pace) = pace
    {
        pace.on();
    }
    answer
}
