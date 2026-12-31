use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn count_the_sphere_for_metalcraft_when_identifying_creatures() {
    let sphere = card_index("b96399f9-c0ba-4507-be13-65cf716b7757");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::RUSTED_RELIC, index::SOL_RING],
            &[],
            &[sphere],
            &[],
        );
        let relic = lk::obj(&e, P0, index::RUSTED_RELIC);
        assert!(!types(&e, relic).contains(TypeSet::CREATURE));
        lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        lk::cast_modal(&mut e, P0, sphere, 0, 4, &[], &[]);
        assert!(types(&e, relic).contains(TypeSet::CREATURE));
        lk::next_main(&mut e, P0);
        assert_eq!(lk::zone_of(&e, relic), Zone::Exile, "revision {revision}");
    }
}

#[test]
fn the_departing_tormod_sees_the_card_leave_the_graveyard() {
    let sphere = card_index("b96399f9-c0ba-4507-be13-65cf716b7757");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::TORMOD_THE_DESECRATOR],
            &[],
            &[sphere, index::GRAY_OGRE],
            &[],
        );
        let ogre = lk::into_graveyard(&mut e, P0, index::GRAY_OGRE);
        lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        lk::cast_modal(&mut e, P0, sphere, 0, 4, &[], &[]);
        lk::next_main(&mut e, P0);
        assert_eq!(lk::zone_of(&e, ogre), Zone::Exile);
        assert!(on_battlefield(&e, P0, index::TORMOD_THE_DESECRATOR).is_none());
        assert_eq!(tokens_of(&e, P0).len(), 1, "revision {revision}");
    }
}

#[test]
fn void_counters_determine_both_sets_before_exile() {
    let sphere = card_index("b96399f9-c0ba-4507-be13-65cf716b7757");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::HILL_GIANT],
            &[index::GRIZZLY_BEARS],
            &[sphere, index::GRAY_OGRE],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let ogre = lk::into_graveyard(&mut e, P0, index::GRAY_OGRE);
        lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
        lk::cast_modal(&mut e, P0, sphere, 0, 3, &[], &[]);
        let source = lk::obj(&e, P0, sphere);
        lk::next_main(&mut e, P1);
        lk::next_main(&mut e, P0);
        for id in [source, bear, ogre] {
            assert_eq!(
                lk::zone_of(&e, id),
                Zone::Exile,
                "revision {revision}, {id:?}"
            );
        }
        assert!(on_battlefield(&e, P0, index::HILL_GIANT).is_some());
    }
}
