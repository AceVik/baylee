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
//! DATABASE_URL=… cargo dev gate processes
//! ```
//!
//! builds the three and runs these; every release is preceded by it
//! (`docs/releasing.md` §"Cutting one").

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

/// A gateway with nothing set up but its database, and nothing fetched.
fn turnkey(label: &str, state: &std::path::Path) -> common::Gateway {
    assert!(
        sibling("baylee-agent").is_some() && sibling("baylee-engine-server").is_some(),
        "build the programs first, as the module header says"
    );
    common::spawn_gateway_with(
        label,
        &[
            ("BAYLEE_COMPANIONS", String::new()),
            ("BAYLEE_AGENT_TOKEN", String::new()),
            ("BAYLEE_PACKAGES", "off".into()),
            ("BAYLEE_STATE_DIR", state.display().to_string()),
            ("RUST_LOG", "debug".into()),
        ],
    )
}

/// Every process `of` started, and what those started, by `ps`.
fn descendants(of: u32) -> Vec<u32> {
    let all = std::process::Command::new("ps")
        .args(["-A", "-o", "pid=,ppid="])
        .output()
        .unwrap();
    let all: Vec<(u32, u32)> = String::from_utf8(all.stdout)
        .unwrap()
        .lines()
        .filter_map(|l| {
            let mut ids = l.split_whitespace().filter_map(|id| id.parse().ok());
            Some((ids.next()?, ids.next()?))
        })
        .collect();
    let mut found = vec![of];
    let mut at = 0;
    while let Some(parent) = found.get(at).copied() {
        found.extend(all.iter().filter(|(_, p)| *p == parent).map(|(id, _)| *id));
        at += 1;
    }
    found.split_off(1)
}

/// What the process `id` was given in the variable `name`, by `ps`.
fn given(id: u32, name: &str) -> String {
    may_read(id, name).unwrap_or_else(|| panic!("{id} was given no {name}"))
}

/// The same where it may have none.
fn may_read(id: u32, name: &str) -> Option<String> {
    let said = std::process::Command::new("ps")
        .args(["eww", "-o", "command=", "-p", &id.to_string()])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    said.split_whitespace()
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        .map(str::to_owned)
}

fn signal(name: &str, ids: &[u32]) -> bool {
    std::process::Command::new("kill")
        .arg(name)
        .args(ids.iter().map(ToString::to_string))
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

async fn all_gone(ids: &[u32]) {
    for _ in 0..common::WAIT_TRIES {
        if ids.iter().all(|id| !signal("-0", &[*id])) {
            return;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    panic!("somebody of {ids:?} is still there");
}

/// Whoever set an agent up keeps the gateway they had: one process, which
/// starts, fetches and supervises nothing.
#[tokio::test]
async fn a_gateway_with_its_operators_token_starts_nothing() {
    let gw = common::spawn_gateway_with("own_agent", &[("BAYLEE_COMPANIONS", String::new())]);
    assert_eq!(descendants(gw.pid()), Vec::<u32>::new());
    // The process that was started is the one that serves.
    let (status, health) = http(gw.port, "GET", "/health", None, "");
    assert_eq!(status, 200, "{health}");
    assert!(health.contains("\"connected\":0"), "{health}");
}

/// The same with nothing set up but the database: the gateway starts the
/// agent beside it, and nobody is left when it is killed, however the agent
/// ended before.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_gateway_with_only_a_database_brings_its_own_agent() {
    let state = tempfile::tempdir().expect("a state directory");
    let mut gw = turnkey("turnkey", state.path());
    let (_, seat) = a_game_is_played(gw.port).await;
    let mut everybody = descendants(gw.pid());
    // The gateway, the agent and one engine.
    assert_eq!(everybody.len(), 3, "{everybody:?}");
    let agent = everybody
        .iter()
        .copied()
        .find(|id| descendants(gw.pid()).contains(id) && descendants(*id).len() == 1)
        .expect("the agent with its engine");
    // What each of the three was given to prove itself with, and the seat's.
    let mut secrets = vec![seat];
    for (id, name) in [
        (agent, "BAYLEE_AGENT_TOKEN"),
        (descendants(agent)[0], "BAYLEE_ENGINE_TOKEN"),
    ] {
        secrets.push(given(id, name));
    }
    let logs = gw.logs();
    assert!(logs.contains("agent | "), "its parts' log is here: {logs}");
    for secret in secrets {
        assert!(secret.len() >= 32, "{} is no secret", secret.len());
        assert!(!logs.contains(&secret), "a secret is in the log");
    }
    assert!(signal("-KILL", &[agent]));
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    everybody.extend(descendants(gw.pid()));
    assert!(everybody.len() > 4, "another agent: {everybody:?}");
    gw.crash();
    all_gone(&everybody).await;
}

/// A supervisor that an older release's program started stops with its pipe,
/// and nobody is left; killed, neither.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_supervisor_that_was_started_by_another_goes_with_it() {
    let state = tempfile::tempdir().expect("a state directory");
    let mut gw = turnkey("turnkey_launched", state.path());
    assert!(gw.stop());
    gw.env
        .push((baylee_companions::wire::LAUNCHED_VAR.into(), "1".into()));
    gw.restart();
    let (game, seat) = a_game_is_played(gw.port).await;
    let everybody = descendants(gw.pid());
    assert_eq!(everybody.len(), 3, "{everybody:?}");
    gw.hang_up();
    assert_eq!(gw.ends_with(), Some(0));
    all_gone(&everybody).await;

    gw.restart();
    let mut ws = common::dial_seat(gw.port, &game, &seat).await;
    is_asked(&mut ws).await;
}

/// systemd signals every process of a service at once. The game is stored
/// all the same, and goes on when the service is back.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_running_game_survives_a_signal_to_everybody() {
    let state = tempfile::tempdir().expect("a state directory");
    let mut gw = turnkey("turnkey_term", state.path());
    let (game, seat) = a_game_is_played(gw.port).await;
    let everybody = descendants(gw.pid());
    assert_eq!(everybody.len(), 3, "{everybody:?}");
    assert!(signal("-TERM", &everybody));
    assert!(gw.stop(), "it stops cleanly");
    all_gone(&everybody).await;

    gw.restart();
    let mut ws = common::dial_seat(gw.port, &game, &seat).await;
    is_asked(&mut ws).await;
}

/// Nobody stores a game for a supervisor that is killed: the gateway does, and
/// the engines stay for as long as it needs them.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_running_game_survives_the_end_of_its_supervisor() {
    let state = tempfile::tempdir().expect("a state directory");
    let mut gw = turnkey("turnkey_killed", state.path());
    let (game, seat) = a_game_is_played(gw.port).await;
    let everybody = descendants(gw.pid());
    assert_eq!(everybody.len(), 3, "{everybody:?}");
    // The gateway itself says that it is at work, for whoever is started after
    // a supervisor that was killed.
    let held = |name: &str| {
        let file = std::fs::File::open(state.path().join(name)).expect(name);
        matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock))
    };
    assert!(held(".alone") && held(".at-work"));
    gw.crash();
    all_gone(&everybody).await;
    assert!(!held(".alone") && !held(".at-work"));
    let logs = gw.logs();
    // Without the colours between the word and its number.
    let stored = logs
        .lines()
        .find(|line| line.contains("records are stored"));
    assert!(
        stored.is_some_and(|line| line.contains("answered") && line.ends_with('1')),
        "its engine was there to answer: {logs}"
    );

    gw.restart();
    let mut ws = common::dial_seat(gw.port, &game, &seat).await;
    is_asked(&mut ws).await;
}

/// A release on trial is judged by its engines too, so one that breaks in the
/// middle of its game is told to the supervisor, and one of a game that goes on
/// or was closed is not.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn the_supervisor_hears_of_an_engine_that_breaks() {
    let state = tempfile::tempdir().expect("a state directory");
    let gw = turnkey("turnkey_breaks", state.path());
    a_game_is_played(gw.port).await;
    let everybody = descendants(gw.pid());
    let serving = everybody
        .iter()
        .find_map(|id| may_read(*id, "BAYLEE_SUPERVISED"))
        .expect("the supervisor's directory");
    let broken = || {
        let says = baylee_companions::wire::Says::read(std::path::Path::new(&serving));
        says.map(|says| says.broken)
    };
    assert_eq!(broken(), Some(0));
    let engine = *everybody.last().expect("its engine");
    assert!(may_read(engine, "BAYLEE_SUPERVISED").is_none());
    assert!(signal("-ABRT", &[engine]));
    for _ in 0..common::WAIT_TRIES {
        if broken() == Some(1) {
            return;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    panic!("nobody heard of it: {:?} {}", broken(), gw.logs());
}

/// The terminal a gateway was started from is closed: that is a stop like any
/// other, and the game goes on at the next start.
#[tokio::test]
#[ignore = "needs programs built first; see the module header"]
async fn a_closed_terminal_stops_everything_in_order() {
    let ignored = std::fs::read_to_string("/proc/self/status").is_ok_and(|status| {
        let mask = status.lines().find_map(|l| l.strip_prefix("SigIgn:"));
        mask.is_some_and(|mask| {
            !mask
                .trim()
                .ends_with(['0', '2', '4', '6', '8', 'a', 'c', 'e'])
        })
    });
    assert!(
        !ignored,
        "not under nohup: what these processes ignore, their children do"
    );
    let state = tempfile::tempdir().expect("a state directory");
    let mut gw = turnkey("turnkey_closed", state.path());
    let (game, seat) = a_game_is_played(gw.port).await;
    let everybody = descendants(gw.pid());
    // The kernel tells the terminal's group: the two that write there.
    let mut hear = vec![gw.pid()];
    hear.extend(
        everybody
            .iter()
            .filter(|id| may_read(**id, "DATABASE_URL").is_some()),
    );
    assert_eq!(hear.len(), 2, "{everybody:?}");
    assert!(signal("-HUP", &hear));
    assert!(gw.ends_well(), "{}", gw.logs());
    all_gone(&everybody).await;
    assert!(gw.logs().contains("records are stored"), "{}", gw.logs());

    gw.restart();
    let mut ws = common::dial_seat(gw.port, &game, &seat).await;
    is_asked(&mut ws).await;
}

/// Somebody signs in, brings a deck and is asked something by an engine; the
/// game and their seat's token.
async fn a_game_is_played(port: u16) -> (String, String) {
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
    is_asked(&mut ws).await;
    (game_id, seat_token)
}

/// The seat is dealt in and asked something.
async fn is_asked(ws: &mut common::Socket) {
    // The seat's first frame is the roster and the print table — and it came
    // out of a process the gateway started through an agent and cannot read.
    let first = next(ws).await;
    assert!(
        matches!(first, Some(v1::envelope::Msg::GameStatic(_))),
        "expected the opening payload, got {first:?}"
    );
    // And then the game actually asks the player something.
    for _ in 0..20 {
        if let Some(v1::envelope::Msg::ChoiceRequest(_)) = next(ws).await {
            return;
        }
    }
    panic!("the engine never asked the seat anything");
}

async fn next(ws: &mut common::Socket) -> Option<v1::envelope::Msg> {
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
