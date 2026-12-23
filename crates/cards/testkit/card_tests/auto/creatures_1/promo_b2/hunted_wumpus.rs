//! Hunted Wumpus (BBD #202), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "When this creature enters, each other player may put a creature card from
/// their hand onto the battlefield."
#[test]
fn hunted_wumpus_lets_the_other_player_put_a_creature_in() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::HUNTED_WUMPUS, gray_ogre()],
        &[index::GRIZZLY_BEARS, sol_ring()],
    );
    let bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, index::HUNTED_WUMPUS);
    assert_eq!(lk::card_choice(&mut e), (lk::P1, vec![bears]));
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(
        on_battlefield(&e, lk::P1, index::GRIZZLY_BEARS),
        Some(bears)
    );
    assert!(in_hand(&e, lk::P0, gray_ogre()).is_some());
}
