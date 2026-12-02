#[allow(clippy::wildcard_imports)]
use super::*;

fn ravaging_riftwurm() -> CardIndex {
    card_index("a71448ce-8d57-418e-b862-bd526726074d")
}

#[test]
fn ravaging_riftwurm_vanishing_two_sacrifices_on_second_upkeep() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[ravaging_riftwurm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, ravaging_riftwurm());
    if matches!(engine.pending(), Pending::YesNo { .. }) {
        engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    } else if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Normal);
        engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    let wurm = on_battlefield(&engine, p0, ravaging_riftwurm()).expect("Riftwurm out");
    assert_eq!(pt(&engine, wurm), (6, 6));
    assert_eq!(counters_on(&engine, wurm, CounterKind::Time), 2);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert!(on_battlefield(&engine, p0, ravaging_riftwurm()).is_some());
    assert_eq!(counters_on(&engine, wurm, CounterKind::Time), 1);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, p0, ravaging_riftwurm()).is_some());
}

#[test]
fn ravaging_riftwurm_kicked_enters_with_five_time_counters() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 7])
        .hand(0, &[ravaging_riftwurm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, ravaging_riftwurm());
    match engine.pending().clone() {
        Pending::YesNo { .. } => {
            engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        }
        Pending::ChooseCastMode { .. } => {
            let slot = choose_cast_kind(&engine, CastModeKind::Kicked);
            engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
        }
        other => panic!("expected Kicker choice, got {other:?}"),
    }
    pass_until(&mut engine, stack_is_empty);

    let wurm = on_battlefield(&engine, p0, ravaging_riftwurm()).expect("kicked Riftwurm out");
    assert_eq!(counters_on(&engine, wurm, CounterKind::Time), 5);
}
