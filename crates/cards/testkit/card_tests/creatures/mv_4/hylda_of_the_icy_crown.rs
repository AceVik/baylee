//! `hylda_of_the_icy_crown.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "You may pay {1}. When you do, choose one": an Elemental for a creature
/// tapped by your spell.
#[test]
fn a_tapped_creature_may_be_an_elemental() {
    let hylda = card_index("1733c71b-fd28-48dd-8a3d-41afd4b22f0e");
    let (bears, tap) = (index::GRIZZLY_BEARS, index::PRESSURE_POINT);
    let mut e = lk::game_now(SEED, &[hylda], &[bears], &[tap], &[]);
    let theirs = lk::obj(&e, P1, bears);
    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, tap);
    lk::aim(&mut e, &[theirs], &[]);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(lk::token_names(&e, P0), ["Elemental"]);
    assert_eq!(lk::pool_total(&e, P0), 0);
}
