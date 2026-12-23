//! Tevesh Szat: Thrulls, a sacrifice that is worth more for a commander, and
//! every commander of the table.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("79a1783f-ea7e-4cdf-95f5-53b383d38c66")
}

/// "+2: Create two 0/1 black Thrull creature tokens."
#[test]
fn two_thrulls_serve() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    let thrulls = tokens_of(&e, P0);
    assert_eq!(
        thrulls.iter().map(|t| pt(&e, *t)).collect::<Vec<_>>(),
        [(0, 1); 2]
    );
}

/// "+1: You may sacrifice another creature or planeswalker. If you do, draw
/// two cards, then draw another card if the sacrificed permanent was a
/// commander."
#[test]
fn a_commander_is_worth_one_card_more_and_nothing_is_worth_none() {
    for (gives, crowned, drawn) in [(true, false, 2), (true, true, 3), (false, false, 0)] {
        let ogre = index::GRAY_OGRE;
        let mut e = kit::game_now(SEED, &[card(), ogre], &[ogre], &[], &[]);
        let victim = kit::obj(&e, P0, ogre);
        if crowned {
            kit::crown(&mut e, victim);
        }
        let before = kit::cards_in_hand(&e, P0);
        activate(&mut e, P0, card(), 1);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        kit::yes_no(&mut e, gives);
        kit::resolve_with(&mut e, &[victim]);
        assert_eq!(
            kit::cards_in_hand(&e, P0) - before,
            drawn,
            "{gives} {crowned}"
        );
        assert_eq!(kit::zone_of(&e, victim) == Zone::Battlefield, !gives);
        assert!(on_battlefield(&e, P0, card()).is_some(), "never himself");
    }
}

/// "-10: Gain control of all commanders. Put all commanders from the command
/// zone onto the battlefield under your control."
#[test]
fn every_commander_of_the_table_serves_him() {
    let (ogre, bears) = (index::GRAY_OGRE, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card()], &[ogre, bears], &[bears], &[bears]);
    let szat = kit::obj(&e, P0, card());
    let fielded = kit::obj(&e, P1, ogre);
    let common = kit::obj(&e, P1, bears);
    kit::crown(&mut e, fielded);
    let waiting = [P0, P1].map(|p| kit::in_command_zone(&mut e, p, bears));
    kit::set_counters(&mut e, szat, CounterKind::Loyalty, 10);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    for id in [fielded, waiting[0], waiting[1]] {
        let object = e.state().object(id).unwrap();
        assert_eq!((object.zone, object.controller), (Zone::Battlefield, P0));
    }
    assert_eq!(
        e.state().object(common).unwrap().controller,
        P1,
        "no commander"
    );
}
