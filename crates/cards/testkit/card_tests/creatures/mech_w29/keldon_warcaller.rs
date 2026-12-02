#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{HISTORY_OF_BENALIA, KELDON_WARCALLER};

#[test]
fn keldon_warcaller_puts_lore_counter_on_target_saga_you_control_when_attacking() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[KELDON_WARCALLER, HISTORY_OF_BENALIA])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let warcaller = on_battlefield(&engine, p0, KELDON_WARCALLER).unwrap();
    let saga = on_battlefield(&engine, p0, HISTORY_OF_BENALIA).unwrap();
    let before = engine
        .state()
        .object(saga)
        .unwrap()
        .counters
        .get(CounterKind::Lore);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(warcaller, Defender::Player(p1))],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![saga],
                players: vec![],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert_eq!(
        engine
            .state()
            .object(saga)
            .unwrap()
            .counters
            .get(CounterKind::Lore),
        before + 1
    );
}
