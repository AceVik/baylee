//! Endless Whispers, played: the dead change sides at the end step, back and forth.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("47630b28-c0bc-4911-8d76-33c6fcabf2d7")
}

#[test]
fn a_dead_creature_rises_for_the_opponent_of_its_controller() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre()],
        &[lightning_bolt(), lightning_bolt()],
        &[],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, lightning_bolt());
    kit::aim(&mut e, &[ogre], &[]);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    assert_eq!(
        e.state().object(ogre).unwrap().controller,
        P0,
        "you were its controller's opponent"
    );
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, lightning_bolt());
    kit::aim(&mut e, &[ogre], &[]);
    kit::resolve_with(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.active == P0);
    assert_eq!(e.state().object(ogre).unwrap().controller, P1, "and back");
}
