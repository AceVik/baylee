//! `crates/cards/sets/2003/src/lgn/magma_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn magma_sliver() -> CardIndex {
    card_index("008ac258-763c-4379-bfcd-b9cc4d7296dd")
}

fn granted_ability_for(e: &Engine<RegistryLookup>, source: ObjectId) -> Option<u32> {
    let Pending::Priority { legal, .. } = e.pending() else {
        return None;
    };
    legal
        .abilities
        .iter()
        .copied()
        .find(|&(id, idx)| id == source && baylee_engine::choice::granted_slot(idx).is_some())
        .map(|(_, idx)| idx)
}

/// Magma Sliver ({3}{R} 3/3 Sliver):
/// "All Slivers have '{T}: Target Sliver creature gets +X/+0 until end of turn,
/// where X is the number of Slivers on the battlefield.'"
#[test]
fn magma_sliver_grants_tap_pump_by_total_sliver_count_to_all_slivers() {
    // 3 Slivers total on the battlefield (Magma + your Metallic + opponent's Metallic)
    // plus a non-Sliver Grizzly Bears -> X = 3.
    let mut e = lk::game(
        SEED,
        &[magma_sliver(), index::METALLIC_SLIVER, index::GRIZZLY_BEARS],
        &[index::METALLIC_SLIVER],
        &[],
        &[],
    );
    let magma = lk::obj(&e, lk::P0, magma_sliver());
    let my_sliver = lk::obj(&e, lk::P0, index::METALLIC_SLIVER);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_sliver = lk::obj(&e, lk::P1, index::METALLIC_SLIVER);

    assert!(granted_ability_for(&e, bears).is_none());
    let idx = granted_ability_for(&e, my_sliver).expect("Metallic Sliver has granted ability");
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: my_sliver,
            ability_index: idx,
        },
    )
    .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Sliver target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&magma));
    assert!(options.contains(&opp_sliver));
    assert!(!options.contains(&bears), "non-Sliver cannot be targeted");

    lk::aim(&mut e, &[magma], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, my_sliver));
    assert_eq!(
        pt(&e, magma),
        (6, 3),
        "+3/+0 for three Slivers on the battlefield"
    );

    // Opponent's Sliver also receives the granted ability.
    lk::pass_once(&mut e);
    assert!(
        granted_ability_for(&e, opp_sliver).is_some(),
        "opponents' Slivers also gain the ability"
    );

    // Pump expires at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, magma), (3, 3));
}
