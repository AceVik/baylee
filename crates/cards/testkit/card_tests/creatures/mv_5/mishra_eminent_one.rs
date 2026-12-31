#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_copy_is_an_artifact_even_when_the_coating_is_not_copied() {
    use baylee_core::types::TypeSet;
    let card = index::MISHRA_EMINENT_ONE;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::LIQUIMETAL_COATING, forest()],
            &[],
            &[],
            &[],
        );
        let land = lk::obj(&e, P0, forest());
        lk::use_ability(&mut e, P0, index::LIQUIMETAL_COATING, 0, &[land], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[land], &[]);
        lk::settle(&mut e);
        let copy = tokens_of(&e, P0)[0];
        let copied = types(&e, copy);
        assert!(copied.contains(TypeSet::LAND) && copied.contains(TypeSet::CREATURE));
        assert_eq!(copied.contains(TypeSet::ARTIFACT), revision >= 9);
    }
}
