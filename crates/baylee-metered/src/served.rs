//! The meter beneath an axum server: each connection can be put on a pace by
//! the route that turns it into a socket.

use crate::{Metered, Pace, Switch};
use axum::extract::connect_info::{ConnectInfo, Connected};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use axum::serve::{IncomingStream, Listener};
use std::sync::Once;

/// A listener whose connections have a [`Switch`], off at first.
#[derive(Debug)]
pub struct Accepting<L>(pub L);

impl<L: Listener> Listener for Accepting<L> {
    type Io = Metered<L::Io>;
    type Addr = L::Addr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let (stream, address) = self.0.accept().await;
        (Metered::later(stream), address)
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.0.local_addr()
    }
}

impl<L: Listener> Connected<IncomingStream<'_, Accepting<L>>> for Switch {
    fn connect_info(stream: IncomingStream<'_, Accepting<L>>) -> Self {
        stream.io().switch()
    }
}

/// A middleware for every route a socket is opened at: puts its connection on
/// the pace. A connection is the socket's alone once it is upgraded, so
/// nothing else is slowed with it.
///
/// It finds the connection by its `ConnectInfo<Switch>`, which a server has
/// that listens with [`Accepting`] and tells its routes so
/// (`into_make_service_with_connect_info`). One that does not is said in the
/// log, once.
pub async fn keep_pace(State(pace): State<Pace>, request: Request, next: Next) -> Response {
    static UNMEASURED: Once = Once::new();
    let switch = request.extensions().get::<ConnectInfo<Switch>>().cloned();
    let answer = next.run(request).await;
    if answer.status() == StatusCode::SWITCHING_PROTOCOLS {
        debug_assert!(switch.is_some(), "a socket without the switch of its pace");
        match switch {
            Some(ConnectInfo(switch)) => switch.on(pace),
            None => UNMEASURED.call_once(|| {
                tracing::warn!("sockets are read without a pace: their listener has no switch");
            }),
        }
    }
    answer
}
