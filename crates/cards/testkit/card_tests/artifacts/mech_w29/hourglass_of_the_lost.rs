#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, HOURGLASS_OF_THE_LOST};

#[test]
fn hourglass_of_the_lost_reanimates_only_nonland_permanents_with_mv_x() {
    let (p0, _p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[HOURGLASS_OF_THE_LOST])
        .hand(0, &[GRIZZLY_BEARS, HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = in_hand(&engine, p0, GRIZZLY_BEARS).unwrap();
    let giant = in_hand(&engine, p0, HILL_GIANT).unwrap();
    for id in [bear, giant] {
        engine
            .dev_state_mut(p0)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Graveyard(p0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    let hg = on_battlefield(&engine, p0, HOURGLASS_OF_THE_LOST).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(hg)
        .unwrap()
        .counters
        .set(CounterKind::Time, 2);
    engine.dev_state_mut(p0).unwrap().refresh_characteristics();
    engine.refresh_offer();

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: hg,
                ability_index: 1,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert_eq!(engine.state().object(hg).unwrap().zone, Zone::Exile);
    assert!(on_battlefield(&engine, p0, GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p0, HILL_GIANT).is_some());
}
