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

    // Again: the same entitlement, not a second one.
    let (status, again) = complete(host.port, &admission.token, year, 1, &win);
    assert_eq!(status, 200);
    assert_eq!(again["reward"]["id"], credited["reward"]["id"]);

    // Without a session nothing is replayed or credited.
    let (status, _) = complete(host.port, "not-a-session", year, 1, &win);
    assert_eq!(status, 401);
}
