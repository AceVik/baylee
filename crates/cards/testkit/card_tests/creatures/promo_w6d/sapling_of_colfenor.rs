//! Behavioral tests for Sapling of Colfenor.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sapling_of_colfenor() -> CardIndex {
    card_index("0c1e2bb8-0629-466c-b435-c4c71cdc755d")
}

#[test]
fn sapling_of_colfenor_gains_toughness_loses_power_and_draws_creature_card() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sapling_of_colfenor()])
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sapling = on_battlefield(&engine, p0, sapling_of_colfenor()).expect("sapling on board");
    let opp_elem = on_battlefield(&engine, p1, earth_elemental()).expect("opp elemental");
    assert!(keywords(&engine, sapling).contains(KeywordSet::INDESTRUCTIBLE));

    // Seed Earth Elemental (4/5) on top of p0's library so Sapling reveals it on attack.
    hand_to_library_top(&mut engine, p0, earth_elemental());
    let lib_before = library_size(&engine, p0);

    let _ = attack_and_collect_blocks(&mut engine, sapling, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_elem, sapling)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    // Earth Elemental (4/5) went to hand; gained 5 life, lost 4 life -> 21 life; survives block.
    assert!(on_battlefield(&engine, p0, sapling_of_colfenor()).is_some());
    assert!(in_hand(&engine, p0, earth_elemental()).is_some());
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(engine.state().players[0].life, 21);

    // Next own attack reveals a Forest (noncreature): no life change and library unchanged.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.active == p0
    });
    let sapling_again = on_battlefield(&engine, p0, sapling_of_colfenor()).expect("still on board");
    let lib_before_second = library_size(&engine, p0);
    let _ = attack_and_collect_blocks(&mut engine, sapling_again, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(library_size(&engine, p0), lib_before_second);
    assert_eq!(engine.state().players[0].life, 21);
}
