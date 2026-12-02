//! `cards/sets/2008/src/ala/viscera_dragger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn viscera_dragger() -> CardIndex {
    card_index("77630700-3828-4063-95a7-f6283f0f9da5")
}

#[test]
fn viscera_dragger_cycles_into_graveyard_and_unearths_for_two() {
    let mut e = lk::game(SEED, &[], &[], &[viscera_dragger()], &[]);
    let dragger = in_hand(&e, lk::P0, viscera_dragger()).unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    activate(&mut e, lk::P0, viscera_dragger(), 0);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, viscera_dragger()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 1);

    activate(&mut e, lk::P0, viscera_dragger(), 1);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, dragger), Zone::Battlefield);
    assert!(keywords(&e, dragger).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[dragger]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, dragger), Zone::Exile);
}
