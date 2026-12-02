#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{ARCBOUND_JAVELINEER, GRIZZLY_BEARS};

#[test]
fn arcbound_javelineer_removes_x_counters_to_damage_attacking_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[GRIZZLY_BEARS])
        .battlefield(1, &[ARCBOUND_JAVELINEER])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, GRIZZLY_BEARS).unwrap();
    let jav = on_battlefield(&engine, p1, ARCBOUND_JAVELINEER).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(jav)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 2);
    engine.dev_state_mut(p0).unwrap().refresh_characteristics();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bear, Defender::Player(p1))],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: jav,
                ability_index: 0,
            },
        )
        .unwrap();
    engine.apply(p1, PlayerAction::ChooseNumber(2)).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    assert!(in_graveyard(&engine, p0, GRIZZLY_BEARS).is_some());
}
