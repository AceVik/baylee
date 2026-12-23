//! Phyrexian Unlife: no loss at 0 life, and from there on damage comes as
//! poison.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6598d988-d60e-4441-88b6-8d0995c4675a")
}

fn poison(e: &Engine<RegistryLookup>, seat: usize) -> u32 {
    e.state().players[seat].poison.into()
}

/// The damage that takes the last life is ordinary damage; the next one leaves
/// life alone and gives poison counters (CR 702.90b).
#[test]
fn damage_turns_to_poison_only_below_one_life() {
    let hand = [index::LIGHTNING_BOLT, index::SHOCK];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    e.dev_state_mut(P0).unwrap().players[0].life = 2;
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P0]);
    assert_eq!((kit::life(&e, P0), poison(&e, 0)), (-1, 0));
    assert!(!e.state().has_left(P0), "0 or less life loses nothing");
    kit::cast_at(&mut e, P0, index::SHOCK, &[], &[P0]);
    assert_eq!((kit::life(&e, P0), poison(&e, 0)), (-1, 2));
}

/// "Dealt to you": the other player takes ordinary damage, with your life at 0.
#[test]
fn an_opponent_takes_ordinary_damage() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::SHOCK], &[]);
    e.dev_state_mut(P0).unwrap().players[0].life = 0;
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[], &[P1]);
    assert_eq!((kit::life(&e, P1), poison(&e, 1)), (18, 0));
}

/// Ten poison counters are lost to all the same (CR 704.5c).
#[test]
fn ten_poison_counters_end_it() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::SHOCK], &[]);
    let you = &mut e.dev_state_mut(P0).unwrap().players[0];
    (you.life, you.poison) = (-4, 8);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::SHOCK);
    kit::aim(&mut e, &[], &[P0]);
    kit::pass_once(&mut e);
    kit::pass_once(&mut e);
    assert!(e.state().has_left(P0));
}
