//! Behavioral test for `cards/enchantments/auras/mv_3/shielding_plax.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shielding_plax() -> CardIndex {
    card_index("e9bdb194-745d-4abb-9312-a65a68c40a18")
}

#[test]
fn shielding_plax_draws_and_blocks_opponent_spells_and_abilities_but_not_yours() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), island(), grizzly_bears()],
        )
        .hand(0, &[shielding_plax(), giant_growth()])
        .battlefield(1, &[mountain(), prodigal_sorcerer()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());
    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    let isl = on_battlefield(&engine, p0, island()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: isl })
        .unwrap();
    cast_with_floating(&mut engine, p0, shielding_plax());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        hand_count(&engine, p0),
        2,
        "ETB drew 1 card (1 Giant Growth + 1 drawn)"
    );

    // Controller P0 CAN still target enchanted Bears with Giant Growth.
    cast_from_hand(&mut engine, p0, giant_growth());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (5, 5));

    // Opponent P1 CANNOT target Bears with Shock spell OR Prodigal Sorcerer's activated ability.
    next_turn_main(&mut engine, p1);
    cast_from_hand(&mut engine, p1, shock());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock target prompt");
    };
    assert!(
        !options.contains(&bears),
        "opponent's spell cannot target Bears"
    );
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

    let sorcerer = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    let ping = granted_ability_on(&engine, sorcerer).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: sorcerer,
                ability_index: ping,
            },
        )
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Sorcerer ping target prompt");
    };
    assert!(
        !options.contains(&bears),
        "opponent's ability cannot target Bears"
    );
}
