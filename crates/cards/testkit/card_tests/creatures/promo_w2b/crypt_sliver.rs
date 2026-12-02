//! `crates/cards/sets/2003/src/lgn/crypt_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn crypt_sliver() -> CardIndex {
    card_index("b0bc2d60-20d0-4ca2-be86-65b297226ac7")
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

/// Crypt Sliver ({1}{B} 1/1 Sliver):
/// "All Slivers have '{T}: Regenerate target Sliver.'"
#[test]
fn crypt_sliver_grants_sliver_regeneration_to_all_slivers_and_not_non_slivers() {
    let mut e = lk::game(
        SEED,
        &[crypt_sliver(), index::METALLIC_SLIVER, index::GRIZZLY_BEARS],
        &[index::METALLIC_SLIVER],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let crypt = lk::obj(&e, lk::P0, crypt_sliver());
    let my_sliver = lk::obj(&e, lk::P0, index::METALLIC_SLIVER);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_sliver = lk::obj(&e, lk::P1, index::METALLIC_SLIVER);

    // Non-Sliver does not receive the granted ability.
    assert!(granted_ability_for(&e, bears).is_none());

    // Crypt Sliver's granted ability can target only Slivers, saving Metallic Sliver from Bolt.
    let idx = granted_ability_for(&e, crypt).expect("Crypt Sliver has granted ability");
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: crypt,
            ability_index: idx,
        },
    )
    .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Sliver target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&my_sliver));
    assert!(options.contains(&opp_sliver));
    assert!(!options.contains(&bears), "non-Sliver cannot be targeted");
    lk::aim(&mut e, &[my_sliver], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, crypt));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[my_sliver], &[]);
    assert!(
        on_battlefield(&e, lk::P0, index::METALLIC_SLIVER).is_some(),
        "regeneration shield saved Metallic Sliver from lethal Lightning Bolt"
    );
    assert!(
        lk::tapped(&e, my_sliver),
        "regeneration tapped Metallic Sliver"
    );

    // Symmetric: opponent's Sliver also receives the granted ability.
    lk::pass_once(&mut e);
    assert!(
        granted_ability_for(&e, opp_sliver).is_some(),
        "all Slivers, including opponents', gain the regenerate ability"
    );
}
