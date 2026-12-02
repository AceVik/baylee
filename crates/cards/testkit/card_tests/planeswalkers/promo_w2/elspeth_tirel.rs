//! `cards/sets/2010/src/som/elspeth_tirel.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn elspeth_tirel() -> CardIndex {
    card_index("5f815e69-fdd6-4186-9317-25f5c7e0b08e")
}

#[test]
fn elspeth_tirel_gains_life_per_creature_makes_soldiers_and_destroys_other_nontokens() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_080, forest())
        .battlefield(
            0,
            &[elspeth_tirel(), llanowar_elves(), forest(), sol_ring()],
        )
        .battlefield(1, &[gray_ogre(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elspeth = on_battlefield(&engine, p0, elspeth_tirel()).expect("Elspeth deployed");

    // -2 creates three 1/1 white Soldier creature tokens.
    activate(&mut engine, p0, elspeth_tirel(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elspeth, CounterKind::Loyalty), 2);
    assert_eq!(tokens_of(&engine, p0).len(), 3);

    // +2 gains 1 life for each creature you control (Elves + 3 Soldiers = 4).
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, elspeth_tirel(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elspeth, CounterKind::Loyalty), 4);
    assert_eq!(engine.state().players[0].life, 24);

    // -5 destroys all other permanents except lands and tokens (Elspeth herself survives).
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, elspeth, 2);
    activate(&mut engine, p0, elspeth_tirel(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, elspeth_tirel()).is_some());
    assert!(on_battlefield(&engine, p0, forest()).is_some());
    assert!(on_battlefield(&engine, p1, plains()).is_some());
    assert_eq!(tokens_of(&engine, p0).len(), 3);
    assert!(in_graveyard(&engine, p0, llanowar_elves()).is_some());
    assert!(in_graveyard(&engine, p0, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}
