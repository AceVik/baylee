//! Tests for `Inexorable Tide` (`40ec0a47-badf-4074-b0a8-749bb7c17b95`).
use super::*;

fn inexorable_tide() -> CardIndex {
    card_index("40ec0a47-badf-4074-b0a8-749bb7c17b95")
}

fn khalni_heart_expedition() -> CardIndex {
    card_index("be6155de-c5b2-415c-ad83-142f9926462a")
}

#[test]
fn inexorable_tide_proliferates_counters_on_spell_cast() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(622, island())
        .battlefield(
            0,
            &[
                inexorable_tide(),
                khalni_heart_expedition(),
                hexdrinker(),
                mountain(),
                plains(),
            ],
        )
        .hand(0, &[plains(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let quest = on_battlefield(&engine, p0, khalni_heart_expedition()).unwrap();
    let snake = on_battlefield(&engine, p0, hexdrinker()).unwrap();

    // Place 1 quest counter (Landfall) and 1 level counter (Hexdrinker {1}).
    let land = in_hand(&engine, p0, plains()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    tap_all_mana_but(&mut engine, p0, Some(mountain()));
    activate(&mut engine, p0, hexdrinker(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        counters_on(&engine, quest, baylee_cards_dsl::counters::QUEST),
        1
    );
    assert_eq!(counters_on(&engine, snake, CounterKind::Level), 1);

    // Casting Shock triggers Inexorable Tide -> proliferate both counters!
    cast_from_hand(&mut engine, p0, shock());
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Proliferate ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::Proliferate);
    assert!(options.contains(&quest));
    assert!(options.contains(&snake));
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: options })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        counters_on(&engine, quest, baylee_cards_dsl::counters::QUEST),
        2
    );
    assert_eq!(counters_on(&engine, snake, CounterKind::Level), 2);
}
