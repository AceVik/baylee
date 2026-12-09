//! Tests for `Khalni Heart Expedition` (`be6155de-c5b2-415c-ad83-142f9926462a`).
use super::*;

fn khalni_heart_expedition() -> CardIndex {
    card_index("be6155de-c5b2-415c-ad83-142f9926462a")
}

#[test]
fn khalni_heart_expedition_fetches_two_tapped_basics_after_three_landfalls() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(624, forest())
        .battlefield(0, &[khalni_heart_expedition(), forest(), forest()])
        .hand(0, &[forest(), forest(), rampant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let exp = on_battlefield(&engine, p0, khalni_heart_expedition()).unwrap();
    let land1 = in_hand(&engine, p0, forest()).unwrap();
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
    let land3 = in_hand(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land3 })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        counters_on(&engine, exp, baylee_cards_dsl::counters::QUEST),
        3
    );

    activate(&mut engine, p0, khalni_heart_expedition(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected expedition search")
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    assert_eq!(max, 2);
    let chosen: Vec<_> = options.into_iter().take(2).collect();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: chosen.clone(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, khalni_heart_expedition()).is_some());
    for id in chosen {
        let obj = engine.state().object(id).unwrap();
        assert_eq!(obj.zone, Zone::Battlefield);
        assert!(obj.status.contains(Status::TAPPED));
    }
}
