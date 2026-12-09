//! Rosethorn Halberd behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rosethorn_halberd() -> CardIndex {
    card_index("94848b02-757c-456c-a12c-b0be193221d0")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

#[test]
fn rosethorn_halberd_attaches_to_nonhuman_on_etb_and_equips_any_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                grizzly_bears(),
                benalish_hero(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[rosethorn_halberd()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Human Hero on board");

    let one_forest = on_battlefield(&engine, p0, forest()).expect("a Forest");
    tap_mana_where(&mut engine, p0, |id| id == one_forest);
    cast_with_floating(&mut engine, p0, rosethorn_halberd());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&bear));
    assert!(!options.contains(&hero), "Human excluded from ETB attach");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: Vec::new(),
            },
        )
        .expect("attach to non-Human Bear");
    pass_until(&mut engine, stack_is_empty);

    let halberd = on_battlefield(&engine, p0, rosethorn_halberd()).expect("Halberd on board");
    assert_eq!(
        engine.state().object(halberd).unwrap().attached_to,
        Some(bear)
    );
    assert_eq!(pt(&engine, bear), (4, 3));

    // Equip {5} can attach to Human creature later.
    tap_mana_where(&mut engine, p0, |id| id != one_forest);
    activate(&mut engine, p0, rosethorn_halberd(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(halberd).unwrap().attached_to,
        Some(hero)
    );
    assert_eq!(pt(&engine, hero), (3, 2));
    assert_eq!(pt(&engine, bear), (2, 2));
}
