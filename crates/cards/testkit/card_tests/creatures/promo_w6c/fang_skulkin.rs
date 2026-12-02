//! `cards/sets/2008/src/eve/fang_skulkin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn fang_skulkin() -> CardIndex {
    card_index("54bed864-fe2e-4359-b0ac-c27a2c225487")
}

#[test]
fn fang_skulkin_grants_wither_to_black_creature_until_eot() {
    let mut e = lk::game(
        SEED,
        &[fang_skulkin(), index::BOG_IMP, grizzly_bears()],
        &[serra_angel()],
        &[],
        &[],
    );
    let imp = lk::obj(&e, lk::P0, index::BOG_IMP);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let angel = lk::obj(&e, lk::P1, serra_angel());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, fang_skulkin(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&imp));
    assert!(!options.contains(&bear), "nonblack creature excluded");
    lk::aim(&mut e, &[imp], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, imp).contains(KeywordSet::WITHER));

    let _ = lk::attack(&mut e, &[imp]);
    lk::block(&mut e, &[(angel, imp)]);
    lk::through_combat(&mut e);

    assert_eq!(counters_on(&e, angel, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, angel), (3, 3));
}
