//! `nightmare_shepherd.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The dead creature is exiled for a 1/1 Nightmare copy of it; a token that
/// dies, that copy included, is worth nothing.
#[test]
fn a_dead_creature_comes_back_as_a_small_nightmare() {
    let shepherd = card_index("b8ee0dfc-f588-43b6-ab96-f3a3c58a8a3d");
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(
        SEED,
        &[shepherd, index::GRIZZLY_BEARS],
        &[],
        &[bolt, bolt],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, bolt);
    lk::aim(&mut e, &[bears], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);
    let copy = tokens_of(&e, P0)[0];
    assert_eq!(pt(&e, copy), (1, 1));
    let copied = e.state().object(copy).unwrap();
    let subtypes = &copied.characteristics().subtypes;
    assert!(subtypes.contains(baylee_core::generated::subtypes::creature::NIGHTMARE));
    assert!(subtypes.contains(baylee_core::generated::subtypes::creature::BEAR));
    lk::cast_at(&mut e, P0, bolt, &[copy], &[]);
    assert!(matches!(e.pending(), Pending::Priority { .. }));
    assert!(tokens_of(&e, P0).is_empty());
}
