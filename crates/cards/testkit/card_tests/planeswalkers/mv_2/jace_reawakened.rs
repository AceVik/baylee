//! `cards/planeswalkers/mv_2/jace_reawakened.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Not castable on the first turns; at -6 each spell is copied.
#[test]
fn he_waits_three_turns_and_then_copies_spells() {
    let card = index::JACE_REAWAKENED;
    let mut e = kit::game_now(SEED, &[], &[], &[card, index::LIGHTNING_BOLT], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!kit::castable(&e, P0, card));
    for _ in 0..3 {
        kit::next_main(&mut e, P0);
    }
    let id = in_hand(&e, P0, card).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    kit::set_counters(&mut e, id, CounterKind::Loyalty, 6);
    let life = kit::life(&e, P1);
    kit::use_ability(&mut e, P0, card, 3, &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P1]);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::life(&e, P1), life - 6);
}
