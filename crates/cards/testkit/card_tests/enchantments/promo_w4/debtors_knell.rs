//! Behavioral test for `cards/enchantments/mv_7/debtors_knell.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn debtors_knell() -> CardIndex {
    card_index("a9ff368b-5208-4ada-bb99-eccbf8eaea28")
}

#[test]
fn debtors_knell_reanimates_target_creature_from_opponents_graveyard_under_your_control() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[debtors_knell()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    bury(&mut engine, &[opp_angel]);
    assert!(in_graveyard(&engine, p1, serra_angel()).is_some());

    // Advance to P0's next upkeep; Debtors' Knell targets Serra Angel in P1's graveyard.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let gy_angel = in_graveyard(&engine, p1, serra_angel()).unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Debtors' Knell target prompt");
    };
    assert!(options.contains(&gy_angel));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![gy_angel],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let reanimated = on_battlefield(&engine, p0, serra_angel())
        .expect("Serra Angel returned under Debtors' Knell controller's control");
    assert_eq!(engine.state().object(reanimated).unwrap().owner, p1);
    assert!(in_graveyard(&engine, p1, serra_angel()).is_none());
}
