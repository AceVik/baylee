//! `cards/instants/promo_w2b/logic_knot.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn logic_knot() -> CardIndex {
    card_index("b2da7acb-d80c-414c-9f7d-753a5d6ccad9")
}

#[test]
fn logic_knot_delves_to_pay_x_and_counters_unless_controller_pays_x() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[logic_knot(), forest(), forest()],
        &[grizzly_bears()],
    );
    let g1 = hand_to_graveyard(&mut engine, lk::P0, forest());
    let g2 = hand_to_graveyard(&mut engine, lk::P0, forest());
    reach_their_main_phase(&mut engine, lk::P1);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, logic_knot());
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::ChooseNumber { .. } => {
                engine.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::ChooseTargets { .. } => {
                lk::aim(&mut engine, &[spell], &[]);
            }
            Pending::ChooseCards {
                prompt: ChoicePrompt::Delve,
                options,
                ..
            } => {
                engine
                    .apply(lk::P0, PlayerAction::ChooseObjects { objects: options })
                    .unwrap();
            }
            _ => break,
        }
    }

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(lk::P1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    assert_eq!(kit::zone_of(&engine, g1), Zone::Exile);
    assert_eq!(kit::zone_of(&engine, g2), Zone::Exile);
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
}

#[test]
fn logic_knot_lets_controller_pay_x_to_keep_spell() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[logic_knot(), forest()],
        &[grizzly_bears()],
    );
    let _ = hand_to_graveyard(&mut engine, lk::P0, forest());
    reach_their_main_phase(&mut engine, lk::P1);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, logic_knot());
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::ChooseNumber { .. } => {
                engine.apply(lk::P0, PlayerAction::ChooseNumber(1)).unwrap();
            }
            Pending::ChooseTargets { .. } => {
                lk::aim(&mut engine, &[spell], &[]);
            }
            Pending::ChooseCards {
                prompt: ChoicePrompt::Delve,
                options,
                ..
            } => {
                engine
                    .apply(lk::P0, PlayerAction::ChooseObjects { objects: options })
                    .unwrap();
            }
            _ => break,
        }
    }

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(lk::P1, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_some());
}
