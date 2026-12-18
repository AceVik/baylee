use super::{
    Event, GatewayIn, Hub, Outcome, RealmOut, Relay, access,
    queue::{Inbox, Queue},
    relay::Principal,
    sessions,
};
use baylee_world_protocol::{
    Command, EnemySetup, Entrant, MAX_CLIENT, MAX_FRAME, Opening, WorkerDown, WorkerUp, wire,
};
use std::sync::Arc;
use uuid::Uuid;

pub(super) fn rival() -> baylee_world_protocol::Rival {
    baylee_world_protocol::Rival {
        zone: baylee_world_protocol::Zone::Dungeon,
        name: baylee_world_protocol::Words {
            de: "Glockenhüter".into(),
            en: "Bellkeeper".into(),
        },
    }
}

fn player() -> Principal {
    let live = sessions::Book::default()
        .open_local(vec![1; 32], &Uuid::now_v7().to_string(), sessions::now())
        .unwrap();
    Principal::Player {
        live,
        name: "Nia".to_owned(),
        tag: "0001".to_owned(),
        guest: false,
    }
}

fn forward(peer: &super::relay::Peer, value: &impl serde::Serialize) -> bool {
    peer.parse(&wire::encode(value).unwrap())
        .is_some_and(|message| peer.forward(&message))
}

fn next(inbox: &mut Inbox) -> GatewayIn {
    wire::decode(&inbox.try_recv().unwrap().bytes).unwrap()
}

fn setup() -> (Hub, Arc<Relay>, Inbox) {
    let (hub, _) = Hub::new(None);
    let (link, upstream) = Relay::new();
    *hub.active.lock() = Some(link.clone());
    assert!(hub.dispatch(&link, RealmOut::Ready(true)));
    (hub, link, upstream)
}

#[test]
fn gateway_binds_identity_and_rejects_role_confusion() {
    let (hub, link, mut upstream) = setup();
    let (peer, mut inbox, _) = link.attach(player()).unwrap();
    let (worker, mut orders, _) = link.attach(Principal::Worker).unwrap();
    assert_eq!(peer.id.get_version_num(), 7);
    let live = peer.live.as_ref().unwrap();
    assert!(matches!(next(&mut upstream),
        GatewayIn::Join { session, owner, name }
            if session == peer.id && owner == access::owner(live).unwrap() && name == "Nia"));
    assert_eq!(hub.player(peer.id).unwrap().0, live.account());
    assert!(hub.player(worker.id).is_none());
    assert!(!forward(&peer, &WorkerUp::Heartbeat));
    assert!(!forward(&worker, &Command::Travel));
    let forged = GatewayIn::Outcome {
        encounter: Uuid::now_v7(),
        result: Outcome::Victory,
        final_life: vec![i32::MAX],
        eliminated: vec![false],
    };
    assert!(!forward(&worker, &forged));
    assert!(!forward(&peer, &forged));

    assert!(forward(&peer, &Command::Travel));
    assert!(matches!(next(&mut upstream),
        GatewayIn::Input { session, command: Command::Travel } if session == peer.id));
    assert!(forward(&worker, &WorkerUp::Heartbeat));
    assert!(matches!(next(&mut upstream),
        GatewayIn::Worker { worker: id, message: WorkerUp::Heartbeat } if id == worker.id));
    assert!(!hub.send_player(worker.id, &Event::Create));
    assert!(!hub.dispatch(
        &link,
        RealmOut::Player {
            session: peer.id,
            event: Event::Watch {
                game: Uuid::now_v7().to_string()
            },
        }
    ));
    assert!(!link.send_worker(peer.id, &WorkerDown::Heartbeat));
    let seat = Event::Seat {
        reinforcements: vec![],
        game: String::new(),
        rival: rival(),
        token: String::new(),
        seat: 0,
    };
    assert!(!hub.dispatch(
        &link,
        RealmOut::Player {
            session: peer.id,
            event: seat.clone()
        }
    ));
    assert!(inbox.try_recv().is_err());
    assert!(orders.try_recv().is_err());
    assert!(hub.send_player(peer.id, &seat));
    assert!(matches!(
        wire::decode::<Event>(&inbox.try_recv().unwrap().bytes),
        Ok(Event::Seat { .. })
    ));
    assert!(orders.try_recv().is_err());
    assert!(upstream.try_recv().is_err());
}

#[test]
fn chat_body_cannot_cross_the_relay_in_either_direction() {
    use baylee_world_protocol::{ChatChannel, ChatMessage};
    let (hub, link, mut upstream) = setup();
    let (peer, mut inbox, _) = link.attach(player()).unwrap();
    assert!(matches!(next(&mut upstream), GatewayIn::Join { .. }));
    let command = Command::Chat {
        channel: ChatChannel::Zone,
        text: "Hi".into(),
    };
    assert!(!forward(&peer, &command));
    assert!(upstream.try_recv().is_err());
    let event = Event::Chat(ChatMessage {
        channel: ChatChannel::Zone,
        author: Uuid::now_v7(),
        name: "Nia".into(),
        tag: "0001".into(),
        text: "Hi".into(),
    });
    assert!(!hub.dispatch(
        &link,
        RealmOut::Player {
            session: peer.id,
            event
        }
    ));
    assert!(inbox.try_recv().is_err());
}

#[test]
fn signout_fences_both_directions_and_emits_one_leave() {
    let (hub, link, mut upstream) = setup();
    let (peer, mut inbox, mut cancelled) = link.attach(player()).unwrap();
    let id = peer.id;
    assert!(matches!(next(&mut upstream), GatewayIn::Join { .. }));
    peer.live.as_ref().unwrap().end(sessions::Ended::SignedOut);
    assert!(!forward(&peer, &Command::Travel));
    assert!(hub.player(id).is_none());
    assert!(!hub.send_player(id, &Event::Create));
    assert!(inbox.try_recv().is_err());
    assert!(matches!(
        cancelled.try_recv(),
        Err(tokio::sync::oneshot::error::TryRecvError::Closed)
    ));
    link.disconnect(id);
    drop(peer);
    assert!(matches!(next(&mut upstream), GatewayIn::Leave { session } if session == id));
    assert!(upstream.try_recv().is_err());
}

#[test]
fn coordinator_replacement_does_not_inherit_connections() {
    let (hub, link, upstream) = setup();
    let (peer, _inbox, _) = link.attach(player()).unwrap();
    drop(upstream);
    let (replacement, mut incoming) = Relay::new();
    *hub.active.lock() = Some(replacement.clone());
    assert!(replacement.attach(player()).is_none());
    let (worker, _orders, _) = replacement.attach(Principal::Worker).unwrap();
    assert_eq!(replacement.workers(), 1);
    assert!(hub.player(peer.id).is_none());
    assert!(!forward(&peer, &Command::Travel));
    assert!(!hub.send_player(peer.id, &Event::Create));
    drop(peer);
    assert!(incoming.try_recv().is_err());
    let id = worker.id;
    drop(worker);
    assert_eq!(replacement.workers(), 0);
    assert!(matches!(next(&mut incoming), GatewayIn::Lost { worker } if worker == id));
    // A worker that dropped before its reassignment cannot take the realm
    // down by being absent when the coordinator's revoke arrives.
    assert!(hub.dispatch(
        &replacement,
        RealmOut::Worker {
            worker: id,
            message: WorkerDown::Revoke {
                zone: baylee_world_protocol::Zone::Town,
                epoch: 1
            },
        }
    ));
    assert!(incoming.try_recv().is_err());
}

#[test]
fn owner_survives_session_and_local_account_changes() {
    let central = Uuid::now_v7();
    let signed = || sessions::Signed::new(*central.as_bytes(), false, None);
    let now = sessions::now();
    let book = sessions::Book::default();
    let first = book
        .open(
            vec![1; 32],
            &Uuid::now_v7().to_string(),
            now + 60,
            now,
            signed(),
        )
        .unwrap();
    let second = book
        .open(
            vec![2; 32],
            &Uuid::now_v7().to_string(),
            now + 60,
            now,
            signed(),
        )
        .unwrap();
    let owner = access::owner(&first).unwrap();
    assert_eq!(owner, access::owner(&second).unwrap());
    assert_eq!(owner, baylee_world_protocol::owner::central(central));
    assert_ne!(owner, baylee_world_protocol::owner::local(central));
}

#[test]
fn slow_downstream_closes_only_its_peer() {
    let (hub, link, mut upstream) = setup();
    let (slow, _inbox, _) = link.attach(player()).unwrap();
    let (fast, mut inbox, _) = link.attach(player()).unwrap();
    for _ in 0..2 {
        assert!(matches!(next(&mut upstream), GatewayIn::Join { .. }));
    }
    for _ in 0..32 {
        assert!(hub.send_player(slow.id, &Event::Create));
    }
    assert!(!hub.send_player(slow.id, &Event::Create));
    assert!(!forward(&slow, &Command::Travel));
    assert!(matches!(next(&mut upstream), GatewayIn::Leave { session } if session == slow.id));
    assert!(hub.send_player(fast.id, &Event::Create));
    assert!(matches!(
        wire::decode(&inbox.try_recv().unwrap().bytes),
        Ok(Event::Create)
    ));
}

#[test]
fn role_limits_and_readiness_do_not_block_worker_recovery() {
    let (hub, link, _upstream) = setup();
    let mut players: Vec<_> = (0..160).map(|_| link.attach(player()).unwrap()).collect();
    assert!(link.attach(player()).is_none());
    players.pop();
    assert!(hub.dispatch(&link, RealmOut::Ready(false)));
    assert!(link.attach(player()).is_none());
    let mut workers: Vec<_> = (0..16)
        .map(|_| link.attach(Principal::Worker).unwrap())
        .collect();
    assert!(link.attach(Principal::Worker).is_none());
    workers.pop();
    assert!(link.attach(Principal::Worker).is_some());
    assert!(hub.dispatch(&link, RealmOut::Ready(true)));
    assert!(link.attach(player()).is_some());
}

#[test]
fn full_upstream_preserves_accepted_input_order_and_departure() {
    let (_hub, link, mut upstream) = setup();
    let (peer, _inbox, _) = link.attach(player()).unwrap();
    assert!(matches!(next(&mut upstream), GatewayIn::Join { .. }));
    for _ in 0..1023 {
        assert!(forward(&peer, &Command::Travel));
    }
    assert!(!forward(&peer, &Command::Travel));
    drop(peer);
    for _ in 0..1023 {
        assert!(matches!(next(&mut upstream), GatewayIn::Input { .. }));
    }
    assert!(matches!(next(&mut upstream), GatewayIn::Leave { .. }));
}

#[test]
fn peer_limits_apply_before_and_after_routing() {
    let (_hub, link, mut upstream) = setup();
    let (peer, _inbox, _) = link.attach(player()).unwrap();
    let (worker, _orders, _) = link.attach(Principal::Worker).unwrap();
    assert!(matches!(next(&mut upstream), GatewayIn::Join { .. }));
    let oversized = Command::SaveDeck {
        slot: 0,
        counts: vec![0; MAX_CLIENT],
    };
    assert!(peer.parse(&wire::encode(&oversized).unwrap()).is_none());
    let hello = |len| {
        wire::encode(&WorkerUp::Hello {
            capacity: 1,
            content: "x".repeat(len),
        })
        .unwrap()
    };
    let large = hello(MAX_FRAME);
    assert!(worker.parse(&large).is_none());
    // At the exact worker limit the routing envelope no longer fits.
    let full = hello(MAX_FRAME - (large.len() - MAX_FRAME));
    assert_eq!(full.len(), MAX_FRAME);
    let routed = worker.parse(&full).unwrap();
    assert!(!worker.forward(&routed));
    assert!(upstream.try_recv().is_err());
}

#[test]
fn byte_limit_covers_in_flight_writes_and_single_frame_cap() {
    let size = wire::encode(&Event::Create).unwrap().len();
    let (queue, mut inbox) = Queue::channel(10, size);
    assert!(queue.send(&Event::Create));
    let frame = inbox.try_recv().unwrap();
    assert_eq!(frame.bytes.len(), size);
    assert!(!queue.send(&Event::Create));
    drop(frame);
    assert!(queue.send(&Event::Create));
    let (queue, _rx) = Queue::channel(10, MAX_FRAME * 2);
    assert!(!queue.send(&"x".repeat(MAX_FRAME)));
}

#[test]
fn malformed_practice_grants_never_enter_the_launch_queue() {
    let (hub, _orders) = Hub::new(None);
    let (link, _upstream) = Relay::new();
    let entrant = || Entrant {
        session: Uuid::now_v7(),
        starter: 0,
        life: 5,
        opening: Opening::default(),
        expedition: Some(baylee_world_protocol::decks::expedition::Permit::strongest(
            1,
        )),
        earned: false,
        victories: 0,
        cards: vec![],
        deck: baylee_world_protocol::decks::expedition::starter(0, 40)
            .unwrap()
            .to_vec(),
    };
    let launch = |players, rivals| {
        hub.dispatch(
            &link,
            RealmOut::Duel {
                encounter: Uuid::now_v7(),
                players: Box::new(players),
                rivals,
            },
        )
    };
    let pair = [entrant(), entrant()];
    let hero = || {
        let mut label = rival();
        label.name.de = "𐐀".repeat(baylee_world_protocol::NAME_LIMIT);
        label.name.en.clone_from(&label.name.de);
        label
    };
    assert!(!launch(
        [pair[0].clone(), pair[0].clone()],
        [hero(), hero()]
    ));
    assert!(!launch(pair.clone(), [rival(), hero()]));
    let mut remote = hero();
    remote.zone = baylee_world_protocol::Zone::Town;
    assert!(!launch(pair.clone(), [hero(), remote]));
    assert!(launch(pair, [hero(), hero()]));
}

#[test]
fn reinforcements_stay_in_the_same_zone_and_fit_one_opposing_team() {
    let (hub, _orders) = Hub::new(None);
    let (link, _upstream) = Relay::new();
    let launch = |reinforcements| {
        hub.dispatch(
            &link,
            RealmOut::Launch {
                encounter: Uuid::now_v7(),
                players: vec![Entrant {
                    session: Uuid::now_v7(),
                    starter: 0,
                    life: 5,
                    opening: Opening::default(),
                    expedition: None,
                    earned: false,
                    victories: 0,
                    cards: vec![],
                    deck: vec![],
                }],
                tier: 0,
                enemy: EnemySetup::default(),
                rival: rival(),
                reinforcements,
            },
        )
    };
    let mut foe = baylee_world_protocol::Reinforcement {
        rival: rival(),
        tier: 2,
        enemy: EnemySetup::default(),
    };
    assert!(launch(vec![foe.clone(); 3]));
    assert!(!launch(vec![foe.clone(); 4]));
    foe.tier = 3;
    assert!(!launch(vec![foe.clone()]));
    foe.tier = 0;
    foe.enemy.life = Some(0);
    assert!(!launch(vec![foe.clone()]));
    foe.enemy.life = None;
    foe.rival.zone = baylee_world_protocol::Zone::Forest;
    assert!(!launch(vec![foe]));
}

#[test]
fn congested_admission_never_reports_an_unconfirmed_abort() {
    let (hub, _orders) = Hub::new(None);
    let (link, mut upstream) = Relay::new();
    assert!(!hub.dispatch(
        &link,
        RealmOut::Reconcile {
            encounter: Uuid::nil()
        }
    ));
    let encounter = Uuid::now_v7();
    assert!(!hub.dispatch(
        &link,
        RealmOut::Launch {
            encounter,
            reinforcements: vec![],
            tier: 0,
            enemy: EnemySetup::default(),
            rival: rival(),
            players: Vec::new()
        }
    ));
    let players = vec![Entrant {
        session: Uuid::now_v7(),
        starter: 0,
        life: 5,
        opening: Opening::default(),
        expedition: None,
        earned: false,
        victories: 0,
        cards: vec![],
        deck: Vec::new(),
    }];
    assert!(!hub.dispatch(
        &link,
        RealmOut::Launch {
            encounter,
            reinforcements: vec![],
            players: players.clone(),
            enemy: EnemySetup::default(),
            rival: rival(),
            tier: 3
        }
    ));
    assert!(!hub.dispatch(
        &link,
        RealmOut::Launch {
            encounter,
            reinforcements: vec![],
            players: players.clone(),
            tier: 2,
            enemy: EnemySetup {
                life: Some(31),
                opening: None
            },
            rival: rival(),
        }
    ));
    let mut invalid = rival();
    invalid.name.en = "x".repeat(65);
    assert!(!hub.dispatch(
        &link,
        RealmOut::Launch {
            encounter,
            reinforcements: vec![],
            players: players.clone(),
            tier: 0,
            enemy: EnemySetup::default(),
            rival: invalid,
        }
    ));
    assert!(hub.dispatch(
        &link,
        RealmOut::Launch {
            encounter,
            reinforcements: vec![],
            rival: rival(),
            enemy: EnemySetup::default(),
            players,
            tier: 2
        }
    ));
    for _ in 0..31 {
        assert!(hub.dispatch(&link, RealmOut::Reconcile { encounter }));
    }
    assert!(upstream.try_recv().is_err());
    assert!(hub.dispatch(&link, RealmOut::Reconcile { encounter }));
    assert!(matches!(next(&mut upstream), GatewayIn::Outcome {
        encounter: id, result: Outcome::Active, final_life, eliminated
    } if id == encounter && final_life.is_empty() && eliminated.is_empty()));
}
