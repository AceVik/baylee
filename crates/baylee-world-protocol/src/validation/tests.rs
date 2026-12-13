use crate::{
    Actor, Appearance, Character, Event, Item, Member, Npc, NpcRole, PARTY_LIMIT, Point, Position,
    Snapshot, Trade, Words, ZONE_LIMIT, Zone,
};
use uuid::Uuid;

fn snapshot() -> Snapshot {
    let id = Uuid::now_v7();
    let me = Character {
        id,
        revision: 1,
        appearance: Appearance::default(),
        starter: 1,
        zone: Zone::Town,
        at: Point::default(),
        gold: 0,
        inventory: vec![],
        equipped: vec![],
        completed: vec![],
        active: None,
        won: false,
        earned: false,
        victories: 0,
    };
    Snapshot {
        me,
        actors: vec![Actor {
            id,
            name: "Rin".into(),
            appearance: Appearance::default(),
            at: Point::default(),
            busy: false,
        }],
        npcs: vec![Npc {
            id: 1,
            name: Words {
                en: "Scout".into(),
                de: "Späher".into(),
            },
            role: NpcRole::Guide,
            appearance: Appearance::default(),
            at: Point::default(),
            dialogue: Words {
                en: "Hello!".into(),
                de: "Hallo!".into(),
            },
            voice: Some("scout.hello".into()),
            offers: vec![],
        }],
        exit: Point::default(),
        quest: None,
        party: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    }
}

#[test]
fn owner_ids_locations_and_every_portrait_are_checked_before_drawing() {
    let mut view = snapshot();
    assert!(view.valid());
    view.me.id = Uuid::now_v7();
    assert!(!view.valid());
    view.me.id = view.actors[0].id;
    view.actors[0].appearance.hair = 6;
    assert!(!view.valid());
    view.actors[0].appearance.hair = 5;
    view.npcs[0].voice = Some("../../not-a-recording".into());
    assert!(!view.valid());
    view.npcs[0].voice = None;
    view.npcs[0].dialogue.en = "x".repeat(513);
    assert!(!view.valid());
    view.npcs[0].dialogue.en = "Welcome".into();
    view.exit.z = 241;
    assert!(!view.valid());
    view.exit.z = 240;
    assert!(view.valid());
    view.actors.push(view.actors[0].clone());
    assert!(!view.valid());
}

#[test]
fn private_offer_requires_a_different_member_in_the_same_region() {
    let mut view = snapshot();
    let other = Uuid::now_v7();
    let trade = Trade {
        id: Uuid::now_v7(),
        other,
        give: Item::Band,
        receive: Item::Charm,
        outgoing: false,
    };
    view.trade = Some(trade);
    assert!(!view.valid());
    view.party.push(Member {
        id: other,
        name: "Kai".into(),
        zone: view.me.zone,
        ready: false,
    });
    assert!(view.valid());
    view.trade = Some(Trade {
        other: view.me.id,
        ..trade
    });
    assert!(!view.valid());
    view.trade = Some(trade);
    view.party[0].zone = Zone::Forest;
    assert!(!view.valid());
}

#[test]
fn oversized_groups_and_motion_updates_or_duplicate_ids_fail_as_a_whole() {
    let mut view = snapshot();
    for _ in 0..PARTY_LIMIT {
        view.party.push(Member {
            id: Uuid::now_v7(),
            name: "Kai".into(),
            zone: Zone::Forest,
            ready: false,
        });
    }
    assert!(view.valid());
    view.party.push(view.party[0].clone());
    assert!(!view.valid());
    let delta = |actors| Event::Motion {
        zone: Zone::Town,
        actors,
        npcs: vec![],
    };
    let mut positions = (0..ZONE_LIMIT)
        .map(|_| Position {
            id: Uuid::now_v7(),
            at: Point::default(),
        })
        .collect::<Vec<_>>();
    assert!(delta(positions.clone()).valid());
    positions.push(Position {
        id: Uuid::now_v7(),
        at: Point::default(),
    });
    assert!(!delta(positions.clone()).valid());
    assert!(!delta(vec![positions[0], positions[0]]).valid());
}
