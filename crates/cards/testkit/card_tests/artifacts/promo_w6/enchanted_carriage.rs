//! Enchanted Carriage behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn enchanted_carriage() -> CardIndex {
    card_index("4f4a3c9e-80c4-4fa1-940d-2c57065901a3")
}

#[test]
fn enchanted_carriage_creates_two_mice_that_can_crew_it() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .hand(0, &[enchanted_carriage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, enchanted_carriage());
    pass_until(&mut engine, stack_is_empty);

    let carriage = on_battlefield(&engine, p0, enchanted_carriage()).expect("Carriage on board");
    assert!(!types(&engine, carriage).contains(TypeSet::CREATURE));

    let mice = tokens_of(&engine, p0);
    assert_eq!(mice.len(), 2, "two Mouse tokens created on ETB");
    for &mouse in &mice {
        assert_eq!(pt(&engine, mouse), (1, 1));
        assert!(
            engine
                .state()
                .object(mouse)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(baylee_core::generated::subtypes::creature::MOUSE)
        );
    }

    // Both 1/1 Mice together satisfy Crew 2.
    activate(&mut engine, p0, enchanted_carriage(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: mice.clone(),
            },
        )
        .expect("tap both Mice to Crew 2");
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, mice[0]) && is_tapped(&engine, mice[1]));
    assert!(types(&engine, carriage).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, carriage).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, carriage), (4, 4));
}
