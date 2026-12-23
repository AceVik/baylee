//! Eiganjo Free-Riders: each upkeep a white creature of yours goes back to
//! its owner's hand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0e381b7e-2d32-4a9a-a327-e9dd1236dc1b")
}

/// "At the beginning of your upkeep, return a white creature you control to
/// its owner's hand."
#[test]
fn a_white_creature_of_yours_returns_and_may_be_itself() {
    let (angel, bears) = (index::SERRA_ANGEL, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card(), angel, bears], &[angel], &[], &[]);
    let (riders, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, angel));
    let (asked, mut options) = kit::card_choice(&mut e);
    options.sort();
    let mut white = vec![riders, mine];
    white.sort();
    assert_eq!((asked, options), (P0, white));
    kit::choose(&mut e, &[mine]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P0, angel), Some(mine));
    assert_eq!(kit::zone_of(&e, riders), Zone::Battlefield);
}

#[test]
fn alone_it_returns_itself() {
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &[], &[], &[]);
    let riders = kit::obj(&e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || kit::zone_of(e, riders) == Zone::Hand
    });
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        kit::choose(&mut e, &[riders]);
    }
    assert_eq!(kit::zone_of(&e, riders), Zone::Hand);
}
