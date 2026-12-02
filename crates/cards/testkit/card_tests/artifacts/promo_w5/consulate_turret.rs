//! `cards/artifacts/.../consulate_turret.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn consulate_turret() -> CardIndex {
    card_index("14d71432-c2e6-4c81-92ef-cf98e1fcf5f8")
}

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

/// `{T}` adds `{E}`, and once at 3+ energy `{T}, Pay {E}{E}{E}` deals 2 damage
/// to target player or planeswalker (not a creature).
#[test]
fn consulate_turret_accumulates_energy_and_fires_at_player_or_planeswalker() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[consulate_turret()])
        .battlefield(1, &[chandra_the_firebrand(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let turret = on_battlefield(&engine, p0, consulate_turret()).expect("Turret on board");
    let chandra = on_battlefield(&engine, p1, chandra_the_firebrand()).expect("Chandra on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    // Charge 3 energy over 3 turns.
    for expected in 1_u32..=3 {
        if expected > 1 {
            assert!(walk_to_own_main(&mut engine, p1));
            assert!(walk_to_own_main(&mut engine, p0));
        }
        assert!(!ability_offered(&engine, turret, 1));
        activate(&mut engine, p0, consulate_turret(), 0);
        pass_until(&mut engine, stack_is_empty);
        assert_eq!(engine.state().players[0].energy, expected);
    }

    // Fourth p0 turn: fire 2 damage at Chandra (creatures excluded from target options).
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, consulate_turret(), 1);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Turret targets");
    };
    assert!(options.contains(&chandra));
    assert!(!options.contains(&giant));
    assert!(player_options.contains(&p1));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![chandra],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].energy, 0);
    assert_eq!(counters_on(&engine, chandra, CounterKind::Loyalty), 1);
}
