//! Tests for `Quest for the Holy Relic` (`0fa5803b-3604-46c7-9774-bf70e4a2b925`).
use super::*;

fn quest_for_the_holy_relic() -> CardIndex {
    card_index("0fa5803b-3604-46c7-9774-bf70e4a2b925")
}

#[test]
fn quest_for_the_holy_relic_fetches_and_attaches_equipment_after_five_casts() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(640, plains())
        .battlefield(0, &[quest_for_the_holy_relic()])
        .hand(
            0,
            &[
                bonesplitter(),
                ornithopter(),
                ornithopter(),
                ornithopter(),
                ornithopter(),
                ornithopter(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let quest = on_battlefield(&engine, p0, quest_for_the_holy_relic()).unwrap();
    let equip_lib = hand_to_library_top(&mut engine, p0, bonesplitter());

    for _ in 0..5 {
        cast_with_floating(&mut engine, p0, ornithopter());
        w6_answer_may(&mut engine, p0, true);
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(
        counters_on(&engine, quest, baylee_cards_dsl::counters::QUEST),
        5
    );

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    activate(&mut engine, p0, quest_for_the_holy_relic(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, prompt, ..
    } = engine.pending().clone()
    else {
        panic!("expected SearchLibrary prompt")
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    assert!(options.contains(&equip_lib));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![equip_lib],
            },
        )
        .unwrap();

    // MoveAttachment asks which creature you control to attach Equipment to.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![thopter],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, quest_for_the_holy_relic()).is_some());
    assert_eq!(
        engine.state().object(equip_lib).unwrap().attached_to,
        Some(thopter)
    );
    assert_eq!(pt(&engine, thopter), (2, 2));
}
