//! `meek_attack.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Power and toughness together are five at most, and the creature is gone by
/// the next end step.
#[test]
fn a_small_creature_attacks_at_once_and_is_sacrificed() {
    let attack = card_index("b9fff42d-31cf-4edf-8353-4a3b996bb77b");
    let hand = [index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = lk::game_now(SEED, &[attack], &[], &hand, &[]);
    let bears = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    activate(&mut e, P0, attack, 0);
    assert_eq!(lk::card_choice(&mut e), (P0, vec![bears]));
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(lk::attackers_offered(&mut e), [bears]);
    lk::declare(&mut e, &[bears]);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}
