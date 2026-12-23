//! Summoning Trap, played: free after an opponent countered a creature spell of yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::priority_of;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2faa8dc1-0370-458c-9aef-44f81a9b5cd5")
}

/// Player 0 casts `spell` with this mana in their main phase and `by` counters it; player 0
/// has priority again.
fn countered(spell: CardIndex, mana: &[(ManaColor, u32)], by: PlayerId) -> Engine<RegistryLookup> {
    let mine = [card(), spell, index::COUNTERSPELL, index::SERRA_ANGEL];
    let mut e = kit::game_now(SEED, &[], &[], &mine, &[index::COUNTERSPELL]);
    kit::put_on_top(&mut e, P0, index::SERRA_ANGEL);
    kit::float(&mut e, P0, mana);
    cast_with_floating(&mut e, P0, spell);
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        kit::aim(&mut e, &[], &[P1]);
    }
    let spell = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    priority_of(&mut e, by);
    kit::float(&mut e, by, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, by, index::COUNTERSPELL, &[spell], &[]);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
    priority_of(&mut e, P0);
    e
}

const TWO_GREEN: &[(ManaColor, u32)] = &[(ManaColor::Green, 2)];

#[test]
fn a_countered_creature_makes_it_free_and_a_creature_arrives() {
    let mut e = countered(index::GRIZZLY_BEARS, TWO_GREEN, P1);
    let seven = kit::top_of(&e, P0, 7);
    assert!(kit::castable(&e, P0, card()));
    cast_with_floating(&mut e, P0, card());
    kit::card_choice(&mut e);
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(min, 0, "you may");
    let angel = seven[0];
    assert!(options.contains(&angel));
    kit::choose(&mut e, &[angel]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, angel), Zone::Battlefield);
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    for card in &seven[1..] {
        assert!(library[..6].contains(card), "the rest is on the bottom");
    }
}

#[test]
fn a_countered_noncreature_spell_does_not() {
    let e = countered(index::LIGHTNING_BOLT, &[(ManaColor::Red, 1)], P1);
    assert!(!kit::castable(&e, P0, card()));
}

#[test]
fn countering_it_yourself_does_not() {
    let e = countered(index::GRIZZLY_BEARS, TWO_GREEN, P0);
    assert!(!kit::castable(&e, P0, card()));
}
