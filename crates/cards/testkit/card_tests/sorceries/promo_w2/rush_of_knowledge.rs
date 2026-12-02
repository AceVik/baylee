//! `Rush of Knowledge` (`SCG`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rush_of_knowledge() -> CardIndex {
    card_index("34282c99-68ef-4855-b683-7bb205fa6374")
}

/// `Rush of Knowledge` draws cards equal to the greatest mana value among
/// permanents you control (ignoring higher-MV permanents your opponent
/// controls, and drawing 0 if all your permanents have MV 0).
#[test]
fn rush_of_knowledge_draws_greatest_mv_among_your_permanents() {
    let p0 = PlayerId::new(0);

    // P0 controls MV 5 Fangren Hunter + MV 0 Islands; P1 controls MV 7 Gargoyle -> draws 5.
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                fangren_hunter(),
            ],
        )
        .battlefield(1, &[darksteel_gargoyle()])
        .hand(0, &[rush_of_knowledge()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, rush_of_knowledge());
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        library_size(&engine, p0),
        lib_before - 5,
        "greatest MV among P0's permanents is 5 (ignores opponent's MV 7)"
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 5);

    // Only MV 0 lands on P0's board -> draws 0.
    let mut zero = Duel::new(SEED, island())
        .battlefield(0, &[island(); 5])
        .battlefield(1, &[darksteel_gargoyle()])
        .hand(0, &[rush_of_knowledge()])
        .start();
    keep_mulligans(&mut zero);
    reach_main_phase(&mut zero, p0);

    let lib_zero = library_size(&zero, p0);
    cast_from_hand(&mut zero, p0, rush_of_knowledge());
    pass_until(&mut zero, |e| at_rest(e, p0));

    assert_eq!(library_size(&zero, p0), lib_zero);
    assert!(zero.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
}
