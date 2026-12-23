//! Unstable Amulet: energy, a card to play until the next one, and damage for
//! a spell from elsewhere.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f3d4f5ab-0ff4-48e1-8cf0-163b290804a5")
}

fn energy(e: &Engine<RegistryLookup>) -> u32 {
    e.state().players[0].energy
}

/// "When this artifact enters, you get {E}{E}. {T}, Pay {E}{E}: Exile the top
/// card of your library. You may play it until you exile another card with
/// this artifact."
#[test]
fn the_card_is_played_from_exile_and_costs_an_opponent_a_life() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert_eq!(energy(&e), 2);
    assert_eq!(kit::life(&e, P1), 20, "it was itself cast from the hand");
    let amulet = kit::obj(&e, P0, card());
    let bolt = kit::put_on_top(&mut e, P0, lightning_bolt());
    kit::use_ability(&mut e, P0, amulet, 2, &[]);
    assert_eq!(energy(&e), 0);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Exile);
    // It stays playable past this turn and the next.
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card: bolt })
        .expect("playable until another card is exiled with the Amulet");
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 16, "3 from the Bolt, 1 from the Amulet");
}

/// The next card exiled with it ends the first permission. So does the same
/// Amulet's own, not another Amulet's.
#[test]
fn another_card_exiled_with_it_ends_the_first() {
    let mut e = kit::game_now(SEED, &[card(), card()], &[], &[], &[]);
    let two = all_on_battlefield(&e, P0, card());
    let mut cards = Vec::new();
    for amulet in [two[0], two[1], two[0]] {
        e.dev_state_mut(P0).unwrap().players[0].energy = 2;
        cards.push(kit::put_on_top(&mut e, P0, forest()));
        e.dev_state_mut(P0)
            .unwrap()
            .object_mut(amulet)
            .unwrap()
            .status
            .remove(baylee_engine::object::Status::TAPPED);
        e.refresh_offer();
        kit::use_ability(&mut e, P0, amulet, 2, &[]);
        kit::settle(&mut e);
    }
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority, got {:?}", e.pending());
    };
    let playable: Vec<bool> = cards.iter().map(|c| legal.lands.contains(c)).collect();
    assert_eq!(playable, [false, true, true]);
}
