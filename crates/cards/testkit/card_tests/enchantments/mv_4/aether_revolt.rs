//! `aether_revolt.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Two energy at once are two damage; and after a permanent has left, damage
/// outside combat is two more.
#[test]
fn energy_is_damage() {
    let revolt = card_index("b73661a6-d136-4c65-804c-461e83484f4b");
    let bears = index::GRIZZLY_BEARS;
    let hand = [index::ATTUNE_WITH_AETHER, index::SHOCK, index::SHOCK];
    let mut e = lk::game_now(SEED, &[revolt, bears], &[], &hand, &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, index::ATTUNE_WITH_AETHER);
    lk::go_on(&mut e);
    lk::choose(&mut e, &[]);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), 18);
    let own = lk::obj(&e, P0, bears);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, P0, index::SHOCK, &[own], &[]);
    assert_eq!(lk::zone_of(&e, own), Zone::Graveyard);
    lk::cast_at(&mut e, P0, index::SHOCK, &[], &[P1]);
    assert_eq!(lk::life(&e, P1), 14);
}
