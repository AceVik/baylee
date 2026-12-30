use super::*;
use baylee_dice::Solid;

fn body() -> Body {
    Body::new(Solid::new(Shape::D8), Look::Ivory.paint().rounding())
}

#[test]
fn each_finish_gets_each_mark_once_per_cycle() {
    for side in 0..2 {
        let mut counts = [0; 8];
        for variant in 0..8 {
            counts[demo(variant)[side] as usize] += 1;
        }
        assert_eq!(counts, [1; 8]);
    }
}

#[test]
fn both_dice_can_be_heard_as_separate_impacts() {
    let body = body();
    for variant in 0..512 {
        let [left, right] = [0, 1].map(|side| way(&body, side, demo(variant)[side], variant));
        assert_eq!((left.contacts().len(), right.contacts().len()), (5, 5));
        for hit in left.contacts() {
            assert!(
                right
                    .contacts()
                    .iter()
                    .all(|other| (hit.at - other.at).abs() > 0.04)
            );
        }
    }
}

/// A system that asks for one thing twice is found when it is first run,
/// which for these is in a client nobody has started yet.
#[test]
fn no_system_asks_for_the_same_thing_twice() {
    let mut world = World::new();
    IntoSystem::into_system(prepare).initialize(&mut world);
    IntoSystem::into_system(open).initialize(&mut world);
    IntoSystem::into_system(advance).initialize(&mut world);
    IntoSystem::into_system(ribbon::sync).initialize(&mut world);
    IntoSystem::into_system(sync_scene).initialize(&mut world);
    IntoSystem::into_system(flight::settle).initialize(&mut world);
}
