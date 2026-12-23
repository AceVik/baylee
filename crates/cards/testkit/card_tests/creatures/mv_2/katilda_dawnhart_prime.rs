//! Katilda, Dawnhart Prime, played: Humans tap for their own colors and the team grows.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6c728edd-ab67-44ce-b19d-aa98dfce68bb")
}

#[test]
fn a_human_taps_for_its_own_color_only() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::ELITE_VANGUARD, gray_ogre()],
        &[],
        &[],
        &[],
    );
    let vanguard = kit::obj(&e, P0, index::ELITE_VANGUARD);
    let ogre = kit::obj(&e, P0, gray_ogre());
    e.apply(P0, PlayerAction::ActivateManaAbility { source: vanguard })
        .unwrap();
    assert!(kit::tapped(&e, vanguard));
    assert_eq!(
        kit::pool_of(&e, P0, ManaColor::White),
        1,
        "a white creature makes white"
    );
    assert_eq!(kit::pool_total(&e, P0), 1);
    assert!(
        e.apply(P0, PlayerAction::ActivateManaAbility { source: ogre })
            .is_err(),
        "an Ogre is no Human"
    );
}

#[test]
fn each_creature_you_control_gets_a_counter() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[gray_ogre()], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5), (ManaColor::White, 1)]);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(pt(&e, kit::obj(&e, P0, card())), (2, 2));
    assert_eq!(pt(&e, kit::obj(&e, P0, gray_ogre())), (3, 3));
    assert_eq!(pt(&e, kit::obj(&e, P1, gray_ogre())), (2, 2));
}
