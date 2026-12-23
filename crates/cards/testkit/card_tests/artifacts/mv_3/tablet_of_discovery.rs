//! Tablet of Discovery — {2}{R} — Artifact
//! One card out of the graveyard, for one turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("19cf5798-4600-4a66-b1c7-de77bde157d0")
}

/// "When this artifact enters, mill a card. You may play that card this turn."
/// The land comes from the graveyard as the turn's land, and the card that was
/// there before stays where it is.
#[test]
fn the_milled_card_may_be_played_and_no_other() {
    let (swamp, bolt) = (index::SWAMP, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), swamp, bolt], &[]);
    let old = kit::into_graveyard(&mut e, P0, bolt);
    let milled = kit::put_on_top(&mut e, P0, swamp);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 2)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::zone_of(&e, milled), Zone::Graveyard);
    let legal = priority_offer(&e);
    assert!(legal.lands.contains(&milled));
    assert!(!legal.castable.contains(&old), "only that card");
    e.apply(P0, PlayerAction::PlayLand { card: milled })
        .unwrap();
    assert_eq!(kit::zone_of(&e, milled), Zone::Battlefield);
}

/// The leave ends with the turn.
#[test]
fn next_turn_the_card_is_only_a_card_in_a_graveyard() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::SWAMP], &[]);
    let milled = kit::put_on_top(&mut e, P0, index::SWAMP);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::next_main(&mut e, P0);
    assert!(!priority_offer(&e).lands.contains(&milled));
}

/// "{T}: Add {R}{R}. Spend this mana only to cast instant and sorcery spells."
#[test]
fn the_two_red_pay_for_an_instant_and_for_no_creature() {
    let (bolt, prey) = (index::LIGHTNING_BOLT, index::RAGING_GOBLIN);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, prey], &[]);
    activate(&mut e, P0, card(), 2);
    assert_eq!(kit::pool_total(&e, P0), 2);
    assert!(kit::castable(&e, P0, bolt));
    assert!(!kit::castable(&e, P0, prey));
}
