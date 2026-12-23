//! Leadership Vacuum: the player's commanders go home, and nothing else does.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5f9dd005-1648-451e-b888-69ef81331c95")
}

/// "Target player returns each commander they control from the battlefield to
/// the command zone. Draw a card." One they have taken from you goes to your
/// command zone; your own on the battlefield stays.
#[test]
fn each_commander_they_control_goes_to_its_owners_command_zone() {
    let (ogre, bears, angel) = (index::GRAY_OGRE, index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[angel, ogre], &[ogre, bears], &[card()], &[]);
    let taken = kit::obj(&e, P0, ogre);
    let (own, theirs) = (kit::obj(&e, P0, angel), kit::obj(&e, P1, ogre));
    let common = kit::obj(&e, P1, bears);
    for id in [taken, own, theirs] {
        kit::crown(&mut e, id);
    }
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(taken)
        .unwrap()
        .set_controller(P1);
    e.refresh_offer();
    let before = kit::cards_in_hand(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(
        [taken, theirs].map(|c| kit::zone_of(&e, c)),
        [Zone::Command; 2]
    );
    assert_eq!(
        [own, common].map(|c| kit::zone_of(&e, c)),
        [Zone::Battlefield; 2]
    );
    let home = e.state().zones.list(ZoneLocation::Command(P0));
    assert!(home.contains(&taken), "to its owner's");
    assert_eq!(kit::cards_in_hand(&e, P0), before, "one spent, one drawn");
}
