//! Take the same route through the first live turn before each interruption.
use super::{
    agent, audit,
    cases::{Case, Kind},
    play, room,
};
use crate::{
    common::{self, Gateway, Socket},
    e2e_moderation::{admin, console},
    e2e_processes::{Agent, descendants, signal},
    e2e_restart::{kept_soon, stored_record},
    e2e_spectate::spectator_table,
};
use baylee_core::preset::GameType;
use baylee_engine::{
    choice::{Pending, PlayerAction},
    engine::NoLoopDetection,
};
use baylee_gamehost::record;
use baylee_protocol::v1::envelope::Msg;
use baylee_seat::{TableMemory, memory::Heard};
use baylee_view::PlayerView;
use serde_json::json;
use std::time::Duration;

fn rows() -> impl Iterator<Item = Case> {
    Kind::all().flat_map(|kind| {
        let seats = match kind.game() {
            GameType::Teams | GameType::HiddenTeams => 4,
            _ => *kind.game().seat_bounds().start(),
        };
        let first = Case {
            kind,
            seats,
            mask: 0,
            format: if kind.limited() { "limited" } else { "modern" },
        };
        std::iter::once(first)
            .chain((kind.game() == GameType::Archenemy).then_some(Case { seats: 4, ..first }))
    })
}

async fn middle(ws: &mut Socket) -> (Vec<u8>, PlayerView) {
    let mut memory = TableMemory::default();
    loop {
        if let Heard::Question {
            pending, raw, note, ..
        } = play::next(ws, &mut memory).await
        {
            let view = memory.view().unwrap();
            assert!(!matches!(*pending, Pending::GameOver(_)));
            if view.turn >= 2 && view.deciding.is_empty() {
                return (raw, view.clone());
            }
            let action = baylee_seat::HouseMind::default().answer_noted(
                &play::context(&memory),
                view,
                &pending,
                note.as_deref(),
            );
            common::send(ws, &play::answer(&action)).await;
        }
    }
}

async fn watch(gw: &Gateway, game: &room::Game, case: Case, seat: &PlayerView, n: usize) {
    let watcher = common::login(gw.port, &format!("watch{n}"), "Watcher");
    let (status, body) = common::ask_ticket(
        gw.port,
        &watcher,
        &json!({"socket":"watch","game":game.id}).to_string(),
    );
    if case.kind.limited() {
        assert_eq!(status, 403, "a private pairing");
        return;
    }
    assert_eq!(status, 200);
    let path = baylee_protocol::watch_socket_path(&game.id, common::json_field(&body, "ticket"));
    let url = format!(
        "ws://127.0.0.1:{}{}",
        gw.port,
        baylee_protocol::with_game_types(&path)
    );
    let mut socket = common::dial(&url).await.unwrap();
    let seen = spectator_table(&mut socket).await;
    assert_eq!(seen.turn, seat.turn);
    assert_eq!(seen.table, seat.table);
    assert!(seen.my_role.is_none() && seen.hand.is_empty() && seen.looking_at.is_empty());
    assert!(seen.shared_hands.iter().all(|h| h.public));
}

fn engine(agent: &Agent) -> u32 {
    let children = descendants(agent.0.id());
    assert_eq!(children.len(), 1, "one engine owned by the test agent");
    children[0]
}

async fn prefix(gw: &Gateway, id: &str, seq: u64) -> Vec<u8> {
    kept_soon(gw, id).await;
    for _ in 0..common::WAIT_TRIES {
        let bytes = stored_record(gw, id);
        let inputs = serde_json::Deserializer::from_slice(&bytes)
            .into_iter::<record::Line>()
            .filter(|l| matches!(l, Ok(record::Line::Input { .. })))
            .count();
        if u64::try_from(inputs).unwrap() >= seq {
            return bytes;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    panic!("record never reached the last answer")
}

fn exact(case: Case, bytes: &[u8]) -> bool {
    if case.kind == Kind::Official {
        record::replay_exact(bytes).unwrap().ended
    } else {
        record::replay_exact_with_detection::<NoLoopDetection>(bytes)
            .unwrap()
            .ended
    }
}

async fn recover(mut gw: Gateway, case: Case, n: usize) {
    let first = agent(&gw).await;
    let game = room::open(gw.port, case, n);
    let mut ws = play::dial(gw.port, &game).await;
    let (question, seat) = middle(&mut ws).await;
    watch(&gw, &game, case, &seat, n).await;
    let bytes = prefix(&gw, &game.id, seat.seq).await;
    let seed = audit::preset(&bytes).seed;
    println!("recover {case:?} seed={seed}");
    assert!(!exact(case, &bytes));
    // Recovery is the cold-start path. Stop the gateway from removing
    // running_game on EOF before killing its engine and restarting both.
    let pid = engine(&first);
    assert!(signal("-STOP", &[gw.pid()]));
    assert!(signal("-KILL", &[pid]));
    gw.crash();
    drop(first);
    drop(ws);
    gw.restart();
    let _next = agent(&gw).await;
    let mut ws = play::dial(gw.port, &game).await;
    let (resumed, now) = middle(&mut ws).await;
    assert_eq!(question, resumed);
    assert_eq!(now.hand, seat.hand);
    assert_eq!(now.table, seat.table);
    assert_eq!(now.turn, seat.turn);
    assert_eq!(now.my_role, seat.my_role);
    let (status, _) = common::http(gw.port, "POST", "/lobby/depart", Some(&game.host), "{}");
    assert_eq!(status, 204);
    let db = sea_orm::Database::connect(gw.database_url()).await.unwrap();
    let stored = audit::load(&db, &game.id).await;
    assert!(stored.bytes.starts_with(&bytes));
    assert!(exact(case, &stored.bytes));
    assert!(
        serde_json::Deserializer::from_slice(&stored.bytes)
            .into_iter::<record::Line>()
            .any(|l| matches!(
                l,
                Ok(record::Line::Input {
                    seat: 0,
                    action: PlayerAction::Concede,
                    ..
                })
            ))
    );
    db.close().await.unwrap();
}

#[tokio::test]
#[ignore = "kills owned engines and restarts the isolated gateway"]
async fn watch_recover_and_depart() {
    for (n, case) in rows().enumerate() {
        println!("watch {case:?}");
        let gw = common::spawn_gateway("recovery");
        tokio::time::timeout(Duration::from_secs(90), recover(gw, case, n))
            .await
            .unwrap();
    }
}

#[tokio::test]
#[ignore = "kills only the engine, with the gateway still listening"]
async fn a_broken_engine_link_closes_the_game() {
    let gw = common::spawn_gateway("link_loss");
    let agent = agent(&gw).await;
    for (n, case) in rows().enumerate() {
        let game = room::open(gw.port, case, n);
        let mut ws = play::dial(gw.port, &game).await;
        let (_, seat) = middle(&mut ws).await;
        let bytes = prefix(&gw, &game.id, seat.seq).await;
        println!("link loss {case:?} seed={}", audit::preset(&bytes).seed);
        assert!(signal("-KILL", &[engine(&agent)]));
        tokio::time::timeout(common::WAIT_BUDGET, async {
            while crate::e2e_restart::kept(&gw, &game.id) != 0 {
                tokio::time::sleep(common::WAIT_STEP).await;
            }
        })
        .await
        .expect("a lost engine is not left waiting for another turn");
        let stored = stored_record(&gw, &game.id);
        assert!(stored.starts_with(&bytes));
        assert!(!exact(case, &stored), "a broken link is not a win");
    }
}

#[tokio::test]
#[ignore = "real agent and both engine binaries"]
async fn the_administrator_closes_each_kind() {
    let c = console("close_matrix");
    let _agent = agent(&c.gw).await;
    for (n, case) in rows().enumerate() {
        println!("close {case:?}");
        let game = room::open(c.gw.port, case, n);
        let mut ws = play::dial(c.gw.port, &game).await;
        middle(&mut ws).await;
        let (status, body) = admin(
            &c,
            "POST",
            &format!("/admin/games/{}/close", game.id),
            r#"{"reason":"test finished"}"#,
        );
        assert_eq!(status, 202, "{body}");
        tokio::time::timeout(common::WAIT_BUDGET, async {
            loop {
                if let Msg::GameClosed(closed) = common::next_msg(&mut ws)
                    .await
                    .expect("seat closed before notice")
                {
                    assert_eq!(closed.reason, "test finished");
                    break;
                }
            }
        })
        .await
        .unwrap();
        assert!(!exact(case, &stored_record(&c.gw, &game.id)));
    }
}
