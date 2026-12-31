#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_clone_has_no_sibling_to_copy_on_entry() {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[index::DEEP_SPACE_9, index::GRIZZLY_BEARS, index::CLONE],
            &[],
        );
        lk::put_on_top(&mut e, P0, index::CLONE);
        let bear = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 9)]);
        lk::cast_until_asked(&mut e, P0, index::DEEP_SPACE_9);
        if revision == 8 {
            assert!(matches!(e.pending(),Pending::ChooseTargets{options,..} if options==&[bear]));
        } else {
            lk::settle(&mut e);
            assert_eq!(lk::obj(&e, P0, index::GRIZZLY_BEARS), bear);
            assert!(in_graveyard(&e, P0, index::CLONE).is_some());
        }
    }
}
