//! Tests for `Soul Stair Expedition` (`24b11ede-26c8-40ed-b874-c0f6b21572c3`).
use super::*;

fn soul_stair_expedition() -> CardIndex {
    card_index("24b11ede-26c8-40ed-b874-c0f6b21572c3")
}

#[test]
fn soul_stair_expedition_returns_two_creatures_after_three_landfalls() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(644, swamp())
        .battlefield(0, &[soul_stair_expedition(), forest(), forest()])
        .hand(
            0,
            &[
                swamp(),
                swamp(),
                rampant_growth(),
                grizzly_bears(),
                coral_commando(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let exp = on_battlefield(&engine, p0, soul_stair_expedition()).unwrap();
    let bears_gy = hand_to_graveyard(&mut engine, p0, grizzly_bears());
    let commando_gy = hand_to_graveyard(&mut engine, p0, coral_commando());
    let land_gy = hand_to_graveyard(&mut engine, p0, forest());

    let land1 = in_hand(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land1 })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p0, rampant_growth());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Rampant Growth search")
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    w6_advance_to_turn_main(&mut engine, 3, p0);
    let land3 = in_hand(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land3 })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        counters_on(&engine, exp, baylee_cards_dsl::counters::QUEST),
        3
    );

    activate(&mut engine, p0, soul_stair_expedition(), 0);
    let menu = target_menu(&engine);
    assert!(menu.contains(&bears_gy));
    assert!(menu.contains(&commando_gy));
    assert!(!menu.contains(&land_gy));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears_gy, commando_gy],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, soul_stair_expedition()).is_some());
    assert!(in_hand(&engine, p0, grizzly_bears()).is_some());
    assert!(in_hand(&engine, p0, coral_commando()).is_some());
}
