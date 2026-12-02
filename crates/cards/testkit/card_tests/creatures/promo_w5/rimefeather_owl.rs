//! `csp/rimefeather_owl.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;

fn rimefeather_owl() -> CardIndex {
    card_index("3c0f7c4d-ac93-4a58-a87f-bf694c709624")
}

/// P/T equals the number of snow permanents on the battlefield; `{1}{S}` puts an
/// ice counter on a permanent, making it snow and growing Rimefeather Owl.
#[test]
fn rimefeather_owl_counts_snow_permanents_and_makes_iced_permanents_snow() {
    let mut e = lk::game(
        SEED,
        &[rimefeather_owl(), forest(), index::SNOW_COVERED_ISLAND],
        &[],
        &[],
        &[],
    );
    let owl = lk::obj(&e, lk::P0, rimefeather_owl());
    let plain_forest = lk::obj(&e, lk::P0, forest());
    let snow_island = lk::obj(&e, lk::P0, index::SNOW_COVERED_ISLAND);

    assert!(keywords(&e, owl).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, owl), (2, 2), "Owl + Snow-Covered Island = 2 snow");

    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility {
            source: plain_forest,
        },
    )
    .unwrap();
    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility {
            source: snow_island,
        },
    )
    .unwrap();
    lk::use_ability(&mut e, lk::P0, rimefeather_owl(), 1, &[plain_forest], &[]);

    assert_eq!(counters_on(&e, plain_forest, counters::ICE), 1);
    assert!(
        e.state()
            .object(plain_forest)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::SNOW),
        "ice counter grants snow supertype"
    );
    assert_eq!(pt(&e, owl), (3, 3), "now 3 snow permanents on battlefield");
}
