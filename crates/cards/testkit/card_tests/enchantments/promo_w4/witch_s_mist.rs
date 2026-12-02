//! Behavioral test for `cards/enchantments/mv_3/witch_s_mist.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn witch_s_mist() -> CardIndex {
    card_index("4327225e-140f-45a4-a56f-dcf472f6c062")
}

#[test]
fn witch_s_mist_destroys_only_creatures_dealt_damage_this_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[witch_s_mist(), swamp(), swamp(), swamp(), mountain()])
        .hand(0, &[shock()])
        .battlefield(1, &[serra_angel(), earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mist = on_battlefield(&engine, p0, witch_s_mist()).unwrap();
    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    // Tap three Swamps: neither creature has taken damage yet, so Witch's Mist has no targets.
    for s in all_on_battlefield(&engine, p0, swamp()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: s })
            .unwrap();
    }
    assert!(
        !ability_offered(&engine, mist, 0),
        "no creature was dealt damage this turn"
    );

    // Shock deals 2 damage to 4/4 Serra Angel (nonlethal); Witch's Mist can now destroy only Angel.
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(ability_offered(&engine, mist, 0));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: mist,
                ability_index: 0,
            },
        )
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Witch's Mist target prompt");
    };
    assert!(options.contains(&angel));
    assert!(
        !options.contains(&elemental),
        "undamaged creature is not a legal target"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, mist));
    assert!(in_graveyard(&engine, p1, serra_angel()).is_some());
}
