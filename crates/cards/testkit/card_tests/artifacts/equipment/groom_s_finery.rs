//! Groom's Finery, played: a Bride's Gown an opponent wears does not count.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b7d2feda-1a0e-4b62-be6d-a8dec7d8ea31")
}

/// "It gets an additional +0/+2 and has deathtouch as long as an Equipment named Bride's Gown is
/// attached to a creature you control."
#[test]
fn a_gown_on_the_other_side_does_not_count() {
    let gown = card_index("63e6c80a-a7c7-4c98-b760-271c36425dd1");
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[gown, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    kit::use_ability(&mut e, P0, card(), 3, &[ogre], &[]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 2)]);
    kit::use_ability(&mut e, P1, gown, 3, &[bears], &[]);
    assert_eq!(pt(&e, ogre), (4, 2));
    assert_eq!(pt(&e, bears), (4, 2));
    assert!(!keywords(&e, ogre).contains(KeywordSet::DEATHTOUCH));
    assert!(!keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE));
}
