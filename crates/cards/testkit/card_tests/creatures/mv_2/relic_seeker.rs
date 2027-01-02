//! `relic_seeker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// Renowned, it may search for an Equipment card; Valeron Wardens draws a
/// card for it.
#[test]
fn renown_finds_an_equipment() {
    let seeker = card_index("1f101363-c7d1-405a-b3a9-e93b46928dbf");
    let wardens = card_index("d1202573-2105-4d4d-ae7d-7164974b6d89");
    let blade = index::BONESPLITTER;
    let mut e = lk::game_now(
        SEED,
        &[seeker, wardens],
        &[],
        &[blade, index::GRIZZLY_BEARS],
        &[],
    );
    let card = lk::put_on_top(&mut e, P0, blade);
    lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let id = lk::obj(&e, P0, seeker);
    lk::attack(&mut e, &[id]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| !stack_is_empty(e));
    lk::resolve_with(&mut e, &[card]);
    assert_eq!(pt(&e, id), (3, 3));
    assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    assert_eq!(lk::cards_in_hand(&e, P0), 2, "the Equipment and a card");
}
