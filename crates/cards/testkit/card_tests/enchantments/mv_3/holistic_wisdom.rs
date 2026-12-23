//! Holistic Wisdom: a land for a land, and never a land for a creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7e108285-52da-473c-accd-d48e646a49c0")
}

/// "Return target card from your graveyard to your hand if it shares a card
/// type with the card exiled this way."
#[test]
fn a_land_buys_back_a_land_and_no_creature() {
    for (wanted, returns) in [(index::ISLAND, true), (index::GRIZZLY_BEARS, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[index::MOUNTAIN], &[]);
        let target = kit::into_graveyard(&mut e, P0, wanted);
        let paid = in_hand(&e, P0, index::MOUNTAIN).expect("in hand");
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        activate(&mut e, P0, card(), 0);
        kit::resolve_with(&mut e, &[target, paid]);
        assert_eq!(kit::zone_of(&e, paid), Zone::Exile);
        assert_eq!(
            kit::zone_of(&e, target) == Zone::Hand,
            returns,
            "{wanted:?}"
        );
    }
}
