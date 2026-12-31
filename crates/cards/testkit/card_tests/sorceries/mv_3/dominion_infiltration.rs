use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn both_changelings_share_one_food_and_gain_haste() {
    let card = card_index("30597aff-ebb6-4927-b350-fe559fb92c8f");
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
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        lk::cast_modal(&mut e, P0, card, 0, 2, &[bear, ogre], &[]);
        assert_eq!(lk::foods(&e, P0), food);
        let changelings = tokens_of(&e, P0)
            .into_iter()
            .filter(|&id| keywords(&e, id).contains(KeywordSet::CHANGELING))
            .count();
        assert_eq!(changelings, 2);
        assert_eq!(lk::attackers_offered(&mut e).len(), 3);
        lk::next_main(&mut e, P1);
        assert!(tokens_of(&e, P0).is_empty());
    }
}
