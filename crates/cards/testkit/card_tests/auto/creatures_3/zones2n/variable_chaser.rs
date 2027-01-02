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

/// Under Narset the other player can't draw seven cards, so they can't choose
/// to (CR 121.3) and are not asked. Below rules revision 10 they were, and lost
/// their hand for one card.
#[test]
fn who_cannot_draw_seven_is_not_asked() {
    for (revision, asked) in [(9, true), (10, false)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::NARSET_PARTER_OF_VEILS],
            &[],
            &[index::VARIABLE_CHASER],
            &[index::GRIZZLY_BEARS],
        );
        let bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).expect("in hand");
        let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
        kit::only_mana(&mut e, lk::P0, &mana);
        cast_with_floating(&mut e, lk::P0, index::VARIABLE_CHASER);
        lk::settle(&mut e);
        let chaser = lk::obj(&e, lk::P0, index::VARIABLE_CHASER);
        kit::only_mana(&mut e, lk::P0, &mana);
        lk::cast_prepared(&mut e, lk::P0, chaser);
        assert_eq!(kit::answer_offer(&mut e, true), (lk::P0, vec![]));
        let offered = matches!(e.pending(), Pending::YesNo { player: lk::P1, .. });
        assert_eq!(offered, asked, "revision {revision}");
        if offered {
            lk::yes_no(&mut e, true);
        }
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 7);
        let at = if asked { Zone::Graveyard } else { Zone::Hand };
        assert_eq!(lk::zone_of(&e, bears), at, "revision {revision}");
    }
}
