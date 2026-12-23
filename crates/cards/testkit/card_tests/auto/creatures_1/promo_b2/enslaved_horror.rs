//! Enslaved Horror (MMQ #134), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "When this creature enters, each other player may return a creature card
/// from their graveyard to the battlefield": theirs, and not its
/// controller's.
#[test]
fn enslaved_horror_returns_a_creature_of_the_other_player() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::ENSLAVED_HORROR, gray_ogre()],
        &[index::GRIZZLY_BEARS, sol_ring()],
    );
    let mine = lk::into_graveyard(&mut e, lk::P0, gray_ogre());
    let bears = lk::into_graveyard(&mut e, lk::P1, index::GRIZZLY_BEARS);
    lk::into_graveyard(&mut e, lk::P1, sol_ring());
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, index::ENSLAVED_HORROR);
    assert_eq!(lk::card_choice(&mut e), (lk::P1, vec![bears]));
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(
        on_battlefield(&e, lk::P1, index::GRIZZLY_BEARS),
        Some(bears)
    );
    assert_eq!(lk::zone_of(&e, mine), Zone::Graveyard);
}
