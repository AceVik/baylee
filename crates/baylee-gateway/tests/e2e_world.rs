//! Exercise the public listener, session book and upgrade boundary. A
//! simulated realm and worker make every relay frame observable here.
mod chat;
mod encounter;

use crate::common::{Gateway, Socket, WAIT_BUDGET, http, json_field, spawn_gateway_with};
use baylee_world_protocol::{
    Command, Event, GatewayIn, RealmOut, Status, VERSION, WorkerDown, WorkerUp, wire,
};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{Error, Message, client::IntoClientRequest};
use uuid::Uuid;

struct World {
    gateway: Gateway,
    realm: String,
    worker: String,
}

impl World {
    fn new() -> Self {
        Self::with_logging("off")
    }

    fn with_logging(filter: &str) -> Self {
        let realm = Uuid::now_v7().to_string();
        let worker = Uuid::now_v7().to_string();
        let gateway = spawn_gateway_with(
            "world",
            &[
                ("BAYLEE_REALM_TOKEN", realm.clone()),
                ("BAYLEE_WORLD_TOKEN", worker.clone()),
                ("RUST_LOG", filter.to_owned()),
            ],
        );
        Self {
            gateway,
            realm,
            worker,
        }
    }

    fn guest(&self) -> String {
        let (status, body) = http(self.gateway.port, "POST", "/auth/guest", None, "{}");
        assert_eq!(status, 200);
        json_field(&body, "token").to_string()
    }

    fn status(&self, session: &str) -> Status {
        let (status, body) = http(self.gateway.port, "GET", "/world/status", Some(session), "");
        assert_eq!(status, 200);
        serde_json::from_str(&body).unwrap()
    }

    fn native_status(&self, session: &str) -> Status {
        let url = format!("http://127.0.0.1:{}/world/status", self.gateway.port);
        let response = ureq::get(url)
            .header("Authorization", format!("Bearer {session}"))
            .header("Accept", "application/cbor")
            .call()
            .expect("authenticated Adventure discovery");
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["Content-Type"], "application/cbor");
        assert_eq!(response.headers()["Cache-Control"], "no-store");
        assert!(
            response
                .headers()
                .get_all("Vary")
                .iter()
                .any(|value| value == "Accept")
        );
        let bytes = response.into_body().read_to_vec().unwrap();
        assert!(bytes.len() <= 1024, "must fit the native discovery budget");
        wire::decode(&bytes).unwrap()
    }

    async fn upgrade(&self, role: &str, version: u16, bearer: &str) -> Result<Socket, u16> {
        let url = format!(
            "ws://127.0.0.1:{}/world/{role}?version={version}",
            self.gateway.port
        );
        let mut request = url.into_client_request().unwrap();
        request
            .headers_mut()
            .insert("authorization", format!("Bearer {bearer}").parse().unwrap());
        match timeout(WAIT_BUDGET, tokio_tungstenite::connect_async(request))
            .await
            .unwrap()
        {
            Ok((socket, _)) => Ok(socket),
            Err(Error::Http(response)) => Err(response.status().as_u16()),
            Err(error) => panic!(
                "world upgrade failed below HTTP ({:?})",
                std::mem::discriminant(&error)
            ),
        }
    }
}

#[tokio::test]
async fn transport_trace_never_prints_the_contents_of_a_frame() {
    let w = World::with_logging(
        "tungstenite=trace,tokio_tungstenite=trace,baylee_gateway::world=debug",
    );
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    let mut worker = w.upgrade("worker", VERSION, &w.worker).await.unwrap();
    let marker = "reserved-world-frame-sentinel";
    send(
        &mut worker,
        &WorkerUp::Hello {
            capacity: 1,
            content: marker.into(),
        },
    )
    .await;
    assert!(matches!(received(&mut realm).await, GatewayIn::Worker {
        message: WorkerUp::Hello { content, .. }, ..
    } if content == marker));
    let logs = w.gateway.logs();
    if std::env::var_os("GATEWAY_DEBUG").is_none() {
        assert!(logs.contains("world link admitted"));
    }
    assert!(!logs.contains(marker));
    assert!(!logs.contains(&w.worker) && !logs.contains(&w.realm));
}

async fn send(socket: &mut Socket, packet: &impl Serialize) {
    let frame = Message::Binary(wire::encode(packet).unwrap().into());
    timeout(WAIT_BUDGET, socket.send(frame))
        .await
        .unwrap()
        .unwrap();
}

async fn read(socket: &mut Socket) -> Message {
    timeout(WAIT_BUDGET, async {
        loop {
            match socket.next().await.unwrap().unwrap() {
                Message::Ping(_) | Message::Pong(_) => {}
                frame => return frame,
            }
        }
    })
    .await
    .unwrap()
}

async fn payload(socket: &mut Socket) -> bytes::Bytes {
    let Message::Binary(bytes) = read(socket).await else {
        panic!("expected binary world message")
    };
    bytes
}

async fn received<T: serde::de::DeserializeOwned>(socket: &mut Socket) -> T {
    wire::decode(&payload(socket).await).unwrap()
}

#[tokio::test]
async fn role_version_and_availability_are_checked_before_upgrade() {
    let w = World::new();
    let guest = w.guest();
    let (status, health) = http(w.gateway.port, "GET", "/health", None, "");
    assert_eq!(status, 200);
    assert!(!health.contains(&w.realm) && !health.contains(&w.worker));
    let health: serde_json::Value = serde_json::from_str(&health).unwrap();
    assert_eq!(
        health["world"],
        serde_json::json!({"workers":0,"online":false})
    );
    assert_eq!(
        http(w.gateway.port, "GET", "/world/status", None, "").0,
        401
    );
    let offline = Status {
        version: VERSION,
        online: false,
    };
    assert_eq!(w.status(&guest), offline);
    assert_eq!(w.native_status(&guest), offline);
    assert!(matches!(
        w.upgrade("realm", VERSION, &w.worker).await,
        Err(401)
    ));
    assert!(matches!(
        w.upgrade("worker", VERSION, &w.realm).await,
        Err(401)
    ));
    assert!(matches!(
        w.upgrade("realm", VERSION, &guest).await,
        Err(401)
    ));
    assert!(matches!(w.upgrade("realm", 7, &w.realm).await, Err(409)));
    assert!(matches!(w.upgrade("worker", 7, &w.worker).await, Err(409)));
    assert!(matches!(
        w.upgrade("worker", VERSION, &w.worker).await,
        Err(503)
    ));
    let _realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    assert!(matches!(
        w.upgrade("realm", VERSION, &w.realm).await,
        Err(409)
    ));
    assert!(matches!(w.upgrade("ws", VERSION, &guest).await, Err(503)));
    assert!(matches!(w.upgrade("ws", 7, &guest).await, Err(409)));
}

#[tokio::test]
async fn text_and_concatenated_commands_close_only_the_sending_socket() {
    let w = World::new();
    let guest = w.guest();
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    send(&mut realm, &RealmOut::Ready(true)).await;
    encounter::wait_for_status(&w, &guest, true).await;

    let command = wire::encode(&Command::Travel).unwrap();
    for frame in [
        Message::Text(r#""Travel""#.into()),
        Message::Binary(command.repeat(2).into()),
    ] {
        let mut player = w.upgrade("ws", VERSION, &guest).await.unwrap();
        let GatewayIn::Join { session, .. } = received(&mut realm).await else {
            panic!("missing join")
        };
        timeout(WAIT_BUDGET, player.send(frame))
            .await
            .unwrap()
            .unwrap();
        assert!(
            matches!(read(&mut player).await, Message::Close(Some(frame))
            if u16::from(frame.code) == 1008)
        );
        assert!(
            matches!(received(&mut realm).await, GatewayIn::Leave { session: id }
            if id == session)
        );
    }
    assert!(w.status(&guest).online);
}

#[tokio::test]
async fn a_players_link_is_read_at_its_pace_in_whatever_pieces_a_message_comes() {
    let w = World::new();
    let guest = w.guest();
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    send(&mut realm, &RealmOut::Ready(true)).await;
    encounter::wait_for_status(&w, &guest, true).await;
    let player = w.upgrade("ws", VERSION, &guest).await.unwrap();
    crate::e2e_frames::keeps_the_pace("Adventure", player, crate::e2e_frames::WORLD).await;
}

#[tokio::test]
async fn guest_and_worker_share_one_relay_with_private_replies_and_revocation() {
    let w = World::new();
    let guest = w.guest();
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    let mut worker = w.upgrade("worker", VERSION, &w.worker).await.unwrap();
    send(&mut worker, &WorkerUp::Heartbeat).await;
    let GatewayIn::Worker {
        worker: id,
        message: WorkerUp::Heartbeat,
    } = received(&mut realm).await
    else {
        panic!("missing worker")
    };
    send(&mut realm, &RealmOut::Ready(true)).await;
    // The following acknowledgement also fences the readiness update.
    send(
        &mut realm,
        &RealmOut::Worker {
            worker: id,
            message: WorkerDown::Heartbeat,
        },
    )
    .await;
    assert_eq!(
        received::<WorkerDown>(&mut worker).await,
        WorkerDown::Heartbeat
    );
    assert!(w.status(&guest).online);
    assert_eq!(
        w.native_status(&guest),
        Status {
            version: VERSION,
            online: true
        }
    );
    let mut player = w.upgrade("ws", VERSION, &guest).await.unwrap();
    let GatewayIn::Join { session, owner, .. } = received(&mut realm).await else {
        panic!("missing join")
    };
    assert!(owner != guest && owner.len() == 64);
    send(
        &mut realm,
        &RealmOut::Player {
            session,
            event: Event::Create,
        },
    )
    .await;
    assert!(matches!(received(&mut player).await, Event::Create));
    send(&mut player, &Command::Travel).await;
    assert!(matches!(received(&mut realm).await, GatewayIn::Input {
        session: id, command: Command::Travel
    } if id == session));

    assert_eq!(
        http(w.gateway.port, "POST", "/auth/logout", Some(&guest), "").0,
        204
    );
    assert!(
        matches!(read(&mut player).await, Message::Close(Some(frame))
        if u16::from(frame.code) == baylee_protocol::refusal::REFUSAL_CLOSE)
    );
    assert!(
        matches!(received(&mut realm).await, GatewayIn::Leave { session: id } if id == session)
    );
    let other = w.guest();
    let mut refused = w.upgrade("ws", VERSION, &other).await.unwrap();
    assert!(matches!(received(&mut realm).await, GatewayIn::Join { .. }));
    // A client cannot impersonate the coordinator. Any frame that only
    // the coordinator speaks must fail this socket and leave the rest up.
    send(&mut refused, &RealmOut::Disconnect { session }).await;
    assert!(
        matches!(read(&mut refused).await, Message::Close(Some(frame))
        if u16::from(frame.code) == 1008)
    );
    assert!(matches!(
        received(&mut realm).await,
        GatewayIn::Leave { .. }
    ));
    assert!(w.status(&other).online);
    let mut next = w.upgrade("ws", VERSION, &other).await.unwrap();
    assert!(matches!(received(&mut realm).await, GatewayIn::Join { .. }));
    drop(realm);
    assert!(matches!(read(&mut worker).await, Message::Close(_)));
    assert!(matches!(read(&mut next).await, Message::Close(_)));
    assert!(!w.status(&other).online);
}
