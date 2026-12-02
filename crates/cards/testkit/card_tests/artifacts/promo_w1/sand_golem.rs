#[allow(clippy::wildcard_imports)]
use super::*;

fn sand_golem() -> CardIndex {
    card_index("0f9b78ca-1556-4157-a91c-55276fd78127")
}

fn skull_fracture() -> CardIndex {
    card_index("3384606b-7724-4584-89fa-fbe006d5de1f")
}

fn scrabbling_claws() -> CardIndex {
    card_index("4538ec2c-867e-412b-b6e3-a57f8e29ba84")
}

#[test]
fn sand_golem_discarded_by_opponent_returns_at_end_step_with_p1p1_counter() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[sand_golem()])
        .battlefield(1, &[swamp()])
        .hand(1, &[skull_fracture()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let golem = in_hand(&engine, p0, sand_golem()).unwrap();
    cast_from_hand(&mut engine, p1, skull_fracture());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![golem],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Still in graveyard during main phase until the beginning of the next end step.
    assert!(in_graveyard(&engine, p0, sand_golem()).is_some());

    assert!(walk_to_own_main(&mut engine, p0));
    let returned = on_battlefield(&engine, p0, sand_golem()).unwrap();
    assert_eq!(counters_on(&engine, returned, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, returned), (4, 4));
}

#[test]
fn sand_golem_self_discard_or_exile_before_end_step_does_not_return() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[swamp(), scrabbling_claws()])
        .hand(0, &[skull_fracture(), sand_golem(), sand_golem()])
        .battlefield(1, &[swamp()])
        .hand(1, &[skull_fracture()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1) Discarded by own spell -> never triggers / never returns.
    let self_golem = in_hand(&engine, p0, sand_golem()).unwrap();
    cast_from_hand(&mut engine, p0, skull_fracture());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![self_golem],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    assert!(in_graveyard(&engine, p0, sand_golem()).is_some());
    assert!(on_battlefield(&engine, p0, sand_golem()).is_none());

    // 2) Discarded by opponent's spell, then exiled from graveyard before end step -> stays exiled.
    let second_golem = in_hand(&engine, p0, sand_golem()).unwrap();
    cast_from_hand(&mut engine, p1, skull_fracture());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![second_golem],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1 passes priority in FirstMain; P0 cracks Scrabbling Claws' {T} ability targeting P0.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    activate(&mut engine, p0, scrabbling_claws(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    let _ = pass_to_card_choice(&mut engine);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![second_golem],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(walk_to_own_main(&mut engine, p0));
    assert!(
        on_battlefield(&engine, p0, sand_golem()).is_none(),
        "exiled Sand Golem no longer returns at end step"
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&second_golem)
    );
}
