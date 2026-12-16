//! Follow the gateway's private handover all the way through an engine
//! verdict and reconciliation after the coordinator reconnects.
use super::{
    Event, GatewayIn, RealmOut, Socket, Uuid, VERSION, WAIT_BUDGET, World, http, received, send,
    timeout,
};
use crate::common;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_protocol::v1::{Envelope, PlayerActionMsg, envelope::Msg};
use baylee_world_protocol::{EnemySetup, Entrant, Opening, Outcome, decks::expedition as ex};
use tokio::time::sleep;

async fn play(socket: &mut Socket, action: &PlayerAction) {
    common::send(
        socket,
        &Envelope {
            msg: Some(Msg::PlayerAction(PlayerActionMsg {
                game_id: String::new(),
                seat_token: String::new(),
                action: baylee_core::wire::encode(action),
            })),
        },
    )
    .await;
}

/// Turn zero is an unscored technical closure. Keep the opening hand
/// after the curtain, then wait for a positive turn before conceding.
async fn keep_until_turn_one(socket: &mut Socket) {
    let mut views = baylee_view::ViewReader::default();
    let mut curtain = false;
    let mut question = false;
    let mut kept = false;
    loop {
        match common::next_msg(socket)
            .await
            .expect("seat closed before turn one")
        {
            Msg::Curtain(_) => curtain = true,
            Msg::ChoiceRequest(request) if !kept => {
                let pending: Pending = baylee_core::wire::decode(&request.pending).unwrap();
                assert!(matches!(pending, Pending::Mulligan { .. }));
                question = true;
            }
            Msg::StateDelta(delta) => {
                // The opening preview can already show a turn number.
                // Decode every delta to keep the reader in sync, but only
                // respond to a view after our opening answer.
                let view = views.read(&delta.view_frame).unwrap();
                if kept && view.is_some_and(|view| view.turn > 0 && view.deciding.is_empty()) {
                    return;
                }
            }
            _ => {}
        }
        if question && curtain && !kept {
            play(socket, &PlayerAction::MulliganKeep).await;
            kept = true;
        }
    }
}

async fn outcome(realm: &mut Socket, encounter: Uuid) -> Outcome {
    let GatewayIn::Outcome {
        encounter: id,
        result,
        final_life,
        eliminated,
    } = received(realm).await
    else {
        panic!("expected an authenticated outcome")
    };
    assert_eq!(id, encounter);
    if result == Outcome::Defeat {
        // The first team conceded while still at positive life.
        // The stored result must be identical after a realm reconnect.
        assert_eq!(final_life, [0]);
        assert_eq!(eliminated, [true]);
    } else {
        assert!(final_life.is_empty());
        assert!(eliminated.is_empty());
    }
    result
}

pub(super) async fn wait_for_status(world: &World, bearer: &str, online: bool) {
    timeout(WAIT_BUDGET, async {
        while world.status(bearer).online != online {
            sleep(common::WAIT_STEP).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn one_launch_one_private_ticket_and_one_engine_verdict() {
    let w = World::new();
    let port = w.gateway.port;
    let agent = common::attach_agent(&w.gateway).await;
    let guest = w.guest();
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    send(&mut realm, &RealmOut::Ready(true)).await;
    wait_for_status(&w, &guest, true).await;
    let mut player = w.upgrade("ws", VERSION, &guest).await.unwrap();
    let GatewayIn::Join { session, .. } = received(&mut realm).await else {
        panic!("missing join")
    };
    let encounter = Uuid::now_v7();
    let launch = |encounter| RealmOut::Launch {
        encounter,
        enemy: EnemySetup::default(),
        rival: baylee_world_protocol::Rival {
            zone: baylee_world_protocol::Zone::Forest,
            name: baylee_world_protocol::Words {
                de: "Wölfin".into(),
                en: "She-wolf".into(),
            },
        },
        players: vec![Entrant {
            session,
            starter: 0,
            life: 5,
            opening: Opening::default(),
            expedition: Some(ex::Permit::strongest(1)),
            earned: false,
            victories: 0,
            cards: vec![],
            deck: ex::starter(0, 40).unwrap().to_vec(),
        }],
        tier: 0,
    };
    send(&mut realm, &launch(encounter)).await;
    // The serial queue must not let a reconciliation race ahead of launch.
    send(&mut realm, &RealmOut::Reconcile { encounter }).await;
    for _ in 0..2 {
        assert_eq!(outcome(&mut realm, encounter).await, Outcome::Active);
    }
    let seat: Event = received(&mut player).await;
    assert!(seat.valid());
    let Event::Seat {
        game,
        token,
        seat: 0,
        rival,
    } = seat
    else {
        panic!("missing private seat")
    };
    assert_eq!(rival.label(true, 0), "Wölfin");
    assert_eq!(rival.zone, baylee_world_protocol::Zone::Forest);

    // An in-flight duplicate must neither fork a game nor mint a new ticket.
    send(&mut realm, &launch(encounter)).await;
    assert_eq!(outcome(&mut realm, encounter).await, Outcome::Active);
    let competing = Uuid::now_v7();
    send(&mut realm, &launch(competing)).await;
    assert_eq!(outcome(&mut realm, competing).await, Outcome::Aborted);
    send(
        &mut realm,
        &RealmOut::Player {
            session,
            event: Event::Create,
        },
    )
    .await;
    assert!(matches!(received(&mut player).await, Event::Create));
    let mut table = common::dial_seat(port, &game, &token).await;
    timeout(WAIT_BUDGET, keep_until_turn_one(&mut table))
        .await
        .unwrap();
    play(&mut table, &PlayerAction::Concede).await;
    assert_eq!(outcome(&mut realm, encounter).await, Outcome::Defeat);
    let rematch = format!("/lobby/games/{game}/rematch");
    assert_eq!(http(port, "POST", &rematch, Some(&guest), "{}").0, 409);

    drop(realm);
    wait_for_status(&w, &guest, false).await;
    let mut replacement = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    send(&mut replacement, &RealmOut::Reconcile { encounter }).await;
    assert_eq!(outcome(&mut replacement, encounter).await, Outcome::Defeat);
    send(&mut replacement, &launch(encounter)).await;
    assert_eq!(outcome(&mut replacement, encounter).await, Outcome::Defeat);
    agent.abort();
}

#[tokio::test]
async fn two_humans_share_one_private_practice_duel() {
    let w = World::new();
    let port = w.gateway.port;
    let agent = common::attach_agent(&w.gateway).await;
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    send(&mut realm, &RealmOut::Ready(true)).await;
    let guests = [w.guest(), w.guest()];
    wait_for_status(&w, &guests[0], true).await;
    let mut peers = Vec::new();
    let mut seats = Vec::new();
    for (i, bearer) in guests.iter().enumerate() {
        peers.push(w.upgrade("ws", VERSION, bearer).await.unwrap());
        let GatewayIn::Join { session, .. } = received(&mut realm).await else {
            panic!("missing practice participant");
        };
        seats.push(Entrant {
            session,
            starter: i as u8,
            life: 4 + i as u8,
            opening: Opening::default(),
            expedition: Some(ex::Permit::strongest(1)),
            earned: false,
            victories: 0,
            cards: vec![],
            deck: ex::starter(i as u8, 40).unwrap().to_vec(),
        });
    }
    let encounter = Uuid::now_v7();
    let rivals = ["Ala", "Boro"].map(|name| baylee_world_protocol::Rival {
        zone: baylee_world_protocol::Zone::Town,
        name: baylee_world_protocol::Words {
            de: name.into(),
            en: name.into(),
        },
    });
    let launch = RealmOut::Duel {
        encounter,
        players: Box::new(seats.try_into().unwrap()),
        rivals: rivals.clone(),
    };
    send(&mut realm, &launch).await;
    assert_eq!(outcome(&mut realm, encounter).await, Outcome::Active);
    let mut games = Vec::new();
    let mut tickets = Vec::new();
    for (i, peer) in peers.iter_mut().enumerate() {
        let Event::Seat {
            game,
            token,
            seat,
            rival,
        } = received(peer).await
        else {
            panic!("missing private practice seat");
        };
        assert_eq!(usize::from(seat), i);
        assert_eq!(rival, rivals[1 - i]);
        games.push(game);
        tickets.push(token);
    }
    assert_eq!(games[0], games[1]);
    assert!(tickets[0] != tickets[1]);
    let (mut challenger, mut guest) = tokio::join!(
        common::dial_seat(port, &games[0], &tickets[0]),
        common::dial_seat(port, &games[1], &tickets[1])
    );
    timeout(WAIT_BUDGET, async {
        tokio::join!(
            keep_until_turn_one(&mut challenger),
            keep_until_turn_one(&mut guest)
        );
    })
    .await
    .unwrap();
    play(&mut challenger, &PlayerAction::Concede).await;
    assert_eq!(outcome(&mut realm, encounter).await, Outcome::Defeat);
    send(&mut realm, &launch).await;
    assert_eq!(outcome(&mut realm, encounter).await, Outcome::Defeat);
    agent.abort();
}
