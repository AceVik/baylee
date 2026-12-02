#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{CRUEL_SADIST, GRIZZLY_BEARS};

#[test]
fn cruel_sadist_removes_x_counters_to_deal_x_damage_to_target_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), CRUEL_SADIST])
        .battlefield(1, &[GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sadist = on_battlefield(&engine, p0, CRUEL_SADIST).unwrap();
    let bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(sadist)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 2);
    engine.dev_state_mut(p0).unwrap().refresh_characteristics();
    tap_all_mana(&mut engine, p0);

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: sadist,
                ability_index: 1,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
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

    assert!(in_graveyard(&engine, p1, GRIZZLY_BEARS).is_some());
    assert_eq!(
        engine
            .state()
            .object(sadist)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0
    );
}
