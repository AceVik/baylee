//! Auriok Glaivemaster — {W} — Creature — Human Soldier (1/1)
//! "As long as this creature is equipped, it gets +1/+1 and has first strike."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn auriok_glaivemaster() -> CardIndex {
    card_index("77ec26f9-c7de-4bd8-bafb-8b9825891015")
}

fn bonesplitter() -> CardIndex {
    card_index("452e3f5f-ce17-4682-966b-5cc100210aee")
}

#[test]
fn auriok_glaivemaster_gets_plus_1_1_and_first_strike_while_equipped() {
    let mut e = lk::game(
        4,
        &[auriok_glaivemaster(), bonesplitter(), grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let glaivemaster = lk::obj(&e, lk::P0, auriok_glaivemaster());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    assert_eq!(pt(&e, glaivemaster), (1, 1));
    assert!(!keywords(&e, glaivemaster).contains(KeywordSet::FIRST_STRIKE));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::use_ability(&mut e, lk::P0, bonesplitter(), 0, &[glaivemaster], &[]);
    assert_eq!(pt(&e, glaivemaster), (4, 2));
    assert!(keywords(&e, glaivemaster).contains(KeywordSet::FIRST_STRIKE));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::use_ability(&mut e, lk::P0, bonesplitter(), 0, &[bears], &[]);
    assert_eq!(pt(&e, glaivemaster), (1, 1));
    assert!(!keywords(&e, glaivemaster).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&e, bears), (4, 2));
}
