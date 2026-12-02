//! Peacewalker Colossus behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn peacewalker_colossus() -> CardIndex {
    card_index("f89f7c7d-6eb3-4335-b9df-0ccaa9c50558")
}

fn sleek_schooner() -> CardIndex {
    card_index("3284010f-aeb2-493e-9252-3b953a192a94")
}

fn venerable_knight() -> CardIndex {
    card_index("ef027846-be81-4959-a6b5-56bd01b1e68a")
}

#[test]
fn peacewalker_colossus_animates_another_vehicle_and_crews_4() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                peacewalker_colossus(),
                sleek_schooner(),
                venerable_knight(),
                venerable_knight(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let colossus = on_battlefield(&engine, p0, peacewalker_colossus()).expect("Colossus on board");
    let schooner = on_battlefield(&engine, p0, sleek_schooner()).expect("Schooner on board");
    let knights = all_on_battlefield(&engine, p0, venerable_knight());
    assert_eq!(knights.len(), 2);

    assert!(!types(&engine, schooner).contains(TypeSet::CREATURE));
    assert!(!types(&engine, colossus).contains(TypeSet::CREATURE));

    // Ability 1 ({1}{W}): Another target Vehicle you control becomes an artifact creature until EOT.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, peacewalker_colossus(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&schooner));
    assert!(
        !options.contains(&colossus),
        "cannot target itself (another)"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![schooner],
                players: Vec::new(),
            },
        )
        .expect("animate Sleek Schooner");
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, schooner).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, schooner).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, schooner), (4, 3));
    assert!(!types(&engine, colossus).contains(TypeSet::CREATURE));

    // Crew 4 (ability 0): two 2-power Knights satisfy Crew 4.
    activate(&mut engine, p0, peacewalker_colossus(), 0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: knights })
        .expect("crew Colossus");
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, colossus).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, colossus), (6, 6));

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, schooner).contains(TypeSet::CREATURE));
    assert!(!types(&engine, colossus).contains(TypeSet::CREATURE));
}
