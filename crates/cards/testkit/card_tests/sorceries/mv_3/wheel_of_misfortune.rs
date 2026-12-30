#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_first_number_changes_neither_hand_nor_life_until_the_second_is_in() {
    let spell = index::WHEEL_OF_MISFORTUNE;
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[],
        &[],
        &[spell, swamp()],
        &[island()],
    );
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, spell);
    lk::go_on(&mut e);
    e.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
    assert_eq!(lk::cards_in_hand(&e, P0), 1);
    assert_eq!(lk::life(&e, P0), 20);
    e.apply(P1, PlayerAction::ChooseNumber(0)).unwrap();
    lk::settle(&mut e);
    assert_eq!((lk::cards_in_hand(&e, P0), lk::life(&e, P0)), (7, 17));
    assert_eq!((lk::cards_in_hand(&e, P1), lk::life(&e, P1)), (1, 20));
}
