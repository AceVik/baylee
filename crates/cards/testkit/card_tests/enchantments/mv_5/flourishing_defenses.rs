//! `flourishing_defenses.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever a -1/-1 counter is put on a creature": three counters are three
/// Elves, and the creature may be anybody's and die of them.
#[test]
fn three_counters_bring_three_elves() {
    let defenses = card_index("f1b26eb1-6337-42d6-a475-53ad6427f00f");
    let (skinrender, giant) = (index::SKINRENDER, index::HILL_GIANT);
    let mut e = lk::game_now(SEED, &[defenses], &[giant], &[skinrender], &[]);
    let id = lk::obj(&e, P1, giant);
    lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, skinrender);
    lk::resolve_with(&mut e, &[id]);
    assert_eq!(lk::zone_of(&e, id), Zone::Graveyard);
    assert_eq!(lk::token_names(&e, P0).len(), 3);
}
