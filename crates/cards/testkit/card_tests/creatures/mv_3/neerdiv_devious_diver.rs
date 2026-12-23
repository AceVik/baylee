//! Neerdiv, Devious Diver: a mill when it taps, and a card for whatever is
//! used out of your graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b015ec84-95b9-4010-afef-d9d0cacb98dd")
}

/// "Whenever Neerdiv becomes tapped, target player mills cards equal to its
/// power."
#[test]
fn it_mills_its_power_when_it_attacks() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let diver = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, diver, CounterKind::P1P1, 1);
    strike(&mut e, &[diver]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    let milled = e.state().zones.list(ZoneLocation::Graveyard(P1)).len();
    assert_eq!(milled, 3);
}

/// "Whenever you cast a spell from your graveyard … draw a card and put a
/// +1/+1 counter on Neerdiv."
#[test]
fn a_flashback_counts_and_a_cast_from_hand_does_not() {
    let twice = index::THINK_TWICE;
    let mut e = kit::game_now(SEED, &[card()], &[], &[twice], &[]);
    let diver = kit::obj(&e, P0, card());
    let spell = in_hand(&e, P0, twice).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, twice, &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
    assert_eq!(pt(&e, diver), (2, 2));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 3, "one of each of the two");
    assert_eq!(pt(&e, diver), (3, 3));
}

/// "… or activate an ability of a card in your graveyard": the card has left
/// the graveyard to pay for it, and it was one of your graveyard all the same.
#[test]
fn an_ability_that_exiles_its_card_counts() {
    let (bears, goliath) = (index::GRIZZLY_BEARS, index::DEADBRIDGE_GOLIATH);
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[goliath], &[]);
    let (diver, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let buried = kit::into_graveyard(&mut e, P0, goliath);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 4)],
    );
    kit::use_ability(&mut e, P0, goliath, 0, &[mine], &[]);
    assert_eq!(kit::zone_of(&e, buried), Zone::Exile);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
    assert_eq!(pt(&e, diver), (3, 3));
    assert_eq!(pt(&e, mine), (7, 7), "scavenge itself");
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
