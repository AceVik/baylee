use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn late_arrival_evades_blockers_without_gaining_hexproof() {
    let card = card_index("21570481-190e-4cfa-a5fd-a0642e2af569");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::MEMNITE],
            &[index::GRIZZLY_BEARS],
            &[index::RAGING_GOBLIN],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        lk::use_ability(&mut e, P0, card, 1, &[], &[]);
        let early = lk::obj(&e, P0, index::MEMNITE);
        assert!(keywords(&e, early).contains(KeywordSet::HEXPROOF));
        lk::cast_at(&mut e, P0, index::RAGING_GOBLIN, &[], &[]);
        let late = lk::obj(&e, P0, index::RAGING_GOBLIN);
        assert!(!keywords(&e, late).contains(KeywordSet::HEXPROOF));
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let blocks = lk::attack(&mut e, &[early, late]);
        assert!(!lk::may_block(&blocks, bear, early));
        assert_eq!(lk::may_block(&blocks, bear, late), revision < 9);
    }
}
