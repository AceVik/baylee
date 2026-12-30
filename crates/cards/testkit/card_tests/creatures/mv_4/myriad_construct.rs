use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn both_target_triggers_use_the_constructs_last_power() {
    let card = card_index("f54111c8-9c20-4a73-a7c4-24d216e7de07");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[index::GIANT_GROWTH; 2], &[]);
        let construct = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        for _ in 0..2 {
            lk::announce(&mut e, P0, index::GIANT_GROWTH, 0, 0, &[construct], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, construct), Zone::Graveyard);
        assert_eq!(
            lk::token_names(&e, P0).len(),
            if revision >= 9 { 8 } else { 4 }
        );
    }
}
