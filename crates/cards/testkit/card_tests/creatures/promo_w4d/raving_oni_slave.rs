#[allow(clippy::wildcard_imports)]
use super::*;

fn raving_oni_slave() -> CardIndex {
    card_index("024ea14f-48b7-485d-8426-317d59f8262d")
}

fn grinning_demon() -> CardIndex {
    card_index("3db0207d-d80b-4915-b157-6a3e5b3a154e")
}

#[test]
fn raving_oni_slave_drains_controller_on_etb_and_ltb_without_demon() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .battlefield(1, &[mountain()])
        .hand(0, &[raving_oni_slave()])
        .hand(1, &[lightning_bolt()])
        .life(0, 20)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, raving_oni_slave());
    pass_until(&mut engine, stack_is_empty);

    let slave = on_battlefield(&engine, p0, raving_oni_slave()).expect("Oni-Slave entered");
    assert_eq!(pt(&engine, slave), (3, 3));
    assert_eq!(engine.state().players[0].life, 17, "ETB lost 3 life");

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![slave],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, raving_oni_slave()).is_some());
    assert_eq!(engine.state().players[0].life, 14, "LTB lost 3 more life");
}

#[test]
fn raving_oni_slave_does_not_lose_life_while_controller_controls_a_demon() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[grinning_demon(), swamp(), swamp()])
        .hand(0, &[raving_oni_slave()])
        .life(0, 20)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let life_before = engine.state().players[0].life;
    cast_from_hand(&mut engine, p0, raving_oni_slave());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[0].life,
        life_before,
        "controlling a Demon avoids ETB life loss"
    );
}
