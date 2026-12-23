//! Vial Smasher the Fierce, played: the first spell of each turn is thrown at an opponent or at a planeswalker there.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1b355139-4891-436c-9079-0ce17ecc2d65")
}

#[test]
fn the_first_spell_of_a_turn_hits_for_its_mana_value() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[craw_wurm(), gray_ogre()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6), (ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, craw_wurm(), &[], &[]);
    assert_eq!(kit::life(&e, P1), 14);
    kit::cast_at(&mut e, P0, gray_ogre(), &[], &[]);
    assert_eq!(kit::life(&e, P1), 14, "the second spell");
}

#[test]
fn a_planeswalker_may_take_it() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre()], &[index::JACE_BELEREN]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P1, index::JACE_BELEREN, &[], &[]);
    assert_eq!(kit::life(&e, P1), 20, "not your spell");
    let jace = kit::obj(&e, P1, index::JACE_BELEREN);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, gray_ogre());
    kit::resolve_with(&mut e, &[jace]);
    assert_eq!(kit::life(&e, P1), 20);
    assert_eq!(
        kit::zone_of(&e, jace),
        Zone::Graveyard,
        "three damage, three loyalty"
    );
}
