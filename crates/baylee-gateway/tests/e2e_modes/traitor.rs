//! A forced reveal is rare in house play. Give each player a socket so the
//! Baron can leave first and each opening hand can be checked on the wire.
use super::{
    agent, audit,
    cases::{Case, Kind},
    play, room,
};
use crate::common;
use baylee_core::{
    ids::PlayerId,
    preset::{GameType, Role},
};
use baylee_engine::{
    choice::{Pending, PlayerAction},
    engine::NoLoopDetection,
    win::{EndReason, Victor},
};
use baylee_gamehost::{Session, record};
use baylee_seat::{TableMemory, memory::Heard};
use serde_json::json;

async fn four_chairs(gw: &common::Gateway) -> (String, Vec<common::Socket>) {
    let case = Case {
        kind: Kind::Room(GameType::Traitor),
        seats: 4,
        mask: 4,
        format: "modern",
    };
    let (game, _) = room::waiting(gw.port, case, common::login(gw.port, "first", "First"));
    let ask = |who: &str, path: &str, body| {
        room::post(
            gw.port,
            who,
            &format!("/lobby/games/{}/{path}", game.id),
            &body,
        )
    };
    let mut chairs = Vec::new();
    for at in 1..case.seats {
        let host = common::login(gw.port, &format!("guest{at}"), "Guest");
        let grant = ask(&host, "join", json!({"seat":at}));
        chairs.push(room::Game {
            id: game.id.clone(),
            token: grant["seat_token"].as_str().unwrap().to_owned(),
            host,
        });
    }
    for chair in chairs.iter().chain([&game]) {
        ask(&chair.host, "ready", json!({"ready":true}));
    }
    ask(&game.host, "start", json!({}));
    let mut sockets = Vec::new();
    for chair in std::iter::once(&game).chain(&chairs) {
        sockets.push(play::dial(gw.port, chair).await);
    }
    (game.id, sockets)
}

#[tokio::test]
#[ignore = "four seat sockets and a real engine"]
async fn the_forced_traitor_wins_alone() {
    let gw = common::spawn_gateway("forced");
    let _agent = agent(&gw).await;
    let (id, mut sockets) = four_chairs(&gw).await;
    let mut memories = Vec::new();
    let mut opening = Vec::new();
    for socket in &mut sockets {
        let mut memory = TableMemory::default();
        loop {
            if let Heard::Question { pending, .. } = play::next(socket, &mut memory).await {
                assert!(matches!(*pending, Pending::Mulligan { .. }));
                break;
            }
        }
        let view = memory.view().unwrap();
        assert_eq!(view.seq, 0);
        assert!(view.table.unwrap().roles.unwrap().revealed.is_none());
        assert!(view.table.unwrap().final_traitor.is_none());
        opening.push(view.clone());
        memories.push(memory);
    }
    let find = |role| {
        opening
            .iter()
            .position(|v| v.my_role == Some(role))
            .unwrap()
    };
    let (baron, traitor) = (find(Role::Baron), find(Role::Traitor));
    let concede = play::answer(&PlayerAction::Concede);
    // Let all four finish loading and answer their opening questions
    // before waiting for a turn-one view of the revealed role.
    let keep = play::answer(&PlayerAction::MulliganKeep);
    for (at, socket) in sockets.iter_mut().enumerate() {
        common::send(socket, if at == baron { &concede } else { &keep }).await;
    }
    loop {
        if let Heard::View = play::next(&mut sockets[traitor], &mut memories[traitor]).await {
            let view = memories[traitor].view().unwrap();
            if view.deciding.is_empty() {
                assert_eq!(view.table.unwrap().roles.unwrap().revealed, Some(view.seat));
                break;
            }
        }
    }
    for (socket, view) in sockets.iter_mut().zip(&opening) {
        if view.my_role == Some(Role::Peasant) {
            common::send(socket, &concede).await;
        }
    }
    let db = sea_orm::Database::connect(gw.database_url()).await.unwrap();
    let stored = tokio::time::timeout(common::WAIT_BUDGET, audit::load(&db, &id))
        .await
        .unwrap();
    db.close().await.unwrap();
    let preset = audit::preset(&stored.bytes);
    println!("forced Traitor seed={}", preset.seed);
    let initial = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
    for (at, view) in opening.iter().enumerate() {
        let seat = PlayerId::new(u8::try_from(at).unwrap());
        audit::private(initial.state(), seat, view);
        assert_eq!(
            play::private_fields(view),
            play::private_fields(&initial.observe_view_with_context(seat))
        );
    }
    let exact = record::replay_exact_with_detection::<NoLoopDetection>(&stored.bytes).unwrap();
    assert!(exact.ended);
    let Pending::GameOver(result) = *exact.engine.pending() else {
        panic!("no result");
    };
    let winner = opening[traitor].seat;
    assert_eq!(result.winner, Some(Victor::Player(winner)));
    assert_eq!(result.reason, EndReason::LastTeamStanding);
    assert_eq!(stored.winners, [winner.get()]);
    assert_eq!(stored.reason, "Conceded");
}
