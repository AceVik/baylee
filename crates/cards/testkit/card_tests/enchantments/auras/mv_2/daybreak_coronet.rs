//! `daybreak_coronet.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// It needs another Aura on the creature, to be cast and to stay.
#[test]
fn it_falls_off_with_the_other_aura() {
    let coronet = card_index("0f5ac364-447b-4c43-9aed-6098dc0bab82");
    let strength = index::HOLY_STRENGTH;
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[coronet, strength, index::DISENCHANT],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    assert!(!lk::castable(&e, P0, coronet));
    lk::cast_at(&mut e, P0, strength, &[bears], &[]);
    lk::cast_at(&mut e, P0, coronet, &[bears], &[]);
    assert_eq!(pt(&e, bears), (6, 7));
    let (aura, crown) = (lk::obj(&e, P0, strength), lk::obj(&e, P0, coronet));
    lk::cast_at(&mut e, P0, index::DISENCHANT, &[aura], &[]);
    assert_eq!(lk::zone_of(&e, crown), Zone::Graveyard);
    assert_eq!(pt(&e, bears), (2, 2));
}
