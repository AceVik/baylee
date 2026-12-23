//! Campfire: every commander of yours comes to hand, and the rest of the
//! graveyard is shuffled away.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("011ff7a5-6bce-4784-a19b-e74f7b49b8f1")
}

/// "{1}, {T}: You gain 2 life."
#[test]
fn it_warms() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(kit::life(&e, P0), 22);
}

/// "Put all commanders you own from the command zone and from your graveyard
/// into your hand. Then shuffle your graveyard into your library." Both come,
/// an opponent's stays where it is, and their owner may still keep one of them
/// in the command zone (CR 903.9b), which is asked and declined here.
#[test]
fn both_commanders_come_to_hand_and_the_graveyard_is_shuffled_away() {
    let (ogre, bears, bolt) = (
        index::GRAY_OGRE,
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[card()], &[], &[ogre, bears, bolt], &[ogre]);
    let waiting = kit::in_command_zone(&mut e, P0, ogre);
    let theirs = kit::in_command_zone(&mut e, P1, ogre);
    let fallen = kit::into_graveyard(&mut e, P0, bears);
    let burnt = kit::into_graveyard(&mut e, P0, bolt);
    kit::crown(&mut e, fallen);
    let fire = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    activate(&mut e, P0, card(), 1);
    for _ in 0..8 {
        if matches!(e.pending(), Pending::YesNo { .. }) {
            kit::yes_no(&mut e, false);
        } else if stack_is_empty(&e) {
            break;
        } else {
            kit::pass_once(&mut e);
        }
    }
    assert_eq!(
        [waiting, fallen].map(|c| kit::zone_of(&e, c)),
        [Zone::Hand; 2]
    );
    assert_eq!(kit::zone_of(&e, theirs), Zone::Command);
    assert_eq!(kit::zone_of(&e, burnt), Zone::Library);
    assert_eq!(kit::zone_of(&e, fire), Zone::Exile, "exiled for the cost");
    assert!(e.state().zones.list(ZoneLocation::Graveyard(P0)).is_empty());
}
