//! `crates/cards/sets/2005/src/psal/twilight_drover.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn twilight_drover() -> CardIndex {
    card_index("b0d60856-80f9-4c64-9768-28a0a690ecb1")
}

/// Twilight Drover ({2}{W} 1/1 Spirit):
/// "Whenever a creature token leaves the battlefield, put a +1/+1 counter on
/// this creature."
/// "{2}{W}, Remove a +1/+1 counter from this creature: Create two 1/1 white
/// Spirit creature tokens with flying."
#[test]
fn twilight_drover_grows_when_tokens_leave_and_spends_counter_for_two_spirits() {
    let mut e = lk::game(
        SEED,
        &[twilight_drover(), index::GRIZZLY_BEARS],
        &[],
        &[
            index::RAISE_THE_ALARM,
            index::LIGHTNING_BOLT,
            index::LIGHTNING_BOLT,
        ],
        &[],
    );
    let drover = lk::obj(&e, lk::P0, twilight_drover());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    // Create two Soldier creature tokens via Raise the Alarm.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, lk::P0, index::RAISE_THE_ALARM, &[], &[]);
    let soldier = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| e.state().object(*id).is_some_and(|o| o.card.is_none()))
        .expect("Soldier token created");

    // Killing a nontoken creature does NOT trigger Twilight Drover.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(counters_on(&e, drover, CounterKind::P1P1), 0);

    // Killing a creature token puts a +1/+1 counter on Twilight Drover.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[soldier], &[]);
    assert_eq!(counters_on(&e, drover, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, drover), (2, 2));

    // Ability 1: {2}{W}, remove a +1/+1 counter -> create two 1/1 white Spirit tokens with Flying.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 2)],
    );
    lk::use_ability(&mut e, lk::P0, twilight_drover(), 1, &[], &[]);
    assert_eq!(counters_on(&e, drover, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, drover), (1, 1));

    let spirits: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SPIRIT)
            })
        })
        .collect();
    assert_eq!(spirits.len(), 2);
    for tok in spirits {
        assert_eq!(pt(&e, tok), (1, 1));
        assert_eq!(
            e.state().object(tok).unwrap().characteristics().colors,
            ColorSet::of(Color::White)
        );
        assert!(keywords(&e, tok).contains(KeywordSet::FLYING));
    }
}
