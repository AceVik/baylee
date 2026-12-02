//! `cards/sets/2026-q4/src/fra/room_of_refuge.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn room_of_refuge() -> CardIndex {
    card_index("27d5b2eb-94fe-45fb-806c-354044de7ba5")
}

#[test]
fn room_of_refuge_chooses_color_enters_tapped_makes_chosen_and_pumps_at_sorcery_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_250, forest())
        .battlefield(0, &[llanowar_elves()])
        .hand(0, &[room_of_refuge()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("elves deployed");
    let land = play_land(&mut engine, p0, room_of_refuge());

    let Pending::ChooseColor { player, options } = engine.pending().clone() else {
        panic!("expected ChooseColor on entry, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert!(!options.contains(&ManaColor::Colorless));
    assert!(options.contains(&ManaColor::Green));
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    assert!(entered_tapped(&engine, land));

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, land));

    activate(&mut engine, p0, room_of_refuge(), 0);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
    assert_eq!(engine.state().players[0].mana_pool.total(), 1);
    assert!(is_tapped(&engine, land));

    // Untap on next own main, then check sorcery-speed restriction on opponent's turn.
    cross_into_the_next_own_main(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    float_mana(&mut engine, p0, ManaColor::Colorless, 5);
    assert!(!ability_offered(&engine, land, 1));

    // Back on p0's main phase: {4} is short; {5} activates and puts two +1/+1 counters on elves.
    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);
    assert!(!priority_offer(&engine).abilities.contains(&(land, 1)));

    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    activate(&mut engine, p0, room_of_refuge(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&elves));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, room_of_refuge()).is_some());
    assert!(on_battlefield(&engine, p0, room_of_refuge()).is_none());
    assert_eq!(counters_on(&engine, elves, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, elves), (3, 3));
}
