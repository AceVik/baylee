#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{AYULA_QUEEN_AMONG_BEARS, GRIZZLY_BEARS};

#[test]
fn ayula_modal_trigger_fight_mode_uses_second_targets() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), AYULA_QUEEN_AMONG_BEARS])
        .battlefield(1, &[GRIZZLY_BEARS])
        .hand(0, &[GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ayula = on_battlefield(&engine, p0, AYULA_QUEEN_AMONG_BEARS).unwrap();
    let their_bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, GRIZZLY_BEARS);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    // Choose mode 1: target Bear you control fights target creature you don't control.
    engine.apply(p0, PlayerAction::ChooseMode(1)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ayula],
                players: vec![],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![their_bear],
                players: vec![],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert!(in_graveyard(&engine, p0, AYULA_QUEEN_AMONG_BEARS).is_some());
    assert!(in_graveyard(&engine, p1, GRIZZLY_BEARS).is_some());
}
