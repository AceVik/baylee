//! `cards/creatures/mv_4/jasmine_seer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::seer_kit;
use baylee_core::generated::index;

fn jasmine_seer() -> CardIndex {
    card_index("d934a7f0-eb46-4a2c-b0fd-e3071e23da4a")
}

/// "{2}{W}, {T}: Reveal any number of white cards in your hand. You gain 2
/// life for each card revealed this way." Below revision 6 there was no
/// ability.
#[test]
fn jasmine_seer_gains_two_life_for_each_white_card_revealed() {
    for (shown, life) in [(3, 26), (1, 22), (0, 20)] {
        let (mut e, white) = seer_kit::press(
            jasmine_seer(),
            ManaColor::White,
            index::SAVANNAH_LIONS,
            lightning_bolt(),
            None,
        );
        seer_kit::reveal(&mut e, lk::P0, &white, &white[..shown]);
        lk::settle(&mut e);
        assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (life, 20));
    }
    assert!(lk::offers_no_ability_at(5, jasmine_seer()));
}
