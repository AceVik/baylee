//! Elite Arcanist: an instant card of your hand is exiled, and a copy of it
//! is cast for the exiled card's mana value.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5bc3c4e2-087d-4255-a576-0b17ed1e8c3f")
}

/// "When this creature enters, you may exile an instant card from your hand.
/// {X}, {T}: Copy the exiled card. You may cast the copy without paying its
/// mana cost. X is the mana value of the exiled card."
#[test]
fn x_is_the_exiled_cards_mana_value() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt, index::GRIZZLY_BEARS], &[]);
    let exiled = in_hand(&e, P0, bolt).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options), (P0, vec![exiled]), "an instant card");
    kit::choose(&mut e, &[exiled]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, exiled), Zone::Exile);

    kit::next_main(&mut e, P0);
    assert!(!kit::offered(&e, card(), P0, 1), "X is 1, not 0");
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, P0, card(), 1);
    assert_eq!(kit::pool_total(&e, P0), 0);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options), (P0, vec![exiled]));
    kit::choose(&mut e, &[exiled]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, exiled), Zone::Exile, "only a copy is cast");
}
