//! Jaya's Phoenix: its hit copies the next loyalty ability, and a planeswalker
//! spell calls it back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c6a67820-5066-462f-a621-1ecab8bf4f97")
}

fn call_jace(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(e, P0, index::JACE_BELEREN, &[], &[]);
}

/// "Whenever this creature deals combat damage to a player or planeswalker,
/// copy the next loyalty ability you activate this turn when you activate it."
/// Jace's "+2: Each player draws a card" happens twice, and once the next
/// turn.
#[test]
fn its_hit_copies_one_loyalty_ability_this_turn() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::JACE_BELEREN], &[]);
    let phoenix = kit::obj(&e, P0, card());
    let before = kit::life(&e, P1);
    kit::attack(&mut e, &[phoenix]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), before - 3);
    call_jace(&mut e);
    for drawn in [2, 1] {
        let held = [P0, P1].map(|seat| kit::cards_in_hand(&e, seat));
        activate(&mut e, P0, index::JACE_BELEREN, 0);
        kit::settle(&mut e);
        let now = [P0, P1].map(|seat| kit::cards_in_hand(&e, seat));
        assert_eq!(now, held.map(|n| n + drawn));
        kit::next_main(&mut e, P0);
    }
}

/// "Whenever you cast a planeswalker spell, you may return this card from your
/// graveyard to the battlefield."
#[test]
fn a_planeswalker_spell_brings_it_back() {
    let hand = [card(), index::MEMNITE, index::JACE_BELEREN];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let phoenix = kit::into_graveyard(&mut e, P0, card());
    kit::cast_at(&mut e, P0, index::MEMNITE, &[], &[]);
    assert_eq!(kit::zone_of(&e, phoenix), Zone::Graveyard);
    call_jace(&mut e);
    assert_eq!(kit::zone_of(&e, phoenix), Zone::Battlefield);
    assert!(!kit::tapped(&e, phoenix));
}
