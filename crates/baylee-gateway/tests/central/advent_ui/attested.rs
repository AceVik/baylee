//! A door won on the engine puzzle table counts: the official gateway replays
//! the player's trace and Central credits it, each over its real
//! `POST /v1/advent/complete` (the gateway's unit tests mock Central, which
//! is how a Central without the route went unnoticed). Synthetic data only.
use super::{Account, Runtime, common, register_home};
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_engine::{
    choice::{Pending, PlayerAction, PriorityHold},
    zone::ZoneLocation,
};
use baylee_gamehost::{Session, advent_puzzles::launch_local};
use sea_orm::DatabaseConnection;
use serde_json::{Value, json};
use uuid::Uuid;

const YOU: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn play(session: &mut Session, trace: &mut Vec<PlayerAction>, action: PlayerAction) {
    trace.push(action.clone());
    session.act(YOU, action).unwrap();
    if session.needs_pump() {
        let _ = session.pump();
    }
}

fn mine(session: &Session, name: &str) -> ObjectId {
    let state = session.state();
    state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            state.object(id).is_some_and(|o| {
                o.controller == YOU && state.names.get(o.characteristics().name) == name
            })
        })
        .unwrap()
}

/// Door 1 as a player wins it at the table: Lightning Bolt at the opponent,
/// "let the stack resolve", then Grizzly Bears attacks for the rest.
fn door_one_win() -> Vec<PlayerAction> {
    let mut session = launch_local(1).unwrap();
    session.discard_frames();
    let _ = session.pump();
    let mut trace = Vec::new();
    let mountain = mine(&session, "Mountain");
    let bear = mine(&session, "Grizzly Bears");
    let bolt = session.state().zones.list(ZoneLocation::Hand(YOU))[0];
    play(
        &mut session,
        &mut trace,
        PlayerAction::ActivateManaAbility { source: mountain },
    );
    play(
        &mut session,
        &mut trace,
        PlayerAction::CastSpell { card: bolt },
    );
    play(
        &mut session,
        &mut trace,
        PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![THEM],
        },
    );
    play(
        &mut session,
        &mut trace,
        PlayerAction::SetPriorityHold(PriorityHold::UntilStackEmpty { depth: 1 }),
    );
    while !matches!(session.pending(), Pending::ChooseAttackers { .. }) {
        play(&mut session, &mut trace, PlayerAction::PassPriority);
    }
    play(
        &mut session,
        &mut trace,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bear, Defender::Player(THEM))],
        },
    );
    while !matches!(session.pending(), Pending::GameOver(_)) {
        play(&mut session, &mut trace, PlayerAction::PassPriority);
    }
    trace
}

/// Door 2 as a player wins it: both Grizzly Bears attack, the opponent's
/// bear blocks one, and Giant Growth lands on the other.
fn door_two_win() -> Vec<PlayerAction> {
    let mut session = launch_local(2).unwrap();
    session.discard_frames();
    let _ = session.pump();
    let mut trace = Vec::new();
    let state = session.state();
    let bears: Vec<ObjectId> = state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            state.object(id).is_some_and(|o| {
                o.controller == YOU && state.names.get(o.characteristics().name) == "Grizzly Bears"
            })
        })
        .collect();
    let forest = mine(&session, "Forest");
    let growth = session.state().zones.list(ZoneLocation::Hand(YOU))[0];
    while !matches!(session.pending(), Pending::ChooseAttackers { .. }) {
        play(&mut session, &mut trace, PlayerAction::PassPriority);
    }
    play(
        &mut session,
        &mut trace,
        PlayerAction::DeclareAttackers {
            attackers: bears
                .iter()
                .map(|&bear| (bear, Defender::Player(THEM)))
                .collect(),
        },
    );
    // The house AI blocks one bear; the first priority after its block is
    // where the trick goes.
    while session.state().combat.blockers.is_empty() {
        play(&mut session, &mut trace, PlayerAction::PassPriority);
    }
    let blocked: Vec<ObjectId> = session
        .state()
        .combat
        .blockers
        .iter()
        .map(|b| b.attacker)
        .collect();
    let free = bears.into_iter().find(|id| !blocked.contains(id)).unwrap();
    play(
        &mut session,
        &mut trace,
        PlayerAction::ActivateManaAbility { source: forest },
    );
    play(
        &mut session,
        &mut trace,
        PlayerAction::CastSpell { card: growth },
    );
    play(
        &mut session,
        &mut trace,
        PlayerAction::ChooseTargets {
            objects: vec![free],
            players: Vec::new(),
        },
    );
    while !matches!(session.pending(), Pending::GameOver(_)) {
        play(&mut session, &mut trace, PlayerAction::PassPriority);
    }
    trace
}

/// Door 2, the fixture's framed playmat, credited through the official
/// gateway once it is released (`table::framing::earn` released it and
/// framed its mat): the replay of a second preset, and a reward with its
/// mat framing, on Central's real route. The door is already earned on the
/// legacy path, so this is the answer for an earned door: the same mat.
pub(super) fn framed_mat(port: u16, token: &str, year: u16, mat: &central_api::advent::Reward) {
    let (status, credited) = complete(port, token, year, 2, &door_two_win());
    assert_eq!(status, 200, "{credited}");
    assert_eq!(credited["verified"], json!(true));
    assert_eq!(credited["door_state"], json!("claimed"));
    assert_eq!(credited["reward"]["id"], json!(mat.id));
    assert_eq!(credited["reward"]["kind"], json!("playmat"));
    assert_eq!(credited["reward"]["door"], json!(2));
    assert_eq!(
        credited["reward"]["asset"]["mat_framing"],
        json!(mat.asset.mat_framing)
    );
}

fn complete(port: u16, token: &str, year: u16, door: u8, actions: &[PlayerAction]) -> (u16, Value) {
    let body = json!({ "year": year, "door": door, "actions": actions });
    let (status, answer) = common::http(
        port,
        "POST",
        "/v1/advent/complete",
        Some(token),
        &body.to_string(),
    );
    (status, serde_json::from_str(&answer).unwrap_or(Value::Null))
}

/// The request the 0.3 clients send: `ehttp::Request::post`'s `text/plain`
/// first and `application/json` after it, which the gateway refused with
/// `415` until it read the body whatever the header said (04.12.2026).
fn complete_as_shipped(
    port: u16,
    token: &str,
    year: u16,
    door: u8,
    actions: &[PlayerAction],
) -> (u16, Value) {
    use std::io::{Read, Write};
    let body = json!({ "year": year, "door": door, "actions": actions }).to_string();
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        stream,
        "POST /v1/advent/complete HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: */*\r\n\
         Content-Type: text/plain; charset=utf-8\r\nContent-Type: application/json\r\n\
         Authorization: Bearer {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).unwrap();
    let (head, answer) = raw.split_once("\r\n\r\n").unwrap();
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap();
    (status, serde_json::from_str(answer).unwrap_or(Value::Null))
}

/// Door 1 is the one released door of the fixture's campaign; `reward` is
/// its art. Runs before the legacy Central puzzle claims the same door.
pub(super) fn exercise(
    rt: &Runtime,
    operator: &DatabaseConnection,
    host: &common::Gateway,
    origin: &str,
    account: &Account,
    year: u16,
    reward: Uuid,
) {
    register_home(rt, operator, origin);
    let admission = account.admit(origin).unwrap();
    let win = door_one_win();

    // A trace that wins nothing is answered without asking Central.
    let (status, idle) = complete(
        host.port,
        &admission.token,
        year,
        1,
        &[PlayerAction::PassPriority],
    );
    assert_eq!(status, 200);
    assert_eq!(idle["verified"], json!(false));

    let (status, credited) = complete(host.port, &admission.token, year, 1, &win);
    assert_eq!(status, 200, "{credited}");
    assert_eq!(credited["verified"], json!(true));
    assert_eq!(credited["door_state"], json!("claimed"));
    assert_eq!(credited["reward"]["id"], json!(reward.as_bytes()));
    assert_eq!(credited["reward"]["door"], json!(1));

    // Again, as a 0.3 client sends it: the same entitlement, not a second one.
    let (status, again) = complete_as_shipped(host.port, &admission.token, year, 1, &win);
    assert_eq!(status, 200, "{again}");
    assert_eq!(again["reward"]["id"], credited["reward"]["id"]);

    // Without a session nothing is replayed or credited.
    let (status, _) = complete(host.port, "not-a-session", year, 1, &win);
    assert_eq!(status, 401);
}
