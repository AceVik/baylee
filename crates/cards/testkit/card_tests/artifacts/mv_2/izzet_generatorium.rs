//! Izzet Generatorium: one energy more each time, and a card for four spent.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const GENERATORIUM: CardIndex = index::IZZET_GENERATORIUM;
const ATTUNE: CardIndex = index::ATTUNE_WITH_AETHER;
const CUB: CardIndex = index::LONGTUSK_CUB;

fn energy(e: &Engine<RegistryLookup>, seat: usize) -> u16 {
    let counters = e.state().players[seat].counters();
    counters
        .into_iter()
        .find_map(|(k, n)| (k == CounterKind::Energy).then_some(n))
        .unwrap_or(0)
}

fn attune(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    kit::float(e, seat, &[(ManaColor::Green, 1)]);
    cast_with_floating(e, seat, ATTUNE);
    kit::resolve_with(e, &[]);
}

/// "If you would get one or more {E}, you get that many plus one {E} instead",
/// and "Activate only if you've paid or lost four or more {E} this turn."
#[test]
fn six_energy_from_two_spells_and_a_card_after_four_are_spent() {
    let mut e = kit::game_now(SEED, &[GENERATORIUM, CUB], &[], &[ATTUNE, ATTUNE], &[]);
    attune(&mut e, P0);
    assert_eq!(energy(&e, 0), 3);
    attune(&mut e, P0);
    assert_eq!(energy(&e, 0), 6);
    kit::use_ability(&mut e, P0, CUB, 1, &[], &[]);
    assert!(!kit::offered(&e, GENERATORIUM, P0, 1), "only two are spent");
    kit::use_ability(&mut e, P0, CUB, 1, &[], &[]);
    let before = kit::cards_in_hand(&e, P0);
    kit::use_ability(&mut e, P0, GENERATORIUM, 1, &[], &[]);
    assert_eq!((energy(&e, 0), kit::cards_in_hand(&e, P0)), (2, before + 1));
}

/// The other seat's energy is not raised.
#[test]
fn an_opponent_gets_what_is_printed() {
    let mut e = kit::game_now(SEED, &[GENERATORIUM], &[], &[], &[ATTUNE]);
    kit::next_main(&mut e, P1);
    attune(&mut e, P1);
    assert_eq!(energy(&e, 1), 2);
}
