//! Tempting Wurm (ONS #291), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "When this creature enters, each opponent may put any number of artifact,
/// creature, enchantment, and/or land cards from their hand onto the
/// battlefield": all three permanents at once, and not the Bolt.
#[test]
fn tempting_wurm_lets_the_opponent_empty_their_hand() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::TEMPTING_WURM],
        &[
            sol_ring(),
            index::GRIZZLY_BEARS,
            island(),
            index::LIGHTNING_BOLT,
        ],
    );
    let gifts =
        [sol_ring(), index::GRIZZLY_BEARS, island()].map(|card| in_hand(&e, lk::P1, card).unwrap());
    let bolt = in_hand(&e, lk::P1, index::LIGHTNING_BOLT).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P0, index::TEMPTING_WURM);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P1);
    assert!(gifts.iter().all(|card| options.contains(card)));
    assert!(!options.contains(&bolt));
    lk::choose(&mut e, &gifts);
    lk::settle(&mut e);
    for card in gifts {
        assert_eq!(lk::zone_of(&e, card), Zone::Battlefield);
    }
    assert_eq!(lk::zone_of(&e, bolt), Zone::Hand);
}
