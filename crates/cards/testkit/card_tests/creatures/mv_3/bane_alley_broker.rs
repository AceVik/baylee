//! Bane Alley Broker: cards given to its keeping and asked back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4993e373-4b76-4582-a789-6a3123e7ca89")
}

/// "{T}: Draw a card, then exile a card from your hand face down. You may look
/// at cards exiled with this creature. {U}{B}, {T}: Return a card exiled with
/// this creature to its owner's hand."
#[test]
fn a_card_goes_into_its_keeping_and_comes_back() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let kept = in_hand(&e, P0, bolt).unwrap();
    activate(&mut e, P0, card(), 0);
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered.len(), 2, "drawn first");
    kit::choose(&mut e, &[kept]);
    kit::settle(&mut e);
    let object = e.state().object(kept).unwrap();
    assert_eq!(object.zone, Zone::Exile);
    assert_eq!([P0, P1].map(|p| object.may_look_at_exile(p)), [true, false]);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    activate(&mut e, P0, card(), 1);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!((player, offered), (P0, vec![kept]));
    kit::choose(&mut e, &[kept]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P0, bolt), Some(kept));
}
