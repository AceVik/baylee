//! `nicanzil_current_conductor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// What the creature found decides which of the two abilities triggers.
#[test]
fn a_land_and_another_card_do_different_things() {
    let nicanzil = card_index("4cb86fb6-3e06-4c67-aee0-d5952178f664");
    let scout = index::MERFOLK_BRANCHWALKER;
    for (found, land) in [(index::FOREST, true), (index::GRIZZLY_BEARS, false)] {
        let mut e = lk::game_now(SEED, &[nicanzil], &[], &[scout, found], &[]);
        let id = lk::obj(&e, P0, nicanzil);
        let top = lk::put_on_top(&mut e, P0, found);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, scout);
        lk::resolve_with(&mut e, &[top]);
        if land {
            assert_eq!(lk::zone_of(&e, top), Zone::Battlefield);
            assert!(lk::tapped(&e, top));
        }
        assert_eq!(pt(&e, id), if land { (2, 3) } else { (3, 4) });
    }
}
