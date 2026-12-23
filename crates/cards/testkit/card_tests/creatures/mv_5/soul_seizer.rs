//! Soul Seizer: combat damage done, it haunts a creature of that player.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("98950aaf-d0b8-420b-9e6a-c7d07d0f8588")
}

/// "When this creature deals combat damage to a player, you may transform it.
/// If you do, attach it to target creature that player controls." "You control
/// enchanted creature."
#[test]
fn it_haunts_a_creature_of_the_player_it_hit() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[card(), ogre], &[ogre], &[], &[]);
    let (seizer, theirs, mine) = (
        kit::obj(&e, P0, card()),
        kit::obj(&e, P1, ogre),
        kit::obj(&e, P0, ogre),
    );
    kit::attack(&mut e, &[seizer]);
    kit::block(&mut e, &[]);
    let offered = pass_until_targets(&mut e, P0);
    assert_eq!(offered, [theirs]);
    assert!(!offered.contains(&mine));
    kit::aim(&mut e, &[theirs], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    let haunting = e.state().object(seizer).unwrap();
    assert_eq!(
        (haunting.face_index, haunting.attached_to),
        (1, Some(theirs))
    );
    assert_eq!(e.state().object(theirs).unwrap().controller, P0);
}
