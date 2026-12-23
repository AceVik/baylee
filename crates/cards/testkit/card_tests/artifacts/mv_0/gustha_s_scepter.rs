//! Gustha's Scepter: a card put aside, taken back, or lost with it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("120e9013-b07b-49d9-8b86-f6c26315581d")
}

/// The Scepter with a Bolt under it, at player 0's next main phase.
fn with_a_card_under_it() -> (Engine<RegistryLookup>, ObjectId) {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let kept = in_hand(&e, P0, bolt).unwrap();
    activate(&mut e, P0, card(), 0);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[kept]);
    kit::settle(&mut e);
    let object = e.state().object(kept).unwrap();
    assert_eq!(object.zone, Zone::Exile);
    assert_eq!([P0, P1].map(|p| object.may_look_at_exile(p)), [true, false]);
    kit::next_main(&mut e, P0);
    (e, kept)
}

/// "{T}: Return a card you own exiled with this artifact to your hand."
#[test]
fn the_card_comes_back_to_the_hand() {
    let (mut e, kept) = with_a_card_under_it();
    activate(&mut e, P0, card(), 1);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!((player, offered), (P0, vec![kept]));
    kit::choose(&mut e, &[kept]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, kept), Zone::Hand);
}

/// "When you lose control of this artifact, put all cards exiled with this
/// artifact into their owner's graveyard."
#[test]
fn the_card_is_lost_with_the_scepter() {
    let (mut e, kept) = with_a_card_under_it();
    let scepter = kit::obj(&e, P0, card());
    kill(&mut e, scepter);
    assert_eq!(kit::zone_of(&e, kept), Zone::Graveyard);
}
