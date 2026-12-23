//! The connections the gateway accepts. One that turns into a socket is read
//! at a pace from then on: a socket's own limits count whole messages, the
//! pace every byte beneath them, in whatever pieces they come. Whoever sends
//! more is read later and not hung up on.

use axum::extract::connect_info::{ConnectInfo, Connected, IntoMakeServiceWithConnectInfo};
use axum::extract::{FromRequestParts, Request, State};
use axum::http::request::Parts;
use axum::http::{Extensions, StatusCode};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse as _, Response};
use axum::serve::IncomingStream;
use axum::{Extension, Router};
pub(crate) use baylee_metered::Accepting;
use baylee_metered::{LEAST_A_READ, Pace, Switch, keep_pace};
use baylee_world_protocol::MAX_CLIENT;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use crate::engine::ViaUnix;
use crate::world::{PLAYER_BURST, PLAYER_RATE};
use crate::{Shared, address_key, address_place, auth, err, seatrate};

/// A seat's: twice what it may send in kibibytes. That limit counts only the
/// whole kibibytes of each message: with those it does not count, a seat
/// within its limits stays below this and never waits.
pub(crate) const SEAT: Pace = Pace::new(SEAT_RATE, SEAT_BURST);
const SEAT_RATE: u32 = 2 * seatrate::KIB_RATE;
const SEAT_BURST: u32 = 2 * seatrate::KIB_BURST;

/// The most a message costs beyond its whole kibibytes, its header included.
const REST: u32 = 1023 + 14;
const _: () = assert!(REST > LEAST_A_READ, "nor does a short one cost more");
const _: () = assert!(SEAT_RATE * 1024 > seatrate::KIB_RATE * 1024 + seatrate::RATE * REST);
const _: () = assert!(SEAT_BURST * 1024 > seatrate::KIB_BURST * 1024 + seatrate::BURST * REST);

/// Of a socket whose reader has nothing to say, the lobby's and a watcher's:
/// pongs, as many at once as its frames are counted to.
pub(crate) const LISTENER: Pace = Pace::new(16, 256);
const _: () = assert!(125 + 6 < LEAST_A_READ && 256 * 1024 > seatrate::BURST * LEAST_A_READ);

/// What a great message costs beyond itself: its header, and the last read of
/// it where that is a short one.
const LAST: usize = 14 + LEAST_A_READ as usize;

/// The chat's: all the messages it takes at once, each of the greatest size.
/// Only somebody who goes on with messages of that size waits for them.
pub(crate) const SOCIAL: Pace = Pace::new(256, 2048);
const _: () = assert!(
    2048 * 1024
        > crate::social::socket::FRAME_BURST as usize
            * (baylee_protocol::social::MAX_SOCIAL_FRAME + LAST)
);

/// The Adventure's: above what a player's link may send.
pub(crate) const WORLD: Pace = Pace::new(128, 256);
const _: () = assert!(128 * 1024 > PLAYER_RATE as usize * (MAX_CLIENT + LAST));
const _: () = assert!(256 * 1024 > PLAYER_BURST as usize * (MAX_CLIENT + LAST));

/// Of a link of the operator's that has said no hello yet: more than any
/// hello is long, and far less than what its frames may be after it.
const STRANGER: Pace = Pace::new(64, 64);

/// How many sockets players may hold open from one address. A player's client
/// has three or four, so this is a house of sixty; beside it an account holds
/// [`crate::presence::SOCKETS_PER_HOLDER`].
pub(crate) const PLAYER_SOCKETS_PER_ADDRESS: usize = 256;

/// Who is at the other end, and what puts them on a pace.
#[derive(Clone)]
pub(crate) struct Peer {
    address: SocketAddr,
    switch: Switch,
}

impl Connected<IncomingStream<'_, Accepting<crate::Listening>>> for Peer {
    fn connect_info(stream: IncomingStream<'_, Accepting<crate::Listening>>) -> Self {
        Self {
            address: *stream.remote_addr(),
            switch: stream.io().switch(),
        }
    }
}

/// Whoever reaches the unix socket is on this machine.
#[cfg(unix)]
impl Connected<IncomingStream<'_, Accepting<tokio::net::UnixListener>>> for Peer {
    fn connect_info(stream: IncomingStream<'_, Accepting<tokio::net::UnixListener>>) -> Self {
        Self {
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
            switch: stream.io().switch(),
        }
    }
}

/// `app` for an [`Accepting`] listener: a handler can ask for the
/// `ConnectInfo<SocketAddr>` of its request, and a socket's route finds its
/// connection.
pub(crate) fn serving(app: Router) -> IntoMakeServiceWithConnectInfo<Router, Peer> {
    app.layer(from_fn(introduce))
        .into_make_service_with_connect_info()
}

async fn introduce(mut request: Request, next: Next) -> Response {
    let known = request.extensions_mut();
    if let Some(ConnectInfo(peer)) = known.remove::<ConnectInfo<Peer>>() {
        known.insert(ConnectInfo(peer.address));
        known.insert(ConnectInfo(peer.switch));
    }
    next.run(request).await
}

/// `sockets`, each a route a player opens one at: read at `pace`, and counted
/// among those of its address.
pub(crate) fn players<S>(places: &Places, pace: Pace, sockets: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    sockets
        .route_layer(from_fn_with_state(pace, keep_pace))
        .route_layer(from_fn_with_state(places.clone(), count))
}

/// The sockets players hold open, per address.
#[derive(Clone)]
pub(crate) struct Places {
    held: Arc<auth::Gauge>,
    trusted: Arc<[IpAddr]>,
}

impl Places {
    /// `trusted` are the proxies that name who is behind them.
    pub(crate) fn new(per_address: usize, trusted: &[IpAddr]) -> Self {
        Self {
            held: Arc::new(auth::Gauge::new(per_address)),
            trusted: trusted.into(),
        }
    }
}

/// Keeps a place of the address with the connection, or refuses with `429`
/// while the address holds all of its own.
async fn count(
    State(places): State<Places>,
    via_unix: Option<Extension<ViaUnix>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let local = via_unix.is_some();
    let headers = request.headers();
    let Ok(place) = address_place(&places.held, &places.trusted, peer, headers, local) else {
        return err(StatusCode::TOO_MANY_REQUESTS, "too many sockets").into_response();
    };
    let switch = switch_of(request.extensions());
    let answer = next.run(request).await;
    if answer.status() == StatusCode::SWITCHING_PROTOCOLS
        && let (Some(place), Some(switch)) = (place, switch)
    {
        switch.keep(place);
    }
    answer
}

/// What the address of a request is counted under; `None` for this machine.
pub(crate) struct Address(pub(crate) Option<String>);

impl FromRequestParts<Shared> for Address {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &Shared) -> Result<Self, StatusCode> {
        let peer = peer_of(parts, state).await?;
        let local = parts.extensions.get::<ViaUnix>().is_some();
        let trusted = &state.trusted_proxies;
        Ok(Self(address_key(trusted, peer, &parts.headers, local)))
    }
}

async fn peer_of(parts: &mut Parts, state: &Shared) -> Result<SocketAddr, StatusCode> {
    match ConnectInfo::from_request_parts(parts, state).await {
        Ok(ConnectInfo(peer)) => Ok(peer),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

fn switch_of(known: &Extensions) -> Option<Switch> {
    let ConnectInfo(switch) = known.get::<ConnectInfo<Switch>>()?;
    Some(switch.clone())
}

/// What a link of the operator's holds until its hello is in and this is
/// dropped: one of the places of its address, and the pace of a stranger.
///
/// These doors are public and read a frame before anything about the sender
/// is known. The greatest frame is set for the whole life of a link, so the
/// pace is what bounds how much of one is taken in before the hello.
pub(crate) struct Stranger {
    _place: Option<auth::Held>,
    switch: Option<Switch>,
    /// Whether it came in on the unix socket.
    pub(crate) local: bool,
}

impl FromRequestParts<Shared> for Stranger {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &Shared) -> Result<Self, StatusCode> {
        let peer = peer_of(parts, state).await?;
        let local = parts.extensions.get::<ViaUnix>().is_some();
        let trusted = &state.trusted_proxies;
        let place = address_place(&state.hellos, trusted, peer, &parts.headers, local)
            .map_err(|()| StatusCode::TOO_MANY_REQUESTS)?;
        let switch = switch_of(&parts.extensions);
        if let Some(switch) = &switch {
            switch.on(STRANGER);
        }
        Ok(Self {
            _place: place,
            switch,
            local,
        })
    }
}

impl Drop for Stranger {
    fn drop(&mut self) {
        if let Some(switch) = &self.switch {
            switch.off();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::ws::WebSocketUpgrade;
    use tokio_tungstenite::tungstenite::{Error, client::IntoClientRequest as _};

    #[tokio::test]
    async fn an_address_holds_only_so_many_sockets_and_a_closed_one_makes_room() {
        let places = Places::new(2, &[IpAddr::from([127, 0, 0, 1])]);
        let hold = |ws: WebSocketUpgrade| async {
            ws.on_upgrade(|mut socket| async move { while socket.recv().await.is_some() {} })
        };
        let route = |path| Router::new().route(path, axum::routing::get(hold));
        // One count over every route, whatever its pace.
        let app: Router = players(&places, SEAT, route("/seat")).merge(players(
            &places,
            LISTENER,
            route("/lobby"),
        ));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let listener =
            axum::serve::ListenerExt::tap_io(listener, (|_| {}) as fn(&mut tokio::net::TcpStream));
        let server = axum::serve(Accepting(listener), serving(app));
        tokio::spawn(async move { server.await });
        let dial = async |from: &str, path: &str| {
            let url = format!("ws://127.0.0.1:{port}{path}");
            let mut request = url.into_client_request().unwrap();
            let headers = request.headers_mut();
            headers.insert("x-forwarded-for", from.parse().unwrap());
            match tokio_tungstenite::connect_async(request).await {
                Ok((socket, _)) => Ok(socket),
                Err(Error::Http(answer)) => Err(answer.status().as_u16()),
                Err(other) => panic!("{other}"),
            }
        };
        let first = dial("203.0.113.9", "/seat").await.unwrap();
        let _second = dial("203.0.113.9", "/lobby").await.unwrap();
        assert_eq!(dial("203.0.113.9", "/seat").await.err(), Some(429));
        assert_eq!(dial("203.0.113.9", "/lobby").await.err(), Some(429));
        assert!(dial("203.0.113.10", "/seat").await.is_ok());
        // This machine is nobody's address.
        for _ in 0..3 {
            assert!(dial("127.0.0.1", "/seat").await.is_ok());
        }
        drop(first);
        let again = async {
            while dial("203.0.113.9", "/seat").await.is_err() {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        };
        let again = tokio::time::timeout(std::time::Duration::from_secs(10), again).await;
        assert!(again.is_ok(), "a closed socket kept its place");
    }
}
