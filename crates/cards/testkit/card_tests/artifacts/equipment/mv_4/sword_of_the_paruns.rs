//! Sword of the Paruns: tapped creatures hit harder while its bearer is
//! tapped, untapped ones stand firmer while it is not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cc33444e-da8c-4af5-b3ed-552e91b0e656")
}

/// "As long as equipped creature is tapped, tapped creatures you control get
/// +2/+0. As long as equipped creature is untapped, untapped creatures you
/// control get +0/+2. {3}: You may tap or untap equipped creature."
#[test]
fn the_bearer_decides_which_creatures_profit() {
    let (bears, ogre, giant) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card(), bears, ogre], &[giant], &[], &[]);
    let (bearer, other) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    let theirs = kit::obj(&e, P1, giant);
    assert_eq!(pt(&e, other), (2, 2), "nothing is equipped");
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::use_ability(&mut e, P0, card(), 3, &[bearer], &[]);
    assert_eq!(
        (pt(&e, bearer), pt(&e, other), pt(&e, theirs)),
        ((2, 4), (2, 4), (3, 3))
    );

    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    activate(&mut e, P0, card(), 2);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, bearer));
    assert_eq!(
        (pt(&e, bearer), pt(&e, other)),
        ((4, 2), (2, 2)),
        "the other is untapped"
    );

    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    activate(&mut e, P0, card(), 2);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, bearer), "and untapped again");
}
