//! `cards/artifacts/.../wolfhunter_s_quiver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wolfhunter_s_quiver() -> CardIndex {
    card_index("f1ebccc2-d12a-4440-8a73-86c1bc901feb")
}

fn kessig_prowler() -> CardIndex {
    card_index("d2aff0ea-5474-4329-ae6a-80ee4908ee8d")
}

/// Grants both ``{T}: 1 damage to any target`` and
/// ``{T}: 3 damage to target Werewolf creature`` (which refuses non-Werewolves).
#[test]
fn wolfhunter_s_quiver_grants_one_damage_ping_and_three_damage_werewolf_shot() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                wolfhunter_s_quiver(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[kessig_prowler(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let werewolf = on_battlefield(&engine, p1, kessig_prowler()).expect("Kessig Prowler on board");
    let non_werewolf = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    let ping_any = baylee_engine::choice::granted_ability(0);
    let ping_wolf = baylee_engine::choice::granted_ability(1);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, wolfhunter_s_quiver(), 0);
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

    // Granted ability 0: {T} deals 1 damage to any target (ping p1).
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ogre,
                ability_index: ping_any,
            },
        )
        .unwrap();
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
    assert_eq!(engine.state().players[1].life, 19);

    // Next p0 turn: granted ability 1 targets only Werewolf creatures and deals 3 damage.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ogre,
                ability_index: ping_wolf,
            },
        )
        .unwrap();
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Werewolf targets, got {:?}", engine.pending());
    };
    assert!(options.contains(&werewolf));
    assert!(!options.contains(&non_werewolf));
    assert!(player_options.is_empty());

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![werewolf],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(werewolf).unwrap().zone,
        Zone::Graveyard
    );
}
