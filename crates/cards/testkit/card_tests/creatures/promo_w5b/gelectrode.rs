//! `crates/cards/sets/2006/src/gpt/gelectrode.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gelectrode() -> CardIndex {
    card_index("8039df5c-b26b-4277-8226-4c08a5a69fbb")
}

/// Gelectrode ({1}{U}{R} 0/1 Weird):
/// "{T}: This creature deals 1 damage to any target."
/// "Whenever you cast an instant or sorcery spell, you may untap this
/// creature."
#[test]
fn gelectrode_pings_and_untaps_on_instant_and_sorcery_casts_only() {
    let mut e = lk::game(
        SEED,
        &[gelectrode()],
        &[],
        &[
            index::GRIZZLY_BEARS,
            index::REACH_THROUGH_MISTS,
            index::DIVINATION,
        ],
        &[],
    );
    let weird = lk::obj(&e, lk::P0, gelectrode());

    // Ping #1 -> taps Gelectrode, P1 at 19.
    lk::use_ability(&mut e, lk::P0, gelectrode(), 0, &[], &[lk::P1]);
    assert!(lk::tapped(&e, weird));
    assert_eq!(lk::life(&e, lk::P1), 19);

    // Creature spell does NOT untap Gelectrode.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::Blue, 2),
            (ManaColor::Colorless, 3),
        ],
    );
    lk::cast_at(&mut e, lk::P0, index::GRIZZLY_BEARS, &[], &[]);
    assert!(lk::tapped(&e, weird));

    // Instant spell triggers MayDo -> untaps Gelectrode for Ping #2 (P1 -> 18).
    cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, weird));

    lk::use_ability(&mut e, lk::P0, gelectrode(), 0, &[], &[lk::P1]);
    assert!(lk::tapped(&e, weird));
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Sorcery spell triggers MayDo -> untaps Gelectrode for Ping #3 (P1 -> 17).
    cast_with_floating(&mut e, lk::P0, index::DIVINATION);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, weird));

    lk::use_ability(&mut e, lk::P0, gelectrode(), 0, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
