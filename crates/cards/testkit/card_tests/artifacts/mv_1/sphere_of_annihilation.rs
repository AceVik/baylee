use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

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
