//! Variable Chaser // Arc of Fortune (FRA), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "Flying, prowess. This creature enters prepared. (While it's prepared, you
/// may cast a copy of its spell. Doing so unprepares it.)" and "Each player may
/// discard their hand and draw seven cards."
#[test]
fn the_chaser_offers_every_player_a_new_hand() {
    let p2 = PlayerId::new(2);
    let mut e = kit::table_now(
        SEED,
        &[
            (&[], &[index::VARIABLE_CHASER, index::SHOCK]),
            (&[], &[index::GRIZZLY_BEARS, index::HILL_GIANT]),
            (&[], &[]),
        ],
    );
    let shock = in_hand(&e, lk::P0, index::SHOCK).expect("in hand");
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
    kit::only_mana(&mut e, lk::P0, &mana);
    cast_with_floating(&mut e, lk::P0, index::VARIABLE_CHASER);
    lk::settle(&mut e);
    let chaser = lk::obj(&e, lk::P0, index::VARIABLE_CHASER);
    let words = keywords(&e, chaser);
    assert!(words.contains(KeywordSet::FLYING) && words.contains(KeywordSet::PROWESS));
    assert!(lk::is_prepared(&e, chaser));

    kit::only_mana(&mut e, lk::P0, &mana);
    lk::cast_prepared(&mut e, lk::P0, chaser);
    assert!(!lk::is_prepared(&e, chaser));
    for (seat, yes) in [(lk::P0, true), (lk::P1, false), (p2, true)] {
        assert_eq!(kit::answer_offer(&mut e, yes), (seat, vec![]));
    }
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, shock), Zone::Graveyard);
    let held = [lk::P0, lk::P1, p2].map(|seat| lk::cards_in_hand(&e, seat));
    assert_eq!(held, [7, 2, 7], "with an empty hand too");
    assert_eq!(pt(&e, chaser), (3, 4), "prowess");
}
