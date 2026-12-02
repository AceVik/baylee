//! `cards/sets/2006/src/tsp/barbed_shocker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn barbed_shocker() -> CardIndex {
    card_index("ae5cf0da-bea8-4ba7-9fb3-0fcb076257ae")
}

#[test]
fn barbed_shocker_tramples_with_haste_and_wheels_damaged_player() {
    let mut e = lk::game(
        SEED,
        &[],
        &[llanowar_elves()],
        &[barbed_shocker()],
        &[plains(), island(), mountain()],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, barbed_shocker());
    lk::settle(&mut e);

    let shocker = lk::obj(&e, lk::P0, barbed_shocker());
    let elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert!(keywords(&e, shocker).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, shocker).contains(KeywordSet::HASTE));
    let p1_lib_before = e.state().zones.list(ZoneLocation::Library(lk::P1)).len();

    let _ = lk::attack(&mut e, &[shocker]);
    lk::block(&mut e, &[(elf, shocker)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19, "1 trample damage over 1/1 Elf");
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        3,
        "all 3 cards in P1's hand were discarded"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P1)).len(),
        3,
        "P1 drew 3 cards"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P1)).len(),
        p1_lib_before - 3
    );
}
