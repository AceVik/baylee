//! Urza's Tome behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn urza_s_tome() -> CardIndex {
    card_index("4734b73e-104c-4b25-ab52-0145f361c9d1")
}

fn renegade_map() -> CardIndex {
    card_index("f8506acb-3fc5-4fdf-8304-586843db6cfd")
}

#[test]
fn urzas_tome_draws_and_skips_discard_only_by_exiling_historic_from_graveyard() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[urza_s_tome(), island(), island(), island()])
        .hand(0, &[renegade_map(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let map = hand_to_graveyard(&mut engine, p0, renegade_map());
    let giant = hand_to_graveyard(&mut engine, p0, hill_giant());
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    // Activate {3}, {T}: draw 1, exile historic Renegade Map instead of discarding.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, urza_s_tome(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected ChooseCards for historic exile, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&map));
    assert!(!options.contains(&giant), "nonhistoric card excluded");

    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![map] })
        .expect("exile historic card from graveyard");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(map).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    // With no historic card left in graveyard, player must discard 1 after drawing 1.
    assert!(walk_to_own_main(&mut engine, p0));
    let hand_before_second = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, urza_s_tome(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let discard_opt = match engine.pending().clone() {
        Pending::ChooseCards {
            options,
            prompt: ChoicePrompt::Discard,
            min: 1,
            max: 1,
            ..
        } => options[0],
        other => panic!("expected mandatory Discard prompt, got {other:?}"),
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard_opt],
            },
        )
        .expect("discard a card");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_second
    );
}
