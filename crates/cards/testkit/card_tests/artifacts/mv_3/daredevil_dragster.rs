use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn losing_the_vehicle_before_the_second_counter_does_not_cost_the_draw() {
    let card = card_index("6aa96a6e-9a88-4662-aa26-b4c16c0ef650");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::GRIZZLY_BEARS],
            &[],
            &[],
            &[index::RAY_OF_COMMAND],
        );
        let vehicle = lk::obj(&e, P0, card);
        let driver = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        for lap in 1..=2 {
            activate(&mut e, P0, card, 0);
            e.apply(
                P0,
                PlayerAction::ChooseObjects {
                    objects: vec![driver],
                },
            )
            .unwrap();
            lk::settle(&mut e);
            lk::attack(&mut e, &[vehicle]);
            if lap == 1 {
                lk::through_combat(&mut e);
                reach_their_main_phase(&mut e, P1);
                reach_their_main_phase(&mut e, P0);
            }
        }
        lk::to_step(&mut e, P1, baylee_engine::turn::Step::CombatEnd);
        assert!(!stack_is_empty(&e));
        let before = lk::cards_in_hand(&e, P0);
        lk::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
        lk::cast_at(&mut e, P1, index::RAY_OF_COMMAND, &[vehicle], &[]);
        assert_eq!(lk::obj(&e, P1, card), vehicle);
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before + if revision >= 9 { 2 } else { 0 }
        );
    }
}
