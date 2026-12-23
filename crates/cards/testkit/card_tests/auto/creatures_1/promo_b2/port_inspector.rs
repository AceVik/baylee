//! Port Inspector (MMQ #90), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever this creature becomes blocked, you may look at defending
/// player's hand": its controller sees the blocker's hand.
#[test]
fn port_inspector_sees_the_hand_of_the_player_who_blocks() {
    let mut e = lk::game_now(
        SEED,
        &[index::PORT_INSPECTOR],
        &[gray_ogre()],
        &[sol_ring()],
        &[index::GRIZZLY_BEARS],
    );
    let inspector = lk::obj(&e, lk::P0, index::PORT_INSPECTOR);
    let ogre = lk::obj(&e, lk::P1, gray_ogre());
    let bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
    lk::attack(&mut e, &[inspector]);
    lk::block(&mut e, &[(ogre, inspector)]);
    assert_eq!(lk::until_asked(&mut e), lk::P0);
    lk::yes_no(&mut e, true);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert!(options.contains(&bears));
    assert_eq!(options.len(), lk::cards_in_hand(&e, lk::P1));
    lk::choose(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
}
