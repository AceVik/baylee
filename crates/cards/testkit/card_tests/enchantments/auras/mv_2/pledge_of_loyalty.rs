//! Pledge of Loyalty: protection from the colors among the permanents of its
//! controller, which are counted as they are now.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e88b3066-eb10-4ade-8207-af4de40facec")
}

#[test]
fn the_colors_follow_your_permanents() {
    let own = [index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let hand = [card(), index::SHOCK, index::TITANIC_GROWTH, index::TERROR];
    let theirs = [index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &own, &theirs, &hand, &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P0, index::GRAY_OGRE);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    assert!(
        on_battlefield(&e, P0, card()).is_some(),
        "it does not remove itself"
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[ogre], &[]);
    // White (the Pledge) and green (the Bears) are left; red went with the Ogre.
    let offer = kit::attack(&mut e, &[bears]);
    assert!(kit::may_block(&offer, giant, bears));
}

#[test]
fn a_color_you_have_cannot_block_it() {
    let own = [index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[card()], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(!kit::may_block(&offer, giant, bears), "the Ogre is red");
}
