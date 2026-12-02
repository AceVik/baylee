//! `crates/cards/sets/2008/src/mor/fendeep_summoner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fendeep_summoner() -> CardIndex {
    card_index("7f207f0d-0834-45fc-aec3-534ec73cdc58")
}

#[test]
fn fendeep_summoner_animates_two_swamps_until_end_of_turn() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, swamp()).battlefield(0, &[fendeep_summoner(), swamp(), swamp()]));
    let swamps = all_on_battlefield(&e, p0, swamp());
    assert_eq!(swamps.len(), 2);

    activate(&mut e, p0, fendeep_summoner(), 0);
    choose_targets(&mut e, p0, swamps.clone(), vec![]);
    pass_until(&mut e, stack_is_empty);

    for &land in &swamps {
        assert!(types(&e, land).contains(TypeSet::CREATURE));
        assert!(types(&e, land).contains(TypeSet::LAND));
        assert_eq!(pt(&e, land), (3, 5));
        let subs = &e
            .state()
            .object(land)
            .expect("Swamp")
            .characteristics()
            .subtypes;
        assert!(subs.contains(baylee_core::generated::subtypes::creature::TREEFOLK));
        assert!(subs.contains(baylee_core::generated::subtypes::creature::WARRIOR));
    }

    cross_turn(&mut e, p0, p1);
    assert!(!types(&e, swamps[0]).contains(TypeSet::CREATURE));
}
