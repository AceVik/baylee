//! Orders suspend a patrol without altering its route or its remaining wait.
use baylee_world_engine::{PATROL_STEP, Simulation, WALK_STEP, World};
use baylee_world_protocol::{Disposition, NpcOrder, Point, Zone};
use uuid::Uuid;

fn next(sim: &mut Simulation<'_>, id: u16) -> Option<Point> {
    sim.tick()
        .npcs
        .into_iter()
        .find(|npc| npc.id == id)
        .map(|npc| npc.at)
}

#[test]
fn conversation_holds_mid_stride_and_resumes_at_the_next_sample() {
    let world = World::builtin().unwrap();
    let mut reference = Simulation::new(&world, Zone::Town);
    let mut actual = Simulation::new(&world, Zone::Town);
    for _ in 0..41 {
        assert_eq!(next(&mut reference, 6), next(&mut actual, 6));
    }
    let mid_stride = next(&mut actual, 6);
    assert!(mid_stride.is_some());
    assert_eq!(next(&mut reference, 6), mid_stride);
    actual.orders(&[NpcOrder::Hold(6)]);
    for _ in 0..50 {
        assert!(next(&mut actual, 6).is_none());
    }
    actual.orders(&[]);
    let mut moves = 0;
    for _ in 0..150 {
        let expected = next(&mut reference, 6);
        moves += usize::from(expected.is_some());
        assert_eq!(next(&mut actual, 6), expected);
    }
    assert!(moves > 20);
}

#[test]
fn a_new_lease_staggers_patrol_departures() {
    let world = World::builtin().unwrap();
    let mut sim = Simulation::new(&world, Zone::Town);
    let mut starts = std::collections::BTreeMap::new();
    for tick in 1..=60 {
        for npc in sim.tick().npcs {
            starts.entry(npc.id).or_insert(tick);
        }
    }
    assert_ne!(starts[&6], starts[&15]);
}

#[test]
fn only_aggressive_enemies_chase_then_walk_back_when_the_target_leaves() {
    let world = World::builtin().unwrap();
    let mut sim = Simulation::new(&world, Zone::Forest);
    let target = Uuid::now_v7();
    let position = Point { x: -20, z: 33 };
    assert!(sim.enter(target, position));
    let home = world.npc(19).unwrap().1.at;
    assert_eq!(world.npc(7).unwrap().1.disposition, Disposition::Neutral);
    sim.orders(&[
        NpcOrder::Pursue { enemy: 7, target },
        NpcOrder::Pursue { enemy: 19, target },
    ]);
    let mut last = home;
    for _ in 0..7 {
        let tick = sim.tick();
        assert_eq!(tick.npcs.len(), 1);
        assert_eq!(tick.npcs[0].id, 19);
        let at = tick.npcs[0].at;
        assert_eq!(at.distance_squared(last), i64::from(WALK_STEP).pow(2));
        last = at;
    }
    assert_eq!(last, position);
    sim.leave(target);
    for _ in 0..18 {
        let at = next(&mut sim, 19).unwrap();
        assert!(at.distance_squared(last) <= i64::from(PATROL_STEP).pow(2));
        assert!(home.distance_squared(at) < home.distance_squared(last));
        last = at;
    }
    assert_eq!(last, home);
    assert!(next(&mut sim, 19).is_none());
}
