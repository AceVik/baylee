use super::*;
use baylee_core::{
    generated::{index, subtypes},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0, P1};

#[test]
fn only_the_new_soldiers_are_copied_together() {
    let card = card_index("bea3ff6e-7649-4e51-b2ad-763f9ac2d4b8");
    for (revision, extra) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at_with(
            revision,
            SEED,
            &[card, index::PEREGRIN_TOOK],
            &[],
            &[index::RAISE_THE_ALARM],
            &[],
            |e| {
                e.apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::SOLDIER))
                    .unwrap();
            },
        );
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        lk::next_main(&mut e, P1);
        assert_eq!(lk::foods(&e, P0), 1 + extra);
        assert_eq!(tokens_of(&e, P0).len(), 5 + extra);
    }
}
