//! Grinning Ignus: one red mana and its return to hand make {C}{C}{R}, at
//! sorcery speed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("eca27964-accc-46cc-8aff-a06183e61e9c")
}

/// "{R}, Return this creature to its owner's hand: Add {C}{C}{R}. Activate
/// only as a sorcery."
#[test]
fn it_returns_to_hand_for_three_mana_without_the_stack() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let ignus = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, P0, card(), 0);
    assert!(stack_is_empty(&e), "a mana ability");
    assert_eq!(kit::zone_of(&e, ignus), Zone::Hand);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Colorless), 2);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 1);
    assert_eq!(kit::pool_total(&e, P0), 3);
    assert!(kit::castable(&e, P0, card()), "{{2}}{{R}} again");
}

#[test]
fn it_waits_for_an_empty_stack() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    assert!(kit::offered(&e, card(), P0, 0));
    kit::announce(&mut e, P0, bolt, 0, 0, &[], &[P1]);
    assert!(!stack_is_empty(&e));
    assert!(!kit::offered(&e, card(), P0, 0), "a spell is on the stack");
}
