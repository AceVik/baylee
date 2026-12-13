use super::*;
use baylee_world_protocol::{Actor, Character, Point, Position, Zone};
use uuid::Uuid;

fn projection(zone: Zone) -> Box<Snapshot> {
    let id = Uuid::now_v7();
    let appearance = Appearance::default();
    let at = Point { x: 1, z: 2 };
    let me = Character {
        id,
        revision: 1,
        appearance,
        starter: 0,
        zone,
        at,
        gold: 12,
        inventory: vec![],
        equipped: vec![],
        completed: vec![],
        active: None,
        won: false,
        earned: false,
        victories: 0,
    };
    Box::new(Snapshot {
        me,
        actors: vec![Actor {
            id,
            name: "Lina".into(),
            appearance,
            at,
            busy: false,
        }],
        npcs: vec![],
        exit: Point::default(),
        quest: None,
        party: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    })
}

#[test]
fn travel_rejects_late_motion_and_does_not_close_an_open_table() {
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Town);
    let id = view.me.id;
    c.apply(Event::View(view.clone()));
    c.apply(Event::Dialogue(1));
    view.me.zone = Zone::Forest;
    c.apply(Event::View(view));
    assert!(c.dialogue.is_none());
    let revision = c.revision;
    let at = Point { x: 8, z: 5 };
    let motion = |zone| Event::Motion {
        zone,
        actors: vec![Position { id, at }],
        npcs: vec![],
    };
    c.apply(motion(Zone::Town));
    assert_ne!(c.view.as_ref().unwrap().me.at, at);
    c.apply(motion(Zone::Forest));
    let now = c.view.as_ref().unwrap();
    assert_eq!(now.me.at, at);
    assert_eq!(now.actors[0].at, at);
    assert_eq!(c.revision, revision);
    c.phase = Phase::Duel;
    let refreshed = now.clone();
    c.apply(Event::View(refreshed));
    assert_eq!(c.phase, Phase::Duel);
}

#[test]
fn repeated_moves_collapse_without_reordering_interactions() {
    let mut c = WorldClient::default();
    for x in 0..=200 {
        c.send(Command::Move(Point { x, z: 0 }));
    }
    c.send(Command::Talk(4));
    c.send(Command::Move(Point::default()));
    assert_eq!(
        c.outbox,
        VecDeque::from([
            Command::Move(Point { x: 200, z: 0 }),
            Command::Talk(4),
            Command::Move(Point::default())
        ])
    );
    for _ in 0..100 {
        c.send(Command::Talk(4));
    }
    assert_eq!(c.outbox.len(), 32);
    assert_eq!(c.notice, Some(Notice::Interrupted));
}
