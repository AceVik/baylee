//! `crates/cards/sets/2004/src/chk/dripping_tongue_zubera.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn dripping_tongue_zubera() -> CardIndex {
    card_index("78b1cb2d-1b48-4068-b6f3-8727ef9e8080")
}

/// Dripping-Tongue Zubera ({1}{G} 1/2 Zubera Spirit):
/// "When this creature dies, create a 1/1 colorless Spirit creature token for
/// each Zubera that died this turn."
#[test]
fn dripping_tongue_zubera_creates_spirit_tokens_per_zubera_that_died() {
    let mut e = lk::game(
        SEED,
        &[dripping_tongue_zubera(), dripping_tongue_zubera()],
        &[],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let zuberas = all_on_battlefield(&e, lk::P0, dripping_tongue_zubera());
    assert_eq!(zuberas.len(), 2);

    let spirit_tokens = |e: &Engine<RegistryLookup>| -> Vec<ObjectId> {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|id| {
                e.state().object(*id).is_some_and(|o| {
                    o.controller == lk::P0
                        && o.token.is_some()
                        && o.characteristics()
                            .subtypes
                            .contains(subtypes::creature::SPIRIT)
                })
            })
            .collect()
    };

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);

    // First Zubera dies: 1 Zubera died this turn -> 1 Spirit token.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[zuberas[0]], &[]);
    let after_first = spirit_tokens(&e);
    assert_eq!(after_first.len(), 1);
    assert_eq!(pt(&e, after_first[0]), (1, 1));
    assert!(
        e.state()
            .object(after_first[0])
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "Spirit tokens are colorless"
    );

    // Second Zubera dies: 2 Zuberas died this turn -> 2 more Spirit tokens (3 total).
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[zuberas[1]], &[]);
    assert_eq!(spirit_tokens(&e).len(), 3);
}
