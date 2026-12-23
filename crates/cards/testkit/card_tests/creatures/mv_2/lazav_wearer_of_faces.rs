//! Lazav, Wearer of Faces: the Clue it finds is the mask it wears.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4ec0b64d-c793-47a6-9c26-9ad4d9e9c182")
}

/// "Whenever Lazav attacks, exile target card from a graveyard, then
/// investigate." and "Whenever you sacrifice a Clue, you may have Lazav become
/// a copy of a creature card exiled with it until end of turn."
#[test]
fn a_sacrificed_clue_makes_lazav_the_exiled_angel() {
    let angel = index::SERRA_ANGEL;
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[angel]);
    let lazav = kit::obj(&e, P0, card());
    let mask = kit::into_graveyard(&mut e, P1, angel);
    strike(&mut e, &[lazav]);
    kit::aim(&mut e, &[mask], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mask), Zone::Exile);
    let clue = tokens_of(&e, P0);
    assert_eq!(clue.len(), 1);
    assert_eq!(pt(&e, lazav), (2, 3));

    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: clue[0],
            ability_index: 0,
        },
    )
    .unwrap();
    kit::resolve_with(&mut e, &[mask]);
    assert_eq!(pt(&e, lazav), (4, 4));
    assert!(keywords(&e, lazav).contains(KeywordSet::FLYING));

    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, lazav), (2, 3), "until end of turn");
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
