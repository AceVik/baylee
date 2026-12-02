//! `crates/cards/sets/2007/src/lrw/elvish_branchbender.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elvish_branchbender() -> CardIndex {
    card_index("6e9fe674-44c8-4ab4-a0ef-ae71d65bbcc0")
}

#[test]
fn elvish_branchbender_animates_forest_into_elf_count_treefolk() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[elvish_branchbender(), llanowar_elves(), forest()]),
    );
    let land = on_battlefield(&e, p0, forest()).expect("Forest");

    activate(&mut e, p0, elvish_branchbender(), 0);
    choose_targets(&mut e, p0, vec![land], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(types(&e, land).contains(TypeSet::CREATURE));
    assert!(types(&e, land).contains(TypeSet::LAND));
    assert_eq!(pt(&e, land), (2, 2));
    assert!(
        e.state()
            .object(land)
            .expect("animated Forest")
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::TREEFOLK)
    );

    cross_turn(&mut e, p0, p1);
    assert!(!types(&e, land).contains(TypeSet::CREATURE));
}
