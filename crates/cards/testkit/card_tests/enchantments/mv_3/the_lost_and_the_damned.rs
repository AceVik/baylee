//! The Lost and the Damned — {1}{U}{R} — Enchantment
//! Everything that does not come out of your hand brings a Spawn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("22e70ad0-1a9c-4d9e-8cc1-ebea485282ca")
}

/// "Whenever a land you control enters from anywhere other than your hand or
/// you cast a spell from anywhere other than your hand, create a 3/3 red Spawn
/// creature token." A land from the hand and a spell from the hand are none;
/// the land the spell finds is one, the flashback spell is the second.
#[test]
fn a_land_from_the_library_and_a_spell_from_the_graveyard_are_a_spawn_each() {
    let (growth, twice, forest) = (index::RAMPANT_GROWTH, index::THINK_TWICE, index::FOREST);
    let hand = [growth, twice, forest];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let land = in_hand(&e, P0, forest).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    kit::settle(&mut e);
    assert!(named(&e, "Spawn").is_empty());

    let mana = [(ManaColor::Green, 1), (ManaColor::Colorless, 1)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, growth);
    let (_, found) = kit::card_choice(&mut e);
    assert!(
        named(&e, "Spawn").is_empty(),
        "the spell came from the hand"
    );
    kit::choose(&mut e, &found[..1]);
    kit::settle(&mut e);
    assert_eq!(named(&e, "Spawn").len(), 1);

    let spell = kit::into_graveyard(&mut e, P0, twice);
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
    kit::float(&mut e, P0, &mana);
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let mode = usize::try_from(options[0].index).unwrap();
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
    let spawn = named(&e, "Spawn");
    assert_eq!(spawn.len(), 2);
    assert_eq!(pt(&e, spawn[1]), (3, 3));
}
