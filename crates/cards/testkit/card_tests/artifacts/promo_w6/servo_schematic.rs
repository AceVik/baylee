//! Servo Schematic behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn servo_schematic() -> CardIndex {
    card_index("6b8c6104-c537-4025-83e2-e89c8668f3ba")
}

#[test]
fn servo_schematic_creates_servo_on_etb_and_dies() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .hand(0, &[servo_schematic(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let two_plains: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_plains.contains(&id));
    cast_with_floating(&mut engine, p0, servo_schematic());
    pass_until(&mut engine, stack_is_empty);

    let schematic = on_battlefield(&engine, p0, servo_schematic()).expect("Schematic on board");
    let first_servos = tokens_of(&engine, p0);
    assert_eq!(first_servos.len(), 1);
    let servo = first_servos[0];
    assert!(types(&engine, servo).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, servo).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, servo), (1, 1));
    assert!(
        engine
            .state()
            .object(servo)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::SERVO)
    );

    // Destroy Servo Schematic -> graveyard trigger creates a 2nd Servo token.
    let rest_plains: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .collect();
    tap_mana_where(&mut engine, p0, |id| rest_plains.contains(&id));
    cast_with_floating(&mut engine, p0, disenchant());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![schematic],
                players: Vec::new(),
            },
        )
        .expect("destroy Servo Schematic");
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, servo_schematic()).is_some());
    assert_eq!(tokens_of(&engine, p0).len(), 2);
}
