#[allow(clippy::wildcard_imports)]
use super::*;

fn clearwater_goblet() -> CardIndex {
    card_index("ffecd3e8-aa28-41a1-8154-a54ae3ce8016")
}

#[test]
fn clearwater_goblet_sunbursts_four_colors_and_may_gain_life_each_upkeep() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), swamp(), mountain(), mountain()])
        .hand(0, &[clearwater_goblet()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, clearwater_goblet());
    pass_until(&mut engine, stack_is_empty);

    let goblet = on_battlefield(&engine, p0, clearwater_goblet()).unwrap();
    assert_eq!(
        counters_on(&engine, goblet, CounterKind::Charge),
        4,
        "paid W+U+B+R+R -> 4 distinct colors"
    );

    // Next upkeep: decline the optional life gain.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(legends_kit::life(&engine, p0), 20);

    // Following upkeep: accept to gain 4 life.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(legends_kit::life(&engine, p0), 24);
}
