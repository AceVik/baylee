//! `cards/creatures/mv_4/ivy_seer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::seer_kit::{self, Target};
use baylee_core::generated::index;

fn ivy_seer() -> CardIndex {
    card_index("f61591d5-0f2a-48cd-a091-863d2e93e019")
}

/// "{2}{G}, {T}: Reveal any number of green cards in your hand. Target
/// creature gets +X/+X until end of turn, where X is the number of cards
/// revealed this way." Below revision 6 there was no ability.
#[test]
fn ivy_seer_grows_a_creature_for_each_green_card_revealed() {
    for shown in [2, 0] {
        let (mut e, green) = seer_kit::press(
            ivy_seer(),
            ManaColor::Green,
            index::LLANOWAR_ELVES,
            lightning_bolt(),
            Some(Target::Giant),
        );
        let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
        seer_kit::reveal(&mut e, lk::P0, &green, &green[..shown]);
        lk::settle(&mut e);
        let grown = 3 + i16::try_from(shown).unwrap();
        assert_eq!(pt(&e, giant), (grown, grown));
        reach_their_main_phase(&mut e, lk::P1);
        assert_eq!(pt(&e, giant), (3, 3), "until end of turn");
    }
    assert!(lk::offers_no_ability_at(5, ivy_seer()));
}
