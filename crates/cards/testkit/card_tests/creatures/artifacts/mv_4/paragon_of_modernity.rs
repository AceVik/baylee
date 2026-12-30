#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn three_colours_to_activate_give_a_permanent_counter() {
    let card = index::PARAGON_OF_MODERNITY;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let angel = lk::obj(&e, P0, card);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::Blue, 1),
                (ManaColor::White, 1),
                (ManaColor::Red, 1),
            ],
        );
        lk::use_ability(&mut e, P0, card, 0, &[], &[]);
        assert_eq!(
            counters_on(&e, angel, baylee_cards_dsl::CounterKind::P1P1),
            1
        );
    }
}

#[test]
fn three_colours_to_cast_do_not_count_towards_a_one_colour_activation() {
    let card = index::PARAGON_OF_MODERNITY;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card], &[]);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::Blue, 2),
                (ManaColor::White, 1),
                (ManaColor::Red, 1),
            ],
        );
        lk::cast_at(&mut e, P0, card, &[], &[]);
        let angel = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        lk::use_ability(&mut e, P0, card, 0, &[], &[]);
        assert_eq!(
            counters_on(&e, angel, baylee_cards_dsl::CounterKind::P1P1),
            0
        );
    }
}
