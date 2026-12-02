//! Behavioral tests for Harvest Gwyllion.

#[allow(clippy::wildcard_imports)]
use super::*;

fn harvest_gwyllion() -> CardIndex {
    card_index("bcdd64d7-8414-488b-9b13-d5678d06625f")
}

#[test]
fn harvest_gwyllion_casts_with_hybrid_mana_and_deals_wither_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[harvest_gwyllion()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Hybrid {2}{W/B}{W/B} is castable with four Plains.
    cast_from_hand(&mut engine, p0, harvest_gwyllion());
    pass_until(&mut engine, stack_is_empty);

    let gwyllion = on_battlefield(&engine, p0, harvest_gwyllion()).expect("gwyllion on board");
    assert_eq!(pt(&engine, gwyllion), (2, 4));
    assert!(keywords(&engine, gwyllion).contains(KeywordSet::WITHER));

    // Next turn, attack into Earth Elemental (4/5); Wither leaves two -1/-1 counters on it.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.active == p0
    });
    let _ = attack_and_collect_blocks(&mut engine, gwyllion, p1);
    let elemental = on_battlefield(&engine, p1, earth_elemental()).expect("elemental on board");
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elemental, gwyllion)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(in_graveyard(&engine, p0, harvest_gwyllion()).is_some());
    assert_eq!(counters_on(&engine, elemental, CounterKind::M1M1), 2);
    assert_eq!(pt(&engine, elemental), (2, 3));
}
