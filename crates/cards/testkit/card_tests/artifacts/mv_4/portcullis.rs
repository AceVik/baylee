//! Portcullis: two are inside, the third waits outside until the gate falls.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("6230c179-0263-4fa4-b0ff-f2cb621de147")
}

/// "Whenever a creature enters, if there are two or more other creatures on the battlefield, exile
/// that creature. Return that card to the battlefield under its owner's control when this artifact
/// leaves the battlefield."
#[test]
fn the_third_creature_waits_in_exile_for_the_gate_to_go() {
    let (bears, giant, disenchant) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::DISENCHANT);
    let mine = [card(), giant];
    let mut e = kit::game_now(SEED, &mine, &[], &[bears, gray_ogre(), disenchant], &[]);
    let gate = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    assert!(
        on_battlefield(&e, P0, bears).is_some(),
        "one other is not two"
    );

    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    kit::cast_at(&mut e, P0, gray_ogre(), &[], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);

    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, disenchant, &[gate], &[]);
    assert_eq!(kit::zone_of(&e, gate), Zone::Graveyard);
    assert!(on_battlefield(&e, P0, gray_ogre()).is_some());
}
