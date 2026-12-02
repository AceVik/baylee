//! Behavioral test for `cards/enchantments/auras/mv_3/hypervolt_grasp.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hypervolt_grasp() -> CardIndex {
    card_index("269a2b53-52d7-4032-ba62-7b7742e7a159")
}

#[test]
fn hypervolt_grasp_grants_tap_ping_and_bounces_for_blue_mana() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                island(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[hypervolt_grasp()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    // Tap three Mountains so an Island and a Mountain stay untapped for {1}{U} bounce.
    let mountains = all_on_battlefield(&engine, p0, mountain());
    for m in &mountains[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, hypervolt_grasp());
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
    let grasp = on_battlefield(&engine, p0, hypervolt_grasp()).unwrap();

    // Enchanted Bears taps via granted "{T}: 1 damage to any target" to destroy 1/1 Elves.
    let ping = granted_ability_on(&engine, bears).expect("granted tap ping ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: bears,
                ability_index: ping,
            },
        )
        .unwrap();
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
    assert!(is_tapped(&engine, bears));
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());

    // Pay {1}{U} (ability 2) to return Hypervolt Grasp to owner's hand; Bears loses ping.
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: grasp,
                ability_index: 2,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, hypervolt_grasp()).is_some());
    assert!(granted_ability_on(&engine, bears).is_none());
}
