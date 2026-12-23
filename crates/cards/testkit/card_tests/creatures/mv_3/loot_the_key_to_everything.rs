//! Loot, the Key to Everything: a card a turn for each kind of thing around him.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const LOOT: CardIndex = index::LOOT_THE_KEY_TO_EVERYTHING;

fn exiled(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    e.state().zones.list(ZoneLocation::Exile(P0)).to_vec()
}

fn playable(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    let Pending::Priority { player, legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    *player == P0 && legal.lands.contains(&card)
}

/// "Exile the top X cards of your library, where X is the number of card types
/// among other nonland permanents you control. You may play those cards this
/// turn": an artifact creature and an enchantment are three types, Loot's own
/// and the lands' do not count.
#[test]
fn three_kinds_are_three_cards_for_the_turn() {
    let board = [
        LOOT,
        index::ORNITHOPTER,
        index::GLORIOUS_ANTHEM,
        index::FOREST,
    ];
    let mut e = kit::game_now(SEED, &board, &[index::JACE_BELEREN], &[], &[]);
    let before = exiled(&e).len();
    kit::next_main(&mut e, P0);
    let cards = exiled(&e)[before..].to_vec();
    assert_eq!(cards.len(), 3);
    assert!(cards.iter().all(|card| playable(&e, *card)));
    kit::next_main(&mut e, P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    assert!(!playable(&e, cards[0]));
}
