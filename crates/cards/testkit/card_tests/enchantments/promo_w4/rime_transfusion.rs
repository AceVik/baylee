//! Behavioral test for `cards/enchantments/snow/mv_2/rime_transfusion.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rime_transfusion() -> CardIndex {
    card_index("d7ff0525-8617-4e0f-92db-660f67d706ca")
}

#[test]
fn rime_transfusion_gives_plus_two_plus_one_and_snow_only_evasion_on_snow_activation() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[snow_covered_swamp(), swamp(), grizzly_bears()])
        .hand(0, &[rime_transfusion()])
        .battlefield(1, &[gray_ogre(), ohran_frostfang()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let frostfang = on_battlefield(&engine, p1, ohran_frostfang()).unwrap();

    // Cast Rime Transfusion with non-snow Swamp + snow Swamp (pay cast with any, leave snow if possible:
    // put two Swamps for cast and keep one Snow-Covered Swamp specifically for {S} activation).
    let reg_swamp = on_battlefield(&engine, p0, swamp()).unwrap();
    let snow_swamp = on_battlefield(&engine, p0, snow_covered_swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: reg_swamp })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: snow_swamp })
        .unwrap();
    cast_with_floating(&mut engine, p0, rime_transfusion());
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
    assert_eq!(pt(&engine, bears), (4, 3), "enchanted creature gets +2/+1");

    // Advance to Turn 3 so snow Swamp untaps cleanly for {S} activation.
    next_turn_main(&mut engine, p0);
    let snow_id = on_battlefield(&engine, p0, snow_covered_swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: snow_id })
        .unwrap();
    let evasion = granted_ability_on(&engine, bears).expect("granted {S} evasion ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: bears,
                ability_index: evasion,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Attack P1: non-snow Gray Ogre cannot block, while snow Ohran Frostfang can block.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(ogre, bears)],
                },
            )
            .is_err(),
        "non-snow creature cannot block after Rime Transfusion activation"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(frostfang, bears)],
            },
        )
        .expect("snow creature can block");
}
