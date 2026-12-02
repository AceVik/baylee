//! `dis/celestial_ancient.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn celestial_ancient() -> CardIndex {
    card_index("41797e0c-94bb-42a1-81ed-ed8c6af79e80")
}

/// Flying 3/3; casting an enchantment spell puts a +1/+1 counter on each creature
/// you control, while non-enchantment spells do not trigger it.
#[test]
fn celestial_ancient_pumps_your_creatures_on_enchantment_cast() {
    let mut e = lk::game(
        SEED,
        &[celestial_ancient(), grizzly_bears()],
        &[scathe_zombies()],
        &[lightning_bolt(), index::SEAL_OF_CLEANSING],
        &[],
    );
    let ancient = lk::obj(&e, lk::P0, celestial_ancient());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    assert!(keywords(&e, ancient).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, ancient), (3, 3));

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(counters_on(&e, ancient, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 0);

    lk::cast_at(&mut e, lk::P0, index::SEAL_OF_CLEANSING, &[], &[]);
    assert_eq!(counters_on(&e, ancient, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);
    assert_eq!(
        counters_on(&e, zombies, CounterKind::P1P1),
        0,
        "opponent's creature does not get a counter"
    );
    assert_eq!(pt(&e, ancient), (4, 4));
    assert_eq!(pt(&e, bear), (3, 3));
}
