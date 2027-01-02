//! `timecrafting.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// The last time counter taken from a suspended card casts it, and a card
/// that waits longer has X more.
#[test]
fn a_suspended_card_comes_sooner_or_later() {
    let (craft, visions) = (index::TIMECRAFTING, index::ANCESTRAL_VISION);
    for sooner in [true, false] {
        let mut e = lk::game_now(SEED, &[], &[], &[craft, visions], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        let card = in_hand(&e, P0, visions).unwrap();
        e.apply(P0, PlayerAction::Suspend { card }).unwrap();
        lk::settle(&mut e);
        assert_eq!(counters_on(&e, card, CounterKind::Time), 4);
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        let held = lk::cards_in_hand(&e, P0);
        lk::cast_modal(&mut e, P0, craft, usize::from(!sooner), 4, &[card], &[]);
        if sooner {
            lk::resolve_with(&mut e, &[]);
            // One card cast, three drawn.
            assert_eq!(lk::cards_in_hand(&e, P0), held + 2);
        } else {
            assert_eq!(counters_on(&e, card, CounterKind::Time), 8);
        }
    }
}
