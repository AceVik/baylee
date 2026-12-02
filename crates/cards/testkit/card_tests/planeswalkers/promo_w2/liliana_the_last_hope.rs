//! `cards/sets/2016/src/emn/liliana_the_last_hope.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn liliana_the_last_hope() -> CardIndex {
    card_index("64a9a6b4-26b5-4d23-be86-85c54e9c4727")
}

#[test]
fn liliana_the_last_hope_shrinks_until_next_turn_raises_dead_and_spawns_zombies() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_180, forest())
        .battlefield(0, &[liliana_the_last_hope()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let liliana =
        on_battlefield(&engine, p0, liliana_the_last_hope()).expect("Liliana deployed");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");

    // +1 gives -2/-1 until your next turn.
    activate(&mut engine, p0, liliana_the_last_hope(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, liliana, CounterKind::Loyalty), 4);
    assert_eq!(pt(&engine, ogre), (0, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, ogre), (0, 1));

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, ogre), (2, 2));

    // -2 mills two cards, then returns a creature card from your graveyard to hand.
    let milled_elf = hand_to_library_top(&mut engine, p0, llanowar_elves());
    activate(&mut engine, p0, liliana_the_last_hope(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("stopped on ChooseCards")
    };
    assert!(options.contains(&milled_elf));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![milled_elf],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, llanowar_elves()).is_some());

    // -7 emblem creates X = 2 + Zombies_you_control 2/2 black Zombies at your end step.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, liliana, 5);
    activate(&mut engine, p0, liliana_the_last_hope(), 2);
    pass_until(&mut engine, stack_is_empty);

    // End of p0's turn: 0 Zombies controlled -> creates 2 Zombies.
    reach_their_main_phase(&mut engine, p1);
    let wave1 = tokens_of(&engine, p0);
    assert_eq!(wave1.len(), 2);
    assert_eq!(pt(&engine, wave1[0]), (2, 2));
    let z_chars = engine.state().object(wave1[0]).unwrap().characteristics();
    assert!(z_chars.colors.contains(baylee_core::color::Color::Black));
    assert!(
        z_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ZOMBIE)
    );

    // Opponent's end step does not trigger; next own end step creates 2 + 2 = 4 more (6 total).
    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(tokens_of(&engine, p0).len(), 2);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(tokens_of(&engine, p0).len(), 6);
}
