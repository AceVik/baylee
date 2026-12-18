use super::*;
use baylee_world_engine::World;

fn traveller(x: i16, z: i16) -> Traveller {
    Traveller {
        session: Uuid::now_v7(),
        actor: Uuid::now_v7(),
        at: Point { x, z },
        aggro_percent: 0,
    }
}

#[test]
fn reduced_aggro_applies_to_acquisition_and_pursuit() {
    let world = World::builtin().unwrap();
    let area = world.zone(Zone::Forest);
    let mut behaviour = Behaviour::default();
    let origin = Point { x: -55, z: 33 };
    let mut visitor = traveller(-24, 33);
    visitor.aggro_percent = MAX_AGGRO_PERCENT;
    assert!(area.traversable(origin, visitor.at));
    assert!(behaviour.target(19, origin, area, &[visitor]).is_none());
    visitor.at.x -= 1;
    assert!(behaviour.target(19, origin, area, &[visitor]).is_some());

    visitor.at.x = -23;
    let enemy = Point { x: 34, z: 33 };
    assert!(area.traversable(enemy, visitor.at));
    assert!(behaviour.target(19, enemy, area, &[visitor]).is_none());
}

#[test]
fn target_sticks_to_the_first_visitor_without_leaving_the_patrol_behind() {
    let world = World::builtin().unwrap();
    let forest = world.zone(Zone::Forest);
    let mut behaviour = Behaviour::default();
    let mut first = traveller(-34, 33);
    let mut second = traveller(-20, 33);
    let origin = Point { x: -55, z: 33 };
    let nearest = behaviour
        .target(19, origin, forest, &[second, first])
        .unwrap();
    assert_eq!(nearest.session, first.session);
    first.at.x = -3;
    second.at.x = -39;
    let same = behaviour
        .target(19, origin, forest, &[second, first])
        .unwrap();
    assert_eq!(same.session, first.session);
    first.at.x = 47;
    let far = Point { x: 27, z: 33 };
    assert!(behaviour.target(19, far, forest, &[first]).is_none());
    assert!(behaviour.target(19, far, forest, &[first]).is_none());
    assert!(behaviour.target(19, origin, forest, &[second]).is_some());
}

#[test]
fn enemies_cannot_see_through_scenery() {
    let world = World::builtin().unwrap();
    let area = world.zone(Zone::Town);
    let mut behaviour = Behaviour::default();
    let at = Point { x: -18, z: 12 };
    let visitor = traveller(18, 12);
    assert!(area.walkable(at) && area.walkable(visitor.at));
    assert!(at.distance_squared(visitor.at) < SIGHT.pow(2));
    assert!(!area.traversable(at, visitor.at));
    assert!(behaviour.target(19, at, area, &[visitor]).is_none());
}

#[test]
fn closing_one_conversation_preserves_other_visitors_and_newer_conversations() {
    use crate::{
        player::memory::Meeting,
        progression,
        story::{Planner, Writer},
    };
    let world = World::builtin().unwrap();
    let hero = progression::create(
        baylee_world_protocol::Appearance::default(),
        0,
        world.zone(Zone::Town).spawn,
    )
    .unwrap();
    let mut writer = Writer::default();
    let mut stories = Planner::new(&mut writer);
    let now = Instant::now();
    let a = Uuid::now_v7();
    let b = Uuid::now_v7();
    stories.greet(&world, &hero, a, 6, Meeting::First, now);
    stories.greet(&world, &hero, b, 6, Meeting::First, now);
    stories.greet(&world, &hero, a, 1, Meeting::First, now);
    stories.end_dialogue(a, 6);
    assert_eq!(stories.speaker(a), Some(1));
    stories.forget_session(a);
    assert_eq!(stories.speaker(b), Some(6));
    stories.end_dialogue(b, 6);
    assert_eq!(stories.speaker(b), None);
}
