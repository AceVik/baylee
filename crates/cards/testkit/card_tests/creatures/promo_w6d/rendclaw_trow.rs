//! Behavioral tests for Rendclaw Trow.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rendclaw_trow() -> CardIndex {
    card_index("86177c7e-a6eb-448b-baf8-aedd06f0a2f3")
}

#[test]
fn rendclaw_trow_deals_wither_combat_damage_and_persists_once() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[rendclaw_trow()])
        .battlefield(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let trow = on_battlefield(&engine, p0, rendclaw_trow()).expect("trow on board");
    let elemental = on_battlefield(&engine, p1, earth_elemental()).expect("elemental on board");
    assert!(keywords(&engine, trow).contains(KeywordSet::WITHER));
    assert!(keywords(&engine, trow).contains(KeywordSet::PERSIST));
    assert_eq!(pt(&engine, trow), (2, 2));

    let _ = attack_and_collect_blocks(&mut engine, trow, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elemental, trow)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    // Earth Elemental took 2 Wither damage (two -1/-1 counters); Trow persisted with one.
    assert_eq!(counters_on(&engine, elemental, CounterKind::M1M1), 2);
    assert_eq!(pt(&engine, elemental), (2, 3));

    let persisted = on_battlefield(&engine, p0, rendclaw_trow()).expect("trow persisted");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (1, 1));

    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, rendclaw_trow()).is_none());
    assert!(in_graveyard(&engine, p0, rendclaw_trow()).is_some());
}
