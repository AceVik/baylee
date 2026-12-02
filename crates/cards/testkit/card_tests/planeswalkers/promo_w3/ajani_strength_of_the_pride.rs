//! `crates/cards/sets/2019/src/m20/ajani_strength_of_the_pride.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("c3974ec7-7af0-4b65-baf6-4c1c4fe8a5c4")
}

#[test]
fn ajani_strength_of_the_pride_lifegain_and_pridemate_token() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let pridemate = tokens[0];
    assert_eq!(pt(&engine, pridemate), (2, 2));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    // 2 creatures (elf + pridemate) + 1 planeswalker (Ajani) = 3 life gained, triggering Pridemate.
    assert_eq!(engine.state().players[0].life, 23);
    assert_eq!(counters_on(&engine, pridemate, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, pridemate), (3, 3));
}

#[test]
fn ajani_strength_of_the_pride_zero_exiles_at_threshold_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .battlefield(1, &[sol_ring(), gray_ogre(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    engine.dev_state_mut(p0).unwrap().players[0].life = 34;

    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, card()).is_some());
    assert!(on_battlefield(&engine, p1, sol_ring()).is_some());
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());

    cross_into_the_next_own_main(&mut engine, p0);
    engine.dev_state_mut(p0).unwrap().players[0].life = 35;
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, card()).is_none());
    assert!(on_battlefield(&engine, p1, sol_ring()).is_none());
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_none());
    assert!(on_battlefield(&engine, p1, plains()).is_some());
}
