//! Bronze Cudgels, played: one, then two, then three more power in one turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("82ebd4fa-9db1-4723-8305-8b8a9ce958e2")
}

#[test]
fn each_activation_is_worth_one_more_than_the_last() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 8)]);
    // Attached to nothing it does nothing, and it counts.
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(pt(&e, ogre), (2, 2));
    kit::use_ability(&mut e, P0, card(), 1, &[ogre], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(pt(&e, ogre), (4, 2), "the second time");
    kit::use_ability(&mut e, P0, card(), 1, &[bears], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(
        pt(&e, bears),
        (5, 2),
        "the third time, on whoever is equipped now"
    );
    assert_eq!(pt(&e, ogre), (4, 2), "X does not grow afterwards");
}

#[test]
fn a_new_turn_starts_at_one_and_the_bonus_ends() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[], &[], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    kit::use_ability(&mut e, P0, card(), 1, &[ogre], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(pt(&e, ogre), (5, 2));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, ogre), (2, 2));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(pt(&e, ogre), (3, 2));
}
