//! Phelia, Exuberant Shepherd: a permanent away until the end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5d86a59a-ba1f-45f7-b829-dca6f9f3e624")
}

/// Attacks and exiles `seat`'s Bonesplitter; Phelia's size on the next turn.
#[track_caller]
fn fetch(seat: PlayerId) -> (i16, i16) {
    let axe = index::BONESPLITTER;
    let boards: [&[CardIndex]; 2] = if seat == P0 {
        [&[card(), axe], &[]]
    } else {
        [&[card()], &[axe]]
    };
    let mut e = kit::game_now(SEED, boards[0], boards[1], &[], &[]);
    let (phelia, stick) = (kit::obj(&e, P0, card()), kit::obj(&e, seat, axe));
    strike(&mut e, &[phelia]);
    kit::aim(&mut e, &[stick], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, stick), Zone::Exile);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::obj(&e, seat, axe), stick, "under its owner's control");
    pt(&e, phelia)
}

/// "At the beginning of the next end step, return that card to the
/// battlefield under its owner's control. If it entered under your control,
/// put a +1/+1 counter on Phelia."
#[test]
fn only_your_own_card_makes_it_grow() {
    assert_eq!(fetch(P0), (3, 3));
    assert_eq!(fetch(P1), (2, 2));
}

/// "Exile up to one other target nonland permanent": not itself, and none
/// is an answer.
#[test]
fn it_names_another_permanent_or_none() {
    let axe = index::BONESPLITTER;
    let mut e = kit::game_now(SEED, &[card(), axe], &[], &[], &[]);
    let (phelia, stick) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, axe));
    strike(&mut e, &[phelia]);
    assert_eq!(pass_until_targets(&mut e, P0), vec![stick]);
    kit::aim(&mut e, &[], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, stick), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, phelia), Zone::Battlefield);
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
