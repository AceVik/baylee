//! Celestial Judgment, played: one creature of each power is chosen, the others die.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d18c40cd-0f38-498b-8882-10381a831751")
}

/// "For each different power among creatures on the battlefield, choose a creature with that power.
/// Destroy each creature not chosen this way."
#[test]
fn one_creature_of_each_power_stays() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), serra_angel()],
        &[ornithopter(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[card()],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P0, serra_angel());
    let thopter = kit::obj(&e, P1, ornithopter());
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::White, 6)]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[angel, thopter, bears, giant]);
    for kept in [angel, thopter, bears, giant] {
        assert_eq!(kit::zone_of(&e, kept), Zone::Battlefield);
    }
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Graveyard,
        "its power was given to the Bears"
    );
}
