//! `csp/rimewind_cryomancer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn rimewind_cryomancer() -> CardIndex {
    card_index("23c881f8-37c7-4899-890e-9f6e26f9f560")
}

/// `{1}, {T}` counters target activated ability only if you control four or more
/// snow permanents.
#[test]
fn rimewind_cryomancer_requires_four_snow_permanents_and_counters_ability() {
    // Only 3 snow permanents: cannot activate even with an ability on the stack.
    let mut e = lk::game(
        SEED,
        &[
            rimewind_cryomancer(),
            index::SNOW_COVERED_ISLAND,
            index::SNOW_COVERED_ISLAND,
            index::SNOW_COVERED_ISLAND,
        ],
        &[index::PRODIGAL_SORCERER],
        &[],
        &[],
    );
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    activate(&mut e, lk::P1, index::PRODIGAL_SORCERER, 0);
    lk::aim(&mut e, &[], &[lk::P0]);
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(
        !lk::offered(&e, rimewind_cryomancer(), lk::P0, 0),
        "3 snow permanents is below the threshold of 4"
    );

    // 4 snow permanents: counters Prodigal Sorcerer's ping ability.
    let mut e = lk::game(
        SEED,
        &[
            rimewind_cryomancer(),
            index::SNOW_COVERED_ISLAND,
            index::SNOW_COVERED_ISLAND,
            index::SNOW_COVERED_ISLAND,
            index::SNOW_COVERED_ISLAND,
        ],
        &[index::PRODIGAL_SORCERER],
        &[],
        &[],
    );
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    activate(&mut e, lk::P1, index::PRODIGAL_SORCERER, 0);
    lk::aim(&mut e, &[], &[lk::P0]);
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::offered(&e, rimewind_cryomancer(), lk::P0, 0));

    let ab = *e
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("activated ability on stack");
    lk::use_ability(&mut e, lk::P0, rimewind_cryomancer(), 0, &[ab], &[]);
    assert_eq!(lk::life(&e, lk::P0), 20);
}
