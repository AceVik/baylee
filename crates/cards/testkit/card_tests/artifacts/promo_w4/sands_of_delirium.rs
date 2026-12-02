//! `cards/artifacts/.../sands_of_delirium.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sands_of_delirium() -> CardIndex {
    card_index("c2cc67bf-59c5-4e06-93a3-dcaa1bf276ba")
}

/// `{X}, {T}` mills target player (opponent or self) for X cards.
#[test]
fn sands_of_delirium_mills_target_player_x_cards() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[sands_of_delirium(), plains(), plains(), plains(), plains()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sands = on_battlefield(&engine, p0, sands_of_delirium()).expect("Sands on board");
    let p1_lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sands_of_delirium(), 0);
    engine.apply(p0, PlayerAction::ChooseNumber(4)).unwrap();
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

    assert!(is_tapped(&engine, sands));
    assert_eq!(library_size(&engine, p1), p1_lib_before - 4);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        4
    );
}
