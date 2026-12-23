//! Stromgald Spy: unblocked, it may open the defending player's hand for as
//! long as it stays, and deals no combat damage then.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b7aa0625-c691-4219-b099-3798b349d09c")
}

#[test]
fn the_hand_stays_open_while_the_spy_lives() {
    let hand = [index::MURDER];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[index::SHOCK]);
    let spy = kit::obj(&e, P0, card());
    assert!(!e.state().hand_revealed(P1));
    kit::attack(&mut e, &[spy]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, P1), 20, "it assigned no combat damage");
    assert!(e.state().hand_revealed(P1));
    assert!(!e.state().hand_revealed(P0));
    kit::next_main(&mut e, P0);
    assert!(e.state().hand_revealed(P1), "it lasts as long as the Spy");
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, index::MURDER, &[spy], &[]);
    assert!(!e.state().hand_revealed(P1), "over as the Spy leaves");
}

/// "You may": declined, the Spy deals its damage and sees nothing.
#[test]
fn declined_it_deals_its_damage() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[index::SHOCK]);
    let spy = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[spy]);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, false);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, P1), 18);
    assert!(!e.state().hand_revealed(P1));
}
