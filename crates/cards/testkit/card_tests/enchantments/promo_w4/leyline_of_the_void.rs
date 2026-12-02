//! Behavioral test for `cards/enchantments/mv_4/leyline_of_the_void.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leyline_of_the_void() -> CardIndex {
    card_index("f4e32fc1-1b8d-441e-8e76-71f19f98e925")
}

#[test]
fn leyline_of_the_void_exiles_cards_entering_opponents_graveyard_from_anywhere() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[leyline_of_the_void(), shock()])
        .battlefield(0, &[mountain()])
        .battlefield(1, &[llanowar_elves(), mountain()])
        .hand(
            1,
            &[
                shock(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    settle_leyline_start(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    // 1. Destroy opponent's creature: goes to exile instead of opponent's graveyard.
    //    P0's own Shock still goes to P0's graveyard.
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    cast_from_hand(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_graveyard(&engine, p0, shock()).is_some(),
        "your own graveyard is unaffected"
    );
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_none());
    assert!(in_exile(&engine, p1, llanowar_elves()).is_some());

    // 2. P1 casts Shock on Turn 2 (spell resolution from stack) and discards at cleanup -> exiled.
    next_turn_main(&mut engine, p1);
    cast_from_hand(&mut engine, p1, shock());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, shock()).is_none());
    assert!(in_exile(&engine, p1, shock()).is_some());

    // P1 had 8 cards after Turn 2 draw - 1 Shock = 7; set up extra draw by putting 8 Plains in
    // P1 hand above -> 9 - 1 = 8 -> P1 discards 1 at cleanup, and Leyline exiles it instead.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 || matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    if matches!(engine.pending(), Pending::DiscardChoice { .. }) {
        let p1_plains = in_hand(&engine, p1, plains()).unwrap();
        engine
            .apply(
                p1,
                PlayerAction::ChooseObjects {
                    objects: vec![p1_plains],
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| e.state().turn.number >= 3);
        assert!(in_exile(&engine, p1, plains()).is_some());
    }
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        0
    );
}
