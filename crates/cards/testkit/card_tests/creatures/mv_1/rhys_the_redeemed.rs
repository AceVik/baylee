use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn both_soldier_copies_share_one_food() {
    let card = card_index("f7252190-ad24-4ba3-a644-2790dd1d680d");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK, card],
            &[],
            &[index::RAISE_THE_ALARM],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::White, 8)]);
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        let before = lk::foods(&e, P0);
        lk::use_ability(&mut e, P0, card, 1, &[], &[]);
        assert_eq!(lk::foods(&e, P0) - before, food);
        assert_eq!(tokens_of(&e, P0).len(), 4 + before + food);
    }
}
