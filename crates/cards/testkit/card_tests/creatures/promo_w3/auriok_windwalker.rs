//! `cards/creatures/promo_w3/auriok_windwalker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn auriok_windwalker() -> CardIndex {
    card_index("f8a06210-de30-4e87-835e-80a6df5716ca")
}

/// Auriok Windwalker ({3}{W} 2/3 Flying Human Wizard):
/// "{T}: Attach target Equipment you control to target creature you control."
#[test]
fn auriok_windwalker_attaches_own_equipment_to_own_creature() {
    let mut e = lk::game(
        SEED,
        &[auriok_windwalker(), index::BONESPLITTER, grizzly_bears()],
        &[index::BONESPLITTER, grizzly_bears()],
        &[],
        &[],
    );
    let walker = lk::obj(&e, lk::P0, auriok_windwalker());
    let my_split = lk::obj(&e, lk::P0, index::BONESPLITTER);
    let opp_split = lk::obj(&e, lk::P1, index::BONESPLITTER);
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, walker).contains(KeywordSet::FLYING));

    activate(&mut e, lk::P0, auriok_windwalker(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Equipment target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&my_split));
    assert!(!options.contains(&opp_split), "only Equipment you control");
    lk::aim(&mut e, &[my_split], &[]);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected creature target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&my_bear));
    assert!(!options.contains(&opp_bear), "only creatures you control");
    lk::aim(&mut e, &[my_bear], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, walker));
    assert_eq!(
        e.state().object(my_split).unwrap().attached_to,
        Some(my_bear)
    );
    assert_eq!(pt(&e, my_bear), (4, 2), "Bonesplitter grants +2/+0");
}
