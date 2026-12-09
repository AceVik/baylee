//! `cards/sets/2008/src/eve/belligerent_hatchling.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn belligerent_hatchling() -> CardIndex {
    card_index("7bd4e504-541e-4b2c-9f1d-3c67957aef2e")
}

#[test]
fn belligerent_hatchling_enters_with_four_minus_counters_and_sheds_on_red_white() {
    let duergar_captain = card_index("3ac276ca-91d5-4c7d-a355-e56c67ac3ba9");
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            belligerent_hatchling(),
            index::RAGING_GOBLIN,
            index::SAVANNAH_LIONS,
            duergar_captain,
        ],
        &[],
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, belligerent_hatchling());
    lk::settle(&mut e);

    let hatchling = lk::obj(&e, lk::P0, belligerent_hatchling());
    assert!(keywords(&e, hatchling).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(counters_on(&e, hatchling, CounterKind::M1M1), 4);
    assert_eq!(pt(&e, hatchling), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 4), (ManaColor::White, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::RAGING_GOBLIN);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, hatchling, CounterKind::M1M1), 3);

    cast_with_floating(&mut e, lk::P0, index::SAVANNAH_LIONS);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, hatchling, CounterKind::M1M1), 2);

    // Hybrid red+white spell triggers both abilities, removing two counters.
    cast_with_floating(&mut e, lk::P0, duergar_captain);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, hatchling, CounterKind::M1M1), 0);
    assert_eq!(pt(&e, hatchling), (6, 6));
}
