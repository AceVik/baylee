//! Fall from Favor, played: only the monarch's creature gets up again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e89e1fae-bac3-4cc0-a233-24b9e08a5290")
}

fn fallen() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[ornithopter()], &[gray_ogre()], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    (e, ogre)
}

#[test]
fn the_creature_stays_down_while_you_are_the_monarch() {
    let (mut e, ogre) = fallen();
    assert!(kit::tapped(&e, ogre));
    assert_eq!(e.state().monarch, Some(P0));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain
    });
    assert!(kit::tapped(&e, ogre));
}

#[test]
fn it_untaps_for_a_controller_who_is_the_monarch() {
    let (mut e, ogre) = fallen();
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state.monarch = Some(P1);
    e.refresh_offer();
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain
    });
    assert!(!kit::tapped(&e, ogre));
}
