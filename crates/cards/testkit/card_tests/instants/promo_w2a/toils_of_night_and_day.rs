//! `cards/2005/src/bok/toils_of_night_and_day.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "a50be01d-821f-4fdc-b12a-4a1a76432a21"
fn toils_of_night_and_day() -> CardIndex {
    card_index("a50be01d-821f-4fdc-b12a-4a1a76432a21")
}

/// Toils of Night and Day ({2}{U}): targets two distinct permanents and lets
/// you optionally untap a tapped one and tap an untapped one.
#[test]
fn toils_of_night_and_day_untaps_one_and_taps_another_distinct_permanent() {
    let mut engine = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[index::HILL_GIANT],
        &[toils_of_night_and_day()],
        &[],
    );
    let elves = lk::obj(&engine, P0, index::LLANOWAR_ELVES);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    tap_mana_where(&mut engine, P0, |id| id == elves);
    assert!(is_tapped(&engine, elves));
    assert!(!is_tapped(&engine, giant));

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, P0, toils_of_night_and_day());
    lk::aim(&mut engine, &[elves], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target choice, got {:?}", engine.pending());
    };
    assert!(
        !options.contains(&elves),
        "second target must be another distinct permanent"
    );
    lk::aim(&mut engine, &[giant], &[]);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    assert!(matches!(engine.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert!(!is_tapped(&engine, elves), "tapped Elves was untapped");
    assert!(is_tapped(&engine, giant), "untapped Giant was tapped");
}

/// Declining the optional choice leaves a targeted permanent untouched while
/// accepting toggles the other.
#[test]
fn toils_of_night_and_day_optional_decline_leaves_permanent_unchanged() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT, index::SOL_RING],
        &[toils_of_night_and_day()],
        &[],
    );
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, P0, toils_of_night_and_day());
    lk::aim(&mut engine, &[giant], &[]);
    lk::aim(&mut engine, &[ring], &[]);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    assert!(matches!(engine.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert!(!is_tapped(&engine, giant), "declined tapping Hill Giant");
    assert!(is_tapped(&engine, ring), "accepted tapping Sol Ring");
}
