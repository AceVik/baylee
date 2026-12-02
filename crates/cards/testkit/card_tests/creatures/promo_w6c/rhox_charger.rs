//! `cards/sets/2008/src/ala/rhox_charger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rhox_charger() -> CardIndex {
    card_index("e1b7db10-58a1-46fc-ac6c-287393ed96c2")
}

#[test]
fn rhox_charger_tramples_and_exalts_to_four_four_when_attacking_alone() {
    let mut e = lk::game(SEED, &[rhox_charger()], &[grizzly_bears()], &[], &[]);
    let charger = lk::obj(&e, lk::P0, rhox_charger());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, charger).contains(KeywordSet::TRAMPLE));

    let _ = lk::attack(&mut e, &[charger]);
    assert_eq!(pt(&e, charger), (4, 4));
    lk::block(&mut e, &[(bear, charger)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P0, rhox_charger()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 18, "2 trample damage over 2/2 Bear");
}
