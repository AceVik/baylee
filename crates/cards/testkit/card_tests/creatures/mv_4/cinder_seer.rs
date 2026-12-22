//! `cards/creatures/mv_4/cinder_seer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::seer_kit::{self, Target};

fn cinder_seer() -> CardIndex {
    card_index("64b63797-9db0-41fa-b2eb-fbf51de0e337")
}

/// "{2}{R}, {T}: Reveal any number of red cards in your hand. This creature
/// deals X damage to any target, where X is the number of cards revealed this
/// way." Two of three red cards are two damage, to a player or a creature,
/// and none is none. Below revision 6 there was no ability.
#[test]
fn cinder_seer_deals_damage_for_each_red_card_revealed() {
    let press = |target| {
        seer_kit::press(
            cinder_seer(),
            ManaColor::Red,
            lightning_bolt(),
            baylee_core::generated::index::LLANOWAR_ELVES,
            Some(target),
        )
    };
    let (mut e, red) = press(Target::Opponent);
    seer_kit::reveal(&mut e, lk::P0, &red, &red[..2]);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (20, 18));

    let (mut e, red) = press(Target::Giant);
    let giant = lk::obj(&e, lk::P1, baylee_core::generated::index::HILL_GIANT);
    seer_kit::reveal(&mut e, lk::P0, &red, &red);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard, "three damage");

    let (mut e, red) = press(Target::Opponent);
    seer_kit::reveal(&mut e, lk::P0, &red, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 20, "none revealed, none dealt");

    assert!(lk::offers_no_ability_at(5, cinder_seer()));
}
