//! `immobilizer_eldrazi.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Each creature with toughness greater than its power can't block this
/// turn" is asked as blockers are declared: one that grew since is held, one
/// that did not is free.
#[test]
fn what_has_grown_tougher_by_the_declaration_cannot_block() {
    let eldrazi = card_index("416f9656-9247-4ef2-971b-1515fc8e031b");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[eldrazi], &[bears, index::HILL_GIANT], &[], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    lk::use_ability(&mut e, P0, eldrazi, 0, &[], &[]);
    let (grown, free) = (lk::obj(&e, P1, bears), lk::obj(&e, P1, index::HILL_GIANT));
    let tougher = CounterKind::Plus {
        power: 0,
        toughness: 1,
    };
    lk::set_counters(&mut e, grown, tougher, 1);
    let attacker = lk::obj(&e, P0, eldrazi);
    let offer = lk::attack(&mut e, &[attacker]);
    assert!(!lk::may_block(&offer, grown, attacker));
    assert!(lk::may_block(&offer, free, attacker));
}
