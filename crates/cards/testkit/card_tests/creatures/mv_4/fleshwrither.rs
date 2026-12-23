//! Fleshwrither: sacrificed, it fetches a creature of its own mana value.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("49815e6d-b9c5-4e45-949e-34d34b3543e8")
}

/// "Transfigure {1}{B}{B}"
#[test]
fn it_becomes_a_creature_of_mana_value_four() {
    let (giant, bears, angel) = (index::HILL_GIANT, index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[card()], &[], &[giant, bears, angel], &[]);
    let wanted = kit::put_on_top(&mut e, P0, giant);
    kit::put_on_top(&mut e, P0, bears);
    kit::put_on_top(&mut e, P0, angel);
    let writher = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    activate(&mut e, P0, card(), 0);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!(
        (asked, options),
        (P0, vec![wanted]),
        "mana value 4 and nothing else"
    );
    assert_eq!(kit::zone_of(&e, writher), Zone::Graveyard);
    kit::choose(&mut e, &[wanted]);
    kit::settle(&mut e);
    assert_eq!(on_battlefield(&e, P0, giant), Some(wanted));
}

#[test]
fn it_transfigures_only_as_a_sorcery() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    assert!(kit::offered(&e, card(), P0, 0));
    kit::to_step(&mut e, P1, baylee_engine::turn::Step::Draw);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    assert!(!kit::offered(&e, card(), P0, 0));
}
