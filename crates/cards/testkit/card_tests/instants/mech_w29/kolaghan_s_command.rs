#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, KOLAGHAN_S_COMMAND, SOL_RING};

#[test]
fn kolaghans_command_resolves_two_chosen_targeting_modes() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[swamp(), mountain(), mountain()])
        .battlefield(1, &[SOL_RING])
        .hand(0, &[KOLAGHAN_S_COMMAND, GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_bear = in_hand(&engine, p0, GRIZZLY_BEARS).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .move_object(
            gy_bear,
            ZoneLocation::Graveyard(p0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    let ring = on_battlefield(&engine, p1, SOL_RING).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, KOLAGHAN_S_COMMAND);
    // Choose mode 2 (Destroy target artifact) and mode 3 (2 damage to any target): bitmask (1<<2)|(1<<3) = 12.
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseCastMode, got {:?}", engine.pending());
    };
    let pos = options
        .iter()
        .position(|o| matches!(o.kind, baylee_engine::choice::CastModeKind::Modes(12)))
        .expect("modes 2+3 offered");
    engine.apply(p0, PlayerAction::ChooseMode(pos)).unwrap();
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
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert!(in_graveyard(&engine, p1, SOL_RING).is_some());
    assert_eq!(engine.state().players[1].life, 18);
}
