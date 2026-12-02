#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_crusher() -> CardIndex {
    card_index("ee496b34-d8e0-482a-a2c2-3122ea376da0")
}

#[test]
fn arcbound_crusher_grows_on_other_artifacts_tramples_and_transfers_all_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest(), ornithopter()])
        .hand(0, &[arcbound_crusher(), ornithopter()])
        .battlefield(1, &[llanowar_elves()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let existing_thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    // Enters with Modular 1 only (its own entry does not trigger "another artifact").
    cast_from_hand(&mut engine, p0, arcbound_crusher());
    pass_until(&mut engine, stack_is_empty);
    let crusher = on_battlefield(&engine, p0, arcbound_crusher()).unwrap();
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 1);

    // P0 casts another artifact -> +1/+1 counter (2/2).
    cast_from_hand(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 2);

    // P1 casts an artifact -> +1/+1 counter (3/3).
    reach_their_main_phase(&mut engine, p1);
    cast_with_floating(&mut engine, p1, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 3);

    // Next P0 combat: 3/3 Trample blocked by 1/1 Llanowar Elves deals 2 trample damage.
    advance_to_next_own_main(&mut engine, p0);
    assert!(keywords(&engine, crusher).contains(KeywordSet::TRAMPLE));
    let _ = attack_and_collect_blocks(&mut engine, crusher, p1);
    legends_kit::block(&mut engine, &[(elves, crusher)]);
    loop {
        pass_until(&mut engine, |e| {
            e.state().turn.phase == Phase::SecondMain
                || matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        if let Pending::ChooseNumber { player, min, .. } = engine.pending().clone() {
            engine
                .apply(player, PlayerAction::ChooseNumber(min))
                .unwrap();
        } else {
            break;
        }
    }
    assert_eq!(legends_kit::life(&engine, p1), 18);

    // Dying transfers all 3 +1/+1 counters (not just printed Modular 1) via Modular.
    kill(&mut engine, crusher);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, existing_thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, existing_thopter, CounterKind::P1P1), 3);
}
