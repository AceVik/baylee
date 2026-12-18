use super::*;
use crate::{progression, realm::Identity};
use baylee_world_engine::Loot;
use baylee_world_protocol::{Appearance, Outcome};
use tokio::time::Instant;

fn player(owner: &str, zone: Zone, busy: bool) -> Player {
    let mut c = progression::create(Appearance::default(), 0, Point::default()).unwrap();
    c.zone = zone;
    Player {
        identity: Identity {
            owner: owner.to_owned(),
            name: "Rin".into(),
        },
        c,
        busy,
        dirty: false,
        checkpoint: Instant::now(),
    }
}

#[test]
fn watch_checks_the_live_hero_zone_group_and_reservation() {
    let world = World::builtin().unwrap();
    let now = Instant::now();
    let [viewer, target, encounter] = std::array::from_fn(|_| Uuid::now_v7());
    let mut players = BTreeMap::from([
        (viewer, player("viewer", Zone::Town, false)),
        (target, player("fighter", Zone::Forest, true)),
    ]);
    let boss = Loot {
        reinforcements: [8, 7, 0],
        ..Loot::standard(9)
    };
    let mut pending = BTreeMap::from([(
        encounter,
        Reservation {
            owners: vec!["fighter".into()],
            duel: false,
            loot: Some(boss),
            check_at: now,
        },
    )]);
    let mut groups = Groups::default();
    let hero = players[&target].c.id;
    let watch = |players: &_, groups: &_, pending: &_, id| {
        watch_target(&world, players, pending, groups, viewer, id)
    };
    assert_eq!(arenas(&world, &players, &pending, Zone::Town).count(), 0);
    let (_, arena) = arenas(&world, &players, &pending, Zone::Forest)
        .next()
        .unwrap();
    assert_eq!(arena.players, [hero]);
    assert_eq!(arena.enemy, Some(9));
    assert_eq!(arena.reinforcements, [8, 7]);
    assert_eq!(watch(&players, &groups, &pending, hero), None);
    groups.invite(viewer, target, now).unwrap();
    let invitation = groups.invitation(target).unwrap().id;
    groups
        .answer(target, viewer, invitation, true, now)
        .unwrap();
    assert_eq!(watch(&players, &groups, &pending, hero), Some(encounter));
    groups.leave(viewer);
    assert_eq!(watch(&players, &groups, &pending, hero), None);
    players.get_mut(&viewer).unwrap().c.zone = Zone::Forest;
    assert_eq!(watch(&players, &groups, &pending, hero), Some(encounter));
    for spoof in [target, encounter, players[&viewer].c.id] {
        assert_eq!(watch(&players, &groups, &pending, spoof), None);
    }
    players.get_mut(&viewer).unwrap().busy = true;
    assert_eq!(watch(&players, &groups, &pending, hero), None);
    players.get_mut(&viewer).unwrap().busy = false;
    players.get_mut(&target).unwrap().busy = false;
    assert_eq!(watch(&players, &groups, &pending, hero), None);
    players.get_mut(&target).unwrap().busy = true;
    pending.clear();
    assert_eq!(watch(&players, &groups, &pending, hero), None);
}

#[test]
fn practice_seat_order_survives_reconnect_and_offline_seats_are_omitted() {
    let world = World::builtin().unwrap();
    let [a, b, encounter] = std::array::from_fn(|_| Uuid::now_v7());
    let mut players = BTreeMap::from([
        (a, player("one", Zone::Town, true)),
        (b, player("two", Zone::Town, true)),
    ]);
    let seats = [players[&b].c.id, players[&a].c.id];
    let mut pending = BTreeMap::from([(
        encounter,
        Reservation {
            owners: vec!["two".into(), "one".into()],
            duel: false,
            loot: None,
            check_at: Instant::now(),
        },
    )]);
    // Historical lootless PvE reservations cannot masquerade as practice.
    assert_eq!(arenas(&world, &players, &pending, Zone::Town).count(), 0);
    pending.get_mut(&encounter).unwrap().duel = true;
    let view = |players: &_| arenas(&world, players, &pending, Zone::Town).next();
    let (_, arena) = view(&players).unwrap();
    assert_eq!(arena.players, seats);
    assert_eq!(arena.enemy, None);
    assert!(arena.reinforcements.is_empty());
    let reconnect = players.remove(&b).unwrap();
    assert_eq!(view(&players).unwrap().1.players, [seats[1]]);
    players.insert(Uuid::now_v7(), reconnect);
    assert_eq!(view(&players).unwrap().1.players, seats);
    players.clear();
    assert_eq!(view(&players), None);
}

#[test]
fn reserved_patrols_stay_at_contact_until_the_result() {
    let world = World::builtin().unwrap();
    let area = world.zone(Zone::Forest);
    let mut spawns = Spawns::default();
    let contact = Point { x: 7, z: 120 };
    let escort = Point { x: 22, z: 118 };
    let loot = Loot {
        site: Some(contact),
        reinforcements: [8, 0, 0],
        ..Loot::standard(7)
    };
    spawns.engage(loot, &BTreeMap::from([(8, escort)]));
    let arena = [Arena {
        players: vec![Uuid::now_v7()],
        enemy: Some(7),
        reinforcements: vec![8],
    }];
    let later = Point { x: 13, z: 110 };
    let positions = BTreeMap::from([(7, later), (8, Point::default())]);
    let project = |spawns: &Spawns, arenas: &[Arena]| {
        project_npcs(area, arenas, spawns, &positions)
            .into_iter()
            .filter(|npc| loot.enemies().any(|enemy| enemy == npc.id))
            .map(|npc| (npc.id, npc.at))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(
        project(&spawns, &arena),
        BTreeMap::from([(7, contact), (8, escort)])
    );
    assert!(loot.enemies().all(|id| !spawns.available(id)));
    assert!(project(&spawns, &[]).is_empty());
    spawns.finish(loot, Outcome::Defeat, Instant::now());
    assert_eq!(project(&spawns, &[]), positions);
    spawns.engage(loot, &positions);
    spawns.finish(loot, Outcome::Victory, Instant::now());
    assert!(project(&spawns, &[]).is_empty());
}
