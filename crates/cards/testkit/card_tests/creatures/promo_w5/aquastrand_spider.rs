//! `dis/aquastrand_spider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn aquastrand_spider() -> CardIndex {
    card_index("cea79fa0-2a76-41f3-846f-4d1a6ff5f629")
}

/// Graft 2 enters with two +1/+1 counters, moves one to an entering creature,
/// and `{G}` grants reach until end of turn only to a creature with a +1/+1 counter.
#[test]
fn aquastrand_spider_grafts_and_grants_reach_to_countered_creatures() {
    let mut e = lk::game(
        SEED,
        &[],
        &[scathe_zombies()],
        &[aquastrand_spider(), grizzly_bears()],
        &[],
    );
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    lk::cast_at(&mut e, lk::P0, aquastrand_spider(), &[], &[]);
    let spider = lk::obj(&e, lk::P0, aquastrand_spider());
    assert_eq!(counters_on(&e, spider, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, spider), (2, 2));

    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, spider, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, bear), (3, 3));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, lk::P0, aquastrand_spider(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bear));
    assert!(options.contains(&spider));
    assert!(
        !options.contains(&zombies),
        "creature without a +1/+1 counter is not a legal target"
    );
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::REACH));
}
