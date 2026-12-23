//! "Target player can't play lands this turn": the player aimed at, whoever's
//! turn it is, and only for that turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::P0;

fn may_play_a_land(e: &Engine<RegistryLookup>) -> bool {
    let Pending::Priority { player, legal } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    *player == P0 && !legal.lands.is_empty()
}

/// Player 0's main phase with `card` in hand, or on the battlefield, beside a
/// Plains, and mana for it.
fn table(revision: u16, card: CardIndex, on_the_battlefield: bool) -> Engine<RegistryLookup> {
    let board = if on_the_battlefield {
        vec![card]
    } else {
        vec![]
    };
    let mut hand = vec![plains()];
    if !on_the_battlefield {
        hand.push(card);
    }
    let mut e = lk::game_at(revision, SEED, &board, &[], &hand, &[]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    assert!(may_play_a_land(&e));
    e
}

/// Pardic Miner (ODY #212): "Sacrifice this creature: Target player can't play
/// lands this turn."
#[test]
fn pardic_miner_stops_the_lands_for_a_turn() {
    let card = index::PARDIC_MINER;
    let mut e = table(baylee_core::preset::RULES_REVISION, card, true);
    let miner = lk::obj(&e, P0, card);
    lk::use_ability(&mut e, P0, card, 0, &[], &[P0]);
    assert_eq!(lk::zone_of(&e, miner), Zone::Graveyard);
    assert!(!may_play_a_land(&e));
    lk::next_main(&mut e, P0);
    assert!(may_play_a_land(&e), "only this turn");
    assert!(lk::offers_no_ability_at(5, card), "it was a stub");
}

/// Turf Wound (INV #177): "Target player can't play lands this turn. Draw a
/// card."
#[test]
fn turf_wound_stops_the_lands_and_draws() {
    let card = index::TURF_WOUND;
    let mut e = table(baylee_core::preset::RULES_REVISION, card, false);
    lk::cast_at(&mut e, P0, card, &[], &[P0]);
    assert!(!may_play_a_land(&e));
    assert_eq!(
        lk::cards_in_hand(&e, P0),
        2,
        "the Plains and the card drawn"
    );
    lk::next_main(&mut e, P0);
    assert!(may_play_a_land(&e));
}

/// Solfatara (VIS #94): "Target player can't play lands this turn. Draw a card
/// at the beginning of the next turn's upkeep." Below rules revision 6 it only
/// drew.
#[test]
fn solfatara_stops_the_lands_and_draws_an_upkeep_later() {
    let card = index::SOLFATARA;
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = table(revision, card, false);
        lk::cast_at(&mut e, P0, card, &[], &[P0]);
        assert_eq!(may_play_a_land(&e), revision == 5, "revision {revision}");
        assert_eq!(lk::cards_in_hand(&e, P0), 1);
        reach_their_main_phase(&mut e, lk::P1);
        assert_eq!(lk::cards_in_hand(&e, P0), 2, "their upkeep is over");
        lk::next_main(&mut e, P0);
        assert!(may_play_a_land(&e));
    }
}
