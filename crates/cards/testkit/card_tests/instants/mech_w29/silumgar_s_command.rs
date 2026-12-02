#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, SILUMGAR_S_COMMAND, SOL_RING};

#[test]
fn silumgars_command_bounces_permanent_and_gives_minus_three_minus_three() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), swamp(), swamp(), swamp()])
        .battlefield(1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(0, &[SILUMGAR_S_COMMAND])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, SOL_RING).unwrap();
    let bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, SILUMGAR_S_COMMAND);
    // Choose mode 1 (Bounce) and mode 2 (-3/-3): bitmask (1<<1)|(1<<2) = 6.
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let pos = options
            .iter()
            .position(|o| matches!(o.kind, baylee_engine::choice::CastModeKind::Modes(6)))
            .expect("modes 1+2 offered");
        engine.apply(p0, PlayerAction::ChooseMode(pos)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert!(in_hand(&engine, p1, SOL_RING).is_some());
    assert!(in_graveyard(&engine, p1, GRIZZLY_BEARS).is_some());
}
