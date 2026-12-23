//! Serra Avatar (USG #45), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Serra Avatar's power and toughness are each equal to your life total",
/// in the hand as well. "When Serra Avatar is put into a graveyard from
/// anywhere, shuffle it into its owner's library."
#[test]
fn serra_avatar_is_as_large_as_your_life_and_goes_back_to_the_library() {
    let mut e = lk::game_now(
        SEED,
        &[index::SERRA_AVATAR],
        &[],
        &[index::SERRA_AVATAR, index::LIGHTNING_BOLT],
        &[],
    );
    let avatar = lk::obj(&e, lk::P0, index::SERRA_AVATAR);
    let held = in_hand(&e, lk::P0, index::SERRA_AVATAR).unwrap();
    assert_eq!(pt(&e, avatar), (20, 20));
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P0]);
    assert_eq!(pt(&e, avatar), (17, 17));
    assert_eq!(pt(&e, held), (17, 17), "in every zone (CR 604.3)");

    let library = library_size(&e, lk::P0);
    kill(&mut e, avatar);
    assert_eq!(lk::zone_of(&e, avatar), Zone::Library);
    assert_eq!(library_size(&e, lk::P0), library + 1);
}

/// Below rules revision 6 the card was a stub: it stays in the graveyard.
#[test]
fn serra_avatar_stayed_in_the_graveyard_below_revision_6() {
    let mut e = lk::game_at(5, SEED, &[gray_ogre()], &[], &[index::SERRA_AVATAR], &[]);
    let avatar = hand_to_graveyard(&mut e, lk::P0, index::SERRA_AVATAR);
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    kill(&mut e, ogre);
    assert_eq!(lk::zone_of(&e, avatar), Zone::Graveyard);
}
