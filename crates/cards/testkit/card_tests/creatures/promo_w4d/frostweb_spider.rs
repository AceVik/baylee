#[allow(clippy::wildcard_imports)]
use super::*;

fn frostweb_spider() -> CardIndex {
    card_index("42176320-ee7f-44c9-916e-5ee4a6108be3")
}

#[test]
fn frostweb_spider_gains_counter_at_end_of_combat_when_blocking_flyer() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[frostweb_spider()])
        .battlefield(1, &[storm_crow()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let spider = on_battlefield(&engine, p0, frostweb_spider()).expect("Frostweb Spider out");
    let crow = on_battlefield(&engine, p1, storm_crow()).expect("Storm Crow out");
    assert!(keywords(&engine, spider).contains(KeywordSet::REACH));
    assert_eq!(pt(&engine, spider), (1, 3));

    let blockers = attack_and_collect_blocks(&mut engine, crow, p0);
    assert!(blockers.iter().any(|b| b.blocker == spider));
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(spider, crow)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert_eq!(counters_on(&engine, spider, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, spider), (2, 4));
}

#[test]
fn frostweb_spider_does_not_gain_counter_when_blocking_non_flyer() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[frostweb_spider()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let spider = on_battlefield(&engine, p0, frostweb_spider()).expect("Frostweb Spider out");
    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Llanowar Elves out");

    let blockers = attack_and_collect_blocks(&mut engine, elves, p0);
    assert!(blockers.iter().any(|b| b.blocker == spider));
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(spider, elves)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert_eq!(counters_on(&engine, spider, CounterKind::P1P1), 0);
    assert_eq!(pt(&engine, spider), (1, 3));
}
