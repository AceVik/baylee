use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_two_soldiers_and_the_food_are_copied_together() {
    let card = card_index("61a6341e-0d36-44b6-8026-9c87c8ef61cb");
    for (revision, extra) in [(8, 3), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[],
            &[index::RAISE_THE_ALARM, card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Green, 4)]);
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        assert_eq!(lk::foods(&e, P0), 1);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        assert_eq!(lk::foods(&e, P0), 2 + extra);
        assert_eq!(tokens_of(&e, P0).len(), 6 + extra);
    }
}
