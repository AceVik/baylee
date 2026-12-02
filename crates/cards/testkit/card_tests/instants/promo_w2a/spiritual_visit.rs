//! `cards/2005/src/sok/spiritual_visit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

// oracle_id = "40759025-91e1-4755-a8cf-0b68c8e9220f"
fn spiritual_visit() -> CardIndex {
    card_index("40759025-91e1-4755-a8cf-0b68c8e9220f")
}

fn spirit_tokens(engine: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            let obj = engine.state().object(*id).unwrap();
            obj.controller == seat
                && obj.token.is_some()
                && obj
                    .characteristics()
                    .subtypes
                    .contains(subtypes::creature::SPIRIT)
        })
        .collect()
}

/// Spiritual Visit ({W}, Splice onto Arcane {W}): splices onto an Arcane spell
/// to create a 1/1 colorless Spirit token while staying in hand, then casts
/// directly to create a second 1/1 colorless Spirit token.
#[test]
fn spiritual_visit_splices_and_casts_to_create_colorless_spirit_tokens() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[spiritual_visit(), index::ETHEREAL_HAZE],
        &[],
    );
    let visit = in_hand(&engine, P0, spiritual_visit()).expect("Spiritual Visit in hand");

    // Splice Spiritual Visit ({W}) onto Ethereal Haze ({W}).
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    splice_onto_arcane(&mut engine, P0, index::ETHEREAL_HAZE, visit);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, visit), Zone::Hand);
    let first = spirit_tokens(&engine, P0);
    assert_eq!(
        first.len(),
        1,
        "spliced Spiritual Visit created 1 Spirit token"
    );
    let ch = engine.state().object(first[0]).unwrap().characteristics();
    assert_eq!(pt(&engine, first[0]), (1, 1));
    assert!(ch.colors.is_empty(), "Spirit token is colorless");

    // Cast Spiritual Visit directly for {W} -> second 1/1 colorless Spirit token.
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, spiritual_visit());
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, visit), Zone::Graveyard);
    assert_eq!(spirit_tokens(&engine, P0).len(), 2);
}
