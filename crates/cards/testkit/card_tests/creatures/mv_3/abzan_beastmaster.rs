//! `cards/creatures/mv_3/abzan_beastmaster.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// A tie for the greatest toughness is enough, a smaller one is not.
#[test]
fn it_draws_with_the_greatest_toughness_or_a_tie() {
    for (mine, theirs, extra) in [
        (index::HILL_GIANT, index::HILL_GIANT, 1),
        (index::GRIZZLY_BEARS, index::HILL_GIANT, 0),
    ] {
        let card = index::ABZAN_BEASTMASTER;
        let mut e = kit::game_now(SEED, &[card, mine], &[theirs], &[], &[]);
        let hand = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Hand(P0)).len();
        let before = hand(&e);
        kit::next_main(&mut e, P0);
        assert_eq!(
            hand(&e) - before,
            1 + extra,
            "the draw step's card, and the Beastmaster's"
        );
    }
}
