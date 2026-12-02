//! `cards/sets/2006/src/tsp/fungus_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn fungus_sliver() -> CardIndex {
    card_index("885c47cb-64fb-4c83-a9ca-4f2eecb7d3e5")
}

#[test]
fn fungus_sliver_grants_damage_counter_trigger_to_surviving_slivers() {
    let mut e = lk::game(
        SEED,
        &[fungus_sliver(), index::METALLIC_SLIVER],
        &[plated_sliver()],
        &[index::SHOCK, index::SHOCK],
        &[],
    );
    let fungus = lk::obj(&e, lk::P0, fungus_sliver());
    let metal = lk::obj(&e, lk::P0, index::METALLIC_SLIVER);
    let p1_sliver = lk::obj(&e, lk::P1, plated_sliver());
    // Plated Sliver gives all Slivers +0/+1, so Fungus is 2/3, Metallic is 1/2.
    assert_eq!(pt(&e, fungus), (2, 3));
    assert_eq!(pt(&e, metal), (1, 2));
    assert_eq!(pt(&e, p1_sliver), (1, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    // 2 damage to P1's 1/2 Plated Sliver -> lethal, dies before trigger gives counter.
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[p1_sliver], &[]);
    assert!(in_graveyard(&e, lk::P1, plated_sliver()).is_some());
    assert_eq!(pt(&e, metal), (1, 1));

    // With two Plated Slivers (+0/+2), Fungus is 2/4 and their Plated is 1/3 -> survive Shock.
    let mut e2 = lk::game(
        SEED,
        &[fungus_sliver(), plated_sliver()],
        &[plated_sliver()],
        &[index::SHOCK, index::SHOCK],
        &[],
    );
    let fungus2 = lk::obj(&e2, lk::P0, fungus_sliver());
    let their_sliver = lk::obj(&e2, lk::P1, plated_sliver());
    lk::float(&mut e2, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e2, lk::P0, index::SHOCK, &[fungus2], &[]);
    assert_eq!(counters_on(&e2, fungus2, CounterKind::P1P1), 1);
    assert_eq!(pt(&e2, fungus2), (3, 5));

    lk::cast_at(&mut e2, lk::P0, index::SHOCK, &[their_sliver], &[]);
    assert_eq!(counters_on(&e2, their_sliver, CounterKind::P1P1), 1);
}
