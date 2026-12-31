use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_blessing_copies_the_new_cat_and_food_together() {
    let card = card_index("b4ce2c8f-a19c-461e-8a2e-0ec2bd3ebca3");
    for (revision, extra) in [(8, 2), (RULES_REVISION, 1)] {
        let mut board = vec![index::FOREST; 8];
        board.extend([card, index::PEREGRIN_TOOK]);
        let mut e = lk::game_at(revision, SEED, &board, &[], &[], &[]);
        let cat = lk::obj(&e, P0, card);
        lk::attack(&mut e, &[cat]);
        lk::next_main(&mut e, P1);
        assert_eq!(lk::life(&e, P0), 21);
        assert_eq!(lk::foods(&e, P0), 2 + extra);
        assert_eq!(tokens_of(&e, P0).len(), 4 + extra);
    }
}
