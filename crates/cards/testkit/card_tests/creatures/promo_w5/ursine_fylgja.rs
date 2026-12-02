//! `csp/ursine_fylgja.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;

fn ursine_fylgja() -> CardIndex {
    card_index("4d244787-66d2-4a32-914d-a3e97d393370")
}

/// Enters with 4 healing counters; `{2}{W}` adds a healing counter, and removing
/// a healing counter prevents the next 1 damage dealt to it this turn.
#[test]
fn ursine_fylgja_enters_with_four_healing_counters_adds_and_prevents_damage() {
    let mut e = lk::game(SEED, &[], &[], &[ursine_fylgja(), lightning_bolt()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 6),
            (ManaColor::White, 2),
            (ManaColor::Red, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, ursine_fylgja(), &[], &[]);
    let bear = lk::obj(&e, lk::P0, ursine_fylgja());
    assert_eq!(counters_on(&e, bear, counters::HEALING), 4);

    // Add one healing counter via {2}{W} -> 5 total.
    lk::use_ability(&mut e, lk::P0, ursine_fylgja(), 1, &[], &[]);
    assert_eq!(counters_on(&e, bear, counters::HEALING), 5);

    // Remove two healing counters -> prevents 2 of Lightning Bolt's 3 damage.
    lk::use_ability(&mut e, lk::P0, ursine_fylgja(), 0, &[], &[]);
    lk::use_ability(&mut e, lk::P0, ursine_fylgja(), 0, &[], &[]);
    assert_eq!(counters_on(&e, bear, counters::HEALING), 3);

    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[bear], &[]);
    assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, bear), 1);
}
