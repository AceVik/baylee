//! Star Athlete: a permanent of theirs, or five damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fb03befb-b4e4-4ae9-908d-a16d5b03b054")
}

/// Attacks and aims at the opponent's Bonesplitter; whether they give it up.
#[track_caller]
fn threaten(give_it_up: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let axe = index::BONESPLITTER;
    let mut e = kit::game_now(SEED, &[card()], &[axe], &[], &[]);
    let (athlete, theirs) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, axe));
    strike(&mut e, &[athlete]);
    kit::aim(&mut e, &[theirs], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(*player, P1, "its controller is asked");
    kit::yes_no(&mut e, give_it_up);
    kit::resolve_with(&mut e, &[theirs]);
    (e, theirs)
}

/// "Whenever this creature attacks, choose up to one target nonland
/// permanent. Its controller may sacrifice it. If they don't, this creature
/// deals 5 damage to that player."
#[test]
fn its_controller_decides() {
    let (e, theirs) = threaten(true);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 20);

    let (e, theirs) = threaten(false);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
    assert_eq!(kit::life(&e, P1), 15);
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
