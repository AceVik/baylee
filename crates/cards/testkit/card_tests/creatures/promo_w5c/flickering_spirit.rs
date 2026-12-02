//! `cards/sets/2006/src/tsp/flickering_spirit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn flickering_spirit() -> CardIndex {
    card_index("ee679e57-4f0b-4ad4-9bfd-f331f4a5fba5")
}

#[test]
fn flickering_spirit_flies_and_blinks_itself_as_a_fresh_permanent() {
    let mut e = lk::game(SEED, &[flickering_spirit()], &[], &[index::SHOCK], &[]);
    let spirit = lk::obj(&e, lk::P0, flickering_spirit());
    assert!(keywords(&e, spirit).contains(KeywordSet::FLYING));
    let before = identity(&e, spirit);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1), (ManaColor::White, 4)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[spirit], &[]);
    assert_eq!(lk::damage_on(&e, spirit), 2);

    activate(&mut e, lk::P0, flickering_spirit(), 0);
    lk::settle(&mut e);

    let returned = lk::obj(&e, lk::P0, flickering_spirit());
    assert_ne!(identity(&e, returned), before, "blinked into new object");
    assert_eq!(lk::damage_on(&e, returned), 0);
    assert_eq!(pt(&e, returned), (2, 2));
}
