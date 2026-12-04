//! Thrull Surgeon's creature body in combat.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::partials_w1b_kit as kit;

fn thrull_surgeon() -> CardIndex {
    card_index("ead5a2bf-f48a-43a2-89bb-df3cc587c843")
}

#[test]
fn thrull_surgeon_attacks_for_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[thrull_surgeon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let body = on_battlefield(&engine, p0, thrull_surgeon()).unwrap();
    kit::declare_attack(&mut engine, &[body], p1);
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 20 - 1);
    assert!(on_battlefield(&engine, p0, thrull_surgeon()).is_some());
}
