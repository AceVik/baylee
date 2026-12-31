//! Pirate's Cutlass behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pirate_s_cutlass() -> CardIndex {
    card_index("ac77591c-39d7-4fd1-a6e9-805f57c6614a")
}

fn fathom_fleet_firebrand() -> CardIndex {
    card_index("a297f9a2-3461-4138-8a3e-75027cbdbe12")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn pirates_cutlass_auto_attaches_to_pirate_on_etb_and_equips_any_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                fathom_fleet_firebrand(),
                benalish_hero(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[pirate_s_cutlass()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let pirate = on_battlefield(&engine, p0, fathom_fleet_firebrand()).expect("Pirate on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");

    let cast_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| cast_lands.contains(&id));
    cast_with_floating(&mut engine, p0, pirate_s_cutlass());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&pirate));
    assert!(
        !options.contains(&hero),
        "ETB trigger targets only Pirates you control"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![pirate],
                players: Vec::new(),
            },
        )
        .expect("attach to Pirate");
    pass_until(&mut engine, stack_is_empty);

    let cutlass = on_battlefield(&engine, p0, pirate_s_cutlass()).expect("Cutlass on board");
    assert_eq!(
        engine.state().object(cutlass).unwrap().attached_to,
        Some(pirate)
    );
    assert_eq!(pt(&engine, pirate), (4, 3));

    // Equip {2} can move Cutlass onto non-Pirate Hero.
    let eq_lands: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .take(2)
        .collect();
    tap_mana_where(&mut engine, p0, |id| eq_lands.contains(&id));
    activate(&mut engine, p0, pirate_s_cutlass(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip non-Pirate Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(cutlass).unwrap().attached_to,
        Some(hero)
    );
    assert_eq!(pt(&engine, hero), (3, 2));
    assert_eq!(pt(&engine, pirate), (2, 2));
}

#[test]
fn pirate_s_cutlass_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::PIRATE_S_CUTLASS;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[], &[card], &[]);

    let target = lk::obj(&e, P0, core);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_until_asked(&mut e, P0, card);
    lk::aim(&mut e, &[target], &[]);
    lk::settle(&mut e);
    assert!(!types(&e, target).intersects(TypeSet::CREATURE));
}
