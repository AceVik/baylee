//! Waterbender's Restoration: as many creatures as were bent for.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const RESTORATION: CardIndex = index::WATERBENDER_S_RESTORATION;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ELVES: CardIndex = index::LLANOWAR_ELVES;

/// "Waterbend {X}", "Exile X target creatures you control. Return those cards
/// to the battlefield under their owner's control at the beginning of the next
/// end step": X is paid by tapping the creatures themselves.
#[test]
fn two_creatures_pay_for_their_own_way_out() {
    let mut e = kit::game_now(SEED, &[BEARS, ELVES], &[BEARS], &[RESTORATION], &[]);
    let both = [kit::obj(&e, P0, BEARS), kit::obj(&e, P0, ELVES)];
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    let card = in_hand(&e, P0, RESTORATION).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
    let mut asked = false;
    while !matches!(e.pending(), Pending::Priority { .. }) {
        match e.pending().clone() {
            Pending::ChooseNumber { .. } => {
                e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::ChooseTargets { options, .. } => {
                asked = true;
                assert_eq!(options.len(), 2, "only your own");
                kit::aim(&mut e, &both, &[]);
            }
            _ => kit::choose(&mut e, &both),
        }
    }
    assert!(asked);
    assert_eq!(both.map(|id| kit::tapped(&e, id)), [true; 2]);
    kit::settle(&mut e);
    assert_eq!(both.map(|id| kit::zone_of(&e, id)), [Zone::Exile; 2]);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(both.map(|id| kit::zone_of(&e, id)), [Zone::Battlefield; 2]);
    assert_eq!(both.map(|id| kit::tapped(&e, id)), [false; 2]);
}
