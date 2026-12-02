#[allow(clippy::wildcard_imports)]
use super::*;

fn decimator_web() -> CardIndex {
    card_index("eeabf42a-b1ac-4579-b82a-aabf9052ec20")
}

#[test]
fn decimator_web_drains_life_poisons_and_mills_target_opponent() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[decimator_web(), forest(), forest(), forest(), forest()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let web = on_battlefield(&engine, p0, decimator_web()).unwrap();
    let lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, decimator_web(), 0);
    let Pending::ChooseTargets {
        player_options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected target opponent choice");
    };
    assert_eq!((min, max), (1, 1));
    assert!(player_options.contains(&p1));
    assert!(!player_options.contains(&p0));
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

    assert!(is_tapped(&engine, web));
    assert_eq!(legends_kit::life(&engine, p1), 18);
    assert_eq!(engine.state().players[1].poison, 1);
    assert_eq!(library_size(&engine, p1), lib_before - 6);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        6
    );
}
