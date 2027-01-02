//! `death_s_oasis.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// The creature that died measures the card that returns: not itself, and
/// nothing above it.
#[test]
fn a_lesser_creature_card_returns_for_one_that_died() {
    let oasis = card_index("b10f6915-96b6-4e87-8171-4d3e96bfd48c");
    let hand = [index::ORNITHOPTER, index::HILL_GIANT, index::LIGHTNING_BOLT];
    let mut e = lk::game_now(SEED, &[oasis, index::GRIZZLY_BEARS], &[], &hand, &[]);
    let small = lk::into_graveyard(&mut e, P0, index::ORNITHOPTER);
    let giant = lk::into_graveyard(&mut e, P0, index::HILL_GIANT);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    lk::aim(&mut e, &[bears], &[]);
    lk::resolve_with(&mut e, &[bears, giant, small]);
    assert_eq!(lk::zone_of(&e, small), Zone::Hand);
    for stays in [bears, giant] {
        assert_eq!(lk::zone_of(&e, stays), Zone::Graveyard);
    }
}
