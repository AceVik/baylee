//! Direct movement and navigation share collision and displacement limits.

use baylee_world_engine::{Simulation, WALK_STEP, World, walk_step_bound};
use baylee_world_protocol::{Point, Zone};
use uuid::Uuid;

const SOUTH: Point = Point { x: 0, z: 100 };

#[test]
fn a_fractional_speed_bonus_applies_to_steering_and_route_steps() {
    let world = World::builtin().unwrap();
    let mut sim = Simulation::new(&world, Zone::Town);
    let at = world.zone(Zone::Town).spawn;
    let id = Uuid::now_v7();
    assert!(sim.enter_at_speed(id, at, 10));
    for z in [45, 51, 56, 62] {
        assert!(sim.steer(id, SOUTH));
        assert_eq!(sim.tick().actors[0].at, Point { x: 0, z });
    }

    assert!(sim.move_to(id, Point { x: 0, z: 100 }));
    for z in [67, 73] {
        assert_eq!(sim.tick().actors[0].at, Point { x: 0, z });
    }
    assert!(sim.set_walk_speed(id, 20));
    assert_eq!(sim.tick().actors[0].at, Point { x: 0, z: 79 });
    assert!(!sim.set_walk_speed(id, 21));
    assert_eq!(sim.tick().actors[0].at, Point { x: 0, z: 85 });
    assert!(sim.set_walk_speed(id, 0));
    assert_eq!(sim.tick().actors[0].at, Point { x: 0, z: 90 });
    assert_eq!(walk_step_bound(0), 5);
    assert_eq!(walk_step_bound(10), 6);
    assert_eq!(walk_step_bound(20), 6);
}

#[test]
fn the_latest_command_owns_movement_and_key_up_never_rewinds() {
    let world = World::builtin().unwrap();
    let mut sim = Simulation::new(&world, Zone::Town);
    let at = world.zone(Zone::Town).spawn;
    let id = Uuid::now_v7();
    assert!(!sim.steer(id, SOUTH));
    assert!(sim.enter(id, at));
    assert!(sim.move_to(id, world.zone(Zone::Town).exit));
    for _ in 0..100 {
        assert!(sim.steer(id, SOUTH));
    }
    assert_eq!(sim.tick().actors[0].at, Point { x: 0, z: 45 });
    assert!(sim.steer(id, Point::default()));
    assert!(sim.tick().actors.is_empty());
    assert!(sim.steer(id, SOUTH));
    assert!(sim.move_to(id, at));
    assert_eq!(sim.tick().actors[0].at, at);
    assert!(sim.tick().actors.is_empty());
}

#[test]
fn steering_expires_without_a_renewal_and_invalid_headings_cannot_extend_it() {
    let world = World::builtin().unwrap();
    let mut sim = Simulation::new(&world, Zone::Town);
    let id = Uuid::now_v7();
    assert!(sim.enter(id, world.zone(Zone::Town).spawn));
    assert!(sim.steer(id, SOUTH));
    for z in [45, 50, 55] {
        assert!(!sim.steer(
            id,
            Point {
                x: i16::MIN,
                z: i16::MAX
            }
        ));
        assert_eq!(sim.tick().actors[0].at, Point { x: 0, z });
    }
    assert!(sim.tick().actors.is_empty());
    assert!(sim.steer(id, SOUTH));
    assert_eq!(sim.tick().actors[0].at, Point { x: 0, z: 60 });
    sim.leave(id);
    assert!(sim.tick().actors.is_empty());
}

#[test]
fn diagonal_steering_slides_along_a_wall_and_stops_head_on() {
    let world = World::builtin().unwrap();
    let area = world.zone(Zone::Town);
    let mut sim = Simulation::new(&world, Zone::Town);
    let id = Uuid::now_v7();
    let mut at = Point { x: -56, z: -30 };
    assert!(sim.enter(id, at));
    for _ in 0..6 {
        assert!(sim.steer(id, Point { x: -80, z: -60 }));
        let next = sim.tick().actors[0].at;
        assert_eq!(
            next,
            Point {
                x: at.x,
                z: at.z - 3
            }
        );
        assert!(area.traversable(at, next));
        at = next;
    }
    assert!(sim.steer(id, Point { x: -100, z: 0 }));
    assert!(sim.tick().actors.is_empty());
}

#[test]
fn long_diagonals_do_not_gain_speed_or_cross_the_world_boundary() {
    let world = World::builtin().unwrap();
    let area = world.zone(Zone::Town);
    let id = Uuid::now_v7();
    let mut sim = Simulation::new(&world, Zone::Town);
    let mut at = Point { x: 120, z: 120 };
    assert!(sim.enter(id, at));
    for _ in 0..50 {
        assert!(sim.steer(id, Point { x: 71, z: 71 }));
        let frame = sim.tick();
        if let Some(position) = frame.actors.first() {
            assert!(area.traversable(at, position.at));
            assert!(at.distance_squared(position.at) <= i64::from(WALK_STEP).pow(2));
            assert!(position.at.x.abs_diff(position.at.z) <= 1);
            at = position.at;
        }
    }
    assert_eq!(at, Point { x: 240, z: 240 });
}
