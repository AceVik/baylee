//! `cards/sets/2009/src/zen/nissa_revane.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn nissa_revane() -> CardIndex {
    card_index("113fc13a-6df9-4eed-b9d4-002a85a036a1")
}

#[test]
fn nissa_revane_fetches_chosen_gains_life_per_elf_and_swarms_elves() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_200, forest())
        .battlefield(0, &[nissa_revane(), llanowar_elves()])
        .hand(0, &[llanowar_elves(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let nissa = on_battlefield(&engine, p0, nissa_revane()).expect("Nissa deployed");

    // +1 (first) searches library specifically for Nissa's Chosen (none in deck -> shuffles cleanly).
    activate(&mut engine, p0, nissa_revane(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        assert!(options.is_empty());
        engine
            .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, nissa, CounterKind::Loyalty), 3);

    // +1 (second) gains 2 life for each Elf you control (1 Llanowar Elves -> +2 life).
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, nissa_revane(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, nissa, CounterKind::Loyalty), 4);
    assert_eq!(engine.state().players[0].life, 22);

    // -7 searches library for any number of Elf creature cards (not Gray Ogre).
    cross_into_the_next_own_main(&mut engine, p0);
    let extra_elf = hand_to_library_top(&mut engine, p0, llanowar_elves());
    let non_elf = hand_to_library_top(&mut engine, p0, gray_ogre());
    add_loyalty(&mut engine, p0, nissa, 3);
    activate(&mut engine, p0, nissa_revane(), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Elf search, got {:?}", engine.pending());
    };
    assert!(options.contains(&extra_elf));
    assert!(!options.contains(&non_elf));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![extra_elf],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(all_on_battlefield(&engine, p0, llanowar_elves()).len(), 2);
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_none());
}
