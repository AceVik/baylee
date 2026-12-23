//! Sway of the Stars: the game begins anew at seven cards and seven life.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c4fccdd5-5b51-46b9-9937-9167c108743d")
}

/// "Each player shuffles their hand, graveyard, and all permanents they own
/// into their library, then draws seven cards. Each player's life total becomes
/// 7." A stolen creature goes to its owner's library, and the spell itself is
/// still on the stack as the graveyards are emptied.
#[test]
fn everything_goes_and_seven_cards_and_seven_life_remain() {
    let (ogre, angel, bolt) = (index::GRAY_OGRE, index::SERRA_ANGEL, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[ogre], &[angel], &[card(), bolt], &[bolt]);
    let (stolen, bird) = (kit::obj(&e, P0, ogre), kit::obj(&e, P1, angel));
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(stolen)
        .unwrap()
        .set_controller(P1);
    e.refresh_offer();
    kit::into_graveyard(&mut e, P0, bolt);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 10)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!([P0, P1].map(|p| kit::life(&e, p)), [7, 7]);
    assert_eq!([P0, P1].map(|p| kit::cards_in_hand(&e, p)), [7, 7]);
    assert!(e.state().zones.list(ZoneLocation::Battlefield).is_empty());
    for (id, owner) in [(stolen, P0), (bird, P1)] {
        let object = e.state().object(id).unwrap();
        assert!(matches!(object.zone, Zone::Library | Zone::Hand));
        assert_eq!(object.zone_owner, Some(owner));
    }
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(P0)).len(),
        1,
        "the spell alone"
    );
}
