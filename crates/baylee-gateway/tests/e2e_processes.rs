//! The whole circle with nothing faked: a real gateway, a real agent, and a
//! real engine process, with a player's socket at the end of it.
//!
//! `e2e_hvh` runs the same protocol with the engine in-process, which is what
//! keeps it fast and independent of what happens to be built. This one costs
//! the other half of that trade — it needs `baylee-agent` and
//! `baylee-engine-server` to exist beside the gateway binary — so it is
//! `#[ignore]`d and run on purpose (a game against the house has no loop rule,
//! so it needs the engine without its default feature):
//!
//! ```bash
//! cargo build -p baylee-gateway -p baylee-agent
//! cargo build -p baylee-engine-server --no-default-features
//! cargo test -p baylee-gateway --test e2e -- --ignored e2e_processes
//! ```

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use baylee_protocol::v1::{self, Envelope};
use common::{http, json_field, login, spawn_gateway};
use futures_util::StreamExt;
use prost::Message;

/// An agent process, torn down with the test. Killing it kills the engines it
/// started: they are spawned with `kill_on_drop`.
struct Agent(std::process::Child);

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A binary beside the gateway's, if it was built.
fn sibling(name: &str) -> Option<std::path::PathBuf> {
    let path = std::path::Path::new(env!("CARGO_BIN_EXE_baylee-gateway"))
        .parent()?
        .join(name);
    path.exists().then_some(path)
}

#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_real_agent_starts_a_real_engine_for_a_real_seat() {
    let (Some(agent_bin), Some(engine_bin)) =
        (sibling("baylee-agent"), sibling("baylee-engine-server"))
    else {
        panic!("build the programs first, as the module header says");
    };

    let gw = spawn_gateway("processes");
    let _agent = Agent(
        std::process::Command::new(&agent_bin)
            .env("BAYLEE_GATEWAY", format!("http://127.0.0.1:{}", gw.port))
            .env("BAYLEE_AGENT_TOKEN", &gw.agent_token)
            .env("BAYLEE_AGENT_NAME", "e2e")
            .env("BAYLEE_ENGINE_BIN", &engine_bin)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn agent"),
    );
    a_game_is_played(gw.port).await;
}

/// The same with nothing set up but the database: the gateway starts the
/// agent beside it, and nobody is left when it is killed.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_gateway_with_only_a_database_brings_its_own_agent() {
    assert!(
        sibling("baylee-agent").is_some() && sibling("baylee-engine-server").is_some(),
        "build the programs first, as the module header says"
    );
    let state = tempfile::tempdir().expect("a state directory");
    let mut gw = common::spawn_gateway_with(
        "turnkey",
        &[
            ("BAYLEE_COMPANIONS", String::new()),
            ("BAYLEE_AGENT_TOKEN", String::new()),
            // Nothing is fetched in a test.
            ("BAYLEE_PACKAGES", "off".into()),
            ("BAYLEE_STATE_DIR", state.path().display().to_string()),
        ],
    );
    a_game_is_played(gw.port).await;
    gw.crash();
}

/// Somebody signs in, brings a deck and is asked something by an engine.
async fn a_game_is_played(port: u16) {
    let token = login(port, "processes", "process_player");
    let (status, body) = http(
        port,
        "POST",
        "/decks",
        Some(&token),
        "{\"name\":\"d\",\"cards\":[\"60 Forest\"]}",
    );
    assert_eq!(status, 200, "create deck: {body}");
    let deck_id = json_field(&body, "deck_id").to_string();

    // The agent needs a moment to register; asked for by `/health` rather than
    // by starting games, which an account may do only so often. Two cold
    // binaries are waited for here, not one in-process runner.
    let mut health = String::new();
    for _ in 0..common::WAIT_TRIES {
        health = http(port, "GET", "/health", None, "").1;
        if health.contains("\"connected\":1") {
            break;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    let create = format!("{{\"deck_id\":\"{deck_id}\",\"mode\":\"ai\"}}");
    let (status, answer) = http(port, "POST", "/lobby/games", Some(&token), &create);
    assert_eq!(status, 200, "{answer}\n{health}");
    let game_id = json_field(&answer, "game_id").to_string();
    let seat_token = json_field(&answer, "seat_token").to_string();

    // Retried, unlike every other dial in this file's history: the gateway
    // has only just ordered the engine, and here that order means an agent
    // spawning a *process*. A bare `connect_async` raced it — it happened to
    // win on an idle machine, which is the same assumption the wait budgets
    // above were raised for.
    let mut ws = common::dial_seat(port, &game_id, &seat_token).await;

    // The seat's first frame is the roster and the print table — and it came
    // out of a process the gateway started through an agent and cannot read.
    let first = next(&mut ws).await;
    assert!(
        matches!(first, Some(v1::envelope::Msg::GameStatic(_))),
        "expected the opening payload, got {first:?}"
    );
    // And then the game actually asks the player something.
    for _ in 0..20 {
        if let Some(v1::envelope::Msg::ChoiceRequest(_)) = next(&mut ws).await {
            return;
        }
    }
    panic!("the engine never asked the seat anything");
}

async fn next(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> Option<v1::envelope::Msg> {
    loop {
        let frame = tokio::time::timeout(std::time::Duration::from_secs(20), ws.next())
            .await
            .expect("no frame within 20s")?
            .expect("frame ok");
        if !frame.is_binary() {
            continue;
        }
        if let Ok(envelope) = Envelope::decode(frame.into_data())
            && let Some(msg) = envelope.msg
        {
            return Some(msg);
        }
    }
}
