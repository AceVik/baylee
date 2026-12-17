//! Contract shared with the realm. A frame is a single, bounded step.

use baylee_world_engine::{Simulation, WALK_STEP, World, ZoneSpec};
use baylee_world_protocol::{Disposition, Item, NpcRole, Point, ZONE_LIMIT, Zone, near};
use uuid::Uuid;

fn walk(area: &ZoneSpec, sim: &mut Simulation<'_>, id: Uuid, from: Point, to: Point) -> Vec<Point> {
    let mut trace = vec![from];
    assert!(sim.move_to(id, to));
    for _ in 0..800 {
        let last = *trace.last().unwrap();
        if last == to {
            assert!(sim.tick().actors.is_empty());
            return trace;
        }
        let changes = sim.tick().actors;
        assert_eq!(
            changes.len(),
            1,
            "failed to walk from {from:?} through {last:?} to {to:?}"
        );
        let next = changes[0];
        assert_eq!(id, next.id);
        assert!(next.at.in_bounds() && area.traversable(last, next.at));
        assert!((1..=i64::from(WALK_STEP).pow(2)).contains(&last.distance_squared(next.at)));
        trace.push(next.at);
    }
    panic!("failed to reach {to:?}");
}

#[test]
fn talk_at_spawn_walk_to_the_warden_then_cross_the_gate_and_reach_the_boss() {
    let world = World::builtin().unwrap();
    let town = world.zone(Zone::Town);
    let id = Uuid::now_v7();
    let mut sim = Simulation::new(&world, Zone::Town);
    assert!(sim.enter(id, town.spawn));
    let guide = world.npc(1).unwrap().1;
    let warden = world.npc(2).unwrap().1;
    assert!(near(guide.at, town.spawn));
    let trace = walk(town, &mut sim, id, town.spawn, warden.at);
    assert!(trace.iter().any(|at| at.z < -95 && at.z > -125));
    for at in trace.iter().filter(|at| (-130..=-90).contains(&at.z)) {
        assert!(at.x.abs() < 22, "walked in the river");
    }
    assert!(near(warden.at, town.exit));
    sim.leave(id);
    assert!(!sim.move_to(id, town.spawn));
    let forest = world.zone(Zone::Forest);
    let mut sim = Simulation::new(&world, Zone::Forest);
    assert!(sim.enter(id, forest.spawn));
    let boss = world.npc(9).unwrap().1;
    assert_eq!(boss.role, NpcRole::Enemy);
    walk(forest, &mut sim, id, forest.spawn, boss.at);
}

#[test]
fn all_spawn_to_npc_routes_are_reversible_and_never_cut_scenery() {
    let world = World::builtin().unwrap();
    let id = Uuid::now_v7();
    for zone in Zone::ALL {
        let area = world.zone(zone);
        let mut sim = Simulation::new(&world, zone);
        assert!(sim.enter(id, area.spawn));
        for npc in &area.npcs {
            let first = walk(area, &mut sim, id, area.spawn, npc.at);
            walk(area, &mut sim, id, npc.at, area.spawn);
            assert_eq!(walk(area, &mut sim, id, area.spawn, npc.at), first);
            walk(area, &mut sim, id, npc.at, area.spawn);
        }
    }
}

#[test]
fn each_trail_walks_into_a_single_crossing_and_returns_to_its_own_gate() {
    let world = World::builtin().unwrap();
    assert_eq!(world.regions(), Zone::ALL);
    for zone in Zone::ALL {
        let area = world.zone(zone);
        for gate in &area.exits {
            let explicit = (gate.trail_end() == gate.at).then_some(gate.to);
            assert_eq!(area.gate(gate.at), explicit);
            let id = Uuid::now_v7();
            let mut sim = Simulation::new(&world, zone);
            assert!(sim.enter(id, area.spawn));
            let approach = walk(area, &mut sim, id, area.spawn, gate.at);
            assert!(
                approach
                    .windows(2)
                    .all(|p| area.crossing(p[0], p[1]).is_none())
            );
            let through = walk(area, &mut sim, id, gate.at, gate.edge);
            let crossings: Vec<_> = through
                .windows(2)
                .filter_map(|p| area.crossing(p[0], p[1]))
                .collect();
            assert_eq!(crossings, [gate.to]);
            assert!(
                through
                    .windows(2)
                    .all(|p| area.crossing(p[1], p[0]).is_none())
            );
            let arrival = world.landing(zone, gate.to).unwrap();
            assert!(
                world
                    .zone(gate.to)
                    .exits
                    .iter()
                    .any(|other| other.to == zone && other.at == arrival)
            );
            assert_eq!(world.landing(gate.to, zone), Some(gate.at));
        }
    }
    assert!(world.landing(Zone::Town, Zone::Dungeon).is_none());
    let forest = world.zone(Zone::Forest);
    let vault = forest
        .exits
        .iter()
        .find(|exit| exit.to == Zone::Dungeon)
        .unwrap();
    assert_ne!(vault.at, vault.trail_end());
    assert_eq!(forest.gate(vault.at), None);
}

#[test]
fn walk_from_the_fountain_to_the_docks_and_over_the_frontier_passes() {
    let world = World::builtin().unwrap();
    let id = Uuid::now_v7();
    let mut zone = Zone::Town;
    let mut at = world.zone(zone).spawn;
    for next in [
        Zone::Meadow,
        Zone::Capital,
        Zone::Harbor,
        Zone::Capital,
        Zone::Summit,
        Zone::Bloom,
        Zone::Gorge,
        Zone::Frost,
        Zone::Ridge,
        Zone::Bloom,
        Zone::Ridge,
        Zone::Fen,
        Zone::Forest,
        Zone::Town,
    ] {
        let area = world.zone(zone);
        let mut sim = Simulation::new(&world, zone);
        assert!(sim.enter(id, at));
        let gate = area.exits.iter().find(|e| e.to == next).unwrap();
        let steps = walk(area, &mut sim, id, at, gate.edge);
        let transitions: Vec<_> = steps
            .windows(2)
            .filter_map(|pair| area.crossing(pair[0], pair[1]))
            .collect();
        assert_eq!(transitions, [next], "approaching {next:?} from {zone:?}");
        at = world.landing(zone, next).unwrap();
        zone = next;
    }
    let area = world.zone(zone);
    let mut sim = Simulation::new(&world, zone);
    assert!(sim.enter(id, at));
    walk(area, &mut sim, id, at, area.spawn);
}

#[test]
fn the_bellkeeper_is_reachable_only_through_all_three_archways() {
    let world = World::builtin().unwrap();
    let zone = Zone::Dungeon;
    let area = world.zone(zone);
    let boss = world.npc(24).unwrap().1;
    assert!(!area.traversable(area.spawn, boss.at));
    let id = Uuid::now_v7();
    let mut sim = Simulation::new(&world, zone);
    assert!(sim.enter(id, area.spawn));
    let trace = walk(area, &mut sim, id, area.spawn, boss.at);
    for (x, z) in [(-120, 100), (120, 0), (0, -100)] {
        assert!(
            trace
                .iter()
                .any(|at| at.z.abs_diff(z) <= 6 && at.x.abs_diff(x) < 25)
        );
    }
    assert_eq!(world.tier(24), 2);
    assert_eq!(world.quests().last().unwrap().enemy, Some(boss.id));
}

#[test]
fn vault_challengers_are_voluntary_detours_off_the_bellkeepers_route() {
    let world = World::builtin().unwrap();
    let zone = Zone::Dungeon;
    let area = world.zone(zone);
    let id = Uuid::now_v7();
    let mut sim = Simulation::new(&world, zone);
    assert!(sim.enter(id, area.spawn));
    let bellkeeper = world.npc(24).unwrap().1.at;
    let main_route = walk(area, &mut sim, id, area.spawn, bellkeeper);
    walk(area, &mut sim, id, bellkeeper, area.spawn);
    for (npc_id, level) in (31..=36).zip([20, 26, 32, 38, 44, 50]) {
        let (region, npc) = world.npc(npc_id).unwrap();
        assert_eq!(region, zone);
        assert_eq!(npc.role, NpcRole::Enemy);
        assert_eq!(npc.disposition, Disposition::Neutral);
        assert!(!area.patrols(npc_id));
        assert_eq!(world.tier(npc_id), 2);
        assert_eq!(world.loot(npc_id).unwrap().level, Some(level));
        assert!(main_route.iter().all(|&at| !near(at, npc.at)));
        walk(area, &mut sim, id, area.spawn, npc.at);
        walk(area, &mut sim, id, npc.at, area.spawn);
    }
    assert_eq!(world.loot(35).unwrap().gear, Some(Item::SunSeal));
    assert_eq!(world.loot(36).unwrap().gear, Some(Item::Eclipse));
}

#[test]
fn detours_reach_both_banks_and_all_edges_of_the_map() {
    let world = World::builtin().unwrap();
    let map = world.zone(Zone::Town);
    let id = Uuid::now_v7();
    let mut sim = Simulation::new(&world, Zone::Town);
    let mut at = map.spawn;
    assert!(sim.enter(id, at));
    for (x, z) in [
        (240, 240),
        (-240, -240),
        (-240, 240),
        (240, -240),
        (-182, 100),
        (240, -180),
        (22, 7),
        (-22, 7),
    ] {
        let to = Point { x, z };
        walk(map, &mut sim, id, at, to);
        at = to;
    }
}

#[test]
fn narrow_paths_between_the_ruins_have_solid_edges_and_walkable_gaps() {
    let world = World::builtin().unwrap();
    let map = world.zone(Zone::Forest);
    let id = Uuid::now_v7();
    let mut sim = Simulation::new(&world, Zone::Forest);
    assert!(sim.enter(id, map.spawn));
    let mut at = map.spawn;
    for sign in [-1, 1] {
        for z in [-182, -157, -131, -106] {
            let x = sign * 51;
            let left = Point { x: x - 14, z };
            let right = Point { x: x + 14, z };
            assert!(!map.walkable(Point { x, z }));
            assert!(!map.traversable(left, right));
            walk(map, &mut sim, id, at, left);
            walk(map, &mut sim, id, left, right);
            at = right;
        }
    }
}

#[test]
fn patrols_are_repeatable_bounded_and_actually_return_home() {
    let world = World::builtin().unwrap();
    for zone in Zone::ALL {
        let spec = world.zone(zone);
        let mut a = Simulation::new(&world, zone);
        let mut b = Simulation::new(&world, zone);
        let mut last = std::collections::BTreeMap::new();
        let mut returned = std::collections::BTreeSet::new();
        for _ in 0..500 {
            let tick = a.tick();
            assert_eq!(tick, b.tick());
            for step in tick.npcs {
                let home = world.npc(step.id).unwrap().1.at;
                let from = last.insert(step.id, step.at).unwrap_or(home);
                assert!(spec.traversable(from, step.at));
                assert!((1..=4).contains(&from.distance_squared(step.at)));
                if home == step.at {
                    returned.insert(step.id);
                }
            }
        }
        let patrols = spec.npcs.iter().filter(|n| spec.patrols(n.id)).count();
        assert!(patrols > 0);
        assert_eq!(last.len(), patrols);
        assert_eq!(last.len(), returned.len());
    }
}

#[test]
fn patrols_leave_space_for_customers_at_both_market_stalls() {
    let world = World::builtin().unwrap();
    let customers = [3, 4].map(|id| {
        let at = world.npc(id).unwrap().1.at;
        Point {
            x: at.x,
            z: at.z + 26,
        }
    });
    let mut sim = Simulation::new(&world, Zone::Town);
    for _ in 0..500 {
        for npc in sim.tick().npcs {
            for at in customers {
                assert!(
                    at.distance_squared(npc.at) >= 100,
                    "patrol {npc:?} crosses {at:?}"
                );
            }
        }
    }
}

#[test]
fn a_click_inside_scenery_approaches_the_near_edge_but_a_far_click_keeps_its_detour() {
    let world = World::builtin().unwrap();
    let zone = world.zone(Zone::Town);
    let aim = |x, z| zone.approach(zone.spawn, Point { x, z });
    assert_eq!(aim(0, 0), Some(Point { x: 0, z: 21 }));
    assert_eq!(aim(0, -21), Some(Point { x: 0, z: -21 }));
    assert_eq!(aim(i16::MIN, i16::MAX), None);
    assert_eq!(aim(241, 0), None);
}

#[test]
fn steering_every_tick_keeps_a_shallow_course_in_both_directions() {
    let world = World::builtin().unwrap();
    for sign in [-1, 1] {
        let id = Uuid::now_v7();
        let mut sim = Simulation::new(&world, Zone::Town);
        let mut at = Point { x: -100, z: 145 };
        assert!(sim.enter(id, at));
        for _ in 0..40 {
            // The pointer stays ten metres ahead and half a metre to the side
            // as the camera moves. One tick of sideways progress rounds to 0.
            let aim = Point {
                x: at.x + 100,
                z: at.z + 5 * sign,
            };
            assert!(sim.move_to(id, aim));
            let next = sim.tick().actors[0].at;
            assert!(next.x > at.x);
            assert!(at.distance_squared(next) <= 25);
            at = next;
        }
        assert!((8..=11).contains(&(sign * (at.z - 145))), "{at:?}");
    }
}

#[test]
fn diagonal_steps_share_rounding_and_keep_up_with_a_cardinal_run() {
    let world = World::builtin().unwrap();
    let zone = world.zone(Zone::Town);
    let mut sim = Simulation::new(&world, Zone::Town);
    let id = Uuid::now_v7();
    let start = Point { x: -60, z: 100 };
    let end = Point { x: 60, z: 220 };
    assert!(sim.enter(id, start));
    let trace = walk(zone, &mut sim, id, start, end);
    // 16.97 metres in 35 ticks, with less than one decimetre of lateral error.
    assert_eq!(trace.len(), 36);
    for at in trace {
        assert!((at.x - start.x).abs_diff(at.z - start.z) <= 1);
    }
}

#[test]
fn one_step_per_tick_even_for_repeated_clicks_duplicates_and_extreme_coordinates() {
    let world = World::builtin().unwrap();
    let map = world.zone(Zone::Town);
    let mut sim = Simulation::new(&world, Zone::Town);
    let id = Uuid::now_v7();
    assert!(!sim.enter(Uuid::nil(), map.spawn));
    let invalid = [
        Point {
            x: i16::MIN,
            z: i16::MAX,
        },
        Point { x: 241, z: 0 },
        Point { x: 0, z: 0 },
        Point { x: 24, z: -112 },
    ];
    for to in invalid {
        assert!(!map.traversable(map.spawn, to));
        assert!(!sim.enter(id, to));
    }
    assert!(sim.enter(id, map.spawn));
    for _ in 0..1000 {
        assert!(sim.move_to(id, map.exit));
    }
    let to = Point { x: 0, z: 100 };
    assert!(sim.move_to(id, to));
    for at in invalid {
        assert!(!sim.move_to(id, at));
    }
    for z in [45, 50] {
        assert!(sim.enter(id, to));
        assert_eq!(sim.tick().actors[0].at, Point { x: 0, z });
    }
    sim.leave(id);
    assert!(sim.tick().actors.is_empty());
}

#[test]
fn roster_has_a_hard_bound_and_updates_are_sorted_by_id() {
    let world = World::builtin().unwrap();
    let map = world.zone(Zone::Forest);
    let mut sim = Simulation::new(&world, Zone::Forest);
    let mut ids: Vec<_> = (0..ZONE_LIMIT).map(|_| Uuid::now_v7()).collect();
    for &id in ids.iter().rev() {
        assert!(sim.enter(id, map.spawn));
        assert!(sim.move_to(id, Point { x: 0, z: 100 }));
    }
    assert!(!sim.enter(Uuid::now_v7(), map.spawn));
    ids.sort_unstable();
    let tick = sim.tick();
    assert_eq!(
        tick.actors.iter().map(|pos| pos.id).collect::<Vec<_>>(),
        ids
    );
    sim.leave(ids[0]);
    assert!(sim.enter(Uuid::now_v7(), map.spawn));
}
