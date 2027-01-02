//! `killian_ink_duelist.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// A creature card in a graveyard is no creature, so Zombify costs all of its
/// mana; below rules revision 10 it cost {2} less.
#[test]
fn a_creature_card_is_no_creature() {
    for (revision, cheaper) in [(9, true), (10, false)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::KILLIAN_INK_DUELIST],
            &[index::GRIZZLY_BEARS],
            &[index::ZOMBIFY, index::MURDER, index::CRAW_WURM],
            &[],
        );
        lk::into_graveyard(&mut e, P0, index::CRAW_WURM);
        lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
        assert!(lk::castable(&e, P0, index::MURDER), "it targets a creature");
        assert_eq!(
            lk::castable(&e, P0, index::ZOMBIFY),
            cheaper,
            "revision {revision}"
        );
    }
}
