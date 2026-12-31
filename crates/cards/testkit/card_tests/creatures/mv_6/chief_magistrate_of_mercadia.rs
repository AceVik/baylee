use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_monarch_copies_the_goblin_and_two_soldiers_together() {
    let card = card_index("6b4544d8-0579-4621-8660-4adb3b2a90be");
    for (revision, extra) in [(8, 3), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[],
            &[index::RAISE_THE_ALARM, card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        lk::float(&mut e, P0, &[(ManaColor::White, 3), (ManaColor::Red, 3)]);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        lk::next_main(&mut e, P0);
        assert_eq!(lk::foods(&e, P0), 2 + extra);
        assert_eq!(tokens_of(&e, P0).len(), 8 + extra);
    }
}
