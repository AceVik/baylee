//! A local session at the real envelope boundary. The gallery joins after
//! two walks. The active seat reconnects partway through the second.
use super::{
    Command, DuelHost, FILE, HostMessage, InstalledHost, Pending, PlayerAction, PlayerId,
    ReplaySource, Table, me, names, project,
};
use crate::host::SeatViews;
use baylee_cards::decks::{DevZone, deal_named};
use baylee_client_core::planeworld::plane;
use baylee_core::{ids::GrantedActionId, preset::SeatController};
use baylee_gamehost::Session;
use baylee_local_link::envelopes::push_host_message;
use baylee_protocol::v1::Envelope;
use std::sync::Arc;

struct Delivery {
    watching: bool,
    messages: Vec<HostMessage>,
}

impl Delivery {
    fn new(watching: bool, frames: Vec<Envelope>) -> Self {
        let mut reader = SeatViews::default();
        let mut messages = vec![];
        for frame in frames {
            push_host_message(&mut messages, frame, &mut reader);
        }
        assert!(!reader.take_lost());
        messages.push(HostMessage::Curtain);
        Self { watching, messages }
    }
}

impl DuelHost for Delivery {
    fn poll(&mut self) -> Vec<HostMessage> {
        std::mem::take(&mut self.messages)
    }
    fn ready(&mut self) {}
    fn seat(&self) -> PlayerId {
        me()
    }
    fn watching(&self) -> bool {
        self.watching
    }
    fn submit(&mut self, _: PlayerAction) {
        panic!("no chair should answer")
    }
}

fn table_name(table: &Table) -> String {
    let duel = table.duel();
    assert_eq!(duel.planes.remaining, Some(2));
    plane(duel.view.as_ref().unwrap()).unwrap().name.to_string()
}

fn game() -> (Session, Vec<Envelope>) {
    let mut preset = crate::host::tests::duel_preset();
    // Both the free roll and the paid roll show the planeswalk face.
    preset.seed = 49;
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    preset.house_rules.starting_player = Some(0);
    preset.seats[1].controller = SeatController::Open;
    deal_named(
        &mut preset,
        "0:Forest;0:Mountain;1:Forest;1:Mountain",
        DevZone::Battlefield,
    )
    .unwrap();
    deal_named(&mut preset, "Fields of Summer;Grixis;Naya", DevZone::Plane).unwrap();
    let mut session = Session::new_recorded(&preset, baylee_build::short()).unwrap();
    let mut frames = vec![session.game_static_envelope(me())];
    let mine = |(seat, frame)| (seat == me()).then_some(frame);
    frames.extend(session.pump().into_iter().filter_map(mine));
    let act = |session: &mut Session, frames: &mut Vec<_>, action| {
        let seat = session.pending().asked().unwrap();
        frames.extend(
            session
                .act(seat, action)
                .unwrap()
                .into_iter()
                .filter_map(mine),
        );
    };
    for action in [
        PlayerAction::MulliganKeep,
        PlayerAction::MulliganKeep,
        PlayerAction::PassPriority,
        PlayerAction::PassPriority,
    ] {
        act(&mut session, &mut frames, action);
    }
    for destination in ["Grixis", "Fields of Summer"] {
        if destination == "Fields of Summer" {
            let Pending::Priority { legal, .. } = session.pending() else {
                panic!("expected priority after the first planeswalk")
            };
            let source = legal.mana_abilities[0];
            act(
                &mut session,
                &mut frames,
                PlayerAction::ActivateManaAbility { source },
            );
        }
        let roll = PlayerAction::TakeGrantedAction {
            id: GrantedActionId::PLANAR_ROLL,
        };
        for action in [roll, PlayerAction::PassPriority, PlayerAction::PassPriority] {
            act(&mut session, &mut frames, action);
        }
        assert_eq!(
            plane(&session.observe_view(me())).unwrap().name.to_string(),
            destination
        );
    }
    (session, frames)
}

#[test]
fn planechase_spectator_reconnect_and_replay_back_two_planes() {
    let (mut host, frames) = game();
    let current = host.observe_view(me());
    let last = plane(&current).unwrap().name.to_string();
    let mut reader = SeatViews::default();
    let mut opening = vec![];
    let mut arrived = vec![];
    for frame in frames {
        let mut messages = vec![];
        push_host_message(&mut messages, frame, &mut reader);
        let changed = messages.iter().any(
            |m| matches!(m, HostMessage::View(v, _) if plane(v).is_some_and(|p| p.name == last)),
        );
        if changed || !arrived.is_empty() {
            arrived.extend(messages);
        } else {
            opening.extend(messages);
        }
    }
    assert!(!reader.take_lost());
    opening.push(HostMessage::Curtain);
    let watching = Table::with_host(Delivery {
        watching: true,
        messages: opening.clone(),
    });
    assert_eq!(watching.duel().throws.told(), 2);
    assert!(crate::planeworld::offer(watching.duel()).is_none());
    let mut player = Table::with_host(Delivery {
        watching: false,
        messages: opening,
    });
    let before = table_name(&player);
    assert_eq!(player.duel().throws.told(), 2);
    assert_ne!(before, last);
    player.app.insert_resource(InstalledHost(Box::new(Delivery {
        watching: false,
        messages: arrived,
    })));
    player.app.update();
    assert_eq!(table_name(&player), last);
    player.duel_mut().planes.tick(0.6, false, true);
    let midway = player.duel().planes.passage();
    assert!((midway.0 - 0.5).abs() < 0.001 && midway.1 > 0.99);
    assert!(host.connection_lost(me(), Some(60)));
    host.connection_back(me());
    host.retell(me());
    let mut fresh = vec![host.game_static_envelope(me())];
    fresh.extend(
        host.pump()
            .into_iter()
            .filter_map(|(seat, frame)| (seat == me()).then_some(frame)),
    );
    player
        .app
        .insert_resource(InstalledHost(Box::new(Delivery::new(false, fresh))));
    player.app.update();
    assert_eq!(table_name(&player), last);
    assert_eq!(player.duel().planes.passage(), midway);
    assert_eq!(player.duel().throws.told(), 2);
    player.duel_mut().planes.tick(1.4, false, true);
    assert_eq!(player.duel().planes.passage(), (1., 0.));

    host.set_spectators(1);
    let gallery = Table::with_host(Delivery::new(true, host.spectator_snapshot()));
    let late = Table::with_host(Delivery::new(true, host.spectator_catch_up().unwrap()));
    for spectator in [gallery, late] {
        assert!(spectator.duel().watching);
        assert!(crate::planeworld::offer(spectator.duel()).is_none());
        assert_eq!(table_name(&spectator), last);
        assert_eq!(spectator.duel().planes.passage(), (1., 0.));
        assert!(spectator.duel().planes.badge().is_none());
        assert_eq!(spectator.duel().throws.told(), 0);
    }
    host.act(me(), PlayerAction::Concede).unwrap();
    let record = host.take_record();
    check_replay(record, &last);
}

fn check_replay(record: Vec<u8>, last: &str) {
    let tape = project(&record);
    let mut changes = vec![];
    for step in 0..tape.frames.len() {
        let view = tape.view(step).unwrap();
        if let Some(here) = plane(&view) {
            let name = here.name.to_string();
            if changes.last().is_none_or(|(_, prior)| prior != &name) {
                changes.push((step, name));
            }
        }
    }
    eprintln!("walks {changes:?}");
    assert_eq!(changes.len(), 3);
    assert_eq!(changes[2].1, last);
    if let Some(dir) = std::env::var_os("BAYLEE_PLANE_FIXTURE") {
        let dir = std::path::Path::new(&dir);
        let steps: Vec<_> = changes
            .iter()
            .map(|(step, name)| {
                (
                    *step,
                    match name.as_str() {
                        "Fields of Summer" => 10,
                        "Grixis" => 15,
                        "Naya" => 27,
                        _ => panic!("unexpected plane {name}"),
                    },
                )
            })
            .collect();
        std::fs::write(dir.join("plane.jsonl"), &record).unwrap();
        std::fs::write(dir.join("plane.json"), serde_json::to_vec(&steps).unwrap()).unwrap();
    }
    let mut replay = Table::new(ReplaySource::Record {
        bytes: Arc::new(record),
        names: names(),
        file: FILE.to_string(),
        by_hand: false,
    });
    for i in [2, 0] {
        replay.ask(Command::Seek(changes[i].0));
        assert_eq!(table_name(&replay), changes[i].1);
        assert_eq!(replay.duel().planes.passage(), (1., 0.));
        assert!(replay.duel().planes.badge().is_none());
        assert_eq!(replay.duel().throws.told(), 0);
    }
}
