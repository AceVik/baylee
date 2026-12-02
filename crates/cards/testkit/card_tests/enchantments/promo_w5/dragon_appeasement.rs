//! Tests for `Dragon Appeasement` (`d3cb9b08-16d2-4574-afb5-068239dbd152`).
use super::*;

fn dragon_appeasement() -> CardIndex {
    card_index("d3cb9b08-16d2-4574-afb5-068239dbd152")
}

fn ooze_garden() -> CardIndex {
    card_index("ed1e065d-93b8-4017-9e12-427443548fc5")
}

#[test]
fn dragon_appeasement_skips_draw_step_and_draws_on_creature_sacrifice() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(518, forest())
        .battlefield(
            0,
            &[
                dragon_appeasement(),
                ooze_garden(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hand_t1 = hand_count(&engine, p0);
    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(hand_count(&engine, p0), hand_t1);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, ooze_garden(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(hand_count(&engine, p0), hand_t1 + 1);
}
