//! Colfenor's Plans: seven cards for the drawing of all others.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ad786230-4045-46af-bc89-078d45891e5b")
}

/// "When this enchantment enters, exile the top seven cards of your library
/// face down. You may look at the cards exiled with this enchantment, and you
/// may play lands and cast spells from among those cards. Skip your draw step.
/// You can't cast more than one spell each turn."
#[test]
fn seven_cards_are_played_one_spell_a_turn_and_nothing_is_drawn() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt], &[]);
    let spell = kit::put_on_top(&mut e, P0, bolt);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let exiled = e.state().zones.list(ZoneLocation::Exile(P0)).clone();
    assert_eq!(exiled.len(), 7);
    assert!(
        exiled
            .iter()
            .all(|id| e.state().object(*id).unwrap().may_look_at_exile(P0))
    );
    let land = *exiled.iter().find(|id| **id != spell).unwrap();
    assert!(
        !kit::playable(&e, P0, spell),
        "the Plans were this turn's spell"
    );
    assert!(kit::playable(&e, P0, land), "a land is no spell");
    let hand = kit::cards_in_hand(&e, P0);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::cards_in_hand(&e, P0), hand, "no draw step");
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_from(&mut e, P0, spell, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 17);
    e.apply(P0, PlayerAction::PlayLand { card: land })
        .expect("a land from exile");
    assert_eq!(kit::zone_of(&e, land), Zone::Battlefield);
}
