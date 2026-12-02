//! `cards/sets/2013/src/psdc/garruk_caller_of_beasts.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn garruk_caller_of_beasts() -> CardIndex {
    card_index("8e2fbc26-5373-4fd7-8e9e-41af5bb9ff18")
}

#[test]
fn garruk_caller_of_beasts_reveals_creatures_drops_green_and_emblem_tutors_on_cast() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_100, forest())
        .battlefield(0, &[garruk_caller_of_beasts()])
        .hand(
            0,
            &[llanowar_elves(), gray_ogre(), serra_angel(), gray_ogre()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let garruk = on_battlefield(&engine, p0, garruk_caller_of_beasts()).expect("Garruk deployed");
    let top_elf = hand_to_library_top(&mut engine, p0, llanowar_elves());
    let top_angel = hand_to_library_top(&mut engine, p0, serra_angel());

    // +1 reveals top 5, puts all creature cards into hand (2 here), bottoms the 3 Forests.
    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, garruk_caller_of_beasts(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || stack_is_empty(e)
    });
    if let Pending::Arrange { cards, .. } = engine.pending().clone() {
        assert_eq!(cards.len(), 3);
        engine
            .apply(p0, PlayerAction::Arrange { piles: vec![cards] })
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, llanowar_elves()).is_some());
    assert!(in_hand(&engine, p0, serra_angel()).is_some());
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert_ne!(top_elf, top_angel);

    // -3 puts a green creature card from hand onto the battlefield (not Red/White).
    cross_into_the_next_own_main(&mut engine, p0);
    let hand_elf = in_hand(&engine, p0, llanowar_elves()).expect("elf in hand");
    let hand_ogre = in_hand(&engine, p0, gray_ogre()).expect("ogre in hand");
    activate(&mut engine, p0, garruk_caller_of_beasts(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseCards, got {:?}", engine.pending());
    };
    assert!(options.contains(&hand_elf));
    assert!(!options.contains(&hand_ogre));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hand_elf],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());

    // -7 emblem: casting a creature spell tutors another creature from library to battlefield.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, garruk, 5);
    let tutor_angel = hand_to_library_top(&mut engine, p0, serra_angel());
    activate(&mut engine, p0, garruk_caller_of_beasts(), 2);
    pass_until(&mut engine, stack_is_empty);

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    cast_from_hand(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("stopped on SearchLibrary")
    };
    assert!(options.contains(&tutor_angel));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![tutor_angel],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, serra_angel()).is_some());
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
}
