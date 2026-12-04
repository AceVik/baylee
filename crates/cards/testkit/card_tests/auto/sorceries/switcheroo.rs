//! Switcheroo: target selection and exchange (CR 115.3, 608.2b, 701.12).

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn switcheroo() -> CardIndex {
    card_index("68227969-39cf-42cf-b3b8-cf8a04647d7e")
}

#[test]
fn switcheroo_exchanges_distinct_creatures_in_either_target_order() {
    for own_first in [true, false] {
        let mut engine = lk::game(
            SEED,
            &[index::GRIZZLY_BEARS, plains()],
            &[index::GRAY_OGRE],
            &[switcheroo()],
            &[],
        );
        let bears = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&engine, lk::P1, index::GRAY_OGRE);
        let land = lk::obj(&engine, lk::P0, plains());
        lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 5)]);
        cast_with_floating(&mut engine, lk::P0, switcheroo());
        let (first, second) = if own_first {
            (bears, ogre)
        } else {
            (ogre, bears)
        };
        let choices = aim_at(&mut engine, lk::P0, first);
        assert!(choices.contains(&bears) && choices.contains(&ogre));
        assert!(!choices.contains(&land));
        let choices = aim_at(&mut engine, lk::P0, second);
        assert!(choices.contains(&second));
        assert!(!choices.contains(&first), "the two targets must differ");
        lk::settle(&mut engine);

        assert_eq!(engine.state().object(bears).unwrap().controller, lk::P1);
        assert_eq!(engine.state().object(ogre).unwrap().controller, lk::P0);
        assert_eq!(engine.state().object(bears).unwrap().owner, lk::P0);
        assert_eq!(engine.state().object(ogre).unwrap().owner, lk::P1);
        reach_their_main_phase(&mut engine, lk::P1);
        assert_eq!(engine.state().object(bears).unwrap().controller, lk::P1);
        assert_eq!(engine.state().object(ogre).unwrap().controller, lk::P0);
    }
}

#[test]
fn switcheroo_allows_two_creatures_with_the_same_controller() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::GRAY_OGRE],
        &[],
        &[switcheroo()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
    let ogre = lk::obj(&engine, lk::P0, index::GRAY_OGRE);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut engine, lk::P0, switcheroo());
    aim_at(&mut engine, lk::P0, bears);
    let choices = aim_at(&mut engine, lk::P0, ogre);
    assert!(choices.contains(&ogre));
    assert!(!choices.contains(&bears));
    lk::settle(&mut engine);
    assert_eq!(engine.state().object(bears).unwrap().controller, lk::P0);
    assert_eq!(engine.state().object(ogre).unwrap().controller, lk::P0);
}

#[test]
fn switcheroo_does_not_exchange_if_either_target_leaves() {
    for first_leaves in [true, false] {
        let mut engine = lk::game(
            SEED,
            &[index::GRIZZLY_BEARS],
            &[index::GRAY_OGRE],
            &[switcheroo(), index::LIGHTNING_BOLT],
            &[],
        );
        let bears = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&engine, lk::P1, index::GRAY_OGRE);
        lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 5)]);
        cast_with_floating(&mut engine, lk::P0, switcheroo());
        aim_at(&mut engine, lk::P0, bears);
        aim_at(&mut engine, lk::P0, ogre);
        let (victim, survivor, controller) = if first_leaves {
            (bears, ogre, lk::P1)
        } else {
            (ogre, bears, lk::P0)
        };
        lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut engine, lk::P0, index::LIGHTNING_BOLT);
        aim_at(&mut engine, lk::P0, victim);
        pass_until(&mut engine, stack_is_empty);

        assert!(
            !engine
                .state()
                .object(victim)
                .is_some_and(|object| object.zone == Zone::Battlefield)
        );
        assert_eq!(
            engine.state().object(survivor).unwrap().controller,
            controller
        );
    }
}
