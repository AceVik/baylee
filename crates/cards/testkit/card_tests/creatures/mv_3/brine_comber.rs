//! `cards/creatures/mv_3/brine_comber.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// One Spirit as it enters, one more for an Aura spell that targets it, and
/// none for another spell.
#[test]
fn entering_and_an_aura_spell_make_a_spirit_each() {
    let comber = index::BRINE_COMBER;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[comber, index::HOLY_STRENGTH, index::GIANT_GROWTH],
        &[],
    );
    let permanents =
        |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Battlefield).len();
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, comber);
    kit::settle(&mut e);
    assert_eq!(permanents(&e), 2);
    let id = kit::obj(&e, P0, comber);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, index::GIANT_GROWTH, &[id], &[]);
    assert_eq!(permanents(&e), 2);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[id], &[]);
    assert_eq!(permanents(&e), 4, "the Aura and a second Spirit");
}
