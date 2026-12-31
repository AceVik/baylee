use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn create_both_copies_together_then_give_them_haste() {
    let card = card_index("2db23ceb-448b-45d6-a931-d72e8ccdb541");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[index::GRIZZLY_BEARS, index::GRAY_OGRE],
            &[card],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, P1, index::GRAY_OGRE);
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        lk::cast_at(&mut e, P0, card, &[bear, ogre], &[]);
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(lk::attackers_offered(&mut e).len(), 3);
        lk::next_main(&mut e, P1);
        assert!(tokens_of(&e, P0).is_empty());
    }
}
