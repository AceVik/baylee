//! `cards/sets/2026-q4/src/fra/hexhaven_dueling_arena.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn hexhaven_dueling_arena() -> CardIndex {
    card_index("2cc075da-f79b-4050-84eb-2c1b9a30260c")
}

fn goblin_glasswright() -> CardIndex {
    card_index("23c3de07-8aa2-48e9-848c-50b5a40bd133")
}

fn spend_prepared_cast(engine: &mut Engine<RegistryLookup>, seat: PlayerId, creature: ObjectId) {
    float_mana(engine, seat, ManaColor::Red, 1);
    engine
        .apply(
            seat,
            PlayerAction::ActivateAbility {
                source: creature,
                ability_index: baylee_engine::choice::PREPARED_CAST,
            },
        )
        .unwrap();
    pass_until(engine, stack_is_empty);
}

#[test]
fn hexhaven_dueling_arena_taps_for_c_and_prepares_an_attacker_at_sorcery_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_280, forest())
        .battlefield(0, &[hexhaven_dueling_arena()])
        .hand(0, &[goblin_glasswright(), goblin_glasswright()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let arena = on_battlefield(&engine, p0, hexhaven_dueling_arena()).expect("arena deployed");
    activate(&mut engine, p0, hexhaven_dueling_arena(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    for _ in 0..2 {
        float_mana(&mut engine, p0, ManaColor::Red, 1);
        float_mana(&mut engine, p0, ManaColor::Colorless, 1);
        cast_with_floating(&mut engine, p0, goblin_glasswright());
        pass_until(&mut engine, stack_is_empty);
    }
    let glasswrights = all_on_battlefield(&engine, p0, goblin_glasswright());
    let (attacker, stay_home) = (glasswrights[0], glasswrights[1]);
    for creature in [attacker, stay_home] {
        spend_prepared_cast(&mut engine, p0, creature);
    }
    assert_eq!(tokens_of(&engine, p0).len(), 2);

    // Attack with `attacker` only; verify ab1 is disallowed during combat, then legal in M2.
    cross_into_the_next_own_main(&mut engine, p0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    float_mana(&mut engine, p0, ManaColor::Colorless, 2);
    assert!(!priority_offer(&engine).abilities.contains(&(arena, 1)));

    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.state().turn.phase, Phase::SecondMain)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    float_mana(&mut engine, p0, ManaColor::Colorless, 2);
    activate(&mut engine, p0, hexhaven_dueling_arena(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&attacker));
    assert!(!options.contains(&stay_home));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![attacker],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    assert!(ability_offered(
        &engine,
        attacker,
        baylee_engine::choice::PREPARED_CAST
    ));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: attacker,
                ability_index: baylee_engine::choice::PREPARED_CAST,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 3);
}

#[test]
fn hexhaven_dueling_arena_prepares_any_creature_at_instant_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_281, forest())
        .battlefield(0, &[hexhaven_dueling_arena()])
        .hand(0, &[goblin_glasswright()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let arena = on_battlefield(&engine, p0, hexhaven_dueling_arena()).expect("arena deployed");
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    cast_with_floating(&mut engine, p0, goblin_glasswright());
    pass_until(&mut engine, stack_is_empty);
    let glasswright = on_battlefield(&engine, p0, goblin_glasswright()).expect("creature resolved");

    spend_prepared_cast(&mut engine, p0, glasswright);
    assert_eq!(tokens_of(&engine, p0).len(), 1);

    // Opponent's turn: ab1 is unavailable, while ab2 activates at instant speed without attacking.
    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);
    assert!(!ability_offered(&engine, arena, 1));
    activate(&mut engine, p0, hexhaven_dueling_arena(), 2);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&glasswright));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![glasswright],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    assert!(ability_offered(
        &engine,
        glasswright,
        baylee_engine::choice::PREPARED_CAST
    ));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: glasswright,
                ability_index: baylee_engine::choice::PREPARED_CAST,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 2);
}
