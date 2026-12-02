#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{COMET_STORM, GRIZZLY_BEARS, HILL_GIANT};

#[test]
fn comet_storm_multikicker_scales_targets_and_deals_x_damage_to_each() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(0, &[COMET_STORM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    tap_all_mana(&mut engine, p0); // 6 red mana: {2}{R}{R} + 2 kicks ({2})
    cast_from_hand(&mut engine, p0, COMET_STORM);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap(); // X = 2
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap(); // kicked 2 times -> 3 targets
    let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!((*min, *max), (3, 3));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![p0, p1],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert!(in_graveyard(&engine, p1, GRIZZLY_BEARS).is_some());
    assert_eq!(engine.state().players[0].life, 18);
    assert_eq!(engine.state().players[1].life, 18);
}
