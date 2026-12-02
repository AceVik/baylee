//! Behavioral tests for Smoldering Butcher.

#[allow(clippy::wildcard_imports)]
use super::*;

fn smoldering_butcher() -> CardIndex {
    card_index("b0f56eef-1abc-437e-8e2e-c079731fe783")
}

#[test]
fn smoldering_butcher_casts_and_deals_wither_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[smoldering_butcher()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, smoldering_butcher());
    pass_until(&mut engine, stack_is_empty);

    let butcher = on_battlefield(&engine, p0, smoldering_butcher()).expect("butcher on board");
    assert_eq!(pt(&engine, butcher), (4, 2));
    assert!(keywords(&engine, butcher).contains(KeywordSet::WITHER));

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.active == p0
    });
    let _ = attack_and_collect_blocks(&mut engine, butcher, p1);
    let elem = on_battlefield(&engine, p1, earth_elemental()).expect("elemental on board");
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elem, butcher)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(in_graveyard(&engine, p0, smoldering_butcher()).is_some());
    assert_eq!(counters_on(&engine, elem, CounterKind::M1M1), 4);
    assert_eq!(pt(&engine, elem), (0, 1));
}
