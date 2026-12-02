//! Behavioral tests for Restless Apparition.

#[allow(clippy::wildcard_imports)]
use super::*;

fn restless_apparition() -> CardIndex {
    card_index("fbd6dda7-ccee-4640-805d-78a9d60f45ef")
}

#[test]
fn restless_apparition_pumps_with_hybrid_mana_and_persists_once() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[restless_apparition(), plains(), plains(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let app = on_battlefield(&engine, p0, restless_apparition()).expect("apparition on board");
    assert!(keywords(&engine, app).contains(KeywordSet::PERSIST));
    assert_eq!(pt(&engine, app), (2, 2));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, restless_apparition(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, app), (5, 5));

    // Pump expires at end of turn.
    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert_eq!(pt(&engine, app), (2, 2));

    kill(&mut engine, app);
    let persisted = on_battlefield(&engine, p0, restless_apparition()).expect("persisted back");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (1, 1));

    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, restless_apparition()).is_none());
    assert!(in_graveyard(&engine, p0, restless_apparition()).is_some());
}
