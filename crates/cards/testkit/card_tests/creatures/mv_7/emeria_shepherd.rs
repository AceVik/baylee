//! `cards/creatures/mv_7/emeria_shepherd.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Any land returns the card to hand; a Plains may put it onto the
/// battlefield instead.
#[test]
fn a_plains_may_return_it_to_the_battlefield_and_another_land_to_hand() {
    for (land, to) in [
        (index::PLAINS, Zone::Battlefield),
        (index::ISLAND, Zone::Hand),
    ] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[index::EMERIA_SHEPHERD], &[], &[land, bears], &[]);
        let card = kit::put_on_top(&mut e, P0, bears);
        to_graveyard(&mut e, card);
        let land = in_hand(&e, P0, land).unwrap();
        e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
        kit::resolve_with(&mut e, &[card]);
        assert_eq!(kit::zone_of(&e, card), to);
    }
}

fn to_graveyard(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            card,
            ZoneLocation::Graveyard(P0),
            ZonePosition::Top,
            Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
}
