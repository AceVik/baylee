//! Malcolm, Alluring Scoundrel: the fourth hit casts what it discards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3bba3b36-f8d7-4fd6-892a-797226210b6e")
}

/// Hits with this many chorus counters on Malcolm already, discards a Bolt
/// and answers every question after that with yes, at the opponent.
#[track_caller]
fn hit_with(before: u16) -> Engine<RegistryLookup> {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let malcolm = kit::obj(&e, P0, card());
    let discard = in_hand(&e, P0, bolt).unwrap();
    kit::set_counters(&mut e, malcolm, counters::CHORUS, before);
    strike(&mut e, &[malcolm]);
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options.len(), 2, "the Bolt and the card just drawn");
    kit::choose(&mut e, &[discard]);
    loop {
        match e.pending() {
            Pending::YesNo { .. } => kit::yes_no(&mut e, true),
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[discard]),
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[], &[P1]),
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, malcolm, counters::CHORUS), before + 1);
    assert_eq!(kit::zone_of(&e, discard), Zone::Graveyard);
    e
}

/// "Put a chorus counter on it. Draw a card, then discard a card. If there are
/// four or more chorus counters on Malcolm, you may cast the discarded card
/// without paying its mana cost."
#[test]
fn the_fourth_chorus_casts_the_discarded_bolt() {
    assert_eq!(kit::life(&hit_with(3), P1), 15);
    assert_eq!(kit::life(&hit_with(2), P1), 18);
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
