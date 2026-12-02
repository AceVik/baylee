#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_lancer() -> CardIndex {
    card_index("fd6ffa00-170b-46d2-810a-f255de62b9d7")
}

#[test]
fn arcbound_lancer_strikes_first_in_combat_and_modulars_four() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                ornithopter(),
            ],
        )
        .hand(0, &[arcbound_lancer()])
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_lancer());
    pass_until(&mut engine, stack_is_empty);

    let lancer = on_battlefield(&engine, p0, arcbound_lancer()).unwrap();
    assert!(keywords(&engine, lancer).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(counters_on(&engine, lancer, CounterKind::P1P1), 4);
    assert_eq!(pt(&engine, lancer), (4, 4));

    // Next turn attack: 4/4 First Strike kills blocking 3/3 Hill Giant before it deals combat damage back.
    assert!(walk_to_own_main(&mut engine, p0));
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    let _ = attack_and_collect_blocks(&mut engine, lancer, p1);
    legends_kit::block(&mut engine, &[(giant, lancer)]);
    legends_kit::through_combat(&mut engine);

    assert!(in_graveyard(&engine, p1, hill_giant()).is_some());
    assert!(on_battlefield(&engine, p0, arcbound_lancer()).is_some());
    assert_eq!(engine.state().object(lancer).unwrap().damage, 0);

    kill(&mut engine, lancer);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 4);
}
