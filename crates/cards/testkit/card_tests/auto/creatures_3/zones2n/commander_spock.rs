//! Commander Spock (TRC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// Two differently named lands, three of them: a card of mana value three is
/// one too many.
const LANDS: fn() -> [CardIndex; 3] = || [forest(), forest(), island()];

/// "Whenever Commander Spock enters or attacks, reveal the top card of your
/// library. You may cast that card without paying its mana cost if that
/// spell's mana value is equal to or less than the number of differently named
/// lands you control. [..] If that card is still on top of your library, draw a
/// card."
#[test]
fn spock_casts_a_cheap_card_for_nothing_and_draws_any_other() {
    for (card, offer) in [
        (index::GRIZZLY_BEARS, Some(true)),
        (index::GRIZZLY_BEARS, Some(false)),
        (index::DIVINATION, None),
    ] {
        let hand = [index::COMMANDER_SPOCK, card];
        let mut e = kit::table_now(SEED, &[(&LANDS(), &hand), (&[], &[])]);
        let top = lk::put_on_top(&mut e, lk::P0, card);
        kit::cast_rich(&mut e, lk::P0, index::COMMANDER_SPOCK);
        if let Some(take) = offer {
            assert_eq!(kit::answer_offer(&mut e, take), (lk::P0, vec![top]));
        }
        lk::settle(&mut e);
        let cast = offer == Some(true);
        let zone = if cast { Zone::Battlefield } else { Zone::Hand };
        assert_eq!(lk::zone_of(&e, top), zone, "{card:?} {offer:?}");
        assert_eq!(lk::cards_in_hand(&e, lk::P0), usize::from(!cast));
    }
}

/// "If it's a land card, you may put it onto the battlefield tapped", also as
/// he attacks.
#[test]
fn spock_puts_a_land_onto_the_battlefield_tapped_or_draws_it() {
    for take in [true, false] {
        let mut e = kit::table_now(SEED, &[(&[index::COMMANDER_SPOCK], &[]), (&[], &[])]);
        lk::next_main(&mut e, lk::P0);
        let spock = lk::obj(&e, lk::P0, index::COMMANDER_SPOCK);
        let top = lk::top_of(&e, lk::P0, 1)[0];
        let held = lk::cards_in_hand(&e, lk::P0);
        kit::charge(&mut e, &[spock]);
        assert_eq!(kit::answer_offer(&mut e, take), (lk::P0, vec![top]));
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), held + usize::from(!take));
        if take {
            assert_eq!(lk::zone_of(&e, top), Zone::Battlefield);
            assert!(lk::tapped(&e, top));
        } else {
            assert_eq!(lk::zone_of(&e, top), Zone::Hand);
        }
    }
}
