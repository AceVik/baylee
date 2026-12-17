use super::*;
use crate::{progression, realm::Identity};
use baylee_world_engine::World;
use baylee_world_protocol::Appearance;

fn player(zone: Zone, at: Point) -> Player {
    let mut c = progression::create(Appearance::default(), 0, at).unwrap();
    c.zone = zone;
    Player {
        identity: Identity {
            owner: c.id.to_string(),
            name: "Rin".into(),
        },
        c,
        busy: false,
        dirty: false,
        checkpoint: Instant::now(),
    }
}

fn join(groups: &mut Groups, from: Uuid, to: Uuid, now: Instant) {
    groups.invite(from, to, now).unwrap();
    let invitation = groups.invitation(to).unwrap().id;
    groups.answer(to, from, invitation, true, now).unwrap();
}

#[test]
fn only_a_free_party_member_in_the_open_world_is_a_destination() {
    let now = Instant::now();
    let [a, b] = std::array::from_fn(|_| Uuid::now_v7());
    let mut players = BTreeMap::from([
        (a, player(Zone::Town, Point::default())),
        (b, player(Zone::Forest, Point::default())),
    ]);
    let mut groups = Groups::default();
    let timers = Rallies::default();
    let hero = players[&b].c.id;
    let target = |players: &_, groups: &_| timers.target(players, groups, a, hero, now);
    assert_eq!(target(&players, &groups), None);
    join(&mut groups, a, b, now);
    assert_eq!(target(&players, &groups), Some(b));
    for wrong in [b, players[&a].c.id, Uuid::now_v7()] {
        assert_eq!(timers.target(&players, &groups, a, wrong, now), None);
    }
    for occupied in [a, b] {
        players.get_mut(&occupied).unwrap().busy = true;
        assert_eq!(target(&players, &groups), None);
        players.get_mut(&occupied).unwrap().busy = false;
    }
    for from in Zone::ALL {
        players.get_mut(&a).unwrap().c.zone = from;
        for to in Zone::ALL {
            players.get_mut(&b).unwrap().c.zone = to;
            let allowed = matches!(from, Zone::Town | Zone::Capital | Zone::Harbor)
                && !matches!(
                    to,
                    Zone::Town | Zone::Capital | Zone::Harbor | Zone::Dungeon
                );
            assert_eq!(
                target(&players, &groups),
                allowed.then_some(b),
                "{from:?} → {to:?}"
            );
        }
    }
    players.get_mut(&a).unwrap().c.zone = Zone::Town;
    players.get_mut(&b).unwrap().c.zone = Zone::Forest;
    assert_eq!(target(&players, &groups), Some(b));
    players.remove(&b);
    assert_eq!(target(&players, &groups), None);
}

#[test]
fn returning_to_town_and_reconnecting_cannot_reset_the_cooldown() {
    let now = Instant::now();
    let [a, b, reconnect] = std::array::from_fn(|_| Uuid::now_v7());
    let mut players = BTreeMap::from([
        (a, player(Zone::Town, Point::default())),
        (b, player(Zone::Forest, Point::default())),
    ]);
    let mut groups = Groups::default();
    let mut timers = Rallies::default();
    let hero = players[&b].c.id;
    timers.record(players[&a].c.id, now);
    let returned = players.remove(&a).unwrap();
    players.insert(reconnect, returned);
    join(&mut groups, reconnect, b, now);
    let ready = now + Duration::from_secs(RALLY_COOLDOWN_SECS);
    let early = ready - Duration::from_millis(1);
    timers.expire(early);
    assert_eq!(
        timers.target(&players, &groups, reconnect, hero, early),
        None
    );
    assert_eq!(
        timers.target(&players, &groups, reconnect, hero, ready),
        Some(b)
    );
    timers.expire(ready);
    assert!(timers.0.is_empty());
}

#[test]
fn landing_keeps_clear_of_actors_obstacles_exits_and_moving_hostiles() {
    let world = World::builtin().unwrap();
    let area = world.zone(Zone::Forest);
    let ally = area.spawn;
    let spawns = Spawns::default();
    let mut players = BTreeMap::from([(Uuid::now_v7(), player(Zone::Forest, ally))]);
    let mut positions = BTreeMap::new();
    let find = |ally, players: &_, positions: &_| {
        landing(Zone::Forest, area, ally, players, positions, &spawns)
    };
    let first = find(ally, &players, &positions).unwrap();
    assert!(first != ally && near(first, ally) && area.traversable(first, ally));
    players.insert(Uuid::now_v7(), player(Zone::Ridge, first));
    assert_eq!(find(ally, &players, &positions), Some(first));
    players.insert(Uuid::now_v7(), player(Zone::Forest, first));
    let second = find(ally, &players, &positions).unwrap();
    assert_ne!(second, first);
    assert_eq!(find(Point { x: 120, z: 0 }, &players, &positions), None);
    let dungeon = area.exits.iter().find(|e| e.to == Zone::Dungeon).unwrap();
    assert_eq!(find(dungeon.at, &players, &positions), None);
    let hostile = area
        .npcs
        .iter()
        .find(|n| n.disposition == Disposition::Aggressive)
        .unwrap();
    positions.insert(hostile.id, ally);
    assert_eq!(find(ally, &players, &positions), None);
}
