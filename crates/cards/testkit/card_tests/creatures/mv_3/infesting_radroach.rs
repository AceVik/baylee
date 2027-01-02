//! `infesting_radroach.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever an opponent mills a nonland card": four lands and one other card
/// are one such card. Glowing One gains a life for it.
#[test]
fn a_milled_card_brings_it_back() {
    let roach = card_index("064f371c-e4f2-423b-9f35-443191dfbb4c");
    let glowing = card_index("b30eae2a-bc1c-45a3-93ae-e1c30d26797c");
    let mut e = lk::game_now(
        SEED,
        &[glowing],
        &[],
        &[roach, index::TOME_SCOUR],
        &[index::GRIZZLY_BEARS],
    );
    let id = lk::into_graveyard(&mut e, P0, roach);
    lk::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::TOME_SCOUR);
    lk::aim_player(&mut e, P1);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, id), Zone::Hand);
    assert_eq!(lk::life(&e, P0), 21);
}
