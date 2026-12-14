//! A refused HTTP upgrade carries a status only. The response body cannot
//! impersonate a WebSocket refusal, an expired bearer or a new credential.

use super::{LobbyState, Visit, accept, desktop, dial, step_until};
use baylee_client_core::lobby::{KeptGuest, LobbyEvent};
use baylee_world_client_core::{ConnectionFailure, Phase, WorldClient};
use baylee_world_protocol::VERSION;
use bevy::prelude::App;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

fn pending(guest: bool) -> (App, TcpListener) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut app = desktop(&listener);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        if guest {
            state.lobby.apply(LobbyEvent::GuestIn(KeptGuest {
                token: "fixture".into(),
                handle: "Guest#abab".into(),
            }));
        } else {
            state.lobby.set_central_bound(true);
            state.lobby.apply(LobbyEvent::BearerRenewed {
                token: "fixture".into(),
                renew_in: 60,
            });
        }
    }
    dial(&mut app, &listener);
    (app, listener)
}

fn refuse(app: &mut App, listener: &TcpListener, status: u16) {
    let mut socket = accept(listener);
    let mut lines = BufReader::new(&socket).lines().map(Result::unwrap);
    assert_eq!(
        lines.next().unwrap(),
        format!("GET /world/ws?version={VERSION} HTTP/1.1")
    );
    for line in lines {
        if line.is_empty() {
            break;
        }
    }
    let body = "refused:session_ended HTTP 401";
    write!(
        socket,
        "HTTP/1.1 {status} Refused\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    drop(socket);
    step_until(app, |world| world.resource::<Visit>().link.is_none());
    let client = app.world().resource::<WorldClient>();
    assert_eq!(client.phase, Phase::Failed);
    assert!(!client.exit);
}

fn renewal_due(app: &mut App) -> bool {
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .bearer_due(0.)
}

#[test]
fn gateway_status_is_local_and_never_renews_a_guest() {
    for (status, expected) in [
        (401, Some(ConnectionFailure::Unauthorized)),
        (403, Some(ConnectionFailure::Forbidden)),
        (409, Some(ConnectionFailure::Incompatible)),
        (429, Some(ConnectionFailure::Busy)),
        (503, Some(ConnectionFailure::Unavailable)),
        (502, None),
    ] {
        let (mut app, listener) = pending(status == 401);
        refuse(&mut app, &listener, status);
        assert_eq!(
            app.world().resource::<WorldClient>().connection_failure,
            expected
        );
        assert!(!renewal_due(&mut app));
    }
}

#[test]
#[allow(clippy::result_large_err)] // tungstenite's callback signature
fn a_central_401_requests_bounded_renewal_and_the_next_dial_uses_it() {
    let (mut app, listener) = pending(false);
    refuse(&mut app, &listener, 401);
    assert!(renewal_due(&mut app));
    // A second refusal while the renewal is in flight must not queue another.
    app.world_mut().resource_mut::<Visit>().next = Duration::ZERO;
    app.update();
    refuse(&mut app, &listener, 401);
    assert!(!renewal_due(&mut app));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::BearerRenewed {
            token: "renewed".into(),
            renew_in: 60,
        });
    app.world_mut().resource_mut::<Visit>().next = Duration::ZERO;
    app.update();
    let mut peer = tungstenite::accept_hdr(
        accept(&listener),
        |request: &tungstenite::handshake::server::Request, reply| {
            assert!(request.headers()["Authorization"] == "Bearer renewed");
            Ok(reply)
        },
    )
    .unwrap();
    peer.send(tungstenite::Message::text("\"Create\"")).unwrap();
    step_until(&mut app, |world| {
        world.resource::<WorldClient>().phase == Phase::Editor
    });
    assert_eq!(app.world().resource::<Visit>().attempts, 0);
    assert_eq!(
        app.world().resource::<WorldClient>().connection_failure,
        None
    );
}
