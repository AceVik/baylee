//! `dack_fayden.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

fn dack_with(loyalty: u16, hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let dack = card_index("9d4b1e44-3c66-4b1b-8a1d-308aa4f841f8");
    let mut e = lk::game_now(
        SEED,
        &[dack],
        &[index::GRIZZLY_BEARS, index::SOL_RING],
        hand,
        &[],
    );
    let id = lk::obj(&e, P0, dack);
    lk::set_counters(&mut e, id, CounterKind::Loyalty, loyalty);
    e
}

/// −2 keeps the artifact for good.
#[test]
fn the_artifact_is_taken() {
    let dack = card_index("9d4b1e44-3c66-4b1b-8a1d-308aa4f841f8");
    let mut e = dack_with(3, &[]);
    let ring = lk::obj(&e, P1, index::SOL_RING);
    lk::use_ability(&mut e, P0, dack, 1, &[ring], &[]);
    lk::next_main(&mut e, P0);
    assert_eq!(on_battlefield(&e, P0, index::SOL_RING), Some(ring));
}

/// The emblem takes the permanents a spell targets, before it resolves.
#[test]
fn a_spell_steals_what_it_targets() {
    let dack = card_index("9d4b1e44-3c66-4b1b-8a1d-308aa4f841f8");
    let mut e = dack_with(6, &[index::GIANT_GROWTH]);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    lk::use_ability(&mut e, P0, dack, 2, &[], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, index::GIANT_GROWTH, &[bears], &[]);
    assert_eq!(on_battlefield(&e, P0, index::GRIZZLY_BEARS), Some(bears));
    assert_eq!(pt(&e, bears), (5, 5));
}
