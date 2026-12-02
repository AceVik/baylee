//! `cards/sets/2008/src/eve/antler_skulkin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn antler_skulkin() -> CardIndex {
    card_index("30572dd1-c982-4872-9f35-a91ed8b238f7")
}

#[test]
fn antler_skulkin_grants_persist_to_white_creature_until_eot() {
    let mut e = lk::game(
        SEED,
        &[antler_skulkin(), serra_angel(), grizzly_bears()],
        &[],
        &[vindicate()],
        &[],
    );
    let angel = lk::obj(&e, lk::P0, serra_angel());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 2),
            (ManaColor::White, 1),
            (ManaColor::Black, 2),
        ],
    );
    activate(&mut e, lk::P0, antler_skulkin(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&angel));
    assert!(!options.contains(&bear), "nonwhite creature excluded");
    lk::aim(&mut e, &[angel], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, angel).contains(KeywordSet::PERSIST));

    lk::cast_at(&mut e, lk::P0, vindicate(), &[angel], &[]);
    let returned = on_battlefield(&e, lk::P0, serra_angel()).unwrap();
    assert_eq!(counters_on(&e, returned, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, returned), (3, 3));
}
