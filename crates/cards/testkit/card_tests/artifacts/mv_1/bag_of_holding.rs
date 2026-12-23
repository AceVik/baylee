//! Bag of Holding: what you discard goes into the Bag, and comes back when it
//! is sacrificed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("63c04040-e109-494e-baa6-c639a6c9a996")
}

const THREE: [(ManaColor, u32); 1] = [(ManaColor::Black, 3)];

/// "Whenever you discard a card, exile that card from your graveyard", first
/// with the Bag's own "Draw a card, then discard a card" and then with an
/// opponent's Mind Rot; and "return all cards exiled with this artifact to
/// their owner's hand". An opponent's discard stays in their graveyard.
#[test]
fn discarded_cards_wait_in_the_bag() {
    let (bears, bolt, rot) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT, index::MIND_ROT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, bolt], &[rot, bears]);
    let bag = kit::obj(&e, P0, card());
    let mine = in_hand(&e, P0, bears).unwrap();
    let theirs = in_hand(&e, P1, bears).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, P0, card(), 1);
    let (chooser, hand) = kit::card_choice(&mut e);
    assert_eq!(
        (chooser, hand.len()),
        (P0, 3),
        "the drawn card is there too"
    );
    kit::choose(&mut e, &[mine]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Exile);

    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &THREE);
    cast_with_floating(&mut e, P1, rot);
    kit::aim_player(&mut e, P0);
    kit::card_choice(&mut e);
    let hand = e.state().zones.list(ZoneLocation::Hand(P0)).clone();
    assert_eq!(hand.len(), 2, "the bolt and a Forest");
    kit::choose(&mut e, &hand);
    kit::settle(&mut e);
    for id in &hand {
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile);
    }
    kit::float(&mut e, P1, &THREE);
    kit::into_graveyard(&mut e, P1, bears);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);

    kit::next_main(&mut e, P0);
    assert!(!kit::tapped(&e, bag), "a turn later it is untapped");
    let before = kit::cards_in_hand(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(kit::zone_of(&e, bag), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), before + 3);
    for id in hand.iter().chain([&mine]) {
        assert_eq!(kit::zone_of(&e, *id), Zone::Hand);
    }
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
}
