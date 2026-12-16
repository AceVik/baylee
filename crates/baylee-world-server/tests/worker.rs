//! Exercise the shipped worker as a separate process against a local relay.

use std::{path::Path, process::Stdio, time::Duration};

use baylee_world_engine::World;
use baylee_world_protocol::{Point, Position, VERSION, WorkerDown, WorkerUp, Zone, wire};
use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::{TcpListener, TcpStream},
    process::Command,
    time::timeout,
};
use tokio_tungstenite::{
    WebSocketStream, accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Callback, ErrorResponse, Request, Response},
    },
};
use uuid::Uuid;

const BINARY: &str = env!("CARGO_BIN_EXE_baylee-world-server");

#[test]
fn operator_can_check_content_without_credentials_or_a_running_realm() {
    let path = Path::new("../baylee-world-engine/content/sonnenhain.json");
    let result = std::process::Command::new(BINARY)
        .env_clear()
        .env("BAYLEE_WORLD_CONTENT", path)
        .arg("--check-content")
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains(&World::load(path).unwrap().digest())
    );
}

struct Upgrade;

impl Callback for Upgrade {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        assert_eq!(
            request.uri().to_string(),
            format!("/world/worker?version={VERSION}")
        );
        assert_eq!(
            request.headers()["authorization"],
            format!("Bearer {}", "x".repeat(32))
        );
        Ok(response)
    }
}

async fn receive(peer: &mut WebSocketStream<TcpStream>) -> WorkerUp {
    let Message::Binary(payload) = peer.next().await.unwrap().unwrap() else {
        panic!("expected a binary worker message");
    };
    wire::decode(&payload).unwrap()
}

async fn send(peer: &mut WebSocketStream<TcpStream>, message: WorkerDown) {
    peer.send(Message::Binary(wire::encode(&message).unwrap().into()))
        .await
        .unwrap();
}

async fn exercise(listener: &TcpListener) {
    let world = World::builtin().unwrap();
    let zone = Zone::Town;
    let at = world.zone(zone).spawn;
    let to = Point { x: 0, z: 120 };
    let previous = Uuid::now_v7();
    // Simulate a realm restart. Its generation numbers start over, and the
    // new session must admit only the actor its realm explicitly restored.
    for (epoch, id) in [(7, previous), (1, Uuid::now_v7())] {
        let stream = listener.accept().await.unwrap().0;
        let mut peer = accept_hdr_async(stream, Upgrade).await.unwrap();
        assert_eq!(
            receive(&mut peer).await,
            WorkerUp::Hello {
                capacity: 1,
                content: world.digest()
            }
        );
        if id != previous {
            assert_eq!(receive(&mut peer).await, WorkerUp::Heartbeat);
            send(&mut peer, WorkerDown::Heartbeat).await;
        }
        send(&mut peer, WorkerDown::Assign { zone, epoch }).await;
        send(
            &mut peer,
            WorkerDown::Move {
                zone,
                epoch,
                id: previous,
                to,
            },
        )
        .await;
        send(
            &mut peer,
            WorkerDown::Enter {
                zone,
                epoch,
                id,
                at,
                speed_percent: 0,
            },
        )
        .await;
        send(
            &mut peer,
            WorkerDown::Move {
                zone,
                epoch,
                id,
                to,
            },
        )
        .await;
        assert_eq!(
            receive(&mut peer).await,
            WorkerUp::Frame {
                zone,
                epoch,
                actors: vec![Position {
                    id,
                    at: Point { x: 0, z: 45 }
                }],
                npcs: Vec::new(),
            }
        );
        // Abrupt loss of transport mid-walk, with no revoke or shutdown.
        drop(peer);
    }
}

#[tokio::test]
async fn reconnects_with_empty_roster_after_mid_walk_disconnect() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut child = Command::new(BINARY)
        .env_clear()
        .env(
            "BAYLEE_WORLD_GATEWAY",
            format!("ws://{}", listener.local_addr().unwrap()),
        )
        .env("BAYLEE_WORLD_CAPACITY", "1")
        .env("BAYLEE_WORLD_TOKEN", "x".repeat(32))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let result = timeout(Duration::from_secs(12), exercise(&listener)).await;
    child.kill().await.unwrap();
    result.unwrap();
}
