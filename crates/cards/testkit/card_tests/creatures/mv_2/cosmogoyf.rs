//! Cosmogoyf: as big as what you lost for good.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const GOYF: CardIndex = index::COSMOGOYF;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

fn exile(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) {
    let id = in_hand(e, seat, card).unwrap();
    let state = e.dev_state_mut(seat).unwrap();
    state
        .move_object(
            id,
            ZoneLocation::Exile,
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
}

/// "Cosmogoyf's power is equal to the number of cards you own in exile and its
/// toughness is equal to that number plus 1": yours, not theirs.
#[test]
fn it_counts_your_cards_in_exile() {
    let mut e = kit::game_now(SEED, &[GOYF], &[], &[BEARS, BEARS], &[BEARS]);
    let goyf = kit::obj(&e, P0, GOYF);
    assert_eq!(pt(&e, goyf), (0, 1));
    exile(&mut e, P1, BEARS);
    assert_eq!(pt(&e, goyf), (0, 1));
    exile(&mut e, P0, BEARS);
    exile(&mut e, P0, BEARS);
    assert_eq!(pt(&e, goyf), (2, 3));
}
