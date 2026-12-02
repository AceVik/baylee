//! `cards/artifacts/.../dynavolt_tower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dynavolt_tower() -> CardIndex {
    card_index("59f56dd9-cc82-4f0d-a522-0d8ed274fa40")
}

/// Gains `{E}{E}` whenever you cast an instant or sorcery spell (ignoring
/// creatures and opponent instants), and pays `{T}`, `{E}{E}{E}{E}{E}` for 3
/// damage to any target.
#[test]
fn dynavolt_tower_charges_two_per_instant_or_sorcery_and_bolts_any_target() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                dynavolt_tower(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(
            0,
            &[
                lightning_bolt(),
                lightning_bolt(),
                lightning_bolt(),
                gray_ogre(),
            ],
        )
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tower = on_battlefield(&engine, p0, dynavolt_tower()).expect("Tower on board");

    // Casting a creature spell (Gray Ogre) gives 0 energy.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 0);

    // Opponent casting Lightning Bolt gives p0 0 energy.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 0);

    // Back on p0 turn: cast three Lightning Bolts -> +6 {E}, then pay 5 {E} to deal 3 damage.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    for _ in 0..3 {
        cast_with_floating(&mut engine, p0, lightning_bolt());
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p1],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(engine.state().players[0].energy, 6);
    assert_eq!(engine.state().players[1].life, 11);

    activate(&mut engine, p0, dynavolt_tower(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, tower));
    assert_eq!(engine.state().players[0].energy, 1);
    assert_eq!(engine.state().players[1].life, 8);
}
