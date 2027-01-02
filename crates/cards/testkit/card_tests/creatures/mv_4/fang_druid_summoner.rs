//! `fang_druid_summoner.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Search your library and/or graveyard for a creature card with no
/// abilities": a Serra Angel is none.
#[test]
fn a_plain_creature_is_found() {
    let druid = card_index("1a9bfe76-6c74-4393-b04e-461422a29ddb");
    let (bears, lions, angel) = (
        index::GRIZZLY_BEARS,
        index::SAVANNAH_LIONS,
        index::SERRA_ANGEL,
    );
    let mut e = lk::game_now(SEED, &[], &[], &[druid, bears, lions, angel], &[]);
    let in_library = lk::put_on_top(&mut e, P0, bears);
    lk::put_on_top(&mut e, P0, angel);
    let in_graveyard = lk::into_graveyard(&mut e, P0, lions);
    lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, druid);
    lk::go_on(&mut e);
    while matches!(e.pending(), Pending::YesNo { .. }) {
        lk::yes_no(&mut e, true);
    }
    let (player, offer) = lk::card_choice(&mut e);
    assert_eq!((player, offer.len()), (P0, 2));
    assert!(offer.contains(&in_library) && offer.contains(&in_graveyard));
    lk::choose(&mut e, &[in_graveyard]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, in_graveyard), Zone::Hand);
}
