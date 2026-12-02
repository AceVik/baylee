//! `cards/sorceries/promo_w3/flame_fusillade.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "b45cb1b8-091a-40d2-a53a-2fa95845f4fa"
fn flame_fusillade() -> CardIndex {
    card_index("b45cb1b8-091a-40d2-a53a-2fa95845f4fa")
}

/// `Flame Fusillade` (`{3}{R}`): grants `"{T}: This permanent deals 1 damage to
/// any target."` until end of turn only to permanents you control as it
/// resolves, not to permanents entering afterward or opponent's permanents.
#[test]
fn flame_fusillade_grants_tap_ping_to_locked_set_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                forest(),
                fastbond(),
            ],
        )
        .battlefield(1, &[index::LLANOWAR_ELVES, plains()])
        .hand(0, &[flame_fusillade(), index::ORNITHOPTER])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forest = on_battlefield(&engine, p0, forest()).unwrap();
    let p0_fastbond = on_battlefield(&engine, p0, fastbond()).unwrap();
    let p1_elf = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    // Tap only the four Mountains so Forest and Fastbond stay untapped.
    tap_mana_where(&mut engine, p0, |id| id != p0_forest);
    cast_with_floating(&mut engine, p0, flame_fusillade());
    pass_until(&mut engine, stack_is_empty);

    // Fastbond (no printed activated abilities) gains the granted tap-ping.
    let legal = priority_offer(&engine);
    let fastbond_ping = legal
        .abilities
        .iter()
        .find_map(|&(src, idx)| (src == p0_fastbond).then_some(idx))
        .expect("Fastbond gained Flame Fusillade's tap ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: p0_fastbond,
                ability_index: fastbond_ping,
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
    assert!(is_tapped(&engine, p0_fastbond));
    assert_eq!(engine.state().players[1].life, 19);

    // Forest also gained the granted ping (distinct from its ability 0 mana ability).
    let legal = priority_offer(&engine);
    let forest_ping = legal
        .abilities
        .iter()
        .filter(|&&(src, idx)| src == p0_forest && idx != 0)
        .map(|&(_, idx)| idx)
        .next()
        .expect("Forest gained Flame Fusillade's tap ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: p0_forest,
                ability_index: forest_ping,
            },
        )
        .unwrap();
    aim_at(&mut engine, p0, p1_elf);
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, p0_forest));
    assert!(
        in_graveyard(&engine, p1, index::LLANOWAR_ELVES).is_some(),
        "Forest's granted ping killed P1's 1/1 Llanowar Elves"
    );

    // CR 611.2c: a permanent entering AFTER resolution does not gain the ability.
    cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);
    let thopter = on_battlefield(&engine, p0, index::ORNITHOPTER).unwrap();
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|&(src, _)| src == thopter),
        "Ornithopter entered after Flame Fusillade resolved and does not gain the ping"
    );

    // Opponent's Plains did not gain it, and the effect expires at end of turn.
    reach_their_main_phase(&mut engine, p1);
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|&(src, idx)| src == p1_plains && idx != 0),
        "opponent's permanent never gained Flame Fusillade's ping"
    );

    reach_their_main_phase(&mut engine, p0);
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|&(src, _)| src == p0_fastbond),
        "granted tap ability wore off at end of turn"
    );
}
