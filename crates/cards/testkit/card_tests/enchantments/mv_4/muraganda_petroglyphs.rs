//! `muraganda_petroglyphs.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Creatures with no abilities get +2/+2", everybody's, until one of them
/// has an ability.
#[test]
fn a_creature_with_an_ability_is_left_out() {
    let stones = card_index("e6eff050-f1f6-49ce-a92e-1d1e13e51084");
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let hand = [index::RAISE_THE_ALARM, index::JUMP];
    let mut e = lk::game_now(SEED, &[stones, bears, angel], &[bears], &hand, &[]);
    let (mine, theirs) = (lk::obj(&e, P0, bears), lk::obj(&e, P1, bears));
    assert_eq!((pt(&e, mine), pt(&e, theirs)), ((4, 4), (4, 4)));
    assert_eq!(pt(&e, lk::obj(&e, P0, angel)), (4, 4));
    lk::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, P0, index::JUMP, &[mine], &[]);
    assert_eq!(pt(&e, mine), (2, 2), "it has flying");
    cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
    lk::settle(&mut e);
    let soldiers: Vec<_> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| o.card.is_none()))
        .map(|id| pt(&e, id))
        .collect();
    assert_eq!(soldiers, [(3, 3), (3, 3)]);
}
