//! `cards/sets/2008/src/ala/vein_drinker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn vein_drinker() -> CardIndex {
    card_index("705d89f6-13a8-4f40-a01a-3d5d0ce4f34e")
}

#[test]
fn vein_drinker_fights_and_grows_when_damaged_creature_dies() {
    let mut e = lk::game(SEED, &[vein_drinker()], &[grizzly_bears()], &[], &[]);
    let drinker = lk::obj(&e, lk::P0, vein_drinker());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, drinker).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, drinker), (4, 4));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::use_ability(&mut e, lk::P0, vein_drinker(), 1, &[bear], &[]);

    assert!(lk::tapped(&e, drinker));
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::damage_on(&e, drinker), 2);
    assert_eq!(counters_on(&e, drinker, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, drinker), (5, 5));
}
