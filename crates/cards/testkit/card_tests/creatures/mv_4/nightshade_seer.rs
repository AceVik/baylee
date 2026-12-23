//! `cards/creatures/mv_4/nightshade_seer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::seer_kit::{self, Target};
use baylee_core::generated::index;

fn nightshade_seer() -> CardIndex {
    card_index("9bcf66d0-8a4d-4c57-b4de-4cc35399465e")
}

/// "{2}{B}, {T}: Reveal any number of black cards in your hand. Target
/// creature gets -X/-X until end of turn, where X is the number of cards
/// revealed this way." Two shrink a 3/3 for the turn, three kill it. Below
/// revision 6 there was no ability.
#[test]
fn nightshade_seer_shrinks_a_creature_for_each_black_card_revealed() {
    let press = || {
        let (e, black) = seer_kit::press(
            nightshade_seer(),
            ManaColor::Black,
            index::SCATHE_ZOMBIES,
            lightning_bolt(),
            Some(Target::Giant),
        );
        let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
        (e, black, giant)
    };
    let (mut e, black, giant) = press();
    seer_kit::reveal(&mut e, lk::P0, &black, &black[..2]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, giant), (1, 1));
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, giant), (3, 3), "until end of turn");

    let (mut e, black, giant) = press();
    seer_kit::reveal(&mut e, lk::P0, &black, &black);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);

    assert!(lk::offers_no_ability_at(5, nightshade_seer()));
}
